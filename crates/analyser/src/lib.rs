mod analyser;
mod arena;
mod array;
mod class;
mod db;
mod enum_;
mod function;
mod generator;
mod imports;
mod symbol;
mod table;
mod types;

use std::{collections::hash_map::Entry, fmt::Write as _};

use ::db::File;
use la_arena::Idx;
use phf::phf_set;
use rustc_hash::FxHashMap;
use sq_3_parser::{
    AstNode, SyntaxKind, SyntaxToken, TextRange, TextSize,
    ast::{
        self, DocComment, Expr, ExpressionWrapper, HasDoc, HasName, LiteralExpressionKind,
        MemberName,
    },
};

use crate::{
    arena::SourceArena,
    class::Inherits,
    db::{top_const_members, top_root_members, top_source_and_root_members, top_source_members},
    function::FunctionImpl,
    imports::{Import, IncludeScope, import_list},
    symbol::{FlatSymbolTable, to_flat_symbol_table},
    table::TableData,
    types::primitive_to_str_generic,
};

pub use arena::{
    ArenaId, ArrayId, ClassId, EnumId, FunctionId, GeneratorId, ScopeId, SymbolId, TableId,
};
pub use db::{
    BUILTINS, Database, FOLDED, SQUIRREL, UnreachableCode, UnusedVariables, VSCRIPT,
    VScriptDatabase, VScriptDbConfig, analysis, class_suggestions, parse, table_suggestions,
};
pub use function::{FunctionBack, FunctionData, FunctionFlags, ParamsState};
pub use imports::dependents;
pub use symbol::{LocalKind, StringKind, Symbol, SymbolFlags, SymbolKind, SymbolTable};
pub use types::{
    DisplayType, FloatValue, HasTypeFlags, IntValue, Primitive, ToPrimitiveError, Type, TypeFlags,
};

const MARKDOWN_MEMBER_LIMIT: usize = 5;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    pub range: TextRange,
    pub severity: DiagnosticSeverity,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticSeverity {
    #[default]
    Error,
    Warning,
    Information,
    Hint,
    UnnecessaryWarn,
    UnnecessaryHint,
    Deprecated,
}

macro_rules! builtin {
    ($members:ident, $symbol:ident => $ty:ident) => {
        fn $members(db: &dyn VScriptDatabase) -> FlatSymbolTable {
            if let Some(builtins) = db.builtins().map(|b| &b.$ty.members) {
                builtins.clone()
            } else {
                FlatSymbolTable::default()
            }
        }

        fn $symbol(db: &dyn VScriptDatabase) -> Option<SymbolId> {
            db.builtins().map(|b| &b.$ty.symbol).cloned()
        }
    };
}

builtin!(integer_members, integer_symbol => integer);
builtin!(float_members, float_symbol => float);
builtin!(boolean_members, boolean_symbol => boolean);
builtin!(string_members, string_symbol => string);
builtin!(array_members, array_symbol => array);
builtin!(function_members, function_symbol => function);
builtin!(generator_members, generator_symbol => generator);
builtin!(thread_members, thread_symbol => thread);
builtin!(weakref_members, weakref_symbol => weakref);
builtin!(instance_members, instance_symbol => instance);
builtin!(builtin_table_members, table_symbol => table);
builtin!(builtin_class_members, class_symbol => class);
builtin!(null_members, null_symbol => null);

#[derive(Debug, Clone, Copy)]
pub enum ImportMembers {
    Target(TableOrClass),
    Const,
    Root,
}

#[derive(Debug, Clone, Copy)]
pub enum FindSymbol {
    OnlyBefore(TextSize),
    BeforeIfInExecutionRange(TextSize, ScopeId),
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum TableOrClass {
    Table(TableId),
    Class(ClassId),
}

impl TableOrClass {
    #[must_use]
    pub fn try_from_type(ty: &Type) -> Option<Self> {
        ty.primitives().iter().find_map(|&p| match p {
            Primitive::Table(Some(id)) => Some(Self::Table(id)),
            Primitive::Class(Some(id)) => Some(Self::Class(id)),
            _ => None,
        })
    }
}

#[derive(Debug)]
pub enum FunctionIdResolution {
    Function(FunctionId),
    DefaultConstructor,
}

#[derive(Debug, Clone, Copy)]
pub enum FunctionMarkdown<'a> {
    Full(&'a str),
    OnlyTypes,
    Anonymous,
}

#[derive(Default)]
struct Visiting {
    functions: Vec<FunctionId>,
    arrays: Vec<ArrayId>,
    generators: Vec<GeneratorId>,
}

bitflags::bitflags! {
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub struct TypeFormatFlags: u8 {
        const INTEGER_LITERAL      = 1 << 0;
        const FLOAT_LITERAL        = 1 << 1;
        const BOOL_LITERAL         = 1 << 2;
        const STRING_LITERAL       = 1 << 3;
        const INSTANCE_NAME        = 1 << 4;
        const ARRAY_ELEMENT_TYPE   = 1 << 5;
        const FUNCTION_SIGNATURE   = 1 << 6;
        const GENERATOR_YIELD_TYPE = 1 << 7;
    }
}

impl TypeFormatFlags {
    pub const NO_LITERALS_AND_FUNCTIONS: Self = Self::INSTANCE_NAME
        .union(Self::ARRAY_ELEMENT_TYPE)
        .union(Self::GENERATOR_YIELD_TYPE);

    pub const NO_LITERALS: Self = Self::NO_LITERALS_AND_FUNCTIONS.union(Self::FUNCTION_SIGNATURE);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceType {
    Declaration,
    Assignment,
    Read,
}

#[must_use]
pub fn can_use_identifier(name: &str) -> bool {
    static HARD_KEYWORDS: phf::Set<&'static str> = phf::phf_set! {
        "base", "break", "case" , "catch", "class", "clone", "const",
        "continue", "default", "delete", "do", "else", "enum",
        "extends", "false", "foreach", "for", "function", "if", "in",
        "instanceof", "local", "null", "rawcall", "resume", "return",
        "static", "switch", "this", "throw", "true", "try", "typeof",
        "while", "yield", "__FILE__", "__LINE__",
    };

    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };

