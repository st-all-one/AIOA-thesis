"""Demonstração executável do fluxo completo.

Execução (a partir de reference/examples/complete-order-pipeline):
    PYTHONPATH=src python3 -m order_pipeline.main
"""

from __future__ import annotations

from decimal import Decimal

from .adapters import load_seed_orders
from .bootstrap import build_app
from .domain import DomainError, Money, OrderId, OrderStatus


def main() -> None:
    app = build_app()
    seed = load_seed_orders(app.orders)
    print(f"seed={seed.id} total={seed.total.amount} {seed.total.currency}")

    placed = app.place_order(
        customer_id="customer-43",
        lines=[("SKU-C", 3, "4.00")],
        zip_code="20040-020",
        city="Rio de Janeiro",
    )
    print(f"placed={placed.order_id} status={placed.status.value} events={len(placed.events)}")

    confirmed = app.confirm_order(placed.order_id)
    print(
        f"confirmed={confirmed.order_id} status={confirmed.status.value} "
        f"txn={confirmed.transaction_id} events={len(confirmed.events)}"
    )

    shipped_events = app.ship_order(placed.order_id, "TRK-998877")
    print(f"shipped={placed.order_id} events={len(shipped_events)}")

    row = app.read_model.get(placed.order_id)
    print(f"read_model={row}")
    print(f"paid_rows={len(app.read_model.list_by_status(OrderStatus.PAID))}")

    # Caminho de falha: pagamento falha e o pedido permanece como rascunho.
    failing = build_app(fail_payment_for="ORD-0001")
    load_seed_orders(failing.orders)
    try:
        failing.confirm_order(OrderId("ORD-0001"))
    except DomainError as exc:
        print(f"payment_failure={exc}")
    untouched = failing.orders.get(OrderId("ORD-0001"))
    print(f"status_after_failure={untouched.status.value if untouched else 'missing'}")


if __name__ == "__main__":
    main()
