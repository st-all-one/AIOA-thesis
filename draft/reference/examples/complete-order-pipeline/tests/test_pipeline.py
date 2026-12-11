"""Testes do exemplo completo: regras de domínio, portas, CQRS e composition root."""

from __future__ import annotations

import unittest
from decimal import Decimal

from order_pipeline.adapters import load_seed_orders
from order_pipeline.bootstrap import build_app
from order_pipeline.domain import (
    DomainError,
    Money,
    Order,
    OrderId,
    OrderLine,
    OrderStatus,
    ProductId,
    Quantity,
    ShippingAddress,
)


class DomainRulesTest(unittest.TestCase):
    def test_money_is_value_object(self) -> None:
        self.assertEqual(Money(Decimal("10")), Money(Decimal("10")))
        self.assertEqual(Money(Decimal("10")).times(2).amount, Decimal("20"))
        with self.assertRaises(DomainError):
            Money(Decimal("-1"))

    def test_aggregate_rejects_invalid_transition(self) -> None:
        order = Order(
            id=OrderId("ORD-X"),
            customer_id="customer-1",
            lines=[OrderLine(ProductId("SKU"), Quantity(1), Money(Decimal("5")))],
            shipping_address=ShippingAddress("00000-000", "City"),
        )
        with self.assertRaises(DomainError):
            order.ship("2026-12-11T00:00:00Z", "TRK-1")
        self.assertIs(order.status, OrderStatus.DRAFT)


class PipelineTest(unittest.TestCase):
    def test_place_confirm_ship_updates_read_model(self) -> None:
        app = build_app()
        placed = app.place_order(
            customer_id="customer-2",
            lines=[("SKU-1", 2, "3.50"), ("SKU-2", 1, "2.00")],
            zip_code="01310-100",
            city="São Paulo",
        )
        self.assertIs(placed.status, OrderStatus.DRAFT)

        confirmed = app.confirm_order(placed.order_id)
        self.assertIs(confirmed.status, OrderStatus.PAID)
        self.assertEqual(confirmed.transaction_id, f"txn-{placed.order_id}-001")

        app.ship_order(placed.order_id, "TRK-1")
        row = app.read_model.get(placed.order_id)
        self.assertIsNotNone(row)
        self.assertEqual(row["status"], OrderStatus.SHIPPED.value)
        self.assertEqual(row["total"], "9.00")
        self.assertEqual(row["tracking_code"], "TRK-1")

    def test_payment_failure_does_not_confirm_order(self) -> None:
        app = build_app(fail_payment_for="ORD-0001")
        load_seed_orders(app.orders)
        with self.assertRaises(DomainError):
            app.confirm_order(OrderId("ORD-0001"))
        order = app.orders.get(OrderId("ORD-0001"))
        assert order is not None
        self.assertIs(order.status, OrderStatus.DRAFT)
        self.assertEqual(app.read_model.get(OrderId("ORD-0001")), None)

    def test_clock_is_injected_and_deterministic(self) -> None:
        app = build_app(now="2030-01-02T03:04:05Z")
        placed = app.place_order("customer-3", [("SKU", 1, "1.00")], "00000-000", "City")
        confirmed = app.confirm_order(placed.order_id)
        self.assertEqual(len(confirmed.events), 2)
        self.assertEqual(
            [event.occurred_at for event in confirmed.events],
            ["2030-01-02T03:04:05Z", "2030-01-02T03:04:05Z"],
        )


if __name__ == "__main__":
    unittest.main()