    if HARD_KEYWORDS.contains(name) {
        return false;
    }

    if !first.is_ascii_alphabetic() && first != '_' {
        return false;
    }

    for char in chars {
        if !char.is_alphanumeric() && char != '_' {
            return false;
        }
    }

    true
}

#[must_use]
fn quote_if_cant_use_identifier(old: &str) -> String {
    if can_use_identifier(old) {
        old.to_owned()
    } else {
        format!("\"{old}\"")
    }
}

/// Shared `Collector` and `SourceFile` behaviour
///
/// Which might (or might not) use the same functions. Note that
/// `SourceSymbol` is immutable once constructed so there's no mutable methods
pub trait Analysable {
    fn file(&self) -> File;
    fn db(&self) -> &dyn VScriptDatabase;
    fn arena(&self) -> &SourceArena;
    fn typed_imports(&self) -> &FxHashMap<TableOrClass, Vec<File>>;
    fn scope(&self, offset: TextSize) -> ScopeId;
    fn source_table(&self) -> TableId;
    fn root_table(&self) -> TableId;
    fn const_table(&self) -> TableId;
    fn range_to_type(&self) -> &FxHashMap<TextRange, Type>;
    fn range_to_symbol(&self) -> &FxHashMap<TextRange, SymbolId>;
    fn references(&self) -> &FxHashMap<SymbolId, Vec<(ReferenceType, TextRange)>>;
    fn diagnostics(&self) -> &[Diagnostic];
    fn extensions(&self) -> &FxHashMap<TableOrClass, SymbolTable>;

    fn get<T>(&self, id: T) -> &T::Data
    where
        T: ArenaId,
        SourceArena: std::ops::Index<Idx<T::Data>, Output = T::Data>;

    fn imp(&self, idx: Idx<FunctionData>) -> &FunctionImpl {
        self.arena()[idx]
            .imp
            .as_ref()
            .expect("Functions that are stored by Idx should have an implementation")
    }

    fn all_symbols(&self) -> impl Iterator<Item = (Idx<Symbol>, &Symbol)> {
        self.arena().all_symbols()
    }

    fn all_functions(
        &self,
    ) -> impl Iterator<Item = (Idx<FunctionData>, &FunctionData, &FunctionImpl)> {
        self.arena().all_functions()
    }

    fn to_function_id(&self, ty: &Type, offset: TextSize) -> Option<FunctionIdResolution> {
        ty.primitives().iter().find_map(|&p| match p {
            Primitive::Class(Some(id)) => {
                let Some(member) =
                    self.find_member_id(TableOrClass::Class(id), "constructor", offset)
                else {
                    return Some(FunctionIdResolution::DefaultConstructor);
                };

                // TODO
                self.to_function_id(&self.get(member).ty, offset)
            }
            Primitive::Function(Some(id)) => Some(FunctionIdResolution::Function(id)),
            Primitive::Table(Some(id)) => {
                let table = self.get(id);
                let delegate_idx = table.delegate?;

                let member =
                    self.find_member_id(TableOrClass::Table(delegate_idx), "_call", offset)?;

                self.to_function_id(&self.get(member).ty, offset)
            }
            Primitive::Instance(Some(id)) => {
                let member = self.find_member_id(TableOrClass::Class(id), "_call", offset)?;

                self.to_function_id(&self.get(member).ty, offset)
            }
            _ => None,
        })
    }

    fn local_members(&self, offset: TextSize) -> FlatSymbolTable {
        let mut scope = Some(self.scope(offset));
        let mut result = FlatSymbolTable::default();

        while let Some(current_scope) = scope {
            let new = self.arena()[current_scope].locals.clone();
            for (name, ids) in new {
                let entry = result.entry(name);
                let Entry::Vacant(entry) = entry else {
                    continue;
                };

                let mut last = None;
                for id in ids {
                    let symbol = self.get(id);
                    if symbol.node.text_range().end() >= offset {
                        break;
                    }

                    last = Some(id);
                }

                if let Some(value) = last {
                    entry.insert(value);
                }
            }
            scope = self.arena()[current_scope].parent;
        }

        result
    }

    fn enum_members(&self, enum_: EnumId) -> FlatSymbolTable {
        let enum_ = self.get(enum_);
        // Enum does not support adding new slots nor defining methods, so there can
        // be only 1 symbol under a certain name for the duration of the whole program
        to_flat_symbol_table(enum_.members.clone())
    }

    fn additional_table_members(&self, id: TableId) -> SymbolTable {
        let table = self.get(id);
        let mut result = table.members.clone();

        if let Some(members) = self.extensions().get(&TableOrClass::Table(id)).cloned() {
            for (k, v) in members {
                result.entry(k).or_insert(v);
            }
        }

        if let Some(delegate) = table.delegate {
            let delegate_members = self.additional_table_members(delegate);
            for (k, v) in delegate_members {
                result.entry(k).or_insert(v);
            }
        }

        result
    }

    fn additional_class_members(&self, id: ClassId) -> SymbolTable {
        let class = self.get(id);
        let mut result = class.members.clone();

        if let Some(members) = self.extensions().get(&TableOrClass::Class(id)).cloned() {
            for (k, v) in members {
                result.entry(k).or_insert(v);
            }
        }

        if let Inherits::Yes(superclass) = class.inherits {
            let superclass_members = self.additional_class_members(superclass);
            for (k, v) in superclass_members {
                result.entry(k).or_insert(v);
            }
        }

        result
    }

