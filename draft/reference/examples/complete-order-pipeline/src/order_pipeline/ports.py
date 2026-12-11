"""Portas (Hexagonal): contratos da aplicação com o mundo externo.

Aqui ficam apenas as costuras que realmente têm valor: identificadores e tempo
(não determinismo), persistência (I/O) e pagamento (política/provedor externo).
"""

from __future__ import annotations

from typing import Protocol

from .domain import DomainEvent, Order, OrderId


class IdGenerator(Protocol):
    def new_order_id(self) -> OrderId: ...


class Clock(Protocol):
    def now(self) -> str: ...


class OrderRepository(Protocol):
    def save(self, order: Order) -> None: ...

    def get(self, order_id: OrderId) -> Order | None: ...

    def list_all(self) -> tuple[Order, ...]: ...


class PaymentGateway(Protocol):
    def charge(self, order_id: OrderId, amount: str, currency: str) -> str: ...


class EventSink(Protocol):
    def publish(self, events: tuple[DomainEvent, ...]) -> None: ...
