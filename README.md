# etl-jsonparse

[![PyPI version](https://badge.fury.io/py/etl-jsonparse.svg)](https://pypi.org/project/etl-jsonparse/)

Parse JSON into tabular datasets using pydantic models. Take complex, multi-grain json records and parse them into simple tabular datasets with proper foreign keys.

## Installation

Install `etl-jsonparse` using your preferred package manager.

## How To

1. Add the json paths as aliases to the model (pydantic or sqlmodel) fields

```python
class Invoice(SQLModel, table=True):
    id: str = Field(primary_key=True, alias="id")
    total_amount: float = Field(alias="total_amount")
    latitude: Optional[float] = Field(alias="geo.latitude", nullable=True)
    longitude: Optional[float] = Field(alias="geo.longitude", nullable=True)


class InvoiceItem(SQLModel, table=True):
    invoice_id: str = Field(foreign_key="invoice.id", alias="id")
    id: str = Field(primary_key=True, alias="invoice_items[*].id")
    sku: str = Field(alias="invoice_items[*].sku")
    description: Optional[str] = Field(
        alias="invoice_items[*].description", nullable=True
    )
    quantity: int = Field(alias="invoice_items[*].quantity")
    unit_price: float = Field(alias="invoice_items[*].unit_price")
    tags: Optional[str] = Field(alias="invoice_items[*].tags", nullable=True)


class InvoiceItemTransaction(SQLModel, table=True):
    invoice_item_id: str = Field(
        foreign_key="invoiceitem.id", alias="invoice_items[*].id"
    )
    tx_id: str = Field(
        primary_key=True, alias="invoice_items[*].transactions[*].tx_id"
    )
    invoice_id: str = Field(foreign_key="invoice.id", alias="id")
    amount: float = Field(alias="invoice_items[*].transactions[*].amount")
    payment_method: str = Field(
        alias="invoice_items[*].transactions[*].payment_method"
    )
    timestamp: datetime = Field(alias="invoice_items[*].transactions[*].timestamp"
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

## Need To Know

1. Use the `[*]` syntax to represent JSON arrays.
2. If you designate a field that is a `key:value` or single value array (`['a', 'b', 'c']`), it will cast it as a string value.
3. Respect the grain. Understand that the lowest nested array (`[*]`) you go down into it is the lowest granularity of the model.