    fn import_members(&self, settings: ImportMembers) -> FlatSymbolTable {
        let db = self.db();
        let imports = import_list(db, self.file());
        let mut result = FlatSymbolTable::default();

        match settings {
            ImportMembers::Target(target) => {
                if target == TableOrClass::Table(self.source_table()) {
                    for &Import { file, .. } in imports {
                        result.extend(top_source_members(db, file));
                    }
                }
                for &file in self.typed_imports().get(&target).into_iter().flatten() {
                    result.extend(top_source_members(db, file));
                }
            }
            ImportMembers::Const => {
                for &Import { file, .. } in imports {
                    result.extend(top_const_members(db, file));
                }
            }
            ImportMembers::Root => {
                for &Import { scope, file } in imports {
                    result.extend(match scope {
                        IncludeScope::Root => top_source_and_root_members(db, file),
                        IncludeScope::Inherit => top_root_members(db, file),
                    });
                }
                for &f in self
                    .typed_imports()
                    .get(&TableOrClass::Table(self.root_table()))
                    .into_iter()
                    .flatten()
                {
                    result.extend(top_source_and_root_members(db, f));
                }
            }
        }
        result
    }

    fn get_scope_execution_range(&self, scope: ScopeId) -> Option<TextRange> {
        let idx = self.arena()[scope].function?;
        let function = &self.imp(idx);
        Some(function.range)
    }

    fn get_scope_this(&self, scope: ScopeId) -> Type {
        self.arena()[scope].function.map_or_else(
            || Type::Primitive(Primitive::Table(Some(self.source_table()))),
            |idx| {
                let imp = self.imp(idx);
                imp.bindenv.clone().unwrap_or_else(|| imp.this.clone())
            },
        )
    }

    fn symbols_at(&self, offset: TextSize, hide_unnecessary: bool) -> FlatSymbolTable {
        let mut items = FlatSymbolTable::default();

        let scope = self.scope(offset);

        for (name, id) in self.local_members(offset) {
            items.entry(name).or_insert(id);
        }

        for (name, id) in self.members_of_table(
            self.const_table(),
            FindSymbol::OnlyBefore(offset),
            ImportMembers::Const,
            hide_unnecessary,
        ) {
            items.entry(name).or_insert(id);
        }

        let container = self.get_scope_this(scope);

        for (name, id) in self.members_of_type(
            &container,
            FindSymbol::BeforeIfInExecutionRange(offset, scope),
            hide_unnecessary,
        ) {
            if !can_use_identifier(name.as_ref()) {
                continue;
            }

            items.entry(name).or_insert(id);
        }

        for (name, id) in self.members_of_table(
            self.root_table(),
            FindSymbol::BeforeIfInExecutionRange(offset, scope),
            ImportMembers::Root,
            hide_unnecessary,
        ) {
            if !can_use_identifier(name.as_ref()) {
                continue;
            }

            items.entry(name).or_insert(id);
        }

        items
    }

    fn members_of_primitive(
        &self,
        primitive: Primitive,
        settings: FindSymbol,
        hide_unnecessary: bool,
    ) -> FlatSymbolTable {
        let primitive_members = match primitive {
            Primitive::Table(id) => {
                let Some(id) = id else {
                    return builtin_table_members(self.db());
                };

                return self.members_of_table(
                    id,
                    settings,
                    ImportMembers::Target(TableOrClass::Table(id)),
                    hide_unnecessary,
                );
            }
            Primitive::Class(id) => {
                let Some(id) = id else {
                    return builtin_class_members(self.db());
                };

                return self.members_of_class(
                    id,
                    settings,
                    ImportMembers::Target(TableOrClass::Class(id)),
                    false,
                    hide_unnecessary,
                );
            }
            Primitive::Instance(id) => {
                let Some(id) = id else {
                    return instance_members(self.db());
                };

                return self.members_of_class(
                    id,
                    settings,
                    ImportMembers::Target(TableOrClass::Class(id)),
                    true,
                    hide_unnecessary,
                );
            }
            Primitive::Integer(_) => integer_members(self.db()),
            Primitive::Float(_) => float_members(self.db()),
            Primitive::String { .. } => string_members(self.db()),
            Primitive::Bool(_) => boolean_members(self.db()),
            Primitive::Array(_) => array_members(self.db()),
            Primitive::Function(_) => function_members(self.db()),
            Primitive::Generator(_) => generator_members(self.db()),
            Primitive::Thread(_) => thread_members(self.db()),
            Primitive::Weakref => weakref_members(self.db()),
            Primitive::Null => null_members(self.db()),
            Primitive::Any | Primitive::This => {
                return FlatSymbolTable::default();
            }
        };

        if !hide_unnecessary {
            return primitive_members;
        }

        primitive_members
            .into_iter()
            .filter(|(_, v)| !self.get(*v).flags.intersects(SymbolFlags::HIDE))
            .collect()
    }

    fn members_of_type(
        &self,
        ty: &Type,
        settings: FindSymbol,
        hide_unnecessary: bool,
    ) -> FlatSymbolTable {
        match ty {
            Type::Never => FlatSymbolTable::default(),
            Type::Enum(id) => self.enum_members(*id),
            Type::Primitive(prim) => self.members_of_primitive(*prim, settings, hide_unnecessary),
            Type::Union(union) => union
                .primitives
                .iter()
                .flat_map(|prim| self.members_of_primitive(*prim, settings, hide_unnecessary))
                .collect(),
        }
    }

