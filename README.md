# etl-jsonparse

[![PyPI version](https://badge.fury.io/py/etl-jsonparse.svg)](https://pypi.org/project/etl-jsonparse/)

Parse JSON into tabular datasets using pydantic or sqlmodel models.

## How To

1. Add the json paths as aliases to the model fields

```python
class Invoice(SQLModel, table=True):
    id: str = Field(primary_key=True, alias="root.id")
    total_amount: float = Field(alias="root.total_amount")
    latitude: Optional[float] = Field(alias="root.geo.latitude", nullable=True)
    longitude: Optional[float] = Field(alias="root.geo.longitude", nullable=True)


class InvoiceItem(SQLModel, table=True):
    invoice_id: str = Field(foreign_key="invoice.id", alias="root.id")
    id: str = Field(primary_key=True, alias="root.invoice_items[*].id")
    sku: str = Field(alias="root.invoice_items[*].sku")
    description: Optional[str] = Field(
        alias="root.invoice_items[*].description", nullable=True
    )
    quantity: int = Field(alias="root.invoice_items[*].quantity")
    unit_price: float = Field(alias="root.invoice_items[*].unit_price")
    tags: Optional[str] = Field(alias="root.invoice_items[*].tags", nullable=True)


class InvoiceItemTransaction(SQLModel, table=True):
    tx_id: str = Field(
        primary_key=True, alias="root.invoice_items[*].transactions[*].tx_id"
    )
    invoice_item_id: str = Field(
        foreign_key="invoiceitem.id", alias="root.invoice_items[*].id"
    )
    invoice_id: str = Field(foreign_key="invoice.id", alias="root.id")
    amount: float = Field(alias="root.invoice_items[*].transactions[*].amount")
    payment_method: str = Field(
        alias="root.invoice_items[*].transactions[*].payment_method"
    )
    timestamp: datetime = Field(alias="root.invoice_items[*].transactions[*].timestamp")
```

2. Parse the JSON records into the model formats
```python
from jsonparse import JsonParser
from pydantic import ValidationError

model_list = [Invoice, InvoiceItem, InvoiceItemTransaction]
parser = JsonParser(model_list)

api_record_batch = httpx2.get("https://example.api.com/invoices").json()

try:
    parsed_records = parser.parse(api_record_batch)
except ValidationError:
    raise

invoice_records = parsed_records[Invoice.__name__]

invoice_item_records = parsed_records[InvoiceItem.__name__]

invoice_item_transaction_records = parsed_records[InvoiceItemTransaction.__name__]
```