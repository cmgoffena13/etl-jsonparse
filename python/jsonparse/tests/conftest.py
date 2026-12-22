import json
from datetime import datetime
from pathlib import Path

import pytest
from pydantic import BaseModel, Field

FIXTURES = Path(__file__).parent / "fixtures"


class Invoice(BaseModel):
    id: str = Field(alias="id")
    total_amount: float = Field(alias="total_amount")
    latitude: float | None = Field(alias="geo.latitude")
    longitude: float | None = Field(alias="geo.longitude")
    payment_details: str | None = Field(alias="payment_details")


class InvoiceItem(BaseModel):
    invoice_id: str = Field(alias="id")
    id: str = Field(alias="invoice_items[*].id")
    sku: str = Field(alias="invoice_items[*].sku")
    description: str | None = Field(alias="invoice_items[*].description")
    quantity: int = Field(alias="invoice_items[*].quantity")
    unit_price: float = Field(alias="invoice_items[*].unit_price")
    tags: str | None = Field(alias="invoice_items[*].tags")


class InvoiceItemTransaction(BaseModel):
    tx_id: str = Field(alias="invoice_items[*].transactions[*].tx_id")
    invoice_item_id: str = Field(alias="invoice_items[*].id")
    invoice_id: str = Field(alias="id")
    amount: float = Field(alias="invoice_items[*].transactions[*].amount")
    payment_method: str = Field(alias="invoice_items[*].transactions[*].payment_method")
    timestamp: datetime = Field(alias="invoice_items[*].transactions[*].timestamp")


class MissingAlias(BaseModel):
    id: str


@pytest.fixture
def invoice() -> dict[str, object]:
    return json.loads((FIXTURES / "invoice.json").read_text())


@pytest.fixture
def invoices() -> list[dict[str, object]]:
    return json.loads((FIXTURES / "invoices.json").read_text())


@pytest.fixture
def invoice_model() -> type[Invoice]:
    return Invoice


@pytest.fixture
def invoice_item_model() -> type[InvoiceItem]:
    return InvoiceItem


@pytest.fixture
def invoice_item_transaction_model() -> type[InvoiceItemTransaction]:
    return InvoiceItemTransaction


@pytest.fixture
def missing_alias_model() -> type[MissingAlias]:
    return MissingAlias


@pytest.fixture
def models(
    invoice_model: type[Invoice],
    invoice_item_model: type[InvoiceItem],
    invoice_item_transaction_model: type[InvoiceItemTransaction],
) -> list[type[BaseModel]]:
    return [invoice_model, invoice_item_model, invoice_item_transaction_model]
