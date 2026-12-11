"""Casos de uso: orquestram domínio e portas, sem conhecer adaptadores concretos."""

from __future__ import annotations

from dataclasses import dataclass
from decimal import Decimal

from .domain import (
    DomainError,
    DomainEvent,
    Money,
    Order,
    OrderId,
    OrderLine,
    OrderStatus,
    ProductId,
    Quantity,
    ShippingAddress,
)
from .ports import Clock, EventSink, IdGenerator, OrderRepository, PaymentGateway


@dataclass(frozen=True, slots=True)
class PlaceOrderResult:
    order_id: OrderId
    status: OrderStatus
    events: tuple[DomainEvent, ...]


@dataclass(frozen=True, slots=True)
class ConfirmOrderResult:
    order_id: OrderId
    status: OrderStatus
    transaction_id: str
    events: tuple[DomainEvent, ...]


class PlaceOrder:
    """CQRS write side: cria um rascunho e publica eventos resultantes."""

    def __init__(
        self,
        orders: OrderRepository,
        ids: IdGenerator,
        clock: Clock,
        events: EventSink,
    ) -> None:
        self.orders = orders
        self.ids = ids
        self.clock = clock
        self.events = events

    def __call__(
        self,
        customer_id: str,
        lines: list[tuple[str, int, str]],
        zip_code: str,
        city: str,
    ) -> PlaceOrderResult:
        order_lines = [
            OrderLine(ProductId(product_id), Quantity(qty), Money(Decimal(amount)))
            for product_id, qty, amount in lines
        ]
        order = Order(
            id=self.ids.new_order_id(),
            customer_id=customer_id,
            lines=order_lines,
            shipping_address=ShippingAddress(zip_code, city),
        )
        self.orders.save(order)
        pending = order.pull_events()
        self.events.publish(pending)
        return PlaceOrderResult(order.id, order.status, pending)


class ConfirmOrder:
    """Confirma e cobra; falha de pagamento não deixa pedido confirmado."""

    def __init__(
        self,
        orders: OrderRepository,
        payments: PaymentGateway,
        clock: Clock,
        events: EventSink,
    ) -> None:
        self.orders = orders
        self.payments = payments
        self.clock = clock
        self.events = events

    def __call__(self, order_id: OrderId) -> ConfirmOrderResult:
        order = self._load(order_id)
        at = self.clock.now()
        total = order.total
        transaction_id = self.payments.charge(order.id, str(total.amount), total.currency)
        order.confirm(at)
        order.mark_paid(at)
        self.orders.save(order)
        pending = order.pull_events()
        self.events.publish(pending)
        return ConfirmOrderResult(order.id, order.status, transaction_id, pending)

    def _load(self, order_id: OrderId) -> Order:
        order = self.orders.get(order_id)
        if order is None:
            raise DomainError(f"pedido não encontrado: {order_id}")
        return order


class RejectOrder:
    def __init__(self, orders: OrderRepository, clock: Clock, events: EventSink) -> None:
        self.orders = orders
        self.clock = clock
        self.events = events

    def __call__(self, order_id: OrderId, reason: str) -> tuple[DomainEvent, ...]:
        order = self.orders.get(order_id)
        if order is None:
            raise DomainError(f"pedido não encontrado: {order_id}")
        order.reject(self.clock.now(), reason)
        self.orders.save(order)
        pending = order.pull_events()
        self.events.publish(pending)
        return pending


class ShipOrder:
    def __init__(self, orders: OrderRepository, clock: Clock, events: EventSink) -> None:
        self.orders = orders
        self.clock = clock
        self.events = events

    def __call__(self, order_id: OrderId, tracking_code: str) -> tuple[DomainEvent, ...]:
        order = self.orders.get(order_id)
        if order is None:
            raise DomainError(f"pedido não encontrado: {order_id}")
        order.ship(self.clock.now(), tracking_code)
        self.orders.save(order)
        pending = order.pull_events()
        self.events.publish(pending)
        return pending


class OrderReadModel:
    """CQRS read side: projeção plana, construída pelo que foi publicado."""

    def __init__(self) -> None:
        self._rows: dict[str, dict[str, str]] = {}

    def project(self, events: tuple[DomainEvent, ...]) -> None:
        for event in events:
            row = self._rows.setdefault(
                event.order_id,
                {"id": event.order_id, "status": OrderStatus.DRAFT.value, "total": "0"},
            )
            if event.event_type == "OrderConfirmed":
                row["status"] = OrderStatus.CONFIRMED.value
                row["total"] = str(event.payload["total"])
            elif event.event_type == "OrderPaid":
                row["status"] = OrderStatus.PAID.value
            elif event.event_type == "OrderRejected":
                row["status"] = OrderStatus.REJECTED.value
                row["reason"] = str(event.payload["reason"])
            elif event.event_type == "OrderShipped":
                row["status"] = OrderStatus.SHIPPED.value
                row["tracking_code"] = str(event.payload["tracking_code"])

    def get(self, order_id: OrderId) -> dict[str, str] | None:
        row = self._rows.get(order_id)
        return None if row is None else dict(row)

    def list_by_status(self, status: OrderStatus) -> tuple[dict[str, str], ...]:
        return tuple(dict(row) for row in self._rows.values() if row["status"] == status.value)
