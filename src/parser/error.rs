use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParserError {
    #[error("Invalid model definition: {0}")]
    InvalidModelDefinition(String),
}
