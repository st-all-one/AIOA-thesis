"""Composition root: único lugar que conhece todos os adaptadores concretos.

Trocar o repositório em memória por SQL, o gateway falso por HTTP ou o relógio
fixo por relógio real não altera uma linha de domain.py nem de application.py.
"""

from __future__ import annotations

from dataclasses import dataclass

from .adapters import (
    DeterministicIds,
    FakePaymentGateway,
    FixedClock,
    InMemoryOrderRepository,
    PrintEventSink,
)
from .application import (
    ConfirmOrder,
    OrderReadModel,
    PlaceOrder,
    RejectOrder,
    ShipOrder,
)
from .domain import OrderId


@dataclass(slots=True)
class App:
    place_order: PlaceOrder
    confirm_order: ConfirmOrder
    reject_order: RejectOrder
    ship_order: ShipOrder
    read_model: OrderReadModel
    orders: InMemoryOrderRepository
    payments: FakePaymentGateway
    events: PrintEventSink


def build_app(*, now: str = "2026-12-11T00:00:00Z", fail_payment_for: str | None = None) -> App:
    """Monta o grafo de dependências com fakes determinísticos."""
    orders = InMemoryOrderRepository()
    events = PrintEventSink()
    read_model = OrderReadModel()
    events.subscribe(read_model)
    clock = FixedClock(now)
    payments = FakePaymentGateway(
        fail_for=OrderId(fail_payment_for) if fail_payment_for else None
    )
    return App(
        place_order=PlaceOrder(orders, DeterministicIds(start=2), clock, events),
        confirm_order=ConfirmOrder(orders, payments, clock, events),
        reject_order=RejectOrder(orders, clock, events),
        ship_order=ShipOrder(orders, clock, events),
        read_model=read_model,
        orders=orders,
        payments=payments,
        events=events,
    )