    // fn members_of_table_or_class(
    //     &self,
    //     from: TableOrClass,
    //     settings: FindSymbol,
    //     hide_unnecessary: bool,
    // ) -> FlatSymbolTable {
    //     match from {
    //         TableOrClass::Table(id) => self.members_of_table(
    //             id,
    //             settings,
    //             ImportMembers::Target(ImportTarget::Table(id)),
    //             hide_unnecessary,
    //         ),
    //         TableOrClass::Class(id) => self.members_of_class(
    //             id,
    //             settings,
    //             ImportMembers::Target(ImportTarget::Class(id)),
    //             false,
    //             hide_unnecessary,
    //         ),
    //         // This::Instance(id) => self.members_of_class(
    //         //     id,
    //         //     settings,
    //         //     ImportMembers::Target(ImportTarget::Class(id)),
    //         //     true,
    //         //     hide_unnecessary,
    //         // ),
    //         // This::Enum(id) => self.enum_members(id),
    //     }
    // }

    fn filter_symbols(&self, settings: FindSymbol, symbols: SymbolTable) -> FlatSymbolTable {
        let filter = move |offset, execution_range: Option<TextRange>| {
            if let Some(range) = execution_range {
                symbols
                    .into_iter()
                    .filter_map(|(name, ids)| {
                        let mut last = None;
                        for id in ids {
                            let symbol = self.get(id);
                            let symbol_range = symbol.node.text_range();
                            if range.contains_range(symbol_range) && symbol_range.end() >= offset {
                                break;
                            }

                            last = Some(id);
                        }

                        Some((name, last?))
                    })
                    .collect()
            } else {
                symbols
                    .into_iter()
                    .filter_map(|(name, ids)| {
                        let mut last = None;
                        for id in ids {
                            let symbol = self.get(id);
                            if symbol.node.text_range().end() >= offset {
                                break;
                            }

                            last = Some(id);
                        }
                        Some((name, last?))
                    })
                    .collect()
            }
        };

        match settings {
            FindSymbol::OnlyBefore(offset) => filter(offset, None),
            FindSymbol::BeforeIfInExecutionRange(offset, scope) => {
                filter(offset, self.get_scope_execution_range(scope))
            }
        }
    }

    fn members_of_table(
        &self,
        table: TableId,
        settings: FindSymbol,
        imports: ImportMembers,
        hide_unnecessary: bool,
    ) -> FlatSymbolTable {
        let mut members = match imports {
            ImportMembers::Const => {
                // This incorrectly calls table builtin methods on const instead of the root when in name
                // expression, e.g. `keys()`. It also breaks redefinition of builtin methods, e.g.
                // `class keys {}` which should normally work
                FlatSymbolTable::default()
            }
            _ => builtin_table_members(self.db()),
        };

        let additional = if table.file() == self.file() {
            self.filter_symbols(settings, self.additional_table_members(table))
        } else {
            to_flat_symbol_table(self.additional_table_members(table))
        };

        let imports = self.import_members(imports);
        if hide_unnecessary {
            for (k, v) in imports {
                if self.get(v).flags.intersects(SymbolFlags::HIDE) {
                    members.remove(&k);
                } else {
                    members.insert(k, v);
                }
            }

            for (k, v) in additional {
                if self.get(v).flags.intersects(SymbolFlags::HIDE) {
                    members.remove(&k);
                } else {
                    members.insert(k, v);
                }
            }
        } else {
            for (k, v) in imports {
                members.insert(k, v);
            }

            for (name, id) in additional {
                members.insert(name, id);
            }
        }

        members
    }

    fn members_of_class(
        &self,
        class: ClassId,
        settings: FindSymbol,
        imports: ImportMembers,
        for_instance: bool,
        hide_unnecessary: bool,
    ) -> FlatSymbolTable {
        let mut members = if for_instance {
            instance_members(self.db())
        } else {
            builtin_class_members(self.db())
        };

        let additional = if class.file() == self.file() {
            self.filter_symbols(settings, self.additional_class_members(class))
        } else {
            to_flat_symbol_table(self.additional_class_members(class))
        };

        let imports = self.import_members(imports);
        if hide_unnecessary {
            for (k, v) in imports {
                if self.get(v).flags.intersects(SymbolFlags::HIDE) {
                    members.remove(&k);
                } else {
                    members.insert(k, v);
                }
            }
            // Just not overwriting the 'members' with symbols that don't pass the filter is not enough
            // Internally the name will be overwritten, but if we don't overwrite it on our side we will
            // show a misleading symbol. Instead we can avoid showing these names to the user by removing
            // them from the table
            for (name, id) in additional {
                let symbol = self.get(id);
                if symbol.flags.intersects(SymbolFlags::HIDE)
                    || for_instance == symbol.flags.intersects(SymbolFlags::STATIC)
                {
                    members.remove(&name);
                } else {
                    members.insert(name, id);
                }
            }

            members.remove("constructor");
        } else {
            for (k, v) in imports {
                members.insert(k, v);
            }

            for (name, id) in additional {
                members.insert(name, id);
            }
        }

        members
    }

    /// The vector is in order of symbols being added, therefore the last symbol that passes the condition
    /// must be the symbol we're looking for
    fn find_member_id(&self, from: TableOrClass, name: &str, offset: TextSize) -> Option<SymbolId> {
        let (file, members) = match from {
            TableOrClass::Table(id) => (id.file(), self.additional_table_members(id)),
            TableOrClass::Class(id) => (id.file(), self.additional_class_members(id)),
        };

        if file != self.file() {
            return to_flat_symbol_table(members).get(name).copied();
        }

        let symbols = members.get(name)?;
        let mut last = None;
        if let Some(range) = self.get_scope_execution_range(self.scope(offset)) {
            for id in symbols {
                let symbol = self.get(*id);
                if range.contains_range(symbol.node.text_range())
                    && symbol.node.text_range().end() > offset
                {
                    break;
                }

                last = Some(*id);
            }
        } else {
            for id in symbols {
                let symbol = self.get(*id);
                if symbol.node.text_range().end() > offset {
                    break;
                }

                last = Some(*id);
            }
        }
        last
    }

