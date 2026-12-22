import json
from typing import Annotated, Any

from pydantic import BaseModel, BeforeValidator, TypeAdapter

from jsonparse._native import NativeParser


class JsonParser:
    def __init__(self, models: list[type[BaseModel]]):
        self._cached_models_adapters: dict[str, TypeAdapter[Any]] = {}

        for model in models:
            # NOTE: TypeAdapter does not like SQLModels
            safe_model = Annotated[Any, BeforeValidator(model.model_validate)]
            self._cached_models_adapters[model.__name__] = TypeAdapter(safe_model)

        self._parser = NativeParser(models)

    def parse(self, json_data: list | dict) -> dict[str, list[dict]]:
        records = json.loads(self._parser.parse(json.dumps(json_data)))
        for model_name, model_records in records.items():
            adapter = self._cached_models_adapters[model_name]
            records[model_name] = [
                adapter.validate_python(data).model_dump() for data in model_records
            ]
        return records
