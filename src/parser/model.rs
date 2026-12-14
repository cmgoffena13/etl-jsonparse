pub struct FieldDefinition {
    pub name: String,
    pub alias: String,
    pub has_wildcard: bool,
}

pub struct ModelDefinition {
    pub name: String,
    pub fields: Vec<FieldDefinition>,
}
