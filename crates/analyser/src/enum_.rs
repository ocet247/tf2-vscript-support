use crate::{arena::SymbolId, symbol::SymbolTable};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EnumData {
    pub symbol: Option<SymbolId>,
    pub members: SymbolTable,
}