    fn type_to_symbols(&self, ty: &Type) -> Vec<SymbolId> {
        let primitives = ty.primitives();
        let has_multiple_types = primitives.len() > 1;
        primitives
            .iter()
            .filter_map(|prim| match prim {
                Primitive::Instance(id) => {
                    if let Some(id) = id
                        && let Some(class_id) = self.get(*id).symbol
                    {
                        Some(class_id)
                    } else {
                        instance_symbol(self.db())
                    }
                }
                Primitive::Integer(_) => integer_symbol(self.db()),
                Primitive::Float(_) => float_symbol(self.db()),
                Primitive::String { .. } => string_symbol(self.db()),
                Primitive::Bool(_) => boolean_symbol(self.db()),
                Primitive::Array(_) => array_symbol(self.db()),
                Primitive::Table(_) => table_symbol(self.db()),
                Primitive::Class(_) => class_symbol(self.db()),
                Primitive::Function(_) => function_symbol(self.db()),
                Primitive::Generator(_) => generator_symbol(self.db()),
                Primitive::Thread(_) => thread_symbol(self.db()),
                Primitive::Weakref => weakref_symbol(self.db()),
                Primitive::Null if !has_multiple_types => null_symbol(self.db()),
                _ => None,
            })
            .collect()
    }

    fn symbol_at(&self, range: TextRange) -> Option<SymbolId> {
        self.range_to_symbol().get(&range).copied()
    }

    fn symbol_of_expr(&self, expr: &Expr) -> Option<SymbolId> {
        self.symbol_at(name_range_of_expr(expr)?)
    }

    fn symbol_of_member_name(&self, name: &MemberName) -> Option<SymbolId> {
        match name {
            MemberName::Identifier(n) => self.symbol_at(n.name()?.identifier()?.text_range()),
            MemberName::String(n) => self.symbol_at(token_name_range(&n.token()?.1)),
            MemberName::Computed(n) => match n.expression()? {
                Expr::Literal(lit) => self.symbol_at(token_name_range(&lit.token()?.1)),
                _ => None,
            },
        }
    }

    fn type_at(&self, text_range: TextRange) -> Option<Type> {
        self.range_to_type().get(&text_range).cloned()
    }

    fn primitive_to_str(&self, primitive: &Primitive, expand: TypeFormatFlags) -> Box<str> {
        self.primitive_to_str_inner(primitive, expand, &mut Visiting::default())
    }

    #[allow(private_interfaces)]
    fn primitive_to_str_inner(
        &self,
        primitive: &Primitive,
        expand: TypeFormatFlags,
        visiting: &mut Visiting,
    ) -> Box<str> {
        match primitive {
            Primitive::Integer(val)
                if let Some(v) = val.get()
                    && expand.contains(TypeFormatFlags::INTEGER_LITERAL) =>
            {
                v.to_string().into()
            }

            Primitive::Float(val)
                if let Some(v) = val.get()
                    && expand.contains(TypeFormatFlags::FLOAT_LITERAL) =>
            {
                format!("{v:?}").into()
            }

            Primitive::Bool(Some(v)) if expand.contains(TypeFormatFlags::BOOL_LITERAL) => {
                v.to_string().into()
            }

            Primitive::String {
                literal: Some(literal),
                ..
            } if expand.contains(TypeFormatFlags::STRING_LITERAL) => {
                format!("\"{}\"", self.get(*literal).text).into()
            }

            Primitive::Instance(Some(id)) if expand.contains(TypeFormatFlags::INSTANCE_NAME) => {
                self.get(*id)
                    .symbol
                    .map_or_else(|| "instance".into(), |symbol| self.get(symbol).name.clone())
            }

            Primitive::Array(Some(id))
                if expand.contains(TypeFormatFlags::ARRAY_ELEMENT_TYPE)
                    && !visiting.arrays.contains(id) =>
            {
                let ty = &self.get(*id).kind;

                if *ty == Type::ANY {
                    return "array".into();
                }

                visiting.arrays.push(*id);
                let s = format!("[{}]", self.type_to_str_inner(ty, expand, visiting));
                visiting.arrays.pop();
                s.into_boxed_str()
            }

            Primitive::Function(Some(id))
                if expand.contains(TypeFormatFlags::FUNCTION_SIGNATURE)
                    && !visiting.functions.contains(id) =>
            {
                self.function_markdown_inner(FunctionMarkdown::Anonymous, *id, visiting)
                    .into_boxed_str()
            }

            Primitive::Generator(Some(id))
                if expand.contains(TypeFormatFlags::GENERATOR_YIELD_TYPE)
                    && !visiting.generators.contains(id) =>
            {
                visiting.generators.push(*id);

                let mut s = String::from("generator<");
                let insides = self.generator_to_str_inner(*id, expand, visiting);
                s.push_str(&insides);
                s.push('>');

                visiting.generators.pop();
                s.into_boxed_str()
            }
            _ => primitive_to_str_generic(primitive).into(),
        }
    }

    #[allow(private_interfaces)]
    fn generator_to_str_inner(
        &self,
        id: GeneratorId,
        expand: TypeFormatFlags,
        visiting: &mut Visiting,
    ) -> Box<str> {
        let data = self.get(id);

        match (&data.yielding, &data.returning) {
            // (&Type::ANY, &Type::NULL) => None,
            (_, &Type::NULL) => self.type_to_str_inner(&data.yielding, expand, visiting),
            (_, _) => format!(
                "{}, {}",
                self.type_to_str_inner(&data.yielding, expand, visiting),
                self.type_to_str_inner(&data.returning, expand, visiting)
            )
            .into_boxed_str(),
        }
    }

    fn type_to_str(&self, ty: &Type, expand: TypeFormatFlags) -> Box<str> {
        self.type_to_str_inner(ty, expand, &mut Visiting::default())
    }

