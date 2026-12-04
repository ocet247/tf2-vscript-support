use std::sync::Arc;

use crate::{
    Symbol,
    arena::{ArrayId, ClassId, EnumId, FunctionId, GeneratorId, StringLiteralId, TableId},
    symbol::{StringKind, SymbolKind},
};

macro_rules! primitive_accessor {
    (
        $name:ident,
        $flag:ident,
        $ret:ty,
        $pattern:pat => $value:expr
    ) => {
        /// # Errors
        /// If the information couldn't be extracted
        pub fn $name(&self) -> Result<$ret, ToPrimitiveError> {
            let flags = self.type_flags();
            if !flags.intersects(TypeFlags::$flag) {
                return Err(if flags.intersects(TypeFlags::ANY) {
                    ToPrimitiveError::WrongTypeWithAny
                } else {
                    ToPrimitiveError::WrongType
                });
            }

            self.find(|p| if let $pattern = p { $value } else { None })
                .ok_or(ToPrimitiveError::NotSpecific)
        }
    };
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Primitive(Primitive),
    Union(Union),
    Enum(EnumId),
    Never,
}

bitflags::bitflags! {
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub struct TypeFlags: u16 {
        const ANY = 1 << 0;
        const NULL = 1 << 1;
        const INTEGER = 1 << 2;
        const FLOAT = 1 << 3;
        const STRING = 1 << 4;
        const BOOL = 1 << 5;
        const INSTANCE = 1 << 6;
        const ARRAY = 1 << 7;
        const TABLE = 1 << 8;
        const CLASS = 1 << 9;
        const FUNCTION = 1 << 10;
        const GENERATOR = 1 << 11;
        const THREAD = 1 << 12;
        const WEAKREF = 1 << 13;
        const THIS = 1 << 14;
    }
}

// Option<i64> is 16 bytes which increases Primitive by 50%
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntValue(i64);

