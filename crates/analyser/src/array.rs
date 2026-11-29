use crate::types::Type;

#[derive(Debug, PartialEq)]
pub struct ArrayData {
    pub kind: Type,
}

// #[derive(Debug, PartialEq)]
// pub enum ArrayData {
//     Array(Type),
//     Tuple(Box<[Type]>),
// }
