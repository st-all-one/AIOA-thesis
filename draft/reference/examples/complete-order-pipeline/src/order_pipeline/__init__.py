"""Pedido de exemplo: DDD tático + Hexagonal + CQRS + funcionamento puro."""

from .domain import (
    DomainError,
    Money,
    Order,
    OrderId,
    ProductId,
    Quantity,
    ShippingAddress,
)
from .ports import EventSink, IdGenerator, OrderRepository, PaymentGateway
from .application import (
    ConfirmOrder,
    ConfirmOrderResult,
    PlaceOrder,
    PlaceOrderResult,
    RejectOrder,
    ShipOrder,
)
from .adapters import InMemoryOrderRepository, PrintEventSink
from .bootstrap import build_app

__all__ = [
    "ConfirmOrder",
    "ConfirmOrderResult",
    "DomainError",
    "EventSink",
    "IdGenerator",
    "InMemoryOrderRepository",
    "Money",
    "Order",
    "OrderId",
    "PlaceOrder",
    "PlaceOrderResult",
    "PaymentGateway",
    "PrintEventSink",
    "ProductId",
    "Quantity",
    "RejectOrder",
    "ShippingAddress",
    "ShipOrder",
    "build_app",
]