impl IntValue {
    pub const UNKNOWN: Self = Self(i64::MIN); // sentinel = "no known value"
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1);

    #[must_use]
    pub const fn new(v: i64) -> Self {
        Self({
            const MIN_PLUS_1: i64 = i64::MIN + 1;
            if MIN_PLUS_1 < v { v } else { MIN_PLUS_1 }
        })
    }

    #[must_use]
    pub fn is_known(self) -> bool {
        self != Self::UNKNOWN
    }

    #[must_use]
    pub fn get(self) -> Option<i64> {
        self.is_known().then_some(self.0)
    }

    #[must_use]
    pub fn fits_i32(self) -> bool {
        self.get().is_some_and(|v| i32::try_from(v).is_ok())
    }

    #[must_use]
    pub fn as_i32(self) -> Option<i32> {
        #[allow(clippy::cast_possible_truncation)]
        self.get().map(|v| v as i32)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FloatValue(u64); // raw f64 bits

impl FloatValue {
    pub const UNKNOWN: Self = Self(0x7FF8_DEAD_BEEF_0001);
    pub const ZERO: Self = Self(0.0_f64.to_bits());
    pub const NEGATIVE_ZERO: Self = Self((-0.0_f64).to_bits());

    #[must_use]
    pub const fn new(v: f64) -> Self {
        // A literal can't be NaN, but canonicalize in case folding produces one
        if v.is_nan() {
            Self::UNKNOWN
        } else {
            Self(v.to_bits())
        }
    }

    #[must_use]
    pub fn is_known(self) -> bool {
        self != Self::UNKNOWN
    }

    #[must_use]
    pub fn get(self) -> Option<f64> {
        self.is_known().then(|| f64::from_bits(self.0))
    }

    #[must_use]
    pub fn as_f32(self) -> Option<f32> {
        #[allow(clippy::cast_possible_truncation)]
        self.get().map(|v| v as f32)
    }
}

/// Single type
///
/// options here basically mean: we know it would be this type
/// but we don't really know what is the exact data behind it
/// for instances tables with different keys, or
/// instances coming from different classes.
/// It's better to use None here rather than to turn everything
/// into Any since we at least can get partial completions
/// and operations
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Primitive {
    #[default]
    Any,
    Integer(IntValue),
    Float(FloatValue),
    String {
        kind: StringKind,
        literal: Option<StringLiteralId>,
    },
    Bool(Option<bool>),
    Null,
    Instance(Option<ClassId>),
    Array(Option<ArrayId>),
    Table(Option<TableId>),
    Class(Option<ClassId>),
    Function(Option<FunctionId>),
    Generator(Option<GeneratorId>),
    Thread(Option<FunctionId>),
    Weakref,
    This,
    // Signature(Option<SignatureId>),
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Union {
    pub primitives: Arc<[Primitive]>,
}

pub enum DisplayType {
    Function,
    Class,
    Variable,
    Constant,
    Field,
    Enum,
    EnumMember,
}

impl From<&Symbol> for DisplayType {
    fn from(value: &Symbol) -> Self {
        match &value.ty {
            Type::Enum(_) => Self::Enum,
            typ => match Primitive::try_from(typ) {
                Ok(Primitive::Class(_)) => Self::Class,
                Ok(Primitive::Function(_)) => Self::Function,
                _ => match value.kind {
                    SymbolKind::SignatureParameter | SymbolKind::Local(_) => Self::Variable,
                    SymbolKind::Constant => Self::Constant,
                    SymbolKind::Property { .. } => Self::Field,
                    SymbolKind::EnumMember => Self::EnumMember,
                },
            },
        }
    }
}

impl TryFrom<&Type> for Primitive {
    type Error = ();
    fn try_from(value: &Type) -> Result<Self, Self::Error> {
        match value {
            Type::Union(union) => {
                let mut new = union
                    .primitives
                    .iter()
                    .filter(|prim| !matches!(prim, Self::Null | Self::Any))
                    .copied();

                new.next()
                    .and_then(|first| new.next().is_none().then_some(first))
                    .ok_or(())
            }
            Type::Primitive(prim) => Ok(*prim),
            Type::Enum(_) | Type::Never => Err(()),
        }
    }
}

impl Primitive {
    const fn order(&self) -> u8 {
        match self {
            Self::Any => 0,

            Self::Bool(_) => 10,
            Self::Integer(_) => 11,
            Self::Float(_) => 12,
            Self::String { .. } => 13,

            Self::Array(_) => 20,
            Self::Table(_) => 21,

            Self::Class(_) => 30,
            Self::Instance(_) => 31,

            Self::Function(_) => 40,
            Self::Generator(_) => 41,
            Self::Thread(_) => 42,

            Self::Weakref => 50,
            Self::This => 51,

            Self::Null => 255,
        }
    }
}

pub enum ToPrimitiveError {
    WrongType,
    WrongTypeWithAny,
    NotSpecific,
}

pub trait HasTypeFlags {
    #[must_use]
    fn type_flags(&self) -> TypeFlags;

    #[must_use]
    fn intersects_flags(&self, flags: TypeFlags) -> bool;

    #[must_use]
    fn is_strict(&self) -> bool {
        !self.intersects_flags(TypeFlags::ANY)
    }
}

impl HasTypeFlags for Primitive {
    fn type_flags(&self) -> TypeFlags {
        match self {
            Self::Any => TypeFlags::ANY,
            Self::Integer(_) => TypeFlags::INTEGER,
            Self::Float(_) => TypeFlags::FLOAT,
            Self::String { .. } => TypeFlags::STRING,
            Self::Bool(_) => TypeFlags::BOOL,
            Self::Null => TypeFlags::NULL,
            Self::Instance(_) => TypeFlags::INSTANCE,
            Self::Array(_) => TypeFlags::ARRAY,
            Self::Table(_) => TypeFlags::TABLE,
            Self::Class(_) => TypeFlags::CLASS,
            Self::Function(_) => TypeFlags::FUNCTION,
            Self::Generator(_) => TypeFlags::GENERATOR,
            Self::Thread(_) => TypeFlags::THREAD,
            Self::Weakref => TypeFlags::WEAKREF,
            Self::This => TypeFlags::THIS,
        }
    }

    fn intersects_flags(&self, flags: TypeFlags) -> bool {
        self.type_flags().intersects(flags)
    }
}

impl HasTypeFlags for Union {
    fn type_flags(&self) -> TypeFlags {
        self.primitives
            .iter()
            .fold(TypeFlags::empty(), |flags, primitive| {
                flags | primitive.type_flags()
            })
    }

    fn intersects_flags(&self, flags: TypeFlags) -> bool {
        self.primitives
            .iter()
            .any(|primitive| flags.intersects(primitive.type_flags()))
    }
}

impl HasTypeFlags for Type {
    fn type_flags(&self) -> TypeFlags {
        match self {
            Self::Never | Self::Enum(_) => TypeFlags::empty(),
            Self::Primitive(prim) => prim.type_flags(),
            Self::Union(union) => union.type_flags(),
        }
    }

    fn intersects_flags(&self, flags: TypeFlags) -> bool {
        match self {
            Self::Never | Self::Enum(_) => false,
            Self::Primitive(prim) => prim.intersects_flags(flags),
            Self::Union(union) => union.intersects_flags(flags),
        }
    }
}

impl Type {
    pub(crate) fn aggregate(collection: &[Self]) -> Self {
        let mut iter = collection.iter();

        let Some(first) = iter.next() else {
            return Self::ANY;
        };

        iter.fold(first.clone(), |acc, ty| acc.merge(ty))
    }

    #[must_use]
    pub fn primitives(&self) -> &[Primitive] {
        match self {
            Self::Primitive(p) => std::slice::from_ref(p),
            Self::Union(u) => u.primitives.as_ref(),
            _ => &[],
        }
    }

    pub fn find<T, U>(&self, func: T) -> Option<U>
    where
        T: Fn(Primitive) -> Option<U>,
    {
        match self {
            Self::Never | Self::Enum(_) => None,
            Self::Union(union) => union.primitives.iter().find_map(|p| func(*p)),
            Self::Primitive(prim) => func(*prim),
        }
    }

    pub fn find_with_filter<T, U, V>(&self, func: T, filter: V) -> Option<U>
    where
        T: Fn(Primitive) -> Option<U>,
        V: Fn(Primitive) -> bool,
    {
        match self {
            Self::Never | Self::Enum(_) => None,
            Self::Union(union) => union
                .primitives
                .iter()
                .filter(|p| filter(**p))
                .find_map(|p| func(*p)),
            Self::Primitive(prim) => func(*prim),
        }
    }

    #[must_use]
    pub fn add_any(&self) -> Self {
        self.merge(&Self::ANY)
    }

    #[must_use]
    pub fn add_null(&self) -> Self {
        self.merge(&Self::NULL)
    }

    #[must_use]
    pub fn remove_this(&self) -> Option<Self> {
        match self {
            Self::Primitive(prim) => (*prim != Primitive::This).then_some(Self::Primitive(*prim)),
            Self::Enum(enum_id) => Some(Self::Enum(*enum_id)),
            Self::Union(union) => {
                let new: Vec<_> = union
                    .primitives
                    .iter()
                    .copied()
                    .filter(|p| *p != Primitive::This)
                    .collect();
                Some(Self::Union(Union {
                    primitives: new.into(),
                }))
            }
            Self::Never => None,
        }
    }

    #[must_use]
    pub fn this_to_concrete(&self, this: &Self) -> Self {
        if self.type_flags().intersects(TypeFlags::THIS) {
            self.remove_this()
                .map_or_else(|| this.clone(), |typ| this.merge(&typ))
        } else {
            self.clone()
        }
    }

    #[must_use]
    pub fn is_useful(&self) -> bool {
        !TypeFlags::ANY_OR_NULL.contains(self.type_flags())
    }

    #[must_use]
    pub fn null_to_any(&self) -> &Self {
        if self.is_useful() { self } else { &Self::ANY }
    }

    primitive_accessor!(
        to_string,
        STRING,
        (StringKind, Option<StringLiteralId>),
        Primitive::String { kind, literal } => Some((kind, literal))
    );

    primitive_accessor!(
        to_function,
        FUNCTION,
        FunctionId,
        Primitive::Function(id) => id
    );

    primitive_accessor!(
        to_table,
        TABLE,
        TableId,
        Primitive::Table(id) => id
    );

    primitive_accessor!(
        to_class,
        CLASS,
        ClassId,
        Primitive::Class(id) => id
    );

    primitive_accessor!(
        to_instance,
        INSTANCE,
        ClassId,
        Primitive::Instance(id) => id
    );

    primitive_accessor!(
        to_array,
        ARRAY,
        ArrayId,
        Primitive::Array(id) => id
    );

    primitive_accessor!(
        to_generator,
        GENERATOR,
        GeneratorId,
        Primitive::Generator(id) => id
    );

    pub const ANY: Self = Self::Primitive(Primitive::Any);
    pub const INTEGER: Self = Self::Primitive(Primitive::Integer(IntValue::UNKNOWN));
    pub const FLOAT: Self = Self::Primitive(Primitive::Float(FloatValue::UNKNOWN));
    pub const STRING: Self = Self::Primitive(Primitive::String {
        kind: StringKind::Arbitrary,
        literal: None,
    });
    pub const BOOL: Self = Self::Primitive(Primitive::Bool(None));
    pub const NULL: Self = Self::Primitive(Primitive::Null);
    pub const INSTANCE: Self = Self::Primitive(Primitive::Instance(None));
    pub const ARRAY: Self = Self::Primitive(Primitive::Array(None));
    pub const TABLE: Self = Self::Primitive(Primitive::Table(None));
    pub const CLASS: Self = Self::Primitive(Primitive::Class(None));
    pub const FUNCTION: Self = Self::Primitive(Primitive::Function(None));
    pub const GENERATOR: Self = Self::Primitive(Primitive::Generator(None));
    pub const THREAD: Self = Self::Primitive(Primitive::Thread(None));
    pub const WEAKREF: Self = Self::Primitive(Primitive::Weakref);
    pub const THIS: Self = Self::Primitive(Primitive::This);

    #[must_use]
    pub(crate) fn merge(&self, other: &Self) -> Self {
        let (l, r) = (self.primitives(), other.primitives());

        // `Never` / `Enum` have no primitives: nothing to merge in, the other side wins
        if l.is_empty() {
            return other.clone();
        }
        if r.is_empty() {
            return self.clone();
        }

        // most joins merge identical types
        if self == other {
            return self.clone();
        }

        type_from_primitives(l.iter().chain(r).copied())
    }
}

impl TypeFlags {
    pub const ANY_OR_NULL: Self = Self::ANY.union(Self::NULL);

    pub const NUMBER: Self = Self::INTEGER.union(Self::FLOAT);
    pub const NUMBER_OR_ANY: Self = Self::NUMBER.union(Self::ANY);

    pub const ARRAY_OR_STRING: Self = Self::ARRAY.union(Self::STRING);

    pub const INSTANCE_OR_ANY: Self = Self::INSTANCE.union(Self::ANY);
    pub const CLASS_OR_ANY: Self = Self::CLASS.union(Self::ANY);

    pub const TABLE_OR_INSTANCE: Self = Self::TABLE.union(Self::INSTANCE);

    pub const HAS_MEMBERS: Self = Self::CLASS.union(Self::TABLE).union(Self::INSTANCE);

    pub const HAS_MEMBERS_OR_ANY: Self = Self::HAS_MEMBERS.union(Self::ANY);

    pub const CAN_COMPARE: Self = Self::NULL
        .union(Self::FLOAT)
        .union(Self::INTEGER)
        .union(Self::BOOL)
        .union(Self::STRING)
        .union(Self::TABLE)
        .union(Self::INSTANCE);

    pub const ARITHMETIC: Self = Self::NUMBER.union(Self::TABLE).union(Self::INSTANCE);

    pub const VALID_DISCRIMINANT: Self = Self::NULL
        .union(Self::FLOAT)
        .union(Self::NUMBER)
        .union(Self::BOOL)
        .union(Self::STRING)
        .union(Self::ANY);
}

fn insert_primitive(into: &mut Vec<Primitive>, prim: Primitive) {
    // merge_primitives only merges equal kinds, so there is at most one entry per kind
    for existing in into.iter_mut() {
        if let Some(merged) = merge_primitives(*existing, prim) {
            *existing = merged;
            return;
        }
    }
    into.push(prim);
}

fn type_from_primitives(primitives: impl IntoIterator<Item = Primitive>) -> Type {
    let mut merged = Vec::new();
    for prim in primitives {
        insert_primitive(&mut merged, prim);
    }
    merged.sort_unstable_by_key(Primitive::order);
    match merged.as_slice() {
        // [] => Type::Never,
        [] => Type::ANY,
        [single] => Type::Primitive(*single),
        _ => Type::Union(Union {
            primitives: merged.into(),
        }),
    }
}

fn merge_primitives(left: Primitive, right: Primitive) -> Option<Primitive> {
    if left == right {
        return Some(left);
    }

    Some(match (left, right) {
        (Primitive::Integer(_), Primitive::Integer(_)) => Primitive::Integer(IntValue::UNKNOWN),
        (Primitive::Float(_), Primitive::Float(_)) => Primitive::Float(FloatValue::UNKNOWN),
        (Primitive::Bool(_), Primitive::Bool(_)) => Primitive::Bool(None),
        (Primitive::String { .. }, Primitive::String { .. }) => Primitive::String {
            kind: StringKind::Arbitrary,
            literal: None,
        },

        (Primitive::Instance(Some(left_id)), Primitive::Instance(Some(right_id))) => {
            return (left_id == right_id).then_some(left);
        }
        // (Primitive::Instance(_), Primitive::Instance(_)) => Primitive::Instance(None),
        (Primitive::Table(_), Primitive::Table(_)) => Primitive::Table(None),
        (Primitive::Class(_), Primitive::Class(_)) => Primitive::Class(None),
        (Primitive::Array(_), Primitive::Array(_)) => Primitive::Array(None),
        (Primitive::Function(_), Primitive::Function(_)) => Primitive::Function(None),
        (Primitive::Generator(_), Primitive::Generator(_)) => Primitive::Generator(None),
        (Primitive::Thread(_), Primitive::Thread(_)) => Primitive::Thread(None),
        (_, _) => {
            return None;
        }
    })
}

pub const fn primitive_to_str_generic(primitive: &Primitive) -> &str {
    match primitive {
        Primitive::Any => "any",
        Primitive::Integer(_) => "integer",
        Primitive::Float(_) => "float",
        Primitive::String { .. } => "string",
        Primitive::Bool(_) => "bool",
        Primitive::Null => "null",
        Primitive::Instance(_) => "instance",
        Primitive::Array(_) => "array",
        Primitive::Table(_) => "table",
        Primitive::Class(_) => "class",
        Primitive::Function(_) => "function",
        Primitive::Generator(_) => "generator",
        Primitive::Thread(_) => "thread",
        Primitive::Weakref => "weakref",
        Primitive::This => "this",
    }
}
