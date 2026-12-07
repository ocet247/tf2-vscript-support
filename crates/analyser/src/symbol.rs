use rustc_hash::FxHashMap;
use sq_3_parser::{SyntaxNodePtr, TextRange};
use string_literals::StringLiteralValues;

use crate::{arena::SymbolId, types::Type};

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Symbol {
    pub name: Box<str>,
    pub name_range: TextRange,
    pub node: SyntaxNodePtr,
    pub kind: SymbolKind,
    pub ty: Type,
    pub description: Option<String>,
    pub flags: SymbolFlags,
}

bitflags::bitflags! {
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub struct SymbolFlags: u8 {
        const TYPE_EXPLICIT = 1 << 1;
        const CONST = 1 << 2;
        const STATIC = 1 << 3;
        const HIDE = 1 << 4;
        const DEPRECATED = 1 << 5;
        const TABLE_SUGGESTION = 1 << 6;
        const CLASS_SUGGESTION = 1 << 7;
    }
}

impl SymbolFlags {
    pub const SUGGESTION: Self = Self::TABLE_SUGGESTION.union(Self::CLASS_SUGGESTION);
}

/// Maps name to multiple symbols
///
/// To represent multiple symbols with the same name
/// we use a vector instead of 1 to 1 mapping
/// this complicated API quite a bit since we need to
/// pass current execution range and offset whenever
/// we want a specific symbol but properly represents
/// what is actually happening in the source file
pub type SymbolTable = FxHashMap<Box<str>, Vec<SymbolId>>;

/// Maps name to a single symbol
///
/// This is used in `members_of_type` where it's possible to flatten the table
pub type FlatSymbolTable = FxHashMap<Box<str>, SymbolId>;

pub fn insert_symbol(table: &mut SymbolTable, name: Box<str>, value: SymbolId) {
    table
        .entry(name)
        .and_modify(|entry| entry.push(value))
        .or_insert_with(|| vec![value]);
}

pub fn to_flat_symbol_table(table: SymbolTable) -> FlatSymbolTable {
    table
        .into_iter()
        .map(|(name, ids)| {
            (
                name,
                *ids.last().expect(
                    "Symbol table vector is guaranteed to contain at least a single symbol",
                ),
            )
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind {
    Local(LocalKind),
    Constant,
    EnumMember,
    Property { show_inlay_hint: bool },
    SignatureParameter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalKind {
    Variable,
    Function,
    Parameter,
    VariedArgs,
    Exception,
    Embedded,
}

impl Default for SymbolKind {
    fn default() -> Self {
        Self::Property {
            show_inlay_hint: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringKind {
    Arbitrary,

    Type,

    Script,

    Attribute,

    Input,
    Output,
    Classname,
    ClassnameSearch,

    Convar,
    ClientConvar,

    PropInt,
    PropIntArray,
    PropFloat,
    PropFloatArray,
    PropEntity,
    PropEntityArray,
    PropBool,
    PropBoolArray,
    PropString,
    PropStringArray,
    PropVector,
    PropVectorArray,
    PropAll,
    PropArray,
}

impl std::fmt::Display for StringKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Type => write!(f, "type"),
            Self::Arbitrary => write!(f, "arbitrary"),
            Self::Script => write!(f, "script"),
            Self::Attribute => write!(f, "attribute"),
            Self::Input => write!(f, "input"),
            Self::Output => write!(f, "output"),
            Self::Classname => write!(f, "classname"),
            Self::ClassnameSearch => write!(f, "classname_search"),
            Self::Convar => write!(f, "convar"),
            Self::ClientConvar => write!(f, "client_convar"),
            Self::PropInt => write!(f, "integer_property"),
            Self::PropIntArray => write!(f, "integer_array_property"),
            Self::PropFloat => write!(f, "float_property"),
            Self::PropFloatArray => write!(f, "float_array_property"),
            Self::PropEntity => write!(f, "entity_property"),
            Self::PropEntityArray => write!(f, "entity_array_property"),
            Self::PropBool => write!(f, "bool_property"),
            Self::PropBoolArray => write!(f, "bool_array_property"),
            Self::PropString => write!(f, "string_property"),
            Self::PropStringArray => write!(f, "string_array_property"),
            Self::PropVector => write!(f, "vector_property"),
            Self::PropVectorArray => write!(f, "vector_array_property"),
            Self::PropAll => write!(f, "property"),
            Self::PropArray => write!(f, "array_property"),
        }
    }
}

impl std::str::FromStr for StringKind {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "script" => Self::Script,
            "attribute" => Self::Attribute,
            "input" => Self::Input,
            "output" => Self::Output,
            "classname" => Self::Classname,
            "classname_search" => Self::ClassnameSearch,
            "convar" => Self::Convar,
            "client_convar" => Self::ClientConvar,
            "integer_property" => Self::PropInt,
            "integer_array_property" => Self::PropIntArray,
            "float_property" => Self::PropFloat,
            "float_array_property" => Self::PropFloatArray,
            "entity_property" => Self::PropEntity,
            "entity_array_property" => Self::PropEntityArray,
            "bool_property" => Self::PropBool,
            "bool_array_property" => Self::PropBoolArray,
            "string_property" => Self::PropString,
            "string_array_property" => Self::PropStringArray,
            "vector_property" => Self::PropVector,
            "vector_array_property" => Self::PropVectorArray,
            "property" => Self::PropAll,
            "property_array" => Self::PropArray,
            _ => return Err(()),
        })
    }
}

impl StringKind {
    #[must_use]
    pub fn values(self) -> Option<&'static [&'static StringLiteralValues]> {
        use string_literals as sl;

        Some(match self {
            Self::Arbitrary | Self::Script => return None,
            Self::Attribute => &sl::ATTRIBUTE,
            Self::Type => &sl::TYPE,
            Self::Input => &sl::INPUT,
            Self::Output => &sl::OUTPUT,
            Self::Classname | Self::ClassnameSearch => &sl::CLASSNAME,
            Self::Convar => &sl::CONVAR,
            Self::ClientConvar => &sl::CLIENT_CONVAR,
            Self::PropInt => &sl::PROPERTY_INTEGER,
            Self::PropIntArray => &sl::PROPERTY_INTEGER_ARRAY,
            Self::PropFloat => &sl::PROPERTY_FLOAT,
            Self::PropFloatArray => &sl::PROPERTY_FLOAT_ARRAY,
            Self::PropEntity => &sl::PROPERTY_ENTITY,
            Self::PropEntityArray => &sl::PROPERTY_ENTITY_ARRAY,
            Self::PropBool => &sl::PROPERTY_BOOL,
            Self::PropBoolArray => &sl::PROPERTY_BOOL_ARRAY,
            Self::PropString => &sl::PROPERTY_STRING,
            Self::PropStringArray => &sl::PROPERTY_STRING_ARRAY,
            Self::PropVector => &sl::PROPERTY_VECTOR,
            Self::PropVectorArray => &sl::PROPERTY_VECTOR_ARRAY,
            Self::PropAll => &sl::PROPERTY_ALL,
            Self::PropArray => &sl::PROPERTY_ARRAY,
        })
    }

    #[must_use]
    pub const fn is_case_sensetive(self) -> bool {
        !matches!(
            self,
            Self::Input | Self::Output | Self::Classname | Self::Convar
        )
    }
}
