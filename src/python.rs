use pyo3::exceptions::{PyUserWarning, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyDict;
use serde_json::Value;
use std::ffi::CString;

use crate::parser::JsonParser;
use crate::parser::model::{FieldDefinition, ModelDefinition};

#[pyclass]
struct NativeParser {
    inner: JsonParser,
}

#[pymethods]
impl NativeParser {
    #[new]
    fn new(models: Vec<Bound<'_, PyAny>>) -> PyResult<Self> {
        let mut definitions = Vec::new();
        for model in models {
            let name: String = model.getattr("__name__")?.extract()?;
            let model_fields = model.getattr("model_fields")?;
            let model_fields = model_fields.cast::<PyDict>()?;
            let mut fields = Vec::new();
            for (field_name, field_info) in model_fields.iter() {
                let field_name: String = field_name.extract()?;
                let alias = field_info.getattr("alias")?;
                if alias.is_none() {
                    return Err(PyValueError::new_err(format!(
                        "Field {field_name} has no alias"
                    )));
                }
                fields.push(FieldDefinition {
                    name: field_name,
                    alias: alias.extract()?,
                    has_wildcard: false,
                });
            }
            definitions.push(ModelDefinition { name, fields });
        }
        let inner =
            JsonParser::new(definitions).map_err(|err| PyValueError::new_err(err.to_string()))?;
        Ok(Self { inner })
    }

    fn parse(&mut self, py: Python<'_>, json_str: &str) -> PyResult<String> {
        let json: Value =
            serde_json::from_str(json_str).map_err(|err| PyValueError::new_err(err.to_string()))?;
        let records = self
            .inner
            .parse(&json)
            .map_err(|err| PyValueError::new_err(err.to_string()))?;
        let serialized =
            serde_json::to_string(records).map_err(|err| PyValueError::new_err(err.to_string()))?;
        let user_warning = py.get_type::<PyUserWarning>();
        for warning in self.inner.take_missing_field_warnings() {
            let message =
                CString::new(warning).map_err(|err| PyValueError::new_err(err.to_string()))?;
            PyErr::warn(py, &user_warning, &message, 1)?;
        }
        Ok(serialized)
    }
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<NativeParser>()?;
    Ok(())
}
