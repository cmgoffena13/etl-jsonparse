import json
from datetime import datetime

import pytest
from jsonparse import JsonParser
from pydantic import BaseModel, ValidationError


def test_parse_invoice(invoice: dict[str, object], models: list[type[BaseModel]]) -> None:
    records = JsonParser(models).parse(invoice)

    assert records["Invoice"] == [
        {
            "id": "inv-1",
            "total_amount": 42.5,
            "latitude": 40.1,
            "longitude": -74.2,
            "payment_details": '{"last4":"4242","method":"card"}',
        }
    ]
    assert [row["id"] for row in records["InvoiceItem"]] == ["item-1", "item-2"]
    assert records["InvoiceItem"][0]["tags"] == '["sale","new"]'
    assert records["InvoiceItem"][1]["description"] is None
    assert [row["tx_id"] for row in records["InvoiceItemTransaction"]] == [
        "tx-1",
        "tx-2",
        "tx-3",
    ]
    assert records["InvoiceItemTransaction"][0]["invoice_item_id"] == "item-1"
    assert records["InvoiceItemTransaction"][1]["invoice_id"] == "inv-1"
    timestamp = records["InvoiceItemTransaction"][0]["timestamp"]
    assert isinstance(timestamp, datetime)
    assert timestamp.isoformat() == "2026-01-15T12:00:00"


def test_parse_invoice_batch(
    invoices: list[dict[str, object]], models: list[type[BaseModel]]
) -> None:
    with pytest.warns(UserWarning, match="payment_details"):
        records = JsonParser(models).parse(invoices)

    assert [row["id"] for row in records["Invoice"]] == ["inv-1", "inv-2"]
    assert [row["sku"] for row in records["InvoiceItem"]] == ["sku-a", "sku-c"]
    assert [row["tx_id"] for row in records["InvoiceItemTransaction"]] == ["tx-1", "tx-4"]


def test_multiple_tags_are_cast_to_string(
    invoice: dict[str, object], models: list[type[BaseModel]]
) -> None:
    records = JsonParser(models).parse(invoice)

    assert records["InvoiceItem"][0]["tags"] == '["sale","new"]'


def test_payment_details_dict_is_cast_to_string(
    invoice: dict[str, object], models: list[type[BaseModel]]
) -> None:
    records = JsonParser(models).parse(invoice)
    payment_details = records["Invoice"][0]["payment_details"]

    assert isinstance(payment_details, str)
    assert json.loads(payment_details) == {"method": "card", "last4": "4242"}


def test_missing_payment_details_is_none(
    invoices: list[dict[str, object]], models: list[type[BaseModel]]
) -> None:
    with pytest.warns(UserWarning, match="payment_details"):
        records = JsonParser(models).parse(invoices[1])

    assert records["Invoice"][0]["payment_details"] is None


def test_missing_alias_raises(missing_alias_model: type[BaseModel]) -> None:
    with pytest.raises(ValueError, match="Field id has no alias"):
        JsonParser([missing_alias_model])


def test_invalid_field_type_raises(
    invoice: dict[str, object], invoice_model: type[BaseModel]
) -> None:
    invoice["total_amount"] = "not-a-float"

    with pytest.raises(ValidationError):
        JsonParser([invoice_model]).parse(invoice)
