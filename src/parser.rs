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
    cached_models_common_path_regex: HashMap<String, Regex>,
    cached_index_pattern: Regex,
    cached_all_aliases_regex: Regex,
    models_records: HashMap<String, Vec<Value>>,
}

impl JsonParser {
    fn populate_model_fields_cache(
        model: &ModelDefinition,
        seen_aliases: &mut HashSet<String>,
        wildcard_aliases: &mut Vec<String>,
        aliases: &mut Vec<String>,
        cached_models_fields: &mut HashMap<String, Vec<FieldDefinition>>,
    ) -> Result<(), ParserError> {
        for field in &model.fields {
            if field.alias.is_empty() {
                return Err(ParserError::InvalidModelDefinition(format!(
                    "Field {} has no alias",
                    field.name
                )));
            }
            seen_aliases.insert(field.alias.clone());
            let has_wildcard = field.alias.contains("[*]");
            if has_wildcard {
                wildcard_aliases.push(field.alias.clone());
            } else {
                aliases.push(field.alias.clone());
            }
            cached_models_fields
                .get_mut(model.name.as_str())
                .unwrap()
                .push(FieldDefinition {
                    name: field.name.clone(),
                    alias: field.alias.clone(),
                    has_wildcard,
                });
        }
        Ok(())
    }

    fn find_deepest_wildcard_path_pattern(wildcard_aliases: &[String]) -> String {
        wildcard_aliases
            .iter()
            .map(|alias| {
                alias
                    .rsplit_once('.')
                    .map(|(prefix, _)| prefix.to_string())
                    .unwrap_or_default()
            })
            .max_by_key(|path| path.matches('.').count())
            .expect("wildcard_aliases is non-empty") // Can't be passed an empty vector
    }

    fn find_deepest_common_path_pattern(aliases: &[String]) -> Result<String, ParserError> {
        let paths: Vec<Vec<&str>> = aliases
            .iter()
            .map(|alias| {
                alias
                    .rsplit_once('.')
                    .map(|(prefix, _)| prefix)
                    .unwrap_or("")
                    .split('.')
                    .collect()
            })
            .collect();

        let min_length = paths.iter().map(Vec::len).min().unwrap_or(0);
        let mut common_path_pieces = Vec::new();
        for index in 0..min_length {
            let piece = paths[0][index];
            if paths.iter().all(|path| path[index] == piece) {
                common_path_pieces.push(piece);
            } else {
                break;
            }
        }

        if common_path_pieces.is_empty() {
            Ok("root".to_string())
        } else {
            Ok(common_path_pieces.join("."))
        }
    }

    pub fn new(models: Vec<ModelDefinition>) -> Result<Self, Box<dyn std::error::Error>> {
        let mut cached_models_fields: HashMap<String, Vec<FieldDefinition>> = HashMap::new();
        let mut models_records: HashMap<String, Vec<Value>> = HashMap::new();
        let mut cached_models_common_path_regex: HashMap<String, Regex> = HashMap::new();

        let mut seen_aliases: HashSet<String> = HashSet::new();
        for model in models {
            cached_models_fields.insert(model.name.clone(), Vec::new());
            models_records.insert(model.name.clone(), Vec::new());

            let mut wildcard_aliases: Vec<String> = Vec::new();
            let mut aliases: Vec<String> = Vec::new();
            Self::populate_model_fields_cache(
                &model,
                &mut seen_aliases,
                &mut wildcard_aliases,
                &mut aliases,
                &mut cached_models_fields,
            )?;

            let common_json_path = if !wildcard_aliases.is_empty() {
                Self::find_deepest_wildcard_path_pattern(&wildcard_aliases)
            } else {
                Self::find_deepest_common_path_pattern(&aliases)?
            };
            let pattern = regex::escape(&common_json_path).replace(r"\[\*\]", r"\[\d+\]");
            let common_path_regex = Regex::new(&pattern)?;
            cached_models_common_path_regex.insert(model.name.clone(), common_path_regex);
        }

        let pattern_strs = seen_aliases
            .iter()
            .map(|alias| regex::escape(alias).replace(r"\[\*\]", r"\[\d+\]"));

        let cached_all_aliases_regex = Regex::new(&format!(
            "^(?:{})$",
            pattern_strs.collect::<Vec<_>>().join("|")
        ))?;

        Ok(Self {
            json_map: HashMap::new(),
            models_records,
            cached_models_fields,
            cached_models_common_path_regex,
            cached_index_pattern: Regex::new(r"\[(\d+)\]").unwrap(),
            cached_all_aliases_regex,
        })
    }

    // pub fn parse(&mut self, json: &Value) -> &HashMap<String, Vec<Value>> {
    //     {}
    // }
}