    #[allow(private_interfaces)]
    fn type_to_str_inner(
        &self,
        ty: &Type,
        expand: TypeFormatFlags,
        visiting: &mut Visiting,
    ) -> Box<str> {
        match ty {
            Type::Never => "never".into(),
            Type::Enum(_) => "enum".into(),
            Type::Primitive(prim) => self.primitive_to_str_inner(prim, expand, visiting),
            Type::Union(id) => id
                .primitives
                .iter()
                .filter(|prim| **prim != Primitive::Any)
                .map(|p| self.primitive_to_str_inner(p, expand, visiting))
                .collect::<Vec<_>>()
                .join("|")
                .into_boxed_str(),
        }
    }

    #[must_use]
    fn symbol_detail(&self, id: SymbolId) -> String {
        let ty = &self.get(id).ty;
        match Primitive::try_from(ty) {
            Ok(Primitive::Function(Some(id))) => {
                self.function_markdown(FunctionMarkdown::OnlyTypes, id)
            }
            _ => self
                .type_to_str(ty, TypeFormatFlags::NO_LITERALS_AND_FUNCTIONS)
                .into_string(),
        }
    }

    #[must_use]
    fn symbol_markdown(&self, id: SymbolId, ty: Type) -> String {
        let s = self.get(id);
        let mut str = "\n```sqDoc\n".to_owned();

        let finish = |str: &mut String| {
            str.push_str("\n```\n");
            if let Some(desc) = &s.description {
                str.push_str(desc);
            }
        };

        let class_or_table_members = |str: &mut String, members| {
            let members: Vec<_> = to_flat_symbol_table(members)
                .into_iter()
                .filter_map(|(name, id)| {
                    let ty = &self.get(id).ty;
                    if matches!(Primitive::try_from(ty), Ok(Primitive::Function(_))) {
                        return None;
                    }
                    Some((quote_if_cant_use_identifier(name.as_ref()), ty))
                })
                .collect();

            let total = members.len();

            if total == 0 {
                return false;
            }

            str.push_str(" {\n");

            for (name, ty) in members.into_iter().take(MARKDOWN_MEMBER_LIMIT) {
                let _ = writeln!(
                    str,
                    "\t{name}: {},",
                    self.type_to_str(ty, TypeFormatFlags::NO_LITERALS)
                );
            }

            if total > MARKDOWN_MEMBER_LIMIT {
                let _ = writeln!(
                    str,
                    "\t// ... {} more members",
                    total - MARKDOWN_MEMBER_LIMIT
                );
            }

            str.push('}');

            true
        };

        let name = quote_if_cant_use_identifier(&s.name);

        match s.kind {
            SymbolKind::SignatureParameter | SymbolKind::Local(_) => str.push_str("local "),
            SymbolKind::Property { .. } => {
                if s.flags.intersects(SymbolFlags::STATIC) {
                    str.push_str("static ");
                }
            }
            SymbolKind::Constant | SymbolKind::EnumMember => {
                let type_text = match ty {
                    Type::Enum(id) => {
                        let _ = write!(str, "enum {name}");

                        let members = self.enum_members(id);
                        let total = members.len();
                        if total == 0 {
                            finish(&mut str);
                            return str;
                        }
                        str.push_str(" {\n");

                        for (name, _) in members.into_iter().take(MARKDOWN_MEMBER_LIMIT) {
                            let _ = writeln!(str, "\t{name},");
                        }

                        if total > MARKDOWN_MEMBER_LIMIT {
                            let _ = writeln!(
                                str,
                                "\t// ... {} more members",
                                total - MARKDOWN_MEMBER_LIMIT
                            );
                        }

                        str.push('}');

                        finish(&mut str);
                        return str;
                    }
                    _ => self.type_to_str(&ty, TypeFormatFlags::all()),
                };

                let _ = write!(&mut str, "const {name}: {type_text}");
                finish(&mut str);
                return str;
            }
        }

        match Primitive::try_from(&ty) {
            Ok(Primitive::Function(Some(id))) => {
                let signature = self.function_markdown(FunctionMarkdown::Full(&name), id);
                str.push_str(&signature);
            }
            Ok(Primitive::Function(None)) => {
                let _ = write!(str, "function {name}(...vargv: any) -> any");
            }
            Ok(Primitive::Class(id)) => {
                let _ = write!(str, "class {name}");
                if let Some(id) = id {
                    class_or_table_members(&mut str, self.additional_class_members(id));
                }
            }
            Ok(Primitive::Table(Some(id))) => {
                let _ = write!(str, "{name}:");
                if !class_or_table_members(&mut str, self.additional_table_members(id)) {
                    str.push_str(" table");
                }
            }
            _ => {
                let flags = if s.ty == ty {
                    TypeFormatFlags::NO_LITERALS
                } else {
                    TypeFormatFlags::all()
                };
                let repr = self.type_to_str(&ty, flags);
                let _ = write!(str, "{name}: {repr}");
            }
        }

        finish(&mut str);
        str
    }

    #[must_use]
    fn function_markdown(&self, kind: FunctionMarkdown, id: FunctionId) -> String {
        self.function_markdown_inner(kind, id, &mut Visiting::default())
    }

