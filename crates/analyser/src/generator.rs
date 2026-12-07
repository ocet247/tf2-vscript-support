use crate::types::Type;

#[derive(Debug, PartialEq, Eq)]
pub struct GeneratorData {
    pub yielding: Type,
    pub returning: Type,
}
