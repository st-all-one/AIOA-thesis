"""Adaptadores: implementações concretas das portas, na borda do sistema.

Nenhuma classe de domínio ou caso de uso importa este módulo. A direção da
dependência é sempre de fora para dentro (Hexagonal / Clean).
"""

from dataclasses import dataclass, field
from decimal import Decimal

from .domain import (
    DomainError,
    DomainEvent,
    Money,
    Order,
    OrderId,
    OrderLine,
    ProductId,
    Quantity,
    ShippingAddress,
)
from .ports import OrderRepository


class DeterministicIds:
    """Fake de IdGenerator: estável para testes e golden files."""

    def __init__(self, prefix: str = "ORD", start: int = 1) -> None:
        self.prefix = prefix
        self.next_value = start

    def new_order_id(self) -> OrderId:
        value = OrderId(f"{self.prefix}-{self.next_value:04d}")
        self.next_value += 1
        return value


class FixedClock:
    """Fake de Clock: tempo injetado, sem now() escondido."""

    def __init__(self, value: str) -> None:
        self.value = value

    def now(self) -> str:
        return self.value


class InMemoryOrderRepository:
    """Adaptador de persistência em memória; trocável por SQL sem tocar no core."""

    def __init__(self) -> None:
        self._items: dict[OrderId, Order] = {}

    def save(self, order: Order) -> None:
        self._items[order.id] = order

    def get(self, order_id: OrderId) -> Order | None:
        return self._items.get(order_id)

    def list_all(self) -> tuple[Order, ...]:
        return tuple(self._items.values())


class FakePaymentGateway:
    """Adaptador de pagamento determinístico, com falha configurável."""

    def __init__(self, *, fail_for: OrderId | None = None) -> None:
        self.fail_for = fail_for
        self.calls: list[tuple[OrderId, str, str]] = []

    def charge(self, order_id: OrderId, amount: str, currency: str) -> str:
        self.calls.append((order_id, amount, currency))
        if order_id == self.fail_for:
            raise DomainError("pagamento recusado pelo provedor")
        return f"txn-{order_id}-{len(self.calls):03d}"


@dataclass(slots=True)
class PrintEventSink:
    """Adaptador de saída: publica eventos para a projeção CQRS inscrita."""

    subscribers: list[object] = field(default_factory=list)

    def subscribe(self, subscriber: object) -> None:
        self.subscribers.append(subscriber)

    def publish(self, events: tuple[DomainEvent, ...]) -> None:
        for subscriber in self.subscribers:
            project = getattr(subscriber, "project", None)
            if callable(project):
                project(events)



def load_seed_orders(repository: OrderRepository) -> Order:
    """Fixture de domínio para demonstrar o fluxo completo sem banco externo."""
    sample = Order(
        id=OrderId("ORD-0001"),
        customer_id="customer-42",
        lines=[
            OrderLine(ProductId("SKU-A"), Quantity(2), Money(Decimal("10.50"))),
            OrderLine(ProductId("SKU-B"), Quantity(1), Money(Decimal("7.50"))),
        ],
        shipping_address=ShippingAddress("01310-100", "São Paulo"),
    )
    repository.save(sample)
    return sample


__all__ = [
    "Clock",
    "DeterministicIds",
    "EventSink",
    "FakePaymentGateway",
    "FixedClock",
    "IdGenerator",
    "InMemoryOrderRepository",
    "OrderRepository",
    "PaymentGateway",
    "PrintEventSink",
    "load_seed_orders",
]