    #[allow(private_interfaces)]
    fn function_markdown_inner(
        &self,
        kind: FunctionMarkdown,
        id: FunctionId,
        visiting: &mut Visiting,
    ) -> String {
        let func = self.get(id);
        visiting.functions.push(id);
        let mut label = match kind {
            FunctionMarkdown::Full(name) => format!("function {name}("),
            FunctionMarkdown::Anonymous | FunctionMarkdown::OnlyTypes => "@(".to_owned(),
        };

        let default_after = if let ParamsState::Default(after) = func.params_state {
            Some(after)
        } else {
            None
        };

        for (i, &param_id) in func.params.iter().enumerate() {
            if i > 0 {
                label.push_str(", ");
            }
            let param = self.get(param_id);
            match kind {
                FunctionMarkdown::OnlyTypes => {
                    label.push_str(&self.type_to_str_inner(
                        &param.ty,
                        TypeFormatFlags::NO_LITERALS,
                        visiting,
                    ));
                }
                FunctionMarkdown::Anonymous | FunctionMarkdown::Full(_) => {
                    label.push_str(&param.name);
                    if let Some(default_after) = default_after
                        && i >= default_after
                    {
                        label.push('?');
                    }
                    let _ = write!(
                        label,
                        ": {}",
                        self.type_to_str_inner(&param.ty, TypeFormatFlags::NO_LITERALS, visiting)
                    );
                }
            }
        }

        if let ParamsState::VarArgs(_, id) = func.params_state {
            if !func.params.is_empty() {
                label.push_str(", ");
            }
            match kind {
                FunctionMarkdown::OnlyTypes => {
                    label.push_str("...");
                    let symbol = self.get(id);
                    if let Type::Primitive(Primitive::Array(Some(id))) = &symbol.ty {
                        label.push_str(&self.type_to_str_inner(
                            &self.get(*id).kind,
                            TypeFormatFlags::NO_LITERALS,
                            visiting,
                        ));
                    }
                }
                FunctionMarkdown::Anonymous | FunctionMarkdown::Full(_) => {
                    label.push_str("...vargv");
                    let symbol = self.get(id);
                    if let Type::Primitive(Primitive::Array(Some(id))) = &symbol.ty {
                        let ty = &self.get(*id).kind;

                        let _ = write!(
                            label,
                            ": {}",
                            self.type_to_str_inner(ty, TypeFormatFlags::NO_LITERALS, visiting)
                        );
                    }
                }
            }
        }

        label.push(')');

        if func.throws.is_some() {
            label.push('!');
        }

        if let Some(back_str) = self.materialise_function_back(id) {
            label.push_str(&back_str);
        }

        visiting.functions.pop();

        label
    }

    fn symbol_and_type_at(&self, token: &SyntaxToken) -> Option<(SymbolId, Type)> {
        let id = self.symbol_at(token_name_range(token))?;
        let node = token.parent()?;

        let declared = self.get(id).ty.clone();
        if ast::LiteralExpression::can_cast(node.kind()) {
            let Some(parent) = node.parent() else {
                return Some((id, declared));
            };

            if !ast::Index::can_cast(parent.kind()) {
                return Some((id, declared));
            }

            let Some(parent) = parent.parent() else {
                return Some((id, declared));
            };

            if !ast::ElementAccessExpression::can_cast(parent.kind()) {
                return Some((id, declared));
            }

            let ty = self.type_at(parent.text_range()).unwrap_or(declared);
            return Some((id, ty));
        }

        if !ast::Name::can_cast(node.kind()) {
            return Some((id, declared));
        }

        let name_ty = self.type_at(node.text_range());

        let Some(parent) = node.parent() else {
            return Some((id, name_ty.unwrap_or(declared)));
        };

        if ast::RootAccessExpression::can_cast(parent.kind()) {
            let ty = self.type_at(parent.text_range()).unwrap_or(declared);
            return Some((id, ty));
        }

        if !ast::MemberPart::can_cast(parent.kind()) {
            return Some((id, name_ty.unwrap_or(declared)));
        }

        let Some(parent) = parent.parent() else {
            return Some((id, name_ty.unwrap_or(declared)));
        };

        if !ast::MemberAccessExpression::can_cast(parent.kind()) {
            return Some((id, name_ty.unwrap_or(declared)));
        }

        let ty = self.type_at(parent.text_range()).unwrap_or(declared);
        Some((id, ty))
    }

    fn materialise_function_back(&self, id: FunctionId) -> Option<String> {
        match &self.get(id).back {
            FunctionBack::Return(ty) => {
                if *ty == Type::NULL {
                    return None;
                }

                Some(format!(
                    " -> {}",
                    self.type_to_str(ty, TypeFormatFlags::NO_LITERALS_AND_FUNCTIONS)
                ))
            }
            FunctionBack::Generator(idx) => {
                let id = GeneratorId::new(id.file(), *idx);
                let mut result = String::from(" ~> ");

                let insides = self.generator_to_str_inner(
                    id,
                    TypeFormatFlags::NO_LITERALS_AND_FUNCTIONS,
                    &mut Visiting::default(),
                );
                result.push_str(&insides);

                Some(result)
            }
        }
    }

