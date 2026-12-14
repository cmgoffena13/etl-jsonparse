pub mod error;
pub mod model;

use error::ParserError;
use model::FieldDefinition;
use model::ModelDefinition;
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::collections::HashSet;

pub struct JsonParser {
    json_map: HashMap<String, Value>,
    cached_models_fields: HashMap<String, Vec<FieldDefinition>>,
    cached_models_common_path_regex: HashMap<String, HashMap<String, Regex>>,
    cached_index_pattern: Regex,
    cached_all_aliases_regex: Option<Regex>,
    models_records: HashMap<String, Vec<Value>>,
}

impl JsonParser {
    pub fn new(models: Vec<ModelDefinition>) -> Result<Self, ParserError> {
        let mut cached_models_fields: HashMap<String, Vec<FieldDefinition>> = HashMap::new();
        let mut models_records: HashMap<String, Vec<Value>> = HashMap::new();
        let cached_models_common_path_regex: HashMap<String, HashMap<String, Regex>> =
            HashMap::new();

        let mut seen_aliases: HashSet<String> = HashSet::new();
        for model in models {
            let model_name = model.name;
            cached_models_fields.insert(model_name.clone(), Vec::new());
            models_records.insert(model_name.clone(), Vec::new());

            let mut wildcard_aliases: Vec<String> = Vec::new();
            let mut aliases: Vec<String> = Vec::new();
            for field in model.fields {
                if field.alias.is_empty() {
                    return Err(ParserError::InvalidModelDefinition(format!(
                        "Field {} has no alias",
                        field.name
                    )));
                }
                seen_aliases.insert(field.alias.clone());
                let has_wildcard = field.alias.contains("*");
                if has_wildcard {
                    wildcard_aliases.push(field.alias.clone());
                } else {
                    aliases.push(field.alias.clone());
                }
                cached_models_fields
                    .get_mut(&model_name)
                    .unwrap()
                    .push(FieldDefinition {
                        name: field.name,
                        alias: field.alias,
                        has_wildcard,
                    });
            }
        }
        // Return
        Ok(Self {
            json_map: HashMap::new(),
            models_records,
            cached_models_fields,
            cached_models_common_path_regex,
            cached_index_pattern: Regex::new(r"\[(\d+)\]").unwrap(),
            cached_all_aliases_regex: None,
        })
    }

    // pub fn parse(&mut self, json: &Value) -> &HashMap<String, Vec<Value>> {
    //     {}
    // }
}
