"""Camada de domínio: regras puras, sem I/O, sem framework, sem relógio implícito.

A estrutura segue DDD tático (Value Objects, Aggregate, evento de domínio) e a
regra da Hexagonal: nada aqui conhece repositório, banco, HTTP, fila ou relógio.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from decimal import Decimal
from enum import Enum
from typing import NewType

OrderId = NewType("OrderId", str)
ProductId = NewType("ProductId", str)


class DomainError(ValueError):
    """Violação de invariante de domínio."""


def _require(condition: bool, message: str) -> None:
    if not condition:
        raise DomainError(message)


@dataclass(frozen=True, slots=True)
class Money:
    """Value Object: imutável, igualdade por valor, sem identidade."""

    amount: Decimal
    currency: str = "BRL"

    def __post_init__(self) -> None:
        _require(len(self.currency) == 3, "currency deve ter 3 letras (ISO 4217)")
        _require(self.amount >= 0, "amount não pode ser negativo")

    def add(self, other: Money) -> Money:
        _require(self.currency == other.currency, "moedas diferentes")
        return Money(self.amount + other.amount, self.currency)

    def times(self, factor: int) -> Money:
        _require(factor >= 0, "factor não pode ser negativo")
        return Money(self.amount * factor, self.currency)


@dataclass(frozen=True, slots=True)
class Quantity:
    value: int

    def __post_init__(self) -> None:
        _require(self.value > 0, "quantidade deve ser positiva")


@dataclass(frozen=True, slots=True)
class ShippingAddress:
    zip_code: str
    city: str
    country: str = "BR"

    def __post_init__(self) -> None:
        _require(bool(self.zip_code.strip()), "CEP obrigatório")
        _require(bool(self.city.strip()), "cidade obrigatória")


@dataclass(frozen=True, slots=True)
class OrderLine:
    product_id: ProductId
    quantity: Quantity
    unit_price: Money

    @property
    def subtotal(self) -> Money:
        return self.unit_price.times(self.quantity.value)


class OrderStatus(str, Enum):
    DRAFT = "draft"
    CONFIRMED = "confirmed"
    PAID = "paid"
    SHIPPED = "shipped"
    REJECTED = "rejected"


@dataclass(frozen=True, slots=True)
class DomainEvent:
    """Evento de domínio como dado imutável: adequado para CQRS/Event Sourcing."""

    event_type: str
    order_id: OrderId
    occurred_at: str  # timestamp injetado pela aplicação; domínio não chama now()
    payload: dict[str, str | int] = field(default_factory=dict)


@dataclass(slots=True)
class Order:
    """Aggregate: raiz de consistência das invariantes de pedido."""

    id: OrderId
    customer_id: str
    lines: list[OrderLine]
    shipping_address: ShippingAddress
    status: OrderStatus = OrderStatus.DRAFT
    events: list[DomainEvent] = field(default_factory=list)

    def __post_init__(self) -> None:
        _require(bool(self.lines), "pedido deve ter ao menos uma linha")
        _require(bool(self.customer_id.strip()), "customer_id obrigatório")

    @property
    def total(self) -> Money:
        total = Money(Decimal("0"))
        for line in self.lines:
            total = total.add(line.subtotal)
        return total

    def confirm(self, at: str) -> None:
        _require(self.status is OrderStatus.DRAFT, "apenas rascunho pode ser confirmado")
        self.status = OrderStatus.CONFIRMED
        self._emit("OrderConfirmed", at, {"total": str(self.total.amount)})

    def mark_paid(self, at: str) -> None:
        _require(self.status is OrderStatus.CONFIRMED, "apenas confirmado pode ser pago")
        self.status = OrderStatus.PAID
        self._emit("OrderPaid", at, {})

    def reject(self, at: str, reason: str) -> None:
        _require(
            self.status in (OrderStatus.DRAFT, OrderStatus.CONFIRMED),
            "apenas rascunho ou confirmado pode ser rejeitado",
        )
        _require(bool(reason.strip()), "motivo da rejeição obrigatório")
        self.status = OrderStatus.REJECTED
        self._emit("OrderRejected", at, {"reason": reason})

    def ship(self, at: str, tracking_code: str) -> None:
        _require(self.status is OrderStatus.PAID, "apenas pago pode ser enviado")
        _require(bool(tracking_code.strip()), "código de rastreio obrigatório")
        self.status = OrderStatus.SHIPPED
        self._emit("OrderShipped", at, {"tracking_code": tracking_code})

    def _emit(self, event_type: str, at: str, payload: dict[str, str | int]) -> None:
        self.events.append(DomainEvent(event_type, self.id, at, payload))

    def pull_events(self) -> tuple[DomainEvent, ...]:
        """Leitura destrutiva controlada: eventos prontos para publicação."""
        pending = tuple(self.events)
        self.events.clear()
        return pending