    fn materialise_function_params(&self, id: FunctionId) -> String {
        let function = self.get(id);

        function
            .params
            .iter()
            .map(|&param| self.get(param).name.to_string())
            .chain(
                matches!(function.params_state, ParamsState::VarArgs(_, _))
                    .then(|| "...".to_owned()),
            )
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn doc_to_symbol(&self, doc: &DocComment) -> Option<SymbolId> {
        let node = doc.syntax().parent()?;

        if let Some(n) = ast::VariableDeclaration::cast(node.clone()) {
            let name = n.name()?;
            return self.symbol_at(name.syntax().text_range());
        }

        if let Some(n) = ast::LocalFunctionDeclaration::cast(node.clone()) {
            let name = n.name()?;
            return self.symbol_at(name.syntax().text_range());
        }

        if let Some(n) = ast::ConstStatement::cast(node.clone()) {
            let name = n.name()?;
            return self.symbol_at(name.syntax().text_range());
        }

        if let Some(n) = ast::EnumStatement::cast(node.clone()) {
            let name = n.name()?;
            return self.symbol_at(name.syntax().text_range());
        }

        if let Some(stmt) = ast::LocalVariableDeclaration::cast(node.clone()) {
            let first_decl = stmt.declarations().next()?;

            if first_decl.doc().is_some() {
                return None;
            }

            let name = first_decl.name()?;
            return self.symbol_at(name.syntax().text_range());
        }

        if let Some(stmt) = ast::FunctionStatement::cast(node.clone()) {
            let name = stmt.name().and_then(|q| q.name())?;

            return self.symbol_at(name.syntax().text_range());
        }

        if let Some(stmt) = ast::ClassStatement::cast(node.clone()) {
            let name = stmt.name()?;
            return self.symbol_of_expr(&name);
        }

        if let Some(stmt) = ast::Property::cast(node.clone()) {
            let name = stmt.name()?;
            return self.symbol_of_member_name(&name);
        }

        if let Some(stmt) = ast::Method::cast(node.clone()) {
            let name = stmt.name()?;
            return self.symbol_at(name.syntax().text_range());
        }

        if let Some(c) = ast::Constructor::cast(node.clone()) {
            let name = c.constructor_keyword()?;
            return self.symbol_at(name.text_range());
        }

        if let Some(bin) = ast::BinaryExpression::cast(node) {
            let lhs = bin.lhs()?;
            return self.symbol_of_expr(&lhs);
        }

        None
    }
}

fn get_name<T: HasName>(node: &T) -> Option<(TextRange, Box<str>)> {
    let name = node.name()?;
    let token = name.identifier()?;
    Some((token.text_range(), token.text().into()))
}

#[must_use]
pub fn token_name_range(token: &SyntaxToken) -> TextRange {
    let token_range = token.text_range();
    match token.kind() {
        SyntaxKind::String => {
            let text = token.text();
            let left = u32::from(text.starts_with('"'));
            let right = u32::from(text.ends_with('"'));

            TextRange::new(
                token_range.start() + TextSize::new(left),
                token_range.end() - TextSize::new(right),
            )
        }
        SyntaxKind::VerbatimString => {
            let text = token.text();
            let left = if text.starts_with("@\"") { 2 } else { 0 };
            let right = u32::from(text.ends_with('"'));

            TextRange::new(
                token_range.start() + TextSize::new(left),
                token_range.end() - TextSize::new(right),
            )
        }
        _ => token_range,
    }
}

#[must_use]
pub fn name_range_of_expr(expr: &Expr) -> Option<TextRange> {
    match expr {
        Expr::Name(name) => Some(name.identifier()?.text_range()),
        Expr::RootAccess(access) => Some(get_name(access)?.0),
        Expr::MemberAccess(access) => Some(get_name(&access.member_part()?)?.0),
        Expr::ElementAccess(access) => {
            let Expr::Literal(lit) = access.index()?.expression()? else {
                return None;
            };
            let (kind, token) = lit.token()?;
            if !matches!(
                kind,
                LiteralExpressionKind::String | LiteralExpressionKind::VerbatimString
            ) {
                return None;
            }
            Some(token_name_range(&token))
        }
        Expr::Parenthesised(e) => name_range_of_expr(&e.inner()?),
        _ => None,
    }
}

pub struct AnalysisHost<'db>(&'db dyn VScriptDatabase, File);

impl<'db> AnalysisHost<'db> {
    pub fn new(db: &'db dyn VScriptDatabase, file: File) -> Self {
        // Wait until ready: source symbol has been computed
        analysis(db, file);
        Self(db, file)
    }

    fn analysis(&self) -> &Analysis {
        analysis(self.0, self.1)
    }
}

impl Analysable for AnalysisHost<'_> {
    fn arena(&self) -> &SourceArena {
        &self.analysis().arena
    }

    fn get<T>(&self, id: T) -> &T::Data
    where
        T: ArenaId,
        SourceArena: std::ops::Index<Idx<T::Data>, Output = T::Data>,
    {
        id.get_data(self.0)
    }

    fn file(&self) -> File {
        self.1
    }

    fn db(&self) -> &dyn VScriptDatabase {
        self.0
    }

    fn typed_imports(&self) -> &FxHashMap<TableOrClass, Vec<File>> {
        &self.analysis().typed_imports
    }

    fn scope(&self, offset: TextSize) -> ScopeId {
        self.analysis().arena.scope_at(offset)
    }

    fn source_table(&self) -> TableId {
        TableId::new(self.1, self.analysis().source_table)
    }

    fn root_table(&self) -> TableId {
        TableId::new(self.1, self.analysis().root_table)
    }

    fn const_table(&self) -> TableId {
        TableId::new(self.1, self.analysis().const_table)
    }

    fn range_to_type(&self) -> &FxHashMap<TextRange, Type> {
        &self.analysis().range_to_type
    }

    fn range_to_symbol(&self) -> &FxHashMap<TextRange, SymbolId> {
        &self.analysis().range_to_symbol
    }

    fn references(&self) -> &FxHashMap<SymbolId, Vec<(ReferenceType, TextRange)>> {
        &self.analysis().references
    }

    fn diagnostics(&self) -> &[Diagnostic] {
        &self.analysis().diagnostics
    }

    fn extensions(&self) -> &FxHashMap<TableOrClass, SymbolTable> {
        &self.analysis().extensions
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Analysis {
    typed_imports: FxHashMap<TableOrClass, Vec<File>>,

    arena: SourceArena,
    const_table: Idx<TableData>,
    root_table: Idx<TableData>,
    source_table: Idx<TableData>,
    extensions: FxHashMap<TableOrClass, SymbolTable>,

    range_to_type: FxHashMap<TextRange, Type>,
    range_to_symbol: FxHashMap<TextRange, SymbolId>,
    references: FxHashMap<SymbolId, Vec<(ReferenceType, TextRange)>>,
    diagnostics: Vec<Diagnostic>,
}

pub static METAMETHODS: phf::Set<&'static str> = phf_set! {
    "_add", "_sub", "_mul", "_div", "_modulo", "_unm", "_typeof",
    "_nexti", "_cmp", "_call", "_cloned", "_newslot", "_delslot",
    "_tostring", "_newmember", "_inherited", "_get", "_set"
};
