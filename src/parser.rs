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
    missing_field_warnings: Vec<String>,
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
            let rooted_alias = Self::rooted_alias(&field.alias);
            seen_aliases.insert(rooted_alias.clone());
            let has_wildcard = field.alias.contains("[*]");
            if has_wildcard {
                wildcard_aliases.push(rooted_alias);
            } else {
                aliases.push(rooted_alias);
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
            missing_field_warnings: Vec::new(),
        })
    }

    fn rooted_alias(alias: &str) -> String {
        format!("root.{alias}")
    }

    fn without_root(path: &str) -> &str {
        path.strip_prefix("root.").unwrap_or("")
    }

    fn fullmatch(pattern: &Regex, path: &str) -> bool {
        pattern
            .find(path)
            .is_some_and(|matched| matched.start() == 0 && matched.end() == path.len())
    }

    fn path_in_aliases(&self, path: &str) -> bool {
        Self::fullmatch(&self.cached_all_aliases_regex, path)
    }

    fn resolve_wildcard_alias(
        &self,
        alias: &str,
        path: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let alias_pieces: Vec<&str> = alias.split('.').collect();
        let path_pieces: Vec<&str> = path.split('.').collect();
        let mut resolved_pieces: Vec<String> = Vec::new();

        let mut path_cursor = 0;
        for alias_piece in alias_pieces {
            if alias_piece.contains("[*]") {
                let key = alias_piece.split('[').next().unwrap_or("");
                let mut index_found = false;
                for (index, current_path_piece) in path_pieces.iter().enumerate().skip(path_cursor)
                {
                    if current_path_piece.starts_with(&format!("{key}["))
                        && let Some(matched) =
                            self.cached_index_pattern.captures(current_path_piece)
                    {
                        resolved_pieces.push(format!("{key}[{}]", &matched[1]));
                        path_cursor = index + 1;
                        index_found = true;
                        break;
                    }
                }
                if !index_found {
                    return Err(format!(
                        "Wildcard alias {} not found in path {}",
                        Self::without_root(alias),
                        Self::without_root(path)
                    )
                    .into());
                }
            } else {
                resolved_pieces.push(alias_piece.to_string());
                if path_cursor < path_pieces.len() && path_pieces[path_cursor] == alias_piece {
                    path_cursor += 1;
                }
            }
        }

        Ok(resolved_pieces.join("."))
    }

    fn extract_values_from_json_map(
        &mut self,
        model_name: &str,
        path: &str,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        let mut data = serde_json::Map::new();
        let mut missing_field_warnings = Vec::new();
        for field in &self.cached_models_fields[model_name] {
            let rooted_alias = Self::rooted_alias(&field.alias);
            let mut key = rooted_alias.clone();
            if field.has_wildcard {
                key = self.resolve_wildcard_alias(&rooted_alias, path)?;
            }
            let mut value = if let Some(value) = self.json_map.get(&key).cloned() {
                value
            } else {
                let display_path = Self::without_root(path);
                let warning = if display_path.is_empty() {
                    format!(
                        "Key {} not found in JSON map for model {model_name}",
                        Self::without_root(&key)
                    )
                } else {
                    format!(
                        "Key {} not found in JSON map for model {model_name} at path {display_path}",
                        Self::without_root(&key)
                    )
                };
                missing_field_warnings.push(warning);
                Value::Null
            };
            if value.is_array() || value.is_object() {
                value = Value::String(value.to_string());
            }
            data.insert(field.alias.clone(), value);
        }
        self.missing_field_warnings.extend(missing_field_warnings);
        Ok(Value::Object(data))
    }

    fn extract_models_records(&mut self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let model_names: Vec<String> = self
            .cached_models_common_path_regex
            .keys()
            .cloned()
            .collect();
        for model_name in model_names {
            if Self::fullmatch(&self.cached_models_common_path_regex[&model_name], path) {
                let data = self.extract_values_from_json_map(&model_name, path)?;
                self.models_records.get_mut(&model_name).unwrap().push(data);
            }
        }
        Ok(())
    }

    fn walk_json(&mut self, json: &Value, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        if self.path_in_aliases(path) {
            self.json_map.insert(path.to_string(), json.clone());
        }

        if let Some(object) = json.as_object() {
            for (key, value) in object {
                let field_path = format!("{path}.{key}");
                if self.path_in_aliases(&field_path) {
                    self.json_map.insert(field_path.clone(), value.clone());
                }
                if value.is_object() || value.is_array() {
                    self.walk_json(value, &field_path)?;
                }
            }
            self.extract_models_records(path)?;
        }

        if let Some(list) = json.as_array() {
            for (index, value) in list.iter().enumerate() {
                let field_path = format!("{path}[{index}]");
                if self.path_in_aliases(&field_path) {
                    self.json_map.insert(field_path.clone(), value.clone());
                }
                if value.is_object() || value.is_array() {
                    self.walk_json(value, &field_path)?;
                }
            }
            self.extract_models_records(path)?;
        }

        Ok(())
    }

    fn clear_models_records(&mut self) {
        for records in self.models_records.values_mut() {
            records.clear();
        }
    }

    fn clear_json_map(&mut self) {
        self.json_map.clear();
    }

    pub(crate) fn take_missing_field_warnings(&mut self) -> Vec<String> {
        std::mem::take(&mut self.missing_field_warnings)
    }

    pub fn parse(
        &mut self,
        json: &Value,
    ) -> Result<&HashMap<String, Vec<Value>>, Box<dyn std::error::Error>> {
        self.missing_field_warnings.clear();
        if let Some(items) = json.as_array() {
            self.clear_models_records();
            for json_obj in items {
                self.clear_json_map();
                self.walk_json(json_obj, "root")?;
            }
        } else if json.is_object() {
            self.clear_models_records();
            self.clear_json_map();
            self.walk_json(json, "root")?;
        }
        Ok(&self.models_records)
    }
}
