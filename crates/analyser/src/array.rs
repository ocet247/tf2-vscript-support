use crate::types::Type;

#[derive(Debug, PartialEq, Eq)]
pub struct ArrayData {
    pub kind: Type,
}

// #[derive(Debug, PartialEq)]
// pub enum ArrayData {
//     Array(Type),
//     Tuple(Box<[Type]>),
// }
