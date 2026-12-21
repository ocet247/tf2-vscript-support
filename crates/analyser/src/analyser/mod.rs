pub mod narrowing;

use std::rc::Rc;

use la_arena::Idx;
use rustc_hash::FxHashMap;
use sq_3_parser::{
    AstChildren, AstNode, SyntaxKind, SyntaxNode, SyntaxNodePtr, SyntaxToken, TextRange, TextSize,
    ast::{
        self, ArrayLiteralExpression, BaseExpression, BinaryExpression, BinaryOperator,
        BlockStatement, BreakStatement, CallExpression, ClassExpression, ClassStatement,
        CloneExpression, ConditionalExpression, ConstStatement, ContinueStatement,
        DeleteExpression, DoWhileStatement, DocComment, DocFunctionBack, DocType, DocTypeFunction,
        ElementAccessExpression, EnumStatement, Expr, ExpressionStatement, ExpressionWrapper,
        ForEachStatement, ForInitialiserKind, ForStatement, FunctionBody, FunctionExpression,
        FunctionStatement, HasBody, HasDoc, HasDocDescription, HasDocName, HasDocType, HasDocTypes,
        HasName, HasOperand, IfStatement, IsClass, IsClassMember, IsFunction, LambdaExpression,
        LiteralExpression, LiteralExpressionKind, LocalFunctionDeclaration,
        LocalVariableDeclaration, Member, MemberAccessExpression, MemberName, Name, NoDiscardTag,
        ParamTag, Parameter, ParenthesisedExpression, PostfixUpdateExpression,
        PostfixUpdateOperator, PrefixUnaryExpression, PrefixUnaryOperator, PrefixUpdateExpression,
        PrefixUpdateOperator, Property, QualifiedName, RawCallExpression, ResumeExpression,
        ReturnStatement, ReturnTag, RootAccessExpression, SourceFile, StaticTag, Stmt,
        StringNameKind, SwitchClause, SwitchStatement, TableLiteralExpression, Tag, ThisExpression,
        ThisTag, ThrowStatement, ThrowTag, TryStatement, TypeOfExpression, VarArgsTag, VarTag,
        VariableDeclaration, WhileStatement, YieldStatement, YieldTag,
    },
};
use string_literals::CLASSNAMES_TO_CLASSES;

use crate::{
    Analysable, Analysis, Diagnostic, DiagnosticSeverity, File, FindSymbol, FunctionIdResolution,
    ImportMembers, ReferenceType, TableOrClass, TypeFormatFlags, UnreachableCode,
    analyser::narrowing::remove_falsy_from_type,
    arena::{
        ArenaAlloc, ArenaId, ArrayId, ClassId, EnumId, FunctionId, GeneratorId, Scope, ScopeId,
        SourceArena, StringLiteralData, StringLiteralId, SymbolId, TableId,
    },
    array::ArrayData,
    class::{ClassData, Inherits},
    db::{NativeFunction, UnusedVariables, VScriptDatabase, class_suggestions, table_suggestions},
    enum_::EnumData,
    function::{FunctionBack, FunctionData, FunctionFlags, FunctionImpl, ParamsState},
    generator::GeneratorData,
    get_name,
    imports::would_cycle,
    name_range_of_expr,
    symbol::{LocalKind, StringKind, Symbol, SymbolFlags, SymbolKind, SymbolTable, insert_symbol},
    table::TableData,
    types::{
        FloatValue, HasTypeFlags, IntValue, Primitive, ToPrimitiveError, Type, TypeFlags, Union,
        primitive_to_str_generic,
    },
};

macro_rules! dispatch_metamethod {
    // For methods returning Option<T>
    ($self:ident, $env: expr,  $operand:expr, $error_keyword:expr, $single_method:ident $(, $extra:expr)*) => {{
        match &$operand.0 {
            Type::Never => {
                $self.no_support("never", $error_keyword, $operand.1);
                None
            }
            Type::Enum(_) => {
                $self.no_support("enum", $error_keyword, $operand.1);
                None
            }
            Type::Primitive(prim) => $self.$single_method($env, prim.clone(), $operand.1, $($extra,)* true),
            Type::Union(union) =>  {
                let mut merged: Option<Type> = None;
                for prim in union.primitives.iter() {
                    if let Some(result) = $self.$single_method(
                        $env,
                        prim.clone(),
                        $operand.1,
                        $($extra,)*
                        false,
                    ) {
                        merged = Some(match merged {
                            None => result,
                            Some(existing) => existing.merge(&result),
                        });
                    }
                }
                if merged.is_none() && union.is_strict() {
                    $self.no_support(&$self.type_to_str(&$operand.0, TypeFormatFlags::NO_LITERALS), $error_keyword, $operand.1);
                }
                merged
            }
        }
    }};
}

#[derive(Debug, Clone)]
enum AssignmentLeftHandSide {
    CanCreate {
        parent: Type,
        expr_range: TextRange,
        new_key: Box<str>,
        name_range: TextRange,
    },
    // Parent doesn't exist for locals
    Exists {
        parent: Option<Type>,
        expr_range: TextRange,
        symbol_id: SymbolId,
        name_range: TextRange,
    },
    NonStringName {
        parent: Type,
        expr_range: TextRange,
        name: TypeWithRange,
    },
    Invalid(Type),
}

#[derive(Debug, Clone, PartialEq)]
struct TypeWithRange(Type, TextRange);

const fn to_operand_and_arguments(
    parent: Type,
    expr_range: TextRange,
    name_range: TextRange,
    argument: TypeWithRange,
) -> (TypeWithRange, [TypeWithRange; 2]) {
    let operand = TypeWithRange(parent, expr_range);
    let arguments = [TypeWithRange(Type::STRING, name_range), argument];

    (operand, arguments)
}

impl AssignmentLeftHandSide {
    fn this(self) -> Option<Type> {
        match self {
            Self::CanCreate { parent, .. } | Self::NonStringName { parent, .. } => Some(parent),
            Self::Exists { parent, .. } => parent,
            Self::Invalid(_) => None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum FunctionResolutionStatus {
    Waiting,
    CommentDone,
    InProgress,
    Done,
}

struct FunctionMetadata {
    idx: Idx<FunctionData>,
    status: FunctionResolutionStatus,
    body: Option<FunctionBody>,
    doc: Option<DocComment>,
    scope: ScopeId,
    raw_param_types: Rc<[Option<TypeWithRange>]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TypeCheckContext {
    Variable,
    Parameter,
    VarArgs,
    Return,
    Throw,
    Yield,
    Suggestion,
}

#[derive(Debug, Clone)]
enum NewSlotResult {
    CanAdd(Type),
    Allowed,
    NotAllowed,
}

#[derive(Debug, Default)]
struct SymbolDocInfo {
    description: Option<String>,
    ty: Option<Type>,
    flags: SymbolFlags,
}

enum SpecialScope {
    Loop(LoopScope),
    Switch(SwitchScope),
    Try(TryScope),
}

#[derive(Debug, Default)]
struct LoopScope {
    breaks: Vec<Env>,
    continues: Vec<Env>,
}

#[derive(Debug, Default)]
struct SwitchScope {
    breaks: Vec<Env>,
}

#[derive(Debug)]
struct TryScope {
    exception_ty: Type,
    throws: Vec<Env>,
}

impl Default for TryScope {
    fn default() -> Self {
        Self {
            // By default invalid operations will produce a string exception
            // it's not worth verifying whether invalid operations did happen
            // as they can be contained in pretty much every try statement
            exception_ty: Type::STRING,
            throws: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Env {
    narrowed: FxHashMap<SymbolId, Type>,
    reachable: bool,
}

impl Env {
    fn new() -> Self {
        Self {
            narrowed: FxHashMap::default(),
            reachable: true,
        }
    }

    fn unreachable() -> Self {
        Self {
            narrowed: FxHashMap::default(),
            reachable: false,
        }
    }
}

struct LoopOutcome {
    back_edge: Env,
    exit: Env,
}

pub struct Analyser<'db> {
    db: &'db dyn VScriptDatabase,
    file: File,

    typed_imports: FxHashMap<TableOrClass, Vec<File>>,

    arena: SourceArena,
    source_table: Idx<TableData>,
    const_table: Idx<TableData>,
    root_table: Idx<TableData>,

    scope: ScopeId,

    special_scopes: Vec<SpecialScope>,

    func_metadata: FxHashMap<TextRange, FunctionMetadata>,

    /// Insertion order, used only for the end-of-file backstop pass over functions
    /// that were never called from anywhere (dead code, or values only ever handed
    /// to an opaque native sink).
    pending_signature_checks: Vec<(FunctionId, FunctionId, TextRange)>,

    range_to_type: FxHashMap<TextRange, Type>,
    range_to_symbol: FxHashMap<TextRange, SymbolId>,
    references: FxHashMap<SymbolId, Vec<(ReferenceType, TextRange)>>,
    diagnostics: Vec<Diagnostic>,

    extensions: FxHashMap<TableOrClass, SymbolTable>,
}

impl Analysable for Analyser<'_> {
    fn file(&self) -> File {
        self.file
    }

    fn db(&self) -> &dyn VScriptDatabase {
        self.db
    }

    fn arena(&self) -> &SourceArena {
        &self.arena
    }

    fn typed_imports(&self) -> &FxHashMap<TableOrClass, Vec<File>> {
        &self.typed_imports
    }

    fn scope(&self, _: TextSize) -> ScopeId {
        self.scope
    }

    fn source_table(&self) -> TableId {
        TableId::new(self.file, self.source_table)
    }

    fn root_table(&self) -> TableId {
        TableId::new(self.file, self.root_table)
    }

    fn const_table(&self) -> TableId {
        TableId::new(self.file, self.const_table)
    }

    fn range_to_type(&self) -> &FxHashMap<TextRange, Type> {
        &self.range_to_type
    }

    fn range_to_symbol(&self) -> &FxHashMap<TextRange, SymbolId> {
        &self.range_to_symbol
    }

    fn references(&self) -> &FxHashMap<SymbolId, Vec<(ReferenceType, TextRange)>> {
        &self.references
    }

    fn get<T>(&self, id: T) -> &T::Data
    where
        T: ArenaId,
        SourceArena: std::ops::Index<Idx<T::Data>, Output = T::Data>,
    {
        // To avoid cycle, get the data from the current file from here
        if id.file() != self.file {
            return id.get_data(self.db);
        }

        &self.arena[id.idx()]
    }

    fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    fn extensions(&self) -> &FxHashMap<TableOrClass, SymbolTable> {
        &self.extensions
    }
}

impl<'db> Analyser<'db> {
    pub fn analyse_source_file(
        db: &'db dyn VScriptDatabase,
        file: File,
        node: &SourceFile,
    ) -> Analysis {
        let mut arena = SourceArena::default();
        // Source table is not always the root table, it depends on which entity
        // was the script executed. script_execute and non-edict entities execute stuff
        // in the root while edict entities with 'vscripts' keyvalue will have their
        // script scope as the execution context
        // This should also drive whether 'self' is present in the scope
        // TODO: Get source file's jsdoc and determine
        let source_table = arena.alloc(TableData::default());
        let root_table = arena.alloc(TableData::default());
        let const_table = arena.alloc(TableData::default());
        let scope = arena.alloc(Scope {
            range: node.syntax().text_range(),
            ..Default::default()
        });

        let mut this = Self {
            db,
            file,
            typed_imports: FxHashMap::default(),
            scope,
            special_scopes: Vec::new(),
            arena,
            source_table,
            const_table,
            root_table,
            func_metadata: FxHashMap::default(),
            pending_signature_checks: Vec::new(),
            range_to_type: FxHashMap::default(),
            range_to_symbol: FxHashMap::default(),
            references: FxHashMap::default(),
            diagnostics: Vec::new(),
            extensions: FxHashMap::default(),
        };

        let mut env = Env::new();
        if let Some(doc) = node.doc() {
            for tag in doc.tags() {
                match tag {
                    Tag::Var(tag) => {
                        this.var_tag(&mut env, &tag);
                    }
                    _ => {}
                }
            }
        }

        this.analyse_stmts(&mut env, node.statements());

        assert_eq!(this.arena[this.scope].parent, None);

        let offset = node.syntax().text_range().end() + TextSize::new(1);
        loop {
            let mut pending: Vec<TextRange> = this
                .func_metadata
                .iter()
                .filter(|(_, m)| m.status != FunctionResolutionStatus::Done)
                .map(|(range, _)| *range)
                .collect();

            if pending.is_empty() {
                break;
            }

            // HashMap order is arbitrary; keep diagnostics deterministic
            pending.sort_by_key(|r| r.start());

            for range in pending {
                this.ensure_function_doc(&mut env, range, offset);
                this.resolve_function(range, false);
            }
        }
        let checks = std::mem::take(&mut this.pending_signature_checks);
        for (expected, actual, range) in checks {
            this.check_function_signature(&env, expected, actual, range);
        }

        let show_unused = Some(file) != db.builtins_lib()
            && Some(file) != db.squirrel_lib()
            && Some(file) != db.vscript_lib()
            && Some(file) != db.folded_lib();

        if !show_unused && this.db.config().unused_variables != UnusedVariables::Off {
            this.unused_variables_diagnostics();
        }

        Analysis {
            typed_imports: this.typed_imports,
            arena: this.arena,
            const_table,
            root_table,
            source_table,
            range_to_type: this.range_to_type,
            range_to_symbol: this.range_to_symbol,
            references: this.references,
            diagnostics: this.diagnostics,
            extensions: this.extensions,
        }
    }

    pub fn get_mut<T>(&mut self, id: T) -> Option<&mut T::Data>
    where
        T: ArenaId,
        SourceArena: std::ops::IndexMut<Idx<T::Data>, Output = T::Data>,
    {
        if id.file() != self.file {
            return None;
        }

        Some(&mut self.arena[id.idx()])
    }

    fn imp_mut(&mut self, idx: Idx<FunctionData>) -> &mut FunctionImpl {
        self.arena[idx]
            .imp
            .as_mut()
            .expect("Functions that are stored by Idx should have an implementation")
    }

    fn new_reference(&mut self, ty: ReferenceType, range: TextRange, id: SymbolId) {
        self.range_to_symbol.insert(range, id);

        let symbol = self.get(id);
        if symbol.flags.intersects(SymbolFlags::DEPRECATED) && ty != ReferenceType::Declaration {
            self.diagnostics.push(Diagnostic {
                message: format!("'{}' is deprecated", symbol.name),
                range,
                severity: DiagnosticSeverity::Deprecated,
            });
        }

        let tuple = (ty, range);
        self.references
            .entry(id)
            .and_modify(|list| {
                list.push(tuple);
            })
            .or_insert_with(|| vec![tuple]);
    }

    fn symbol(&mut self, env: &mut Env, symbol: Symbol) -> SymbolId {
        let class_id = symbol.ty.to_class();
        let function_id = symbol.ty.to_function();

        let name_range = symbol.name_range;
        let id = if let Some(&id) = self.range_to_symbol.get(&name_range) {
            if let Some(existing) = self.get_mut(id) {
                existing.ty = symbol.ty;
            }
            id
        } else {
            SymbolId::new(self.file, self.arena.alloc(symbol))
        };

        if let Ok(class_id) = class_id
            && let Some(class) = self.get_mut(class_id)
            && class.symbol.is_none()
        {
            class.symbol = Some(id);
        }

        if let Ok(function_id) = function_id
            && let Some(function) = self.get_mut(function_id)
            && function.symbol.is_none()
        {
            function.symbol = Some(id);
        }

        self.new_reference(ReferenceType::Declaration, name_range, id);
        env.narrowed.insert(id, self.get(id).ty.clone());
        id
    }

    fn symbol_with_comment(
        &mut self,
        env: &mut Env,
        mut symbol: Symbol,
        doc: &DocComment,
        context: TypeCheckContext,
        ty: Option<TypeWithRange>,
        table_or_class: Option<TableOrClass>,
    ) -> SymbolId {
        let info =
            self.resolve_variable_doc(env, doc, &symbol.name, symbol.name_range, table_or_class);

        let ty = ty.unwrap_or(TypeWithRange(symbol.ty, symbol.name_range));

        symbol.ty = if let Some(doc_ty) = info.ty {
            self.check_type(&doc_ty, &ty, context)
        } else {
            ty.0
        };

        symbol.flags |= info.flags;
        symbol.description = info.description;

        self.symbol(env, symbol)
    }

    fn assign_symbol(&mut self, env: &mut Env, symbol_id: SymbolId, new: &TypeWithRange) {
        let symbol = self.get(symbol_id);
        let is_explicit = symbol.flags.intersects(SymbolFlags::TYPE_EXPLICIT);

        let declared = symbol.ty.clone();
        let assigned_to = if !is_explicit
            && matches!(symbol.kind, SymbolKind::Property { .. })
            && declared.type_flags() == TypeFlags::ANY_OR_NULL
        {
            new.0.add_any()
        } else {
            self.update_type(&declared, is_explicit, new, TypeCheckContext::Variable)
        };

        if let Some(s) = self.get_mut(symbol_id) {
            s.ty = assigned_to;
        }

        env.narrowed.insert(symbol_id, new.0.clone());
    }

    fn class(&mut self, env: &mut Env, class: &impl IsClass) -> ClassId {
        let expr = class.extends().and_then(|e| e.expression());

        let inherits = if let Some(expr) = expr {
            let ty = self.analyse_expr(env, &expr).0;
            match ty.to_class() {
                Ok(id) => Inherits::Yes(id),
                Err(ToPrimitiveError::WrongType) => {
                    self.diagnostics.push(Diagnostic {
                        message: format!(
                            "Trying to inherit from '{}'",
                            self.type_to_str(&ty, TypeFormatFlags::empty())
                        ),
                        range: expr.syntax().text_range(),
                        ..Default::default()
                    });
                    Inherits::YesButUnknown
                }
                Err(ToPrimitiveError::WrongTypeWithAny | ToPrimitiveError::NotSpecific) => {
                    Inherits::YesButUnknown
                }
            }
        } else {
            Inherits::No
        };

        ClassId::new(
            self.file,
            self.arena.alloc(ClassData {
                inherits,
                members: SymbolTable::default(),
                symbol: None,
            }),
        )
    }

    fn array(&mut self, kind: Type) -> ArrayId {
        ArrayId::new(self.file, self.arena.alloc(ArrayData { kind }))
    }

    fn string(&mut self, token_result: &(StringNameKind, SyntaxToken)) -> StringLiteralId {
        let (left_offset, right_offset, text) = match token_result.0 {
            StringNameKind::Normal => {
                let input = token_result.1.text();
                let (s, left) = input.strip_prefix('"').map_or((input, 0u32), |s| (s, 1));
                let (s, right) = s.strip_suffix('"').map_or((s, 0u32), |s| (s, 1));

                (left, right, s.to_owned())
            }
            StringNameKind::Verbatim => {
                let input = token_result.1.text();
                let (s, left) = input.strip_prefix("@\"").map_or((input, 0u32), |s| (s, 2));
                let (s, right) = s.strip_suffix('"').map_or((s, 0u32), |s| (s, 1));

                (
                    left,
                    right,
                    s.replace('\n', "\\n")
                        .replace('\r', "\\r")
                        .replace("\"\"", "\\\""),
                )
            }
        };

        let range = token_result.1.text_range();

        let unquoted_range = TextRange::new(
            range.start() + TextSize::new(left_offset),
            range.end() - TextSize::new(right_offset),
        );

        StringLiteralId::new(
            self.file,
            self.arena.alloc(StringLiteralData {
                text: text.into_boxed_str(),
                range,
                unquoted_range,
            }),
        )
    }

    fn current_scope(&mut self) -> &mut Scope {
        &mut self.arena[self.scope]
    }

    fn current_function(&self) -> Option<Idx<FunctionData>> {
        self.arena[self.scope].function
    }

    fn enter_scope(&mut self, range: TextRange) {
        self.scope = self.arena.alloc(Scope {
            parent: Some(self.scope),
            locals: SymbolTable::default(),
            range,
            function: self.current_function(),
        });
    }

    fn enter_function_scope(&mut self, range: TextRange, function: Idx<FunctionData>) {
        self.scope = self.arena.alloc(Scope {
            parent: Some(self.scope),
            locals: SymbolTable::default(),
            range,
            function: Some(function),
        });
    }

    fn exit_scope(&mut self) {
        self.scope = self.arena[self.scope]
            .parent
            .expect("We shouldn't use exit_scope without enter_scope first");
    }

    fn enter_loop_scope(&mut self) {
        self.special_scopes
            .push(SpecialScope::Loop(LoopScope::default()));
    }

    fn enter_switch_scope(&mut self) {
        self.special_scopes
            .push(SpecialScope::Switch(SwitchScope::default()));
    }

    fn enter_try_scope(&mut self) {
        self.special_scopes
            .push(SpecialScope::Try(TryScope::default()));
    }

    fn exit_loop_scope(&mut self) -> LoopScope {
        let Some(SpecialScope::Loop(loop_scope)) = self.special_scopes.pop() else {
            panic!("Did not pop a loop scope out")
        };
        loop_scope
    }

    fn exit_switch_scope(&mut self) -> SwitchScope {
        let Some(SpecialScope::Switch(switch_scope)) = self.special_scopes.pop() else {
            panic!("Did not pop a switch scope out")
        };
        switch_scope
    }

    fn exit_try_scope(&mut self) -> TryScope {
        let Some(SpecialScope::Try(try_scope)) = self.special_scopes.pop() else {
            panic!("Did not pop a try scope out")
        };
        try_scope
    }

    fn current_this(&self) -> Type {
        self.get_scope_this(self.scope)
    }

    fn add_member_to_type(&mut self, ty: &Type, name: &str, symbol: SymbolId) {
        if self.get(symbol).flags.intersects(SymbolFlags::SUGGESTION) {
            return;
        }

        for &prim in ty.primitives() {
            match prim {
                Primitive::Table(Some(id)) => {
                    if let Some(suggestion) =
                        table_suggestions(self.db, self.file).get(name).copied()
                        && symbol.file() == self.file
                    {
                        let suggestion_symbol = self.get(suggestion);
                        let description = suggestion_symbol.description.clone();
                        let flags = suggestion_symbol.flags;

                        self.arena[symbol.idx()].description = description;
                        self.arena[symbol.idx()].flags |= flags;
                    }

                    if let Some(data) = self.get_mut(id) {
                        insert_symbol(&mut data.members, name.into(), symbol);
                    }
                }
                Primitive::Class(Some(id)) => {
                    if let Some(suggestion) =
                        class_suggestions(self.db, self.file).get(name).copied()
                        && symbol.file() == self.file
                    {
                        let suggestion_symbol = self.get(suggestion);
                        let description = suggestion_symbol.description.clone();
                        let flags = suggestion_symbol.flags;

                        self.arena[symbol.idx()].description = description;
                        self.arena[symbol.idx()].flags |= flags;
                    }

                    if let Some(data) = self.get_mut(id) {
                        insert_symbol(&mut data.members, name.into(), symbol);
                    }
                }
                _ => {}
            }
        }
    }

    /// This is only a speculation, you can actually execute static member as an instance
    /// and the other way around. The best approximation is this though
    fn try_swap_to_instance(
        &mut self,
        class_idx: Idx<ClassData>,
        member: &impl IsClassMember,
        method_idx: Option<Idx<FunctionData>>,
    ) -> bool {
        if member.static_keyword().is_some() {
            return false;
        }

        if let Some(imp) = method_idx.and_then(|idx| self.arena[idx].imp.as_mut()) {
            imp.this = Type::Primitive(Primitive::Instance(Some(ClassId::new(
                self.file, class_idx,
            ))));
        }

        true
    }

    fn no_member_error(&mut self, obj: &Type, member_name: &str, error_range: TextRange) {
        if obj.intersects_flags(TypeFlags::HAS_MEMBERS_OR_ANY) {
            return;
        }

        let message = if let Type::Enum(id) = obj
            && let Some(symbol) = self.get(*id).symbol
        {
            let name = &self.get(symbol).name;
            format!("enum '{name}' has no member named '{member_name}'")
        } else {
            format!(
                "'{}' has no member named '{}'",
                self.type_to_str(obj, TypeFormatFlags::empty()),
                member_name
            )
        };

        self.diagnostics.push(Diagnostic {
            message,
            range: error_range,
            ..Default::default()
        });
    }

    fn resolve_name(&self, text: &str, offset: TextSize) -> Option<SymbolId> {
        let locals = self.local_members(offset).get(text).copied();

        let consts = || {
            self.members_of_table(
                self.const_table(),
                FindSymbol::OnlyBefore(offset),
                ImportMembers::Const,
                false,
            )
            .get(text)
            .copied()
        };

        let members = || {
            self.members_of_type(
                &self.current_this(),
                FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                false,
            )
            .get(text)
            .copied()
        };

        let root = || {
            self.members_of_table(
                self.root_table(),
                FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                ImportMembers::Root,
                false,
            )
            .get(text)
            .copied()
        };

        locals.or_else(consts).or_else(members).or_else(root)
    }

    fn doc_type_single(&mut self, env: &mut Env, ty: &DocType, offset: TextSize) -> Option<Type> {
        Some(match ty {
            DocType::Name(name) => {
                let identifier = name.identifier()?;
                let text = identifier.text();
                let ty = match text {
                    "any" => Type::ANY,
                    "int" | "integer" => Type::INTEGER,
                    "float" => Type::FLOAT,
                    "string" => Type::STRING,
                    "bool" | "boolean" => Type::BOOL,
                    "null" => Type::NULL,
                    "instance" => Type::INSTANCE,
                    "array" => Type::ARRAY,
                    "table" => Type::TABLE,
                    "class" => Type::CLASS,
                    "function" => Type::FUNCTION,
                    "generator" => {
                        let Some(generic) = name.generic() else {
                            return Some(Type::GENERATOR);
                        };

                        let mut params = generic.params();
                        let Some(yielding) = params
                            .next()
                            .and_then(|p| self.doc_type(env, p.types(), offset))
                        else {
                            return Some(Type::GENERATOR);
                        };

                        let Some(returning) = params
                            .next()
                            .and_then(|p| self.doc_type(env, p.types(), offset))
                        else {
                            let idx = self.arena.alloc(GeneratorData {
                                yielding,
                                returning: Type::NULL,
                            });
                            return Some(Type::Primitive(Primitive::Generator(Some(
                                GeneratorId::new(self.file, idx),
                            ))));
                        };

                        let idx = self.arena.alloc(GeneratorData {
                            yielding,
                            returning,
                        });

                        Type::Primitive(Primitive::Generator(Some(GeneratorId::new(
                            self.file, idx,
                        ))))
                    }
                    "thread" => Type::THREAD,
                    "weakref" => Type::WEAKREF,
                    "this" => Type::THIS,
                    _ => {
                        if let Ok(kind) = text.parse::<StringKind>() {
                            Type::Primitive(Primitive::String {
                                kind,
                                literal: None,
                            })
                        } else {
                            let Some(id) = self.resolve_name(text, offset) else {
                                self.diagnostics.push(Diagnostic {
                                    message: format!(
                                        "Couldn't find type '{identifier}', defaulting to using 'any'"
                                    ),
                                    range: name.syntax().text_range(),
                                    severity: DiagnosticSeverity::Information,
                                });
                                return Some(Type::ANY);
                            };

                            let Ok(id) = self.symbol_value(env, id).to_class() else {
                                return Some(Type::ANY);
                            };

                            Type::Primitive(Primitive::Instance(Some(id)))
                        }
                    }
                };

                for symbol in self.type_to_symbols(&ty) {
                    self.new_reference(
                        ReferenceType::Declaration,
                        name.syntax().text_range(),
                        symbol,
                    );
                }

                ty
            }
            DocType::Array(array) => {
                let ty = self
                    .doc_type(env, array.types(), offset)
                    .unwrap_or(Type::ANY);
                Type::Primitive(Primitive::Array(Some(self.array(ty))))
            }
            DocType::Function(func) => {
                let id = self.doc_function_signature(env, func, offset);
                Type::Primitive(Primitive::Function(Some(id)))
            }
        })
    }

    fn doc_function_signature(
        &mut self,
        env: &mut Env,
        func: &DocTypeFunction,
        offset: TextSize,
    ) -> FunctionId {
        let idx = self.arena.alloc(FunctionData::default());
        let mut params_state = ParamsState::NoDefault;

        for (count, param) in func.parameters().enumerate() {
            let ty = self
                .doc_type(env, param.types(), offset)
                .unwrap_or(Type::ANY);

            let (name_range, name) = param.identifier().map_or_else(
                || {
                    (
                        param.syntax().text_range(),
                        format!("arg{count}").into_boxed_str(),
                    )
                },
                |tok| (tok.text_range(), tok.text().into()),
            );

            if param.ellipsis_token().is_some() {
                let array = self.array(ty);
                let symbol = self.symbol(
                    env,
                    Symbol {
                        name,
                        ty: Type::Primitive(Primitive::Array(Some(array))),
                        kind: SymbolKind::SignatureParameter,
                        node: SyntaxNodePtr::new(param.syntax()),
                        name_range,
                        description: None,
                        flags: SymbolFlags::TYPE_EXPLICIT,
                    },
                );

                if matches!(params_state, ParamsState::VarArgs(_, _)) {
                    self.diagnostics.push(Diagnostic {
                        message: "There can't be 2 varied arguments in a function signature"
                            .to_owned(),
                        range: param.syntax().text_range(),
                        ..Default::default()
                    });
                } else {
                    params_state = ParamsState::VarArgs(count, symbol);
                }
                continue;
            }

            let symbol = self.symbol(
                env,
                Symbol {
                    name,
                    ty,
                    kind: SymbolKind::SignatureParameter,
                    name_range,
                    node: SyntaxNodePtr::new(param.syntax()),
                    description: None,
                    flags: SymbolFlags::TYPE_EXPLICIT,
                },
            );

            self.arena[idx].params.push(symbol);

            match params_state {
                ParamsState::NoDefault => {
                    if param.question_token().is_some() {
                        params_state = ParamsState::Default(count);
                    }
                }
                ParamsState::Default(_) => {
                    if param.question_token().is_none() {
                        self.diagnostics.push(Diagnostic {
                            message: "Non-optional parameter cannot follow an optional parameter"
                                .to_owned(),
                            range: param.syntax().text_range(),
                            ..Default::default()
                        });
                    }
                }
                ParamsState::VarArgs(var_args_at, _) => {
                    self.diagnostics.push(Diagnostic {
                        message: "Parameters cannot be preceded by varied arguments".to_owned(),
                        range: param.syntax().text_range(),
                        ..Default::default()
                    });
                    params_state = ParamsState::Default(var_args_at);
                }
            }
        }

        self.arena[idx].params_state = params_state;

        let back = func
            .back()
            .map_or(FunctionBack::Return(Type::NULL), |ret| match ret {
                DocFunctionBack::Return(ret) => {
                    let ret_type = self.doc_type(env, ret.types(), offset).unwrap_or(Type::ANY);
                    FunctionBack::Return(ret_type)
                }
                DocFunctionBack::Generator(info) => {
                    let yielding = info
                        .yields()
                        .and_then(|y| self.doc_type(env, y.types(), offset))
                        .unwrap_or(Type::ANY);
                    let returning = info
                        .returns()
                        .and_then(|r| self.doc_type(env, r.types(), offset))
                        .unwrap_or(Type::NULL);
                    FunctionBack::Generator(self.arena.alloc(GeneratorData {
                        yielding,
                        returning,
                    }))
                }
            });
        self.arena[idx].back = back;

        FunctionId::new(self.file, idx)
    }

    fn doc_type(
        &mut self,
        env: &mut Env,
        mut types: impl Iterator<Item = DocType>,
        offset: TextSize,
    ) -> Option<Type> {
        let first = types.next()?;

        let mut last_type = self.doc_type_single(env, &first, offset);
        for ty in types {
            let Some(next_type) = self.doc_type_single(env, &ty, offset) else {
                continue;
            };

            if let Some(ty) = last_type {
                last_type = Some(ty.merge(&next_type));
            } else {
                last_type = Some(next_type);
            }
        }

        last_type
    }

    fn check_primitive(
        &mut self,
        original: Primitive,
        other: Primitive,
        error_range: TextRange,
    ) -> Option<Primitive> {
        match (original, other) {
            (
                Primitive::String { kind, .. },
                Primitive::String {
                    literal: Some(literal),
                    ..
                },
            ) => {
                let text = &self.get(literal).text;

                let text = if kind.is_case_sensetive() {
                    text.to_string()
                } else {
                    text.to_lowercase()
                };

                match kind {
                    StringKind::Script => {
                        if let Err(message) = self.db().get_script(&text) {
                            self.diagnostics.push(Diagnostic {
                                message,
                                range: error_range,
                                severity: DiagnosticSeverity::Information,
                            });
                        }
                    }

                    StringKind::Classname => {
                        if let Some(message) = kind
                            .values()
                            .is_some_and(|values| !values.iter().any(|set| set.0.contains(&text)))
                            .then_some("Cannot use non-default classname")
                        {
                            self.diagnostics.push(Diagnostic {
                                message: message.to_owned(),
                                range: error_range,
                                severity: DiagnosticSeverity::Warning,
                            });
                        }
                    }
                    _ => {}
                }

                let prim = Primitive::String {
                    kind,
                    literal: Some(literal),
                };

                if literal.file() == self.file {
                    self.range_to_type
                        .insert(self.get(literal).range, Type::Primitive(prim));
                }

                Some(prim)
            }
            (Primitive::Instance(Some(original_id)), Primitive::Instance(Some(other_id))) => {
                let mut class_id = Some(other_id);
                while let Some(id) = class_id {
                    if id == original_id {
                        return Some(original);
                    }
                    let class = self.get(id);
                    class_id = class.inherits.into();
                }

                // If we have a function that specifies return only as a mutual superclass
                // instance rather than union of all possible instances we assume the user knows
                // what they're doing by what normal language would describe as auto-casting
                // the polymorphic superclass instance into the required instance as long as the
                // class of the required instance has this superclass in it's inheritance tree
                // E.g.
                // ```
                // class A {}
                // class B extends A {}
                // /** @returns {A} */
                // local function get_class(get_b) { return get_b ? B() : A() }
                // /** @type {B} */
                // local b_holder = get_class(/* get_b: */ true)
                // ```
                //
                // However this can also lead to an incorrect behaviour, e.g
                // ```
                // /** @type {B} */
                // local b_holder = get_class(/* get_b: */ false)
                // ```
                // This will make `b_holder` actually hold A (so having no additional methods
                // that were defined in B) while having no error denoting this
                class_id = Some(original_id);
                while let Some(id) = class_id {
                    if id == other_id {
                        return Some(original);
                    }
                    let class = self.get(id);
                    class_id = class.inherits.into();
                }

                None
            }
            // We have doc type of table but only the value assigned can have the shape of the table
            // so to not lose this information we use the assigned value type
            //
            // We don't do this for class or instance because if a variable can take a type of multiple classes
            // then we're producing errors by taking id from the first assignment rather than sticking to
            // generic 'instance' or 'class' types
            // E.g.
            // ```tf2vscript
            // /** @type {instance} */
            // local a /*: CBaseEntity */ = CBaseEntity();
            // // error
            // a = regexp();
            // ```
            (Primitive::Table(None), Primitive::Table(Some(_)))
            | (Primitive::Class(None), Primitive::Class(Some(_)))
            | (Primitive::Array(None), Primitive::Array(Some(_)))
            | (Primitive::Function(None), Primitive::Function(_))
            | (Primitive::Generator(None), Primitive::Generator(Some(_)))
            | (Primitive::Thread(None), Primitive::Thread(Some(_)))
            | (Primitive::Bool(None), Primitive::Bool(Some(_))) => Some(other),

            (Primitive::Integer(a), Primitive::Integer(b)) if !a.is_known() && b.is_known() => {
                Some(other)
            }
            (Primitive::Float(a), Primitive::Float(b)) if !a.is_known() && b.is_known() => {
                Some(other)
            }
            (Primitive::Function(Some(expected_id)), Primitive::Function(Some(actual_id))) => {
                self.pending_signature_checks
                    .push((expected_id, actual_id, error_range));
                Some(original)
            }
            (Primitive::Function(Some(_)), Primitive::Function(None))
            | (Primitive::String { .. }, Primitive::String { .. })
            | (Primitive::Table(_), Primitive::Table(_))
            | (Primitive::Class(_), Primitive::Class(_))
            | (Primitive::Array(_), Primitive::Array(_))
            | (Primitive::Generator(_), Primitive::Generator(_))
            | (Primitive::Thread(_), Primitive::Thread(_))
            | (Primitive::Instance(_), Primitive::Instance(_))
            | (Primitive::Integer(_) | Primitive::Float(_), Primitive::Integer(_))
            | (Primitive::Float(_), Primitive::Float(_))
            | (Primitive::Bool(_), Primitive::Bool(_))
            | (Primitive::Weakref, Primitive::Weakref)
            | (Primitive::Null, Primitive::Null) => Some(original),
            (_, _) => None,
        }
    }

    fn check_type(
        &mut self,
        doc_type: &Type,
        other_type: &TypeWithRange,
        context: TypeCheckContext,
    ) -> Type {
        let message = |this: &Self| match context {
            TypeCheckContext::Variable => format!(
                "Trying to assign a variable of type '{}' to '{}'",
                this.type_to_str(doc_type, TypeFormatFlags::NO_LITERALS),
                this.type_to_str(&other_type.0, TypeFormatFlags::NO_LITERALS)
            ),
            TypeCheckContext::VarArgs | TypeCheckContext::Parameter => format!(
                "Expected parameter of type '{}', but got '{}'",
                this.type_to_str(doc_type, TypeFormatFlags::NO_LITERALS),
                this.type_to_str(&other_type.0, TypeFormatFlags::NO_LITERALS)
            ),
            TypeCheckContext::Return => format!(
                "Trying to return a value of type '{}' in a function with declared return type of '{}'",
                this.type_to_str(&other_type.0, TypeFormatFlags::NO_LITERALS),
                this.type_to_str(doc_type, TypeFormatFlags::NO_LITERALS),
            ),
            TypeCheckContext::Throw => format!(
                "Trying to throw a value of type '{}' in a function with declared throw type of '{}'",
                this.type_to_str(&other_type.0, TypeFormatFlags::NO_LITERALS),
                this.type_to_str(doc_type, TypeFormatFlags::NO_LITERALS),
            ),
            TypeCheckContext::Yield => format!(
                "Trying to yield a value of type '{}' in a function with declared yield type of '{}'",
                this.type_to_str(&other_type.0, TypeFormatFlags::NO_LITERALS),
                this.type_to_str(doc_type, TypeFormatFlags::NO_LITERALS),
            ),
            TypeCheckContext::Suggestion => format!(
                "This member is expected to be '{}', but got '{}'",
                this.type_to_str(doc_type, TypeFormatFlags::NO_LITERALS),
                this.type_to_str(&other_type.0, TypeFormatFlags::NO_LITERALS)
            ),
        };

        let range = other_type.1;

        match (doc_type, &other_type.0) {
            (Type::Union(doc), Type::Union(other)) => {
                let mut result = Vec::new();
                let mut matched = false;
                'inner: for left in doc.primitives.iter() {
                    for right in other.primitives.iter() {
                        if let Some(merged) = self.check_primitive(*left, *right, range) {
                            result.push(merged);
                            matched = true;
                            continue 'inner;
                        }
                    }
                    result.push(*left);
                }

                if !matched && doc.is_strict() && other.is_strict() {
                    self.diagnostics.push(Diagnostic {
                        message: message(self),
                        range,
                        severity: DiagnosticSeverity::Warning,
                    });
                }

                Type::Union(Union {
                    primitives: result.into(),
                })
            }

            (Type::Union(doc), Type::Primitive(other)) => {
                let mut result = Vec::new();
                let mut iter = doc.primitives.iter();
                while let Some(left) = iter.next() {
                    if let Some(merged) = self.check_primitive(*left, *other, range) {
                        result.push(merged);
                        result.extend(&mut iter);

                        return Type::Union(Union {
                            primitives: result.into(),
                        });
                    }

                    result.push(*left);
                }

                if doc.is_strict()
                    && *other != Primitive::Any
                    && (context != TypeCheckContext::Variable || *other != Primitive::Null)
                {
                    self.diagnostics.push(Diagnostic {
                        message: message(self),
                        range,
                        severity: DiagnosticSeverity::Warning,
                    });
                }

                doc_type.clone()
            }

            (Type::Primitive(doc), Type::Union(other)) => {
                for right in other.primitives.iter() {
                    if let Some(merged) = self.check_primitive(*doc, *right, range) {
                        return Type::Primitive(merged);
                    }
                }

                if *doc != Primitive::Any && other.is_strict() {
                    self.diagnostics.push(Diagnostic {
                        message: message(self),
                        range,
                        severity: DiagnosticSeverity::Warning,
                    });
                }

                doc_type.clone()
            }

            (Type::Primitive(doc), Type::Primitive(other)) => {
                if let Some(merged) = self.check_primitive(*doc, *other, range) {
                    Type::Primitive(merged)
                } else {
                    if *doc != Primitive::Any
                        && *other != Primitive::Any
                        && (context != TypeCheckContext::Variable || *other != Primitive::Null)
                    {
                        self.diagnostics.push(Diagnostic {
                            message: message(self),
                            range,
                            severity: DiagnosticSeverity::Warning,
                        });
                    }
                    doc_type.clone()
                }
            }

            _ => doc_type.clone(),
        }
    }

    fn update_type(
        &mut self,
        current: &Type,
        is_explicit: bool,
        new: &TypeWithRange,
        context: TypeCheckContext,
    ) -> Type {
        if is_explicit {
            self.check_type(current, new, context)
        } else {
            current.merge(&new.0)
        }
    }

    fn add_new_throw<const PROPAGATE: bool>(&mut self, env: &Env, throw: TypeWithRange) {
        let scope = self
            .special_scopes
            .iter_mut()
            .rev()
            .find_map(|scope| match scope {
                SpecialScope::Try(scope) => Some(scope),
                _ => None,
            });

        if let Some(scope) = scope {
            scope.exception_ty = scope.exception_ty.merge(&throw.0);
            scope.throws.push(env.clone());
            // Do not add exceptions to the function if it's inside `try` block
            return;
        }

        if !PROPAGATE {
            return;
        }

        let Some(function) = self.current_function() else {
            return;
        };

        let Some(throws) = self.arena[function].throws.clone() else {
            self.arena[function].throws = Some(throw.0);
            return;
        };

        let is_explicit = self
            .imp(function)
            .flags
            .intersects(FunctionFlags::THROW_EXPLICIT);

        let new = self.update_type(&throws, is_explicit, &throw, TypeCheckContext::Throw);

        self.arena[function].throws = Some(new);
    }

    fn function_arity(&self, id: FunctionId) -> (usize, usize, bool) {
        let data = self.get(id);
        let total = data.params.len();
        match data.params_state {
            ParamsState::NoDefault => (total, total, false),
            ParamsState::Default(from) => (from, total, false),
            ParamsState::VarArgs(from, _) => (from, total, true),
        }
    }

    fn primitive_accepts(&self, target: Primitive, source: Primitive) -> bool {
        if matches!(target, Primitive::Any) || matches!(source, Primitive::Any) {
            return true;
        }
        match (target, source) {
            (Primitive::Instance(Some(t)), Primitive::Instance(Some(s))) => {
                let mut cur = Some(s);
                while let Some(id) = cur {
                    if id == t {
                        return true;
                    }
                    cur = self.get(id).inherits.into();
                }
                false
            }
            (Primitive::Instance(_), Primitive::Instance(_))
            | (Primitive::Function(_), Primitive::Function(_)) => true,
            _ => std::mem::discriminant(&target) == std::mem::discriminant(&source),
        }
    }

    fn type_accepts(&self, target: &Type, source: &Type) -> bool {
        if !target.is_strict() || !source.is_strict() {
            return true;
        }
        match (target, source) {
            (Type::Primitive(t), Type::Primitive(s)) => self.primitive_accepts(*t, *s),
            (Type::Union(t), Type::Primitive(s)) => {
                t.primitives.iter().any(|p| self.primitive_accepts(*p, *s))
            }
            (Type::Primitive(t), Type::Union(s)) => {
                s.primitives.iter().all(|p| self.primitive_accepts(*t, *p))
            }
            (Type::Union(t), Type::Union(s)) => s.primitives.iter().all(|sp| {
                t.primitives
                    .iter()
                    .any(|tp| self.primitive_accepts(*tp, *sp))
            }),
            (Type::Enum(t), Type::Enum(s)) => t == s,
            _ => false,
        }
    }

    /// `expected` is the declared/doc shape a caller promises to invoke with;
    /// `actual` is the concrete function being checked against it (an assigned
    /// value, or an argument passed where `expected` is a parameter's type).
    fn check_function_signature(
        &mut self,
        env: &Env,
        expected: FunctionId,
        actual: FunctionId,
        error_range: TextRange,
    ) -> bool {
        if expected == actual {
            return true;
        }

        let mut ok = true;

        let (exp_required, exp_total, exp_varargs) = self.function_arity(expected);
        let (act_required, act_total, act_varargs) = self.function_arity(actual);

        if !exp_varargs && act_required > exp_required {
            self.diagnostics.push(Diagnostic {
            message: format!(
                "Function requires at least {act_required} parameter(s), but only {exp_required} would be provided"
            ),
            range: error_range,
            severity: DiagnosticSeverity::Warning,
        });
            ok = false;
        }

        // Heuristic: if the expected side is variadic itself, its worst-case
        // argument count isn't known statically, so we don't flag a max-count
        // mismatch to avoid false positives.
        if !act_varargs && !exp_varargs && act_total < exp_total {
            self.diagnostics.push(Diagnostic {
            message: format!(
                "Function accepts at most {act_total} parameter(s), but {exp_total} would be provided"
            ),
            range: error_range,
            severity: DiagnosticSeverity::Warning,
        });
            ok = false;
        }

        for i in 0..exp_total.min(act_total) {
            let exp_param = self.get(expected).params[i];
            let act_param = self.get(actual).params[i];

            let exp_name = self.get(exp_param).name.clone();
            let act_name = self.get(act_param).name.clone();
            if exp_name != act_name && !act_name.starts_with('_') && !exp_name.starts_with('_') {
                self.diagnostics.push(Diagnostic {
                    message: format!(
                        "Parameter {} is named '{act_name}' here, but '{exp_name}' in the expected signature",
                        i + 1
                    ),
                    range: self.get(act_param).name_range,
                    severity: DiagnosticSeverity::Hint,
                });
            }

            // Contravariant: the caller will pass `exp` values in; `act`'s
            // declared param type must be able to accept them.
            let exp_typ = self.get(exp_param).ty.clone();
            let act_typ = self.symbol_value(env, act_param);
            if !self.type_accepts(&act_typ, &exp_typ) {
                self.diagnostics.push(Diagnostic {
                message: format!(
                    "Parameter '{}' expects '{}', which is incompatible with the caller-provided '{}'",
                    act_name,
                    self.type_to_str(&act_typ, TypeFormatFlags::NO_LITERALS),
                    self.type_to_str(&exp_typ, TypeFormatFlags::NO_LITERALS),
                ),
                range: self.get(act_param).name_range,
                severity: DiagnosticSeverity::Warning,
            });
                ok = false;
            }
        }

        // Covariant: the caller reads `act`'s return; it must fit what `exp` promised.
        match (
            self.get(expected).back.clone(),
            self.get(actual).back.clone(),
        ) {
            (FunctionBack::Return(exp_ret), FunctionBack::Return(act_ret)) => {
                if !self.type_accepts(&exp_ret, &act_ret) {
                    self.diagnostics.push(Diagnostic {
                        message: format!(
                            "Function returns '{}', which is incompatible with the expected return type '{}'",
                            self.type_to_str(&act_ret, TypeFormatFlags::NO_LITERALS),
                            self.type_to_str(&exp_ret, TypeFormatFlags::NO_LITERALS),
                        ),
                        range: error_range,
                        severity: DiagnosticSeverity::Warning,
                    });
                    ok = false;
                }
            }
            (FunctionBack::Generator(exp_idx), FunctionBack::Generator(act_idx)) => {
                let exp_yld = &self.arena[exp_idx].yielding;
                let act_yld = &self.arena[act_idx].yielding;

                if !self.type_accepts(exp_yld, act_yld) {
                    self.diagnostics.push(Diagnostic {
                        message: format!(
                            "Generator yields '{}', which is incompatible with the expected yield type '{}'",
                            self.type_to_str(act_yld, TypeFormatFlags::NO_LITERALS),
                            self.type_to_str(exp_yld, TypeFormatFlags::NO_LITERALS),
                        ),
                        range: error_range,
                        severity: DiagnosticSeverity::Warning,
                    });
                    ok = false;
                }

                let exp_ret = &self.arena[exp_idx].returning;
                let act_ret = &self.arena[act_idx].returning;

                if !self.type_accepts(exp_ret, act_ret) {
                    self.diagnostics.push(Diagnostic {
                        message: format!(
                            "Generator returns '{}', which is incompatible with the expected return type '{}'",
                            self.type_to_str(act_ret, TypeFormatFlags::NO_LITERALS),
                            self.type_to_str(exp_ret, TypeFormatFlags::NO_LITERALS),
                        ),
                        range: error_range,
                        severity: DiagnosticSeverity::Warning,
                    });
                    ok = false;
                }
            }
            _ => {
                self.diagnostics.push(Diagnostic {
                    message: "One function returns while the other yields (generator mismatch)"
                        .to_owned(),
                    range: error_range,
                    severity: DiagnosticSeverity::Warning,
                });
                ok = false;
            }
        }

        ok
    }

    fn collect_params(
        &mut self,
        env: &mut Env,
        idx: Idx<FunctionData>,
        parameters: impl Iterator<Item = Parameter>,
        expected: Option<FunctionId>,
    ) -> Vec<Option<TypeWithRange>> {
        let mut raw_param_types = Vec::new();
        let mut params_state = ParamsState::NoDefault;

        for (count, param) in parameters.enumerate() {
            match param {
                Parameter::Variable(var) => {
                    let Some((name_range, name)) = get_name(&var) else {
                        if let Some(expr) = var.initialiser().and_then(|i| i.expression()) {
                            self.analyse_expr(env, &expr);
                        }

                        continue;
                    };

                    let mut symbol = Symbol {
                        name: name.clone(),
                        name_range,
                        node: SyntaxNodePtr::new(var.syntax()),
                        kind: SymbolKind::Local(LocalKind::Parameter),
                        ty: Type::ANY,
                        description: expected
                            .and_then(|id| self.get(id).params.get(count).copied())
                            .and_then(|sym| self.get(sym).description.clone()),
                        flags: SymbolFlags::empty(),
                    };

                    let id;
                    if let Some(init) = var.initialiser().and_then(|i| i.expression()) {
                        match params_state {
                            ParamsState::NoDefault => {
                                params_state = ParamsState::Default(count);
                            }
                            ParamsState::Default(_) => {}
                            ParamsState::VarArgs(var_args_at, _) => {
                                self.diagnostics.push(Diagnostic {
                                    message: "Parameters cannot be preceded by varied arguments"
                                        .to_owned(),
                                    range: var.syntax().text_range(),
                                    ..Default::default()
                                });
                                params_state = ParamsState::Default(var_args_at);
                            }
                        }

                        let expr_type = self.analyse_expr(env, &init);
                        raw_param_types.push(Some(expr_type.clone()));
                        symbol.ty = expr_type.0.clone();
                        if let Some(doc) = var.doc() {
                            id = self.symbol_with_comment(
                                env,
                                symbol,
                                &doc,
                                TypeCheckContext::Parameter,
                                Some(expr_type),
                                None,
                            );
                        } else {
                            id = self.symbol(env, symbol);
                        }
                    } else {
                        match params_state {
                            ParamsState::Default(_) => {
                                self.diagnostics.push(Diagnostic {
                                    message: "Non-default parameter cannot be preceded by a default parameter".to_owned(),
                                    range: var.syntax().text_range(),
                                    ..Default::default()
                                });
                                params_state = ParamsState::NoDefault;
                            }
                            ParamsState::VarArgs(_, _) => {
                                self.diagnostics.push(Diagnostic {
                                    message: "Parameters cannot be preceded by varied arguments"
                                        .to_owned(),
                                    range: var.syntax().text_range(),
                                    ..Default::default()
                                });
                                params_state = ParamsState::NoDefault;
                            }
                            ParamsState::NoDefault => {}
                        }

                        raw_param_types.push(None);
                        let fallback_ty = expected
                            .and_then(|sig| self.get(sig).params.get(count).copied())
                            .map(|sym| self.get(sym).ty.clone());

                        if let Some(fallback) = fallback_ty {
                            symbol.ty = fallback;
                        }

                        if let Some(doc) = var.doc() {
                            id = self.symbol_with_comment(
                                env,
                                symbol,
                                &doc,
                                TypeCheckContext::Parameter,
                                None,
                                None,
                            );
                        } else {
                            id = self.symbol(env, symbol);
                        }
                    }

                    insert_symbol(&mut self.current_scope().locals, name, id);
                    self.arena[idx].params.push(id);
                }
                Parameter::Ellipsis(var_args) => match params_state {
                    ParamsState::NoDefault => {
                        let array = self.array(Type::ANY);
                        let symbol = self.symbol(
                            env,
                            Symbol {
                                name: "vargv".into(),
                                name_range: var_args.syntax().text_range(),
                                node: SyntaxNodePtr::new(var_args.syntax()),
                                kind: SymbolKind::Local(LocalKind::VariedArgs),
                                ty: Type::Primitive(Primitive::Array(Some(array))),
                                description: None,
                                flags: SymbolFlags::default(),
                            },
                        );

                        insert_symbol(&mut self.current_scope().locals, "vargv".into(), symbol);
                        params_state = ParamsState::VarArgs(count, symbol);
                    }
                    ParamsState::Default(_) => {
                        self.diagnostics.push(Diagnostic {
                            message:
                                "Function with varied arguments cannot have default parameters"
                                    .to_owned(),
                            range: var_args.syntax().text_range(),
                            ..Default::default()
                        });
                    }
                    ParamsState::VarArgs(_, _) => {
                        self.diagnostics.push(Diagnostic {
                            message: "There can't be 2 varied arguments in a function signature"
                                .to_owned(),
                            range: var_args.syntax().text_range(),
                            ..Default::default()
                        });
                    }
                },
            }
        }

        self.arena[idx].params_state = params_state;
        raw_param_types
    }

    fn call_metamethod_primitive(
        &mut self,
        env: &mut Env,
        callable: Primitive,
        range: TextRange,
        metamethod: &str,
        arguments: &[TypeWithRange],
        error_keyword: Option<&str>,
    ) -> Option<Type> {
        match callable {
            Primitive::Table(id) => {
                let Some(id) = id else {
                    return Some(Type::ANY);
                };

                let table = self.get(id);
                let Some(delegate_idx) = table.delegate else {
                    if let Some(keyword) = error_keyword {
                        self.diagnostics.push(Diagnostic {
                            message: format!(
                                "'table' does not support {keyword}: no delegate assigned"
                            ),
                            range,
                            ..Default::default()
                        });
                    }
                    return None;
                };

                // possibly change error_range.start() to the real offset parameter?
                let Some(member) =
                    self.find_member_id(TableOrClass::Table(delegate_idx), metamethod, range.end())
                else {
                    if let Some(keyword) = error_keyword {
                        self.diagnostics.push(Diagnostic {
                            message: format!("'table' does not support {keyword}: delegate has no '{metamethod}' metamethod"),
                            range,
                            ..Default::default()
                        });
                    }
                    return None;
                };

                self.callable(
                    env,
                    &Type::Primitive(callable),
                    &TypeWithRange(self.symbol_value(env, member), range),
                    arguments,
                )
            }
            Primitive::Instance(id) => {
                let Some(id) = id else {
                    return Some(Type::ANY);
                };

                let Some(member) =
                    self.find_member_id(TableOrClass::Class(id), metamethod, range.start())
                else {
                    if let Some(keyword) = error_keyword {
                        let repr = self.primitive_to_str(&callable, TypeFormatFlags::NO_LITERALS);
                        self.diagnostics.push(Diagnostic {
                            message: format!("'{repr}' does not support {keyword}: class has no '{metamethod}' metamethod"),
                            range,
                            ..Default::default()
                        });
                    }

                    return None;
                };

                self.callable(
                    env,
                    &Type::Primitive(callable),
                    &TypeWithRange(self.symbol_value(env, member), range),
                    arguments,
                )
            }
            Primitive::Any => None,
            _ => {
                if let Some(keyword) = error_keyword {
                    self.no_support(primitive_to_str_generic(&callable), keyword, range);
                }
                None
            }
        }
    }

    fn call_metamethod(
        &mut self,
        env: &mut Env,
        operand: &TypeWithRange,
        metamethod: &str,
        arguments: &[TypeWithRange],
        // This is a bit misleading, it still errors on enums since they don't support any operations
        should_error: bool,
        error_keyword: &str,
    ) -> Option<Type> {
        match &operand.0 {
            Type::Never => None,
            Type::Enum(_) => {
                self.no_support("never", error_keyword, operand.1);
                None
            }
            Type::Primitive(prim) => self.call_metamethod_primitive(
                env,
                *prim,
                operand.1,
                metamethod,
                arguments,
                should_error.then_some(error_keyword),
            ),
            Type::Union(union) => {
                for prim in union.primitives.iter() {
                    if let Some(result) = self.call_metamethod_primitive(
                        env, *prim, operand.1, metamethod, arguments, None,
                    ) {
                        return Some(result);
                    }
                }
                if should_error && union.is_strict() {
                    self.no_support(
                        &self.type_to_str(&operand.0, TypeFormatFlags::empty()),
                        error_keyword,
                        operand.1,
                    );
                }
                None
            }
        }
    }

    fn new_slot_primitive(
        &mut self,
        env: &mut Env,
        operand: Primitive,
        range: TextRange,
        arguments: &[TypeWithRange],
    ) -> NewSlotResult {
        match operand {
            Primitive::Class(id) => {
                if id.is_none() {
                    return NewSlotResult::Allowed;
                }
                NewSlotResult::CanAdd(Type::Primitive(operand))
            }
            Primitive::Table(id) => {
                if id.is_none() {
                    return NewSlotResult::Allowed;
                }
                self.call_metamethod_primitive(env, operand, range, "_newslot", arguments, None);
                NewSlotResult::CanAdd(Type::Primitive(operand))
            }
            _ => NewSlotResult::NotAllowed,
        }
    }

    fn new_slot(
        &mut self,
        env: &mut Env,
        operand: &TypeWithRange,
        arguments: &[TypeWithRange],
    ) -> NewSlotResult {
        let mut state = NewSlotResult::NotAllowed;
        for prim in operand.0.primitives() {
            match self.new_slot_primitive(env, *prim, operand.1, arguments) {
                NewSlotResult::Allowed => match state {
                    NewSlotResult::CanAdd(_) | NewSlotResult::Allowed => {}
                    NewSlotResult::NotAllowed => {
                        state = NewSlotResult::Allowed;
                    }
                },
                NewSlotResult::CanAdd(new) => match state {
                    NewSlotResult::CanAdd(other) => {
                        state = NewSlotResult::CanAdd(new.merge(&other));
                    }
                    NewSlotResult::Allowed => {}
                    NewSlotResult::NotAllowed => {
                        state = NewSlotResult::CanAdd(new);
                    }
                },
                NewSlotResult::NotAllowed => {}
            }
        }

        if matches!(state, NewSlotResult::NotAllowed) && operand.0.is_strict() {
            self.no_support(
                &self.type_to_str(&operand.0, TypeFormatFlags::empty()),
                "new slot operator",
                operand.1,
            );
        }
        state
    }

    fn delete_primitive(
        &mut self,
        env: &mut Env,
        operand: Primitive,
        range: TextRange,
        index: TypeWithRange,
        should_error: bool,
    ) -> Option<Type> {
        match operand {
            Primitive::Class(_) => Some(Type::ANY),
            Primitive::Table(_) => Some(
                self.call_metamethod_primitive(env, operand, range, "_delslot", &[index], None)
                    .unwrap_or(Type::ANY),
            ),
            _ => self.call_metamethod_primitive(
                env,
                operand,
                range,
                "_delslot",
                &[index],
                should_error.then_some("delete operator"),
            ),
        }
    }

    fn delete(
        &mut self,
        env: &mut Env,
        operand: &TypeWithRange,
        index: &TypeWithRange,
    ) -> Option<Type> {
        dispatch_metamethod!(
            self,
            env,
            operand,
            "delete operator",
            delete_primitive,
            index.clone()
        )
    }

    fn set_single(
        &mut self,
        env: &mut Env,
        operand: Primitive,
        range: TextRange,
        arguments: &[TypeWithRange],
        should_error: bool,
    ) -> Option<Type> {
        match operand {
            Primitive::Array(_) | Primitive::Class(_) => Some(arguments.last()?.0.clone()),
            Primitive::Table(_) | Primitive::Instance(_) => Some(
                self.call_metamethod_primitive(env, operand, range, "_set", arguments, None)
                    .unwrap_or(arguments.last()?.0.clone()),
            ),
            _ => self.call_metamethod_primitive(
                env,
                operand,
                range,
                "_set",
                arguments,
                should_error.then_some("equals operator"),
            ),
        }
    }

    fn set(
        &mut self,
        env: &mut Env,
        operand: &TypeWithRange,
        arguments: &[TypeWithRange],
    ) -> Option<Type> {
        dispatch_metamethod!(self, env, operand, "equals operator", set_single, arguments)
    }

    fn no_support(&mut self, repr: &str, keyword: &str, range: TextRange) {
        self.diagnostics.push(Diagnostic {
            message: format!("'{repr}' does not support {keyword}"),
            range,
            severity: DiagnosticSeverity::Error,
        });
    }

    fn arithmetic_primitive(
        &mut self,
        env: &mut Env,
        operand: Primitive,
        range: TextRange,
        with: &TypeWithRange,
        operator: BinaryOperator,
        should_error: bool,
    ) -> Option<Type> {
        let (metamethod, keyword) = match operator {
            BinaryOperator::Add | BinaryOperator::AddAssign => ("_add", "adding"),
            BinaryOperator::Subtract | BinaryOperator::SubtractAssign => ("_sub", "subtracting"),
            BinaryOperator::Multiply | BinaryOperator::MultiplyAssign => ("_mul", "multiplying"),
            BinaryOperator::Divide | BinaryOperator::DivideAssign => ("_div", "dividing"),
            BinaryOperator::Modulo | BinaryOperator::ModuloAssign => ("_modulo", "modulo"),
            _ => unreachable!(),
        };

        let operand_flags = operand.type_flags();
        let with_flags = with.0.type_flags();

        if matches!(operator, BinaryOperator::Add | BinaryOperator::AddAssign)
            && (operand_flags.intersects(TypeFlags::STRING)
                || with_flags.intersects(TypeFlags::STRING))
        {
            let ret = Type::Primitive(Primitive::String {
                kind: StringKind::Arbitrary,
                literal: None,
            });
            return Some(ret);
        }

        if !operand_flags.intersects(TypeFlags::ARITHMETIC) {
            if should_error && !operand_flags.intersects(TypeFlags::ANY) {
                self.no_support(primitive_to_str_generic(&operand), keyword, range);
            }

            if !with_flags.intersects(TypeFlags::ARITHMETIC)
                && !with_flags.intersects(TypeFlags::ANY)
            {
                if should_error {
                    self.no_support(
                        &self.type_to_str(&with.0, TypeFormatFlags::empty()),
                        keyword,
                        with.1,
                    );
                }
                return None;
            }
            // Stuff like
            // player: any
            // player.EyeAngles() * 30 will output integer
            // which is not correct and will lead us to error
            return Some(with.0.add_any());
        }

        if operand_flags.intersects(TypeFlags::INTEGER) && with_flags.intersects(TypeFlags::INTEGER)
        {
            let ret = Type::Primitive(Primitive::Integer(IntValue::UNKNOWN));
            if operand_flags == TypeFlags::INTEGER {
                return Some(ret);
            }
            return Some(ret.add_any());
        }

        if operand_flags.intersects(TypeFlags::NUMBER) && with_flags.intersects(TypeFlags::NUMBER) {
            let ret = Type::Primitive(Primitive::Float(FloatValue::UNKNOWN));
            if TypeFlags::NUMBER.contains(operand_flags) {
                return Some(ret);
            }
            return Some(ret.add_any());
        }

        if operand_flags.intersects(TypeFlags::TABLE_OR_INSTANCE) {
            self.call_metamethod_primitive(
                env,
                operand,
                range,
                metamethod,
                std::slice::from_ref(with),
                should_error.then_some(keyword),
            )
            .map(|t| {
                if TypeFlags::TABLE_OR_INSTANCE.contains(operand_flags) {
                    t
                } else {
                    t.add_any()
                }
            })
        } else {
            if should_error && !with_flags.intersects(TypeFlags::ANY) {
                self.no_support(
                    &format!(
                        "{}' and '{}",
                        primitive_to_str_generic(&operand),
                        self.type_to_str(&with.0, TypeFormatFlags::empty())
                    ),
                    keyword,
                    with.1,
                );
            }
            Some(Type::Primitive(operand).add_any())
        }
    }

    fn arithmetic(
        &mut self,
        env: &mut Env,
        operand: &TypeWithRange,
        with: &TypeWithRange,
        operator: BinaryOperator,
    ) -> Option<Type> {
        dispatch_metamethod!(
            self,
            env,
            operand,
            "arithmetic operations",
            arithmetic_primitive,
            with,
            operator
        )
    }

    fn iterable_primitive(
        &mut self,
        env: &mut Env,
        iterable: Primitive,
        range: TextRange,
        should_error: bool,
    ) -> Option<(Type, Type)> {
        match iterable {
            Primitive::Table(_) => {
                let arguments = [TypeWithRange(Type::NULL, range)];
                self.call_metamethod_primitive(env, iterable, range, "_nexti", &arguments, None);
                Some((Type::STRING.add_any(), Type::ANY))
            }
            Primitive::Array(kind) => {
                let ty = kind.map_or(Type::ANY, |id| self.get(id).kind.clone());
                Some((Type::INTEGER, ty))
            }
            Primitive::Generator(id) => {
                let ty = id.map_or(Type::ANY, |id| self.get(id).yielding.clone());
                Some((Type::INTEGER, ty))
            }
            Primitive::String { .. } => Some((Type::INTEGER, Type::INTEGER)),
            Primitive::Class(_) => Some((Type::STRING.add_any(), Type::ANY)),
            _ => {
                let arguments = [TypeWithRange(Type::NULL, range)];

                self.call_metamethod_primitive(
                    env,
                    iterable,
                    range,
                    "_nexti",
                    &arguments,
                    should_error.then_some("iterating"),
                )
                .map(|ty| (Type::STRING.add_any(), ty))
            }
        }
    }

    fn iterable(&mut self, env: &mut Env, iterable: &TypeWithRange) -> Option<(Type, Type)> {
        match &iterable.0 {
            Type::Never => {
                self.no_support("never", "iterating", iterable.1);
                None
            }
            Type::Enum(_) => {
                self.no_support("enum", "iterating", iterable.1);
                None
            }
            Type::Primitive(prim) => self.iterable_primitive(env, *prim, iterable.1, true),
            Type::Union(union) => {
                let mut merged: Option<(Type, Type)> = None;
                for prim in union.primitives.iter() {
                    if let Some((k, v)) = self.iterable_primitive(env, *prim, iterable.1, false) {
                        merged = Some(match merged {
                            None => (k, v),
                            Some((ek, ev)) => (ek.merge(&k), ev.merge(&v)),
                        });
                    }
                }
                if merged.is_none() && union.is_strict() {
                    self.no_support(
                        &self.type_to_str(&iterable.0, TypeFormatFlags::empty()),
                        "iterating",
                        iterable.1,
                    );
                }
                merged
            }
        }
    }

    fn ensure_function_doc(&mut self, env: &mut Env, range: TextRange, offset: TextSize) {
        let Some(m) = self.func_metadata.get_mut(&range) else {
            return;
        };
        if m.status != FunctionResolutionStatus::Waiting {
            return;
        }
        let Some(doc) = m.doc.clone() else { return };
        m.status = FunctionResolutionStatus::CommentDone;
        let (idx, raw) = (m.idx, m.raw_param_types.clone());

        self.resolve_function_doc(env, idx, &doc, &raw, offset);
    }

    fn callable_primitive(
        &mut self,
        env: &mut Env,
        callable: Primitive,
        range: TextRange,
        context: &Type,
        arguments: &[TypeWithRange],
        should_error: bool,
    ) -> Option<Type> {
        match callable {
            Primitive::Function(id) => {
                let Some(id) = id else {
                    return Some(Type::ANY);
                };

                if let Some(range) = self.metadata_range(id) {
                    self.ensure_function_doc(env, range, range.end());
                }

                let mut params_changed = false;
                for (count, argument) in arguments.iter().cloned().enumerate() {
                    let Some(&param) = self.get(id).params.get(count) else {
                        let ParamsState::VarArgs(_, vargv) = self.get(id).params_state else {
                            self.diagnostics.push(Diagnostic {
                                message: format!(
                                    "Passing {} parameters when only {} is possible",
                                    count + 1,
                                    self.get(id).params.len()
                                ),
                                range: argument.1,
                                ..Default::default()
                            });
                            continue;
                        };

                        let vargv_typ = self.get(vargv).ty.clone();

                        let Type::Primitive(Primitive::Array(Some(array_id))) = vargv_typ else {
                            continue;
                        };

                        let old = self.get(array_id).kind.clone();
                        let new_typ = self.update_type(
                            &old,
                            self.get(vargv).flags.intersects(SymbolFlags::TYPE_EXPLICIT),
                            &argument,
                            TypeCheckContext::VarArgs,
                        );

                        if new_typ != old {
                            params_changed = true;
                        }

                        if let Some(array) = self.get_mut(array_id) {
                            array.kind = new_typ;
                        }
                        continue;
                    };

                    let old = self.get(param).ty.clone();
                    let new = self.update_type(
                        &old,
                        self.get(param).flags.intersects(SymbolFlags::TYPE_EXPLICIT),
                        &argument,
                        TypeCheckContext::Parameter,
                    );

                    if new != old {
                        params_changed = true;
                    }

                    if let Some(param) = self.get_mut(param) {
                        param.ty = new;
                    }
                }

                let least_params_required = match self.get(id).params_state {
                    ParamsState::NoDefault => self.get(id).params.len(),
                    ParamsState::Default(from) | ParamsState::VarArgs(from, _) => from,
                };

                if arguments.len() < least_params_required {
                    self.diagnostics.push(Diagnostic {
                        message: format!(
                            "Passing {} parameters when at least {} is required",
                            arguments.len(),
                            least_params_required
                        ),
                        range,
                        ..Default::default()
                    });
                }

                if let Some(range) = self.metadata_range(id) {
                    self.resolve_function(range, params_changed);
                }

                if let Some(throws) = self.get(id).throws.clone() {
                    self.add_new_throw::<false>(env, TypeWithRange(throws, range));
                }

                if let Some(native) = self.db.check_native(id)
                    && let Some(override_return) = self.native_function(native, context, arguments)
                {
                    return Some(override_return);
                }

                Some(match &self.get(id).back {
                    FunctionBack::Return(ty) => ty.this_to_concrete(context),
                    FunctionBack::Generator(idx) => Type::Primitive(Primitive::Generator(Some(
                        GeneratorId::new(id.file(), *idx),
                    ))),
                })
            }
            Primitive::Class(id) => {
                let Some(id) = id else {
                    return Some(Type::INSTANCE);
                };

                if let Some(id) =
                    self.find_member_id(TableOrClass::Class(id), "constructor", range.start())
                {
                    let old = self.range_to_symbol.get(&range).copied();
                    self.new_reference(ReferenceType::Read, range, id);
                    if let Some(old) = old {
                        self.range_to_symbol.insert(range, old);
                    }

                    self.callable(
                        env,
                        context,
                        &TypeWithRange(self.symbol_value(env, id), range),
                        arguments,
                    );
                } else if !arguments.is_empty() {
                    self.diagnostics.push(Diagnostic {
                        message: "Default constructor should have no parameters".to_owned(),
                        range,
                        ..Default::default()
                    });
                }

                Some(Type::Primitive(Primitive::Instance(Some(id))))
            }
            _ => self.call_metamethod_primitive(
                env,
                callable,
                range,
                "_call",
                arguments,
                should_error.then_some("calling"),
            ),
        }
    }

    fn callable(
        &mut self,
        env: &mut Env,
        context: &Type,
        callable: &TypeWithRange,
        arguments: &[TypeWithRange],
    ) -> Option<Type> {
        dispatch_metamethod!(
            self,
            env,
            callable,
            "calling",
            callable_primitive,
            context,
            arguments
        )
    }

    fn check_constant(&mut self, expr: &Expr) {
        match expr {
            Expr::Literal(lit)
                if lit
                    .token()
                    .is_none_or(|(k, _)| k != LiteralExpressionKind::Null) => {}
            _ => self.diagnostics.push(Diagnostic {
                message:
                    "Constant can only hold value of literal 'integer', 'float', 'string' or 'bool'"
                        .to_owned(),
                range: expr.syntax().text_range(),
                ..Default::default()
            }),
        }
    }

    fn collect_function<T: IsFunction + Clone + 'static>(
        &mut self,
        env: &mut Env,
        node: &T,
        this: Option<Type>,
        expected: Option<FunctionId>,
    ) -> Idx<FunctionData> {
        let bindenv = node
            .environment()
            .and_then(|e| e.expression())
            .map(|e| self.analyse_expr(env, &e))
            .and_then(|ty| {
                if !ty.0.intersects_flags(TypeFlags::HAS_MEMBERS_OR_ANY) {
                    self.diagnostics.push(Diagnostic {
                        message: format!(
                            "Trying to use '{}' as function's environment",
                            self.type_to_str(&ty.0, TypeFormatFlags::empty())
                        ),
                        range: ty.1,
                        severity: DiagnosticSeverity::Warning,
                    });
                }
                None
            });

        let range = match &node.body() {
            Some(FunctionBody::Expr(body)) => body.syntax().text_range(),
            Some(FunctionBody::Stmt(body)) => body.syntax().text_range(),
            None => TextRange::empty(node.syntax().text_range().end()),
        };

        let data = FunctionData {
            imp: Some(FunctionImpl {
                range,
                node: SyntaxNodePtr::new(node.syntax()),
                this: this.unwrap_or_else(|| self.current_this()),
                bindenv,
                flags: FunctionFlags::default(),
            }),
            back: if node.body().is_none() {
                FunctionBack::Return(Type::ANY)
            } else {
                FunctionBack::UNRESOLVED
            },
            ..Default::default()
        };

        let idx = if let Some(metadata) = self.func_metadata.get(&range) {
            self.arena[metadata.idx] = data;
            metadata.idx
        } else {
            self.arena.alloc(data)
        };

        self.enter_function_scope(range, idx);

        let raw_param_types = node.parameter_list().map_or_default(|param_list| {
            self.collect_params(env, idx, param_list.parameters(), expected)
                .into()
        });

        self.func_metadata.insert(
            range,
            FunctionMetadata {
                idx,
                status: FunctionResolutionStatus::Waiting,
                body: node.body(),
                doc: function_doc(node),
                scope: self.scope,
                raw_param_types,
            },
        );

        self.exit_scope();

        idx
    }

    fn resolve_variable_doc(
        &mut self,
        env: &mut Env,
        doc: &DocComment,
        name: &str,
        name_range: TextRange,
        table_or_class: Option<TableOrClass>,
    ) -> SymbolDocInfo {
        let range = doc.syntax().text_range();

        let mut info = SymbolDocInfo::default();

        if let Some(desc) = doc.full_description() {
            info.description = Some(desc);
        }

        let offset = range.end();
        for tag in doc.tags() {
            match tag {
                Tag::Type(type_tag) => {
                    let Some(ty) = type_tag.ty() else {
                        continue;
                    };

                    let Some(doc_type) = self.doc_type(env, ty.types(), offset) else {
                        continue;
                    };

                    let doc_type = doc_type.this_to_concrete(&self.current_this());

                    // let ty = self.update_type(
                    //     &self.get(symbol).ty.clone(),
                    //     self.get(symbol).is_type_explicit,
                    //     NewType::Explicit {
                    //         ty: doc_type,
                    //         value_range: self.get(symbol).node.text_range(),
                    //     },
                    //     CheckTypeSource::Variable,
                    // );

                    info.ty = Some(doc_type);
                    info.flags |= SymbolFlags::TYPE_EXPLICIT;
                }
                Tag::Const(_) => {
                    info.flags |= SymbolFlags::CONST;
                }
                Tag::Hide(_) => {
                    info.flags |= SymbolFlags::HIDE;
                }
                Tag::Deprecated(_) => {
                    info.flags |= SymbolFlags::DEPRECATED;
                }
                Tag::Static(_) => {
                    info.flags |= SymbolFlags::STATIC;
                }
                Tag::Suggestion(tag) => {
                    let Some(ty) = tag.ty() else {
                        continue;
                    };

                    let Some(doc_type) = self.doc_type(env, ty.types(), offset) else {
                        continue;
                    };

                    let mut incorrect_type = false;

                    for p in doc_type.primitives() {
                        match p {
                            Primitive::Table(None) => info.flags |= SymbolFlags::TABLE_SUGGESTION,
                            Primitive::Class(None) => info.flags |= SymbolFlags::CLASS_SUGGESTION,
                            _ => incorrect_type = true,
                        }
                    }

                    if incorrect_type {
                        self.diagnostics.push(Diagnostic {
                            message: "Only anonymous table or class is allowed for suggestions"
                                .to_owned(),
                            range,
                            severity: DiagnosticSeverity::Warning,
                        });
                    }
                }
                Tag::Override(_) => {
                    self.check_override_tag(table_or_class, name, name_range);
                }
                _ => {}
            }
        }

        info
    }

    fn resolve_function_doc(
        &mut self,
        env: &mut Env,
        idx: Idx<FunctionData>,
        doc: &DocComment,
        raw_param_types: &[Option<TypeWithRange>],
        offset: TextSize,
    ) {
        // if self.func_metadata[idx].status != FunctionResolutionStatus::No {
        //     return;
        // }

        // self.func_metadata[idx].status = FunctionResolutionStatus::Comment;

        for tag in doc.tags() {
            match tag {
                Tag::Return(tag) => self.return_tag(env, &tag, offset, idx),
                Tag::Param(tag) => self.param_tag(env, &tag, offset, raw_param_types, idx),
                Tag::Throw(tag) => self.throw_tag(env, &tag, offset, idx),
                Tag::Yield(tag) => self.yield_tag(env, &tag, offset, idx),
                Tag::VarArgs(tag) => self.var_args_tag(env, &tag, offset, idx),
                Tag::This(tag) => self.this_tag(env, &tag, offset, idx),
                Tag::Static(tag) => self.static_tag(&tag, idx),
                Tag::NoDiscard(tag) => self.no_discard_tag(&tag, idx),
                Tag::Var(tag) => self.var_tag(env, &tag),
                _ => {}
            }
        }
    }

    fn return_tag(
        &mut self,
        env: &mut Env,
        tag: &ReturnTag,
        offset: TextSize,
        idx: Idx<FunctionData>,
    ) {
        if self
            .imp(idx)
            .flags
            .intersects(FunctionFlags::RETURN_EXPLICIT)
        {
            self.diagnostics.push(Diagnostic {
                message: "Duplicated @return tag. This tag is being ignored".to_owned(),
                range: tag.syntax().text_range(),
                severity: DiagnosticSeverity::Information,
            });
            return;
        }

        // if self
        //     .imp(idx)
        //     .flags
        //     .intersects(FunctionFlags::YIELD_EXPLICIT)
        // {
        //     self.diagnostics.push(Diagnostic {
        //         message: "Function cannot both yield and return. This tag is being ignored"
        //             .to_owned(),
        //         range: tag.syntax().text_range(),
        //         severity: DiagnosticSeverity::Information,
        //     });
        //     return;
        // }

        self.imp_mut(idx).flags |= FunctionFlags::RETURN_EXPLICIT;
        let doc_type = tag
            .ty()
            .and_then(|ty| self.doc_type(env, ty.types(), offset))
            .unwrap_or(Type::ANY);

        match self.arena[idx].back.clone() {
            FunctionBack::Return(_) => self.arena[idx].back = FunctionBack::Return(doc_type),
            FunctionBack::Generator(idx) => {
                self.arena[idx].returning = doc_type;
            }
        }
    }

    fn param_tag(
        &mut self,
        env: &mut Env,
        tag: &ParamTag,
        offset: TextSize,
        raw_param_types: &[Option<TypeWithRange>],
        idx: Idx<FunctionData>,
    ) {
        let Some(param_name) = tag.name().and_then(|n| n.identifier()) else {
            return;
        };

        let text = param_name.text();

        let Some((param_idx, &param_id)) = self.arena[idx]
            .params
            .iter()
            .enumerate()
            .rev()
            .find(|(_, id)| self.get(**id).name.as_ref() == text)
        else {
            self.diagnostics.push(Diagnostic {
                message: format!("Couldn't find param '{text}'"),
                range: param_name.text_range(),
                severity: DiagnosticSeverity::Information,
            });
            return;
        };

        self.new_reference(
            ReferenceType::Declaration,
            param_name.text_range(),
            param_id,
        );

        if let Some(param) = self.get_mut(param_id)
            && let Some(desc) = tag.description()
        {
            param.description = desc.content();
        }

        let Some(ty) = tag.ty() else {
            return;
        };

        let Some(doc_type) = self.doc_type(env, ty.types(), offset) else {
            return;
        };

        let doc_type = doc_type.this_to_concrete(&self.current_this());

        let new_type = if let Some(param_type) = raw_param_types[param_idx].clone() {
            self.check_type(&doc_type, &param_type, TypeCheckContext::Parameter)
        } else {
            doc_type
        };

        if let Some(param) = self.get_mut(param_id) {
            param.ty = new_type;
            param.flags |= SymbolFlags::TYPE_EXPLICIT;
        }
    }

    fn throw_tag(
        &mut self,
        env: &mut Env,
        tag: &ThrowTag,
        offset: TextSize,
        idx: Idx<FunctionData>,
    ) {
        self.imp_mut(idx).flags |= FunctionFlags::THROW_EXPLICIT;

        let Some(ty) = tag.ty() else { return };

        if let Some(doc_type) = self.doc_type(env, ty.types(), offset) {
            self.arena[idx].throws = Some(doc_type);
        }
    }

    fn yield_tag(
        &mut self,
        env: &mut Env,
        tag: &YieldTag,
        offset: TextSize,
        idx: Idx<FunctionData>,
    ) {
        if self
            .imp(idx)
            .flags
            .intersects(FunctionFlags::YIELD_EXPLICIT)
        {
            self.diagnostics.push(Diagnostic {
                message: "Duplicated @yield tag. This tag is being ignored".to_owned(),
                range: tag.syntax().text_range(),
                severity: DiagnosticSeverity::Information,
            });
            return;
        }

        // if self
        //     .imp(idx)
        //     .flags
        //     .intersects(FunctionFlags::RETURN_EXPLICIT)
        // {
        //     self.diagnostics.push(Diagnostic {
        //         message: "Function cannot both yield and return. This tag is being ignored"
        //             .to_owned(),
        //         range: tag.syntax().text_range(),
        //         severity: DiagnosticSeverity::Information,
        //     });
        //     return;
        // }

        self.imp_mut(idx).flags |= FunctionFlags::YIELD_EXPLICIT;

        let yielding = tag
            .ty()
            .and_then(|ty| self.doc_type(env, ty.types(), offset))
            .unwrap_or(Type::ANY);

        match self.arena[idx].back.clone() {
            FunctionBack::Generator(gen_idx) => {
                self.arena[gen_idx].yielding = yielding;
            }
            FunctionBack::Return(ty) => {
                let gen_idx = self.arena.alloc(GeneratorData {
                    yielding,
                    returning: ty,
                });

                self.arena[idx].back = FunctionBack::Generator(gen_idx);
            }
        }
    }

    fn var_args_tag(
        &mut self,
        env: &mut Env,
        tag: &VarArgsTag,
        offset: TextSize,
        idx: Idx<FunctionData>,
    ) {
        let ParamsState::VarArgs(_, id) = self.arena[idx].params_state else {
            return;
        };

        if let Some(symbol) = self.get_mut(id)
            && let Some(desc) = tag.description()
        {
            symbol.description = desc.content();
        }

        let Some(ty) = tag.ty() else {
            return;
        };

        let Some(doc_type) = self.doc_type(env, ty.types(), offset) else {
            return;
        };

        let doc_type = doc_type.this_to_concrete(&self.current_this());
        let array = self.array(doc_type);
        if let Some(symbol) = self.get_mut(id) {
            symbol.ty = Type::Primitive(Primitive::Array(Some(array)));
            symbol.flags |= SymbolFlags::TYPE_EXPLICIT;
        }
    }

    fn this_tag(&mut self, env: &mut Env, tag: &ThisTag, offset: TextSize, idx: Idx<FunctionData>) {
        let Some(tag_type) = tag.ty() else {
            return;
        };

        let Some(doc_type) = self.doc_type(env, tag_type.types(), offset) else {
            return;
        };

        let doc_type = doc_type.this_to_concrete(&self.current_this());

        if doc_type.intersects_flags(TypeFlags::HAS_MEMBERS) {
            self.imp_mut(idx).bindenv = Some(doc_type);
        } else if doc_type.is_strict() {
            self.diagnostics.push(Diagnostic {
                message: format!(
                    "Trying to use '{}' as function's environment",
                    self.type_to_str(&doc_type, TypeFormatFlags::empty())
                ),
                range: tag_type.syntax().text_range(),
                severity: DiagnosticSeverity::Warning,
            });
        }
    }

    fn static_tag(&mut self, _tag: &StaticTag, idx: Idx<FunctionData>) {
        if let Type::Primitive(Primitive::Instance(id)) = self.imp(idx).this {
            self.imp_mut(idx).this = Type::Primitive(Primitive::Class(id));
        }
    }

    fn no_discard_tag(&mut self, tag: &NoDiscardTag, idx: Idx<FunctionData>) {
        if self.imp(idx).flags.intersects(FunctionFlags::NO_DISCARD) {
            self.diagnostics.push(Diagnostic {
                message: "Duplicated @nodiscard tag. This tag has no additional effect".to_owned(),
                range: tag.syntax().text_range(),
                severity: DiagnosticSeverity::Information,
            });
            return;
        }

        self.imp_mut(idx).flags |= FunctionFlags::NO_DISCARD;
    }

    fn var_tag(&mut self, env: &mut Env, tag: &VarTag) {
        let Some(var_name) = tag.name().and_then(|n| n.identifier()) else {
            return;
        };
        let text = var_name.text();
        let mut symbol = Symbol {
            name: text.into(),
            ty: Type::ANY,
            kind: SymbolKind::Local(LocalKind::Embedded),
            name_range: var_name.text_range(),
            node: SyntaxNodePtr::new(tag.syntax()),
            description: None,
            flags: SymbolFlags::default(),
        };

        if let Some(ty) = tag
            .ty()
            .and_then(|t| self.doc_type(env, t.types(), tag.syntax().text_range().start()))
        {
            symbol.ty = ty.this_to_concrete(&self.current_this());
            symbol.flags |= SymbolFlags::TYPE_EXPLICIT;
        }

        let id = self.symbol(env, symbol);
        insert_symbol(&mut self.current_scope().locals, text.into(), id);
    }

    fn metadata_range(&self, id: FunctionId) -> Option<TextRange> {
        if id.file() != self.file {
            return None;
        }
        let range = self.arena[id.idx()].imp.as_ref()?.range;
        self.func_metadata.contains_key(&range).then_some(range)
    }

    fn resolve_function(&mut self, range: TextRange, forceful: bool) {
        let Some(m) = self.func_metadata.get_mut(&range) else {
            return;
        };
        let Some(body) = m.body.clone() else {
            m.status = FunctionResolutionStatus::Done;
            return;
        };

        match m.status {
            FunctionResolutionStatus::InProgress => return,
            FunctionResolutionStatus::Done => {
                if !forceful {
                    return;
                }
                let r = match &body {
                    FunctionBody::Expr(e) => e.syntax().text_range(),
                    FunctionBody::Stmt(s) => s.syntax().text_range(),
                };
                m.status = FunctionResolutionStatus::InProgress;
                let (idx, scope) = (m.idx, m.scope);
                self.purge_range_bookkeeping(r);
                self.run_deferred(range, idx, scope, &body);
                return;
            }
            _ => {}
        }

        m.status = FunctionResolutionStatus::InProgress;
        let (idx, scope) = (m.idx, m.scope);
        self.run_deferred(range, idx, scope, &body);
    }

    fn run_deferred(
        &mut self,
        range: TextRange,
        idx: Idx<FunctionData>,
        scope: ScopeId,
        body: &FunctionBody,
    ) {
        let save_scope = std::mem::replace(&mut self.scope, scope);
        let save_special = std::mem::take(&mut self.special_scopes);

        self.process_deferred_function_body(body, idx);

        self.scope = save_scope;
        self.special_scopes = save_special;

        if let Some(m) = self.func_metadata.get_mut(&range)
            && m.idx == idx
        {
            m.status = FunctionResolutionStatus::Done;
        }
    }

    fn purge_range_bookkeeping(&mut self, range: TextRange) {
        self.references.retain(|_, ranges| {
            ranges.retain(|(_, r)| !range.contains_range(*r));
            !ranges.is_empty()
        });
        self.diagnostics.retain(|d| !range.contains_range(d.range));
    }

    fn process_deferred_function_body(&mut self, body: &FunctionBody, idx: Idx<FunctionData>) {
        let is_return_explicit = self
            .imp(idx)
            .flags
            .intersects(FunctionFlags::RETURN_EXPLICIT);

        let mut env = Env::new();
        match body {
            FunctionBody::Expr(expr) => {
                let new_ret = self.analyse_expr(&mut env, expr);

                if self.arena[idx].back.is_unresolved() {
                    self.arena[idx].back = FunctionBack::Return(new_ret.0);
                    return;
                }

                let ret = match &self.arena[idx].back {
                    FunctionBack::Return(ret) => ret.clone(),
                    // Lambdas can't be generators -> omit error?
                    FunctionBack::Generator { .. } => return,
                };

                let new =
                    self.update_type(&ret, is_return_explicit, &new_ret, TypeCheckContext::Return);
                self.arena[idx].back = FunctionBack::Return(new);
            }
            FunctionBody::Stmt(stmt) => {
                self.analyse_stmt(&mut env, stmt);

                if !env.reachable {
                    return;
                }

                if self.arena[idx].back.is_unresolved() {
                    self.arena[idx].back = FunctionBack::Return(Type::NULL);
                    return;
                }

                match self.arena[idx].back.clone() {
                    FunctionBack::Return(ret) => {
                        // In cases where we cannot prove whether the env is reachable or not
                        // we don't want to trigger false errors
                        // let new = self.update_type(
                        //     ret,
                        //     is_return_explicit,
                        //     &TypeWithRange(Type::NULL, stmt.syntax().text_range()),
                        //     CheckTypeSource::Return,
                        // );
                        if is_return_explicit {
                            return;
                        }
                        let new = ret.merge(&Type::NULL);

                        self.arena[idx].back = FunctionBack::Return(new);
                    }
                    FunctionBack::Generator(id) => {
                        // Same as above
                        // let new = self.update_type(
                        //     yld,
                        //     is_yield_explicit,
                        //     &TypeWithRange(Type::NULL, stmt.syntax().text_range()),
                        //     CheckTypeSource::Yield,
                        // );
                        if is_return_explicit {
                            return;
                        }

                        let new = self.arena[id].returning.merge(&Type::NULL);
                        self.arena[id].returning = new;
                    }
                }
            }
        }
    }

    fn native_function(
        &mut self,
        kind: NativeFunction,
        context: &Type,
        arguments: &[TypeWithRange],
    ) -> Option<Type> {
        match kind {
            // NativeFunction::CopySelf => return Some(context.clone()),
            NativeFunction::GetRootTable => {
                return Some(Type::Primitive(Primitive::Table(Some(self.root_table()))));
            }
            NativeFunction::GetConstTable => {
                return Some(Type::Primitive(Primitive::Table(Some(self.const_table()))));
            }
            NativeFunction::NewThread => {
                if let Some(first) = arguments.first()
                    && let Ok(id) = first.0.to_function()
                {
                    return Some(Type::Primitive(Primitive::Thread(Some(id))));
                }
                return Some(Type::THREAD);
            }
            NativeFunction::SetDelegate => {
                self.set_delegate(context, arguments);
                return Some(context.clone());
            }
            NativeFunction::Bindenv => {
                return Some(self.bindenv(context, arguments));
            }
            NativeFunction::Array => {
                let second = arguments
                    .get(1)
                    .map_or(Type::NULL, |t| t.0.clone())
                    .add_any();

                return Some(Type::Primitive(Primitive::Array(Some(self.array(second)))));
            }
            // NativeFunction::ArrayAppend => {}
            NativeFunction::ArrayExtend => {
                let id = context.to_array().ok()?;
                let other = arguments.first()?;
                let other_id = other.0.to_array().ok()?;
                let ty = self.get(id).kind.add_any();
                let other_ty = self.get(other_id).kind.clone();
                let new = self.array(ty.merge(&other_ty));
                return Some(Type::Primitive(Primitive::Array(Some(new))));
            }
            // NativeFunction::ArrayFind => todo!(),
            // NativeFunction::ArrayInsert => todo!(),
            NativeFunction::ArrayReturnItem => {
                let id = context.to_array().ok()?;
                return Some(self.get(id).kind.clone());
            } // NativeFunction::ArrayPush => todo!(),
            // NativeFunction::ArrayResize => todo!(),
            NativeFunction::IncludeScript => {
                self.include_script(arguments);
            }
            NativeFunction::DoIncludeScript => {
                self.do_include_script(arguments);
            }
            NativeFunction::CreateEntity => {
                return self.create_entity(arguments);
            }
            NativeFunction::FindEntity => {
                return self.find_entity(arguments);
            }
            NativeFunction::Type => {}
        }
        None
    }

    fn get_member_name(
        &mut self,
        env: &mut Env,
        name: MemberName,
    ) -> Option<(TextRange, Box<str>)> {
        match name {
            MemberName::Identifier(n) => {
                let name = n.name()?;
                let identifier = name.identifier()?;
                Some((identifier.text_range(), identifier.text().into()))
            }
            MemberName::String(n) => {
                let id = n.token().map(|r| self.string(&r))?;
                let s = self.get(id);
                Some((s.unquoted_range, s.text.clone()))
            }
            MemberName::Computed(n) => {
                let expr = n.expression()?;
                let ty = self.analyse_expr(env, &expr).0;

                if ty == Type::NULL {
                    self.diagnostics.push(Diagnostic {
                        message: "'null' cannot be a name".to_owned(),
                        range: expr.syntax().text_range(),
                        severity: DiagnosticSeverity::Error,
                    });
                    return None;
                }

                if !matches!(expr, Expr::Literal(_)) {
                    return None;
                }
                let Type::Primitive(Primitive::String {
                    literal: Some(literal),
                    ..
                }) = ty
                else {
                    return None;
                };
                let s = self.get(literal);
                Some((s.unquoted_range, s.text.clone()))
            }
        }
    }

    fn check_override_tag(
        &mut self,
        table_or_class: Option<TableOrClass>,
        name: &str,
        name_range: TextRange,
    ) {
        let Some(TableOrClass::Class(class_id)) = table_or_class else {
            self.diagnostics.push(Diagnostic {
                message: "'@override' can only be used inside class declarations".to_owned(),
                range: name_range,
                severity: DiagnosticSeverity::Warning,
            });
            return;
        };

        let base_id = match self.get(class_id).inherits {
            Inherits::Yes(base_id) => base_id,
            Inherits::YesButUnknown => return,
            Inherits::No => {
                self.diagnostics.push(Diagnostic {
                    message: "Current class does have a base class to use '@override'".to_owned(),
                    range: name_range,
                    severity: DiagnosticSeverity::Warning,
                });
                return;
            }
        };

        let found = self
            .find_member_id(TableOrClass::Class(base_id), name, name_range.start())
            .is_some();

        if !found {
            self.diagnostics.push(Diagnostic {
                message: format!(
                    "Member '{name}' is marked as '@override' but does not override any base class member"
                ),
                range: name_range,
                severity: DiagnosticSeverity::Warning,
            });
        }
    }

    fn analyse_table_member(&mut self, env: &mut Env, table_idx: Idx<TableData>, member: &Member) {
        let id = TableId::new(self.file, table_idx);
        let this = Type::Primitive(Primitive::Table(Some(id)));
        match member {
            Member::Property(property) => self.analyse_table_property(env, table_idx, property),
            Member::Method(method) => {
                let name = get_name(method);

                let suggestion = name
                    .as_ref()
                    .and_then(|(_, name)| table_suggestions(self.db, self.file).get(name).copied());

                let expected_function =
                    suggestion.and_then(|id| self.get(id).ty.to_function().ok());

                let idx = self.collect_function(env, method, Some(this), expected_function);

                if let Some(expected) = expected_function {
                    self.pending_signature_checks.push((
                        expected,
                        FunctionId::new(self.file, idx),
                        method.syntax().text_range(),
                    ));
                }

                let Some((name_range, name)) = name else {
                    return;
                };

                let symbol = Symbol {
                    name: name.clone(),
                    name_range,
                    node: SyntaxNodePtr::new(method.syntax()),
                    kind: SymbolKind::Property {
                        show_inlay_hint: false,
                    },
                    ty: Type::Primitive(Primitive::Function(Some(FunctionId::new(self.file, idx)))),
                    // Will be overriden by the doc comment if present
                    description: suggestion.and_then(|s| self.get(s).description.clone()),
                    flags: SymbolFlags::empty(),
                };

                let symbol_id = if let Some(doc) = method.doc() {
                    let ty = TypeWithRange(
                        symbol.ty.clone(),
                        method
                            .function_token()
                            .map_or_else(|| method.syntax().text_range(), |t| t.text_range()),
                    );
                    self.symbol_with_comment(
                        env,
                        symbol,
                        &doc,
                        TypeCheckContext::Variable,
                        Some(ty),
                        Some(TableOrClass::Table(id)),
                    )
                } else {
                    self.symbol(env, symbol)
                };

                self.arena[idx].symbol = Some(symbol_id);
                insert_symbol(&mut self.arena[table_idx].members, name, symbol_id);
            }
            Member::Constructor(constructor) => {
                let idx = self.collect_function(env, constructor, Some(this), None);

                let Some(keyword) = constructor.constructor_keyword() else {
                    return;
                };
                let name_range = keyword.text_range();

                let symbol = Symbol {
                    name: "constructor".into(),
                    name_range,
                    node: SyntaxNodePtr::new(constructor.syntax()),
                    kind: SymbolKind::Property {
                        show_inlay_hint: false,
                    },
                    ty: Type::Primitive(Primitive::Function(Some(FunctionId::new(self.file, idx)))),
                    description: None,
                    flags: SymbolFlags::empty(),
                };

                let symbol_id = if let Some(doc) = constructor.doc() {
                    let ty = TypeWithRange(
                        symbol.ty.clone(),
                        constructor
                            .constructor_keyword()
                            .map_or_else(|| constructor.syntax().text_range(), |t| t.text_range()),
                    );
                    self.symbol_with_comment(
                        env,
                        symbol,
                        &doc,
                        TypeCheckContext::Variable,
                        Some(ty),
                        Some(TableOrClass::Table(id)),
                    )
                } else {
                    self.symbol(env, symbol)
                };

                self.arena[idx].symbol = Some(symbol_id);
                insert_symbol(
                    &mut self.arena[table_idx].members,
                    "constructor".into(),
                    symbol_id,
                );
            }
        }
    }

    fn analyse_class_member(&mut self, env: &mut Env, class_idx: Idx<ClassData>, member: &Member) {
        let id = ClassId::new(self.file, class_idx);
        let this = Type::Primitive(Primitive::Class(Some(id)));
        match member {
            Member::Property(property) => self.analyse_class_property(env, class_idx, property),
            Member::Method(method) => {
                let name = get_name(method);

                let suggestion = name
                    .as_ref()
                    .and_then(|(_, name)| class_suggestions(self.db, self.file).get(name).copied());

                let expected_function =
                    suggestion.and_then(|id| self.get(id).ty.to_function().ok());

                let idx = self.collect_function(env, method, Some(this), expected_function);
                if let Some(expected) = expected_function {
                    self.pending_signature_checks.push((
                        expected,
                        FunctionId::new(self.file, idx),
                        method.syntax().text_range(),
                    ));
                }

                let did_swap = self.try_swap_to_instance(class_idx, method, Some(idx));

                let Some((name_range, name)) = name else {
                    return;
                };

                let symbol = Symbol {
                    name: name.clone(),
                    name_range,
                    node: SyntaxNodePtr::new(method.syntax()),
                    kind: SymbolKind::Property {
                        show_inlay_hint: false,
                    },
                    ty: Type::Primitive(Primitive::Function(Some(FunctionId::new(self.file, idx)))),
                    // will be overriden by the doc comment if present
                    description: suggestion.and_then(|s| self.get(s).description.clone()),
                    flags: if did_swap {
                        SymbolFlags::default()
                    } else {
                        SymbolFlags::STATIC
                    },
                };

                let symbol_id = if let Some(doc) = method.doc() {
                    let ty = TypeWithRange(
                        symbol.ty.clone(),
                        method
                            .function_token()
                            .map_or_else(|| method.syntax().text_range(), |t| t.text_range()),
                    );
                    self.symbol_with_comment(
                        env,
                        symbol,
                        &doc,
                        TypeCheckContext::Variable,
                        Some(ty),
                        Some(TableOrClass::Class(id)),
                    )
                } else {
                    self.symbol(env, symbol)
                };

                self.arena[idx].symbol = Some(symbol_id);
                insert_symbol(&mut self.arena[class_idx].members, name, symbol_id);
            }
            Member::Constructor(constructor) => {
                let idx = self.collect_function(env, constructor, Some(this), None);
                let did_swap = self.try_swap_to_instance(class_idx, constructor, Some(idx));

                let Some(keyword) = constructor.constructor_keyword() else {
                    return;
                };
                let name_range = keyword.text_range();
                let symbol = Symbol {
                    name: "constructor".into(),
                    name_range,
                    node: SyntaxNodePtr::new(constructor.syntax()),
                    kind: SymbolKind::Property {
                        show_inlay_hint: false,
                    },
                    ty: Type::Primitive(Primitive::Function(Some(FunctionId::new(self.file, idx)))),
                    description: None,
                    flags: if did_swap {
                        SymbolFlags::default()
                    } else {
                        SymbolFlags::STATIC
                    },
                };

                let id = if let Some(doc) = constructor.doc() {
                    let ty = TypeWithRange(
                        symbol.ty.clone(),
                        constructor
                            .constructor_keyword()
                            .map_or_else(|| constructor.syntax().text_range(), |t| t.text_range()),
                    );
                    self.symbol_with_comment(
                        env,
                        symbol,
                        &doc,
                        TypeCheckContext::Variable,
                        Some(ty),
                        Some(TableOrClass::Class(id)),
                    )
                } else {
                    self.symbol(env, symbol)
                };

                self.arena[idx].symbol = Some(id);
                insert_symbol(&mut self.arena[class_idx].members, "constructor".into(), id);
            }
        }
    }

    fn analyse_table_property(
        &mut self,
        env: &mut Env,
        table_idx: Idx<TableData>,
        property: &Property,
    ) {
        let id = TableId::new(self.file, table_idx);
        let name = property.name().and_then(|n| self.get_member_name(env, n));

        let suggestion = name
            .as_ref()
            .and_then(|(_, name)| table_suggestions(self.db, self.file).get(name).copied());

        let init_ty = property.value().map(|v| {
            self.analyse_expr_inner::<false>(
                env,
                &v,
                Some(Type::Primitive(Primitive::Table(Some(id)))),
                suggestion,
            )
        });

        let Some((name_range, name)) = name else {
            return;
        };

        let mut symbol = Symbol {
            name: name.clone(),
            name_range,
            node: SyntaxNodePtr::new(property.syntax()),
            kind: SymbolKind::Property {
                show_inlay_hint: true,
            },
            ty: Type::ANY,
            // Will be overriden by the doc comment if present
            description: suggestion.and_then(|s| self.get(s).description.clone()),
            flags: SymbolFlags::empty(),
        };

        let id = if let Some(doc) = property.doc() {
            self.symbol_with_comment(
                env,
                symbol,
                &doc,
                TypeCheckContext::Variable,
                init_ty,
                Some(TableOrClass::Table(id)),
            )
        } else {
            if let Some(init_ty) = init_ty {
                symbol.ty = init_ty.0.add_any();
            }
            self.symbol(env, symbol)
        };

        insert_symbol(&mut self.arena[table_idx].members, name, id);
    }

    fn analyse_class_property(
        &mut self,
        env: &mut Env,
        class_idx: Idx<ClassData>,
        property: &Property,
    ) {
        let id = ClassId::new(self.file, class_idx);

        let name = property.name().and_then(|n| self.get_member_name(env, n));

        let suggestion = name
            .as_ref()
            .and_then(|(_, name)| class_suggestions(self.db, self.file).get(name).copied());

        let init_ty = property.value().map(|v| {
            self.analyse_expr_inner::<false>(
                env,
                &v,
                Some(Type::Primitive(Primitive::Class(Some(id)))),
                suggestion,
            )
        });

        let did_swap = self.try_swap_to_instance(
            class_idx,
            property,
            // Should check for literal?
            init_ty
                .as_ref()
                .and_then(|t| t.0.to_function().ok())
                .and_then(|func| (func.file() == self.file).then_some(func.idx())),
        );

        let Some((name_range, name)) = name else {
            return;
        };

        let mut symbol = Symbol {
            name: name.clone(),
            name_range,
            node: SyntaxNodePtr::new(property.syntax()),
            kind: SymbolKind::Property {
                show_inlay_hint: true,
            },
            ty: Type::ANY,
            // Will be overriden by the doc comment if present
            description: suggestion.and_then(|s| self.get(s).description.clone()),
            flags: if did_swap {
                SymbolFlags::empty()
            } else {
                SymbolFlags::STATIC
            },
        };

        let id = if let Some(doc) = property.doc() {
            self.symbol_with_comment(
                env,
                symbol,
                &doc,
                TypeCheckContext::Variable,
                init_ty,
                Some(TableOrClass::Class(id)),
            )
        } else {
            if let Some(init_ty) = init_ty {
                symbol.ty = init_ty.0.add_any();
            }
            self.symbol(env, symbol)
        };

        insert_symbol(&mut self.arena[class_idx].members, name, id);
    }

    /// returns whether the value was assigned via '=' (used to increment the internal auto assign counter)
    fn analyse_enum_property(
        &mut self,
        env: &mut Env,
        enum_idx: Idx<EnumData>,
        property: &Property,
        default_value: i64,
    ) -> bool {
        let (has_value, expr_ty) = property.value().map_or_else(
            || {
                (
                    false,
                    TypeWithRange(
                        Type::Primitive(Primitive::Integer(IntValue::new(default_value))),
                        property.syntax().text_range(),
                    ),
                )
            },
            |expr| {
                self.check_constant(&expr);
                (
                    true,
                    self.analyse_expr_inner::<false>(
                        env,
                        &expr,
                        Some(Type::Enum(EnumId::new(self.file, enum_idx))),
                        None,
                    ),
                )
            },
        );

        let Some((name_range, name)) = property.name().and_then(|n| self.get_member_name(env, n))
        else {
            return has_value;
        };

        let symbol = Symbol {
            name: name.clone(),
            name_range,
            node: SyntaxNodePtr::new(property.syntax()),
            kind: SymbolKind::EnumMember,
            ty: expr_ty.0.clone(),
            description: None,
            flags: SymbolFlags::CONST,
        };

        let id = if let Some(doc) = property.doc() {
            self.symbol_with_comment(
                env,
                symbol,
                &doc,
                TypeCheckContext::Variable,
                Some(expr_ty),
                None,
            )
        } else {
            self.symbol(env, symbol)
        };

        insert_symbol(&mut self.arena[enum_idx].members, name, id);

        has_value
    }

    fn analyse_stmt(&mut self, env: &mut Env, stmt: &Stmt) {
        match stmt {
            Stmt::LocalVariable(stmt) => self.analyse_local_statement(env, stmt),
            Stmt::LocalFunction(stmt) => self.analyse_local_function(env, stmt),
            Stmt::Block(stmt) => self.analyse_block(env, stmt),
            Stmt::Const(stmt) => self.analyse_const(env, stmt),
            Stmt::ForEach(stmt) => self.analyse_foreach(env, stmt),
            Stmt::For(stmt) => self.analyse_for(env, stmt),
            Stmt::Class(stmt) => self.analyse_class_statement(env, stmt),
            Stmt::Function(stmt) => self.analyse_function_statement(env, stmt),
            Stmt::Enum(stmt) => self.analyse_enum(env, stmt),
            Stmt::Expression(stmt) => self.analyse_expr_statement(env, stmt),
            Stmt::Empty(_) => (),
            Stmt::If(stmt) => self.analyse_if(env, stmt),
            Stmt::While(stmt) => self.analyse_while(env, stmt),
            Stmt::DoWhile(stmt) => self.analyse_do_while(env, stmt),
            Stmt::Switch(stmt) => self.analyse_switch(env, stmt),
            Stmt::Return(stmt) => self.analyse_return(env, stmt),
            Stmt::Yield(stmt) => self.analyse_yield(env, stmt),
            Stmt::Continue(stmt) => self.analyse_continue(env, stmt),
            Stmt::Break(stmt) => self.analyse_break(env, stmt),
            Stmt::Try(stmt) => self.analyse_try(env, stmt),
            Stmt::Throw(stmt) => self.analyse_throw(env, stmt),
        }
    }

    fn analyse_local_statement(&mut self, env: &mut Env, s: &LocalVariableDeclaration) {
        for (index, decl) in s.declarations().enumerate() {
            let doc = decl
                .doc()
                .or_else(|| if index == 0 { s.doc() } else { None });
            let init_ty = decl
                .initialiser()
                .and_then(|i| i.expression())
                .map(|e| self.analyse_expr(env, &e));

            let Some((name_range, name)) = get_name(&decl) else {
                continue;
            };

            let mut symbol = Symbol {
                name: name.clone(),
                name_range,
                node: SyntaxNodePtr::new(decl.syntax()),
                kind: SymbolKind::Local(LocalKind::Variable),
                ty: Type::NULL,
                description: None,
                flags: SymbolFlags::empty(),
            };

            let id = if let Some(doc) = doc {
                self.symbol_with_comment(
                    env,
                    symbol,
                    &doc,
                    TypeCheckContext::Variable,
                    init_ty,
                    None,
                )
            } else {
                if let Some(init_ty) = init_ty {
                    symbol.ty = init_ty.0;
                }
                self.symbol(env, symbol)
            };

            insert_symbol(&mut self.current_scope().locals, name, id);
        }
    }

    fn analyse_local_function(&mut self, env: &mut Env, decl: &LocalFunctionDeclaration) {
        let idx = self.collect_function(env, decl, None, None);
        let Some((name_range, name)) = get_name(decl) else {
            return;
        };

        let symbol = Symbol {
            name: name.clone(),
            name_range,
            node: SyntaxNodePtr::new(decl.syntax()),
            kind: SymbolKind::Local(LocalKind::Function),
            ty: Type::Primitive(Primitive::Function(Some(FunctionId::new(self.file, idx)))),
            description: None,
            flags: SymbolFlags::empty(),
        };

        let id = if let Some(doc) = decl.doc() {
            let ty = TypeWithRange(
                symbol.ty.clone(),
                decl.function_token()
                    .map_or_else(|| decl.syntax().text_range(), |t| t.text_range()),
            );
            self.symbol_with_comment(
                env,
                symbol,
                &doc,
                TypeCheckContext::Variable,
                Some(ty),
                None,
            )
        } else {
            self.symbol(env, symbol)
        };

        self.arena[idx].symbol = Some(id);
        insert_symbol(&mut self.current_scope().locals, name, id);
    }

    fn analyse_stmts(&mut self, env: &mut Env, stmts: AstChildren<Stmt>) {
        let mut reported = false;
        for stmt in stmts {
            if !env.reachable && !matches!(stmt, Stmt::Empty(_)) {
                match self.db.config().unreachable_code {
                    UnreachableCode::Hint => {
                        self.diagnostics.push(Diagnostic {
                            message: "Unreachable statement detected".to_owned(),
                            range: stmt.syntax().text_range(),
                            severity: DiagnosticSeverity::UnnecessaryHint,
                        });
                    }
                    UnreachableCode::Warn if !reported => {
                        reported = true;
                        self.diagnostics.push(Diagnostic {
                            message: "Unreachable statement detected".to_owned(),
                            range: stmt.syntax().text_range(),
                            severity: DiagnosticSeverity::UnnecessaryWarn,
                        });
                    }
                    _ => {}
                }
            }
            self.analyse_stmt(env, &stmt);
        }
    }

    fn analyse_block(&mut self, env: &mut Env, stmt: &BlockStatement) {
        self.enter_scope(stmt.syntax().text_range());
        self.analyse_stmts(env, stmt.statements());
        self.exit_scope();
    }

    fn analyse_const(&mut self, env: &mut Env, stmt: &ConstStatement) {
        let init_ty = stmt.value().and_then(|v| v.expression()).map(|expr| {
            self.check_constant(&expr);
            self.analyse_expr(env, &expr)
        });

        let Some((name_range, name)) = get_name(stmt) else {
            return;
        };

        let mut symbol = Symbol {
            name: name.clone(),
            name_range,
            node: SyntaxNodePtr::new(stmt.syntax()),
            kind: SymbolKind::Constant,
            ty: init_ty.as_ref().map_or(Type::ANY, |t| t.0.clone()),
            description: None,
            flags: SymbolFlags::CONST,
        };

        let id = if let Some(doc) = stmt.doc() {
            self.symbol_with_comment(env, symbol, &doc, TypeCheckContext::Variable, init_ty, None)
        } else {
            if let Some(init_ty) = init_ty {
                symbol.ty = init_ty.0;
            }
            self.symbol(env, symbol)
        };

        insert_symbol(&mut self.arena[self.const_table].members, name, id);
    }

    fn analyse_class_statement(&mut self, env: &mut Env, stmt: &ClassStatement) {
        let class = self.class(env, stmt);

        if let Some(name) = stmt.name().map(|n| self.assignment_lhs(env, &n)) {
            self.symbol_from_expr::<true, _>(
                env,
                stmt,
                name,
                TypeWithRange(
                    Type::Primitive(Primitive::Class(Some(class))),
                    stmt.syntax().text_range(),
                ),
            );
        }

        for member in stmt.members() {
            self.analyse_class_member(env, class.idx(), &member);
        }
    }

    fn function_statement_container(
        &mut self,
        env: &mut Env,
        name: &QualifiedName,
    ) -> Option<Type> {
        let mut parts = name.parts();
        let Some(first) = parts.next() else {
            return Some(self.current_this());
        };

        let (range, first_name) = get_name(&first)?;

        let offset = name.syntax().text_range().end();

        let members = self
            .members_of_type(
                &self.current_this(),
                FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                false,
            )
            .get(&first_name)
            .copied();

        let root = || {
            self.members_of_table(
                self.root_table(),
                FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                ImportMembers::Root,
                false,
            )
            .get(&first_name)
            .copied()
        };

        let Some(symbol_id) = members.or_else(root) else {
            if self.local_members(offset).contains_key(&first_name) {
                self.diagnostics.push(Diagnostic {
                    message: "Function statement does not lookup locals. Initial symbol not found"
                        .to_owned(),
                    range,
                    severity: DiagnosticSeverity::Information,
                });
            }
            return None;
        };

        let mut ty = TypeWithRange(self.symbol_value(env, symbol_id), range);
        self.new_reference(ReferenceType::Read, range, symbol_id);

        for segment in parts {
            let arguments = [
                TypeWithRange(Type::STRING, ty.1),
                TypeWithRange(Type::ANY, segment.syntax().text_range()),
            ];

            let NewSlotResult::CanAdd(this) = self.new_slot(env, &ty, &arguments) else {
                return None;
            };

            let (range, name) = get_name(&segment)?;

            let id = self
                .members_of_type(
                    &this,
                    FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                    false,
                )
                .get(&name)
                .copied()?;

            ty = TypeWithRange(self.symbol_value(env, id), range);
            self.new_reference(ReferenceType::Read, range, id);
        }

        let range = name.name()?.identifier()?.text_range();

        let arguments = [
            TypeWithRange(Type::STRING, ty.1),
            // Possibly figure out the shape of the function before sending it?
            TypeWithRange(Type::FUNCTION, range),
        ];

        if let NewSlotResult::CanAdd(container) = self.new_slot(env, &ty, &arguments) {
            Some(container)
        } else {
            None
        }
    }

    fn analyse_function_statement(&mut self, env: &mut Env, stmt: &FunctionStatement) {
        let Some(qualified_name) = stmt.name() else {
            self.collect_function(env, stmt, None, None);
            return;
        };
        let name = get_name(&qualified_name);

        let mut maybe_this = self.function_statement_container(env, &qualified_name);
        let mut suggestion = None;

        if let Some(this) = &mut maybe_this {
            let mut instance = None;

            for &p in this.primitives() {
                match p {
                    Primitive::Table(_) => {
                        if suggestion.is_none()
                            && let Some((_, name)) = &name
                        {
                            suggestion = table_suggestions(self.db, self.file).get(name).copied();
                        }
                    }
                    Primitive::Class(maybe_id) => {
                        if suggestion.is_none()
                            && let Some((_, name)) = &name
                        {
                            suggestion = class_suggestions(self.db, self.file).get(name).copied();
                        }
                        instance = Some(Primitive::Instance(maybe_id));
                    }
                    _ => {}
                }
            }

            if let Some(instance) = instance {
                *this = this.merge(&Type::Primitive(instance));
            }
        }

        let expected_function = suggestion.and_then(|id| self.get(id).ty.to_function().ok());
        let idx = self.collect_function(env, stmt, maybe_this.clone(), expected_function);
        if let Some(expected) = expected_function {
            self.pending_signature_checks.push((
                expected,
                FunctionId::new(self.file, idx),
                stmt.syntax().text_range(),
            ));
        }

        let Some((name_range, name)) = name else {
            return;
        };

        let symbol = Symbol {
            name: name.clone(),
            name_range,
            node: SyntaxNodePtr::new(stmt.syntax()),
            kind: SymbolKind::Property {
                show_inlay_hint: false,
            },
            ty: Type::Primitive(Primitive::Function(Some(FunctionId::new(self.file, idx)))),
            description: None,
            flags: SymbolFlags::empty(),
        };

        let id = if let Some(doc) = stmt.doc() {
            let ty = TypeWithRange(
                symbol.ty.clone(),
                stmt.function_token()
                    .map_or_else(|| stmt.syntax().text_range(), |t| t.text_range()),
            );
            self.symbol_with_comment(
                env,
                symbol,
                &doc,
                TypeCheckContext::Variable,
                Some(ty),
                None,
            )
        } else {
            self.symbol(env, symbol)
        };

        self.arena[idx].symbol = Some(id);

        if let Some(ty) = maybe_this {
            self.add_member_to_type(&ty, &name, id);
        }
    }

    fn analyse_enum(&mut self, env: &mut Env, stmt: &EnumStatement) {
        let enum_id = EnumId::new(self.file, self.arena.alloc(EnumData::default()));

        if let Some((name_range, name)) = get_name(stmt) {
            let symbol = Symbol {
                name: name.clone(),
                name_range,
                node: SyntaxNodePtr::new(stmt.syntax()),
                kind: SymbolKind::Constant,
                ty: Type::Enum(enum_id),
                description: None,
                flags: SymbolFlags::CONST,
            };

            let id = if let Some(doc) = stmt.doc() {
                let ty = TypeWithRange(symbol.ty.clone(), stmt.syntax().text_range());
                self.symbol_with_comment(
                    env,
                    symbol,
                    &doc,
                    TypeCheckContext::Variable,
                    Some(ty),
                    None,
                )
            } else {
                self.symbol(env, symbol)
            };

            self.arena[enum_id.idx()].symbol = Some(id);
            insert_symbol(&mut self.arena[self.const_table].members, name, id);
        }

        let mut value = 0;
        for property in stmt.members() {
            if !self.analyse_enum_property(env, enum_id.idx(), &property, value) {
                value += 1;
            }
        }
    }

    fn analyse_expr_statement(&mut self, env: &mut Env, stmt: &ExpressionStatement) {
        let Some(expr) = stmt.expression() else {
            return;
        };

        self.analyse_expr_inner::<true>(env, &expr, None, None);
    }

    fn check_no_discard(&mut self, expr: &Expr) {
        let range = expr.syntax().text_range();
        let Some(ty) = self.type_at(range) else {
            return;
        };

        let Some(resolution) = self.to_function_id(&ty, range.start()) else {
            return;
        };

        let message = match resolution {
            FunctionIdResolution::DefaultConstructor => {
                "Default constructor produces no side effects so returned object should not be ignored".to_owned()
            }
            FunctionIdResolution::Function(id) => {
                if !self.get(id).imp.as_ref().is_some_and(|i| i.flags.intersects(FunctionFlags::NO_DISCARD)) {
                    return;
                }

                self.get(id).symbol.map_or_else(
                || {
                    "Return value of this function is marked '@nodiscard' and should not be ignored"
                        .to_owned()
                },
                |s| {
                    format!(
                        "Return value of '{}' is marked '@nodiscard' and should not be ignored",
                        self.get(s).name
                    )
                },
            )
            }
        };

        self.diagnostics.push(Diagnostic {
            message,
            range: name_range_of_expr(expr).unwrap_or(range),
            severity: DiagnosticSeverity::Warning,
        });
    }

    fn join(&self, a: Env, b: Env) -> Env {
        if !a.reachable {
            return b;
        }
        if !b.reachable {
            return a;
        }
        let mut out = Env::new();
        let mut keys: Vec<&SymbolId> = a.narrowed.keys().collect();
        for k in b.narrowed.keys() {
            if !a.narrowed.contains_key(k) {
                keys.push(k);
            }
        }
        for k in keys {
            let declared = &self.get(*k).ty;
            let ta = a.narrowed.get(k).unwrap_or(declared);
            let tb = b.narrowed.get(k).unwrap_or(declared);
            out.narrowed.insert(*k, ta.merge(tb));
        }
        out
    }

    fn analyse_if(&mut self, env: &mut Env, s: &IfStatement) {
        let cond = s.condition();
        if let Some(c) = &cond {
            self.analyse_expr(env, c);
        }
        let mut then_env = env.clone();
        if let Some(c) = &cond {
            self.narrow(&mut then_env, c, true);
        }
        if let Some(st) = s.statement() {
            self.analyse_stmt(&mut then_env, &st);
        }
        let mut else_env = env.clone();
        if let Some(c) = &cond {
            self.narrow(&mut else_env, c, false);
        }
        if let Some(st) = s.else_branch().and_then(|b| b.statement()) {
            self.analyse_stmt(&mut else_env, &st);
        }
        *env = self.join(then_env, else_env);
    }

    // Todo
    fn is_const_true(expr: &Expr) -> bool {
        matches!(expr, Expr::Literal(l) if l.token()
                .is_none_or(|(kind, _)| kind == LiteralExpressionKind::True))
    }

    fn run_loop<F>(&mut self, env: &mut Env, range: Option<TextRange>, mut pass: F)
    where
        F: FnMut(&mut Analyser, &Env) -> LoopOutcome,
    {
        let entry = env.clone();
        let mut head = entry.clone();

        let Some(range) = range else {
            let out = pass(self, env);
            *env = out.exit;
            return;
        };

        for _ in 0..2 {
            let out = pass(self, &head);
            self.purge_range_bookkeeping(range);
            let next = self.join(entry.clone(), out.back_edge);
            if next == head {
                break;
            }
            head = next;
        }
        let out = pass(self, &head);
        *env = out.exit;
    }

    fn analyse_while(&mut self, env: &mut Env, s: &WhileStatement) {
        let cond = s.condition();
        let body = s.body();
        let const_true = cond.as_ref().is_some_and(Analyser::is_const_true);
        let range = body.as_ref().map(|b| b.syntax().text_range());

        if let Some(range) = range {
            self.enter_scope(range);
        }

        self.run_loop(env, range, |this, head| {
            let mut e = head.clone();
            if let Some(c) = &cond {
                this.analyse_expr(&mut e, c);
            }

            let mut body_env = e.clone();
            if let Some(c) = &cond {
                this.narrow(&mut body_env, c, true);
            }

            let LoopScope { breaks, continues } = body.as_ref().map_or_default(|b| {
                this.enter_loop_scope();
                this.analyse_stmt(&mut body_env, b);
                this.exit_loop_scope()
            });

            let mut back = body_env;
            for c in continues {
                back = this.join(back, c);
            }
            let mut exit = if const_true {
                Env::unreachable()
            } else {
                let mut x = e;
                if let Some(c) = &cond {
                    this.narrow(&mut x, c, false);
                }
                x
            };
            for b in breaks {
                exit = this.join(exit, b);
            }
            LoopOutcome {
                back_edge: back,
                exit,
            }
        });

        if body.is_some() {
            self.exit_scope();
        }
    }

    fn analyse_do_while(&mut self, env: &mut Env, s: &DoWhileStatement) {
        let cond = s.condition();
        let body = s.body();
        let const_true = cond.as_ref().is_some_and(Analyser::is_const_true);
        let range = body.as_ref().map(|b| b.syntax().text_range());

        if let Some(range) = range {
            self.enter_scope(range);
        }

        self.run_loop(env, range, |this, head| {
            let mut body_env = head.clone();
            let LoopScope { breaks, continues } = body.as_ref().map_or_default(|b| {
                this.enter_loop_scope();
                this.analyse_stmt(&mut body_env, b);
                this.exit_loop_scope()
            });

            for c in continues {
                body_env = this.join(body_env, c);
            }
            if let Some(c) = &cond {
                this.analyse_expr(&mut body_env, c);
            }
            let mut back = body_env.clone();
            if let Some(c) = &cond {
                this.narrow(&mut back, c, true);
            }
            let mut exit = if const_true {
                Env::unreachable()
            } else {
                let mut x = body_env;
                if let Some(c) = &cond {
                    this.narrow(&mut x, c, false);
                }
                x
            };
            for b in breaks {
                exit = this.join(exit, b);
            }
            LoopOutcome {
                back_edge: back,
                exit,
            }
        });

        if body.is_some() {
            self.exit_scope();
        }
    }

    fn analyse_foreach(&mut self, env: &mut Env, stmt: &ForEachStatement) {
        let body = stmt.body();
        let range = body.as_ref().map(|b| b.syntax().text_range());

        if let Some(range) = range {
            self.enter_scope(range);
        }

        let (key_type, value_type) = stmt
            .iterable()
            .and_then(|iterable| {
                let ty = self.analyse_expr(env, &iterable);
                self.iterable(env, &ty)
            })
            .unwrap_or_else(|| (Type::STRING.add_any(), Type::ANY));

        if let Some(key) = stmt.key()
            && let Some((name_range, name)) = get_name(&key)
        {
            let symbol = Symbol {
                name: name.clone(),
                name_range,
                node: SyntaxNodePtr::new(key.syntax()),
                kind: SymbolKind::Local(LocalKind::Variable),
                ty: key_type,
                description: None,
                flags: SymbolFlags::empty(),
            };

            let id = if let Some(doc) = key.doc() {
                let ty = TypeWithRange(symbol.ty.clone(), key.syntax().text_range());
                self.symbol_with_comment(
                    env,
                    symbol,
                    &doc,
                    TypeCheckContext::Variable,
                    Some(ty),
                    None,
                )
            } else {
                self.symbol(env, symbol)
            };

            if body.is_some() {
                insert_symbol(&mut self.current_scope().locals, name, id);
            }
        }

        if let Some(value) = stmt.value()
            && let Some((name_range, name)) = get_name(&value)
        {
            let symbol = Symbol {
                name: name.clone(),
                name_range,
                node: SyntaxNodePtr::new(value.syntax()),
                kind: SymbolKind::Local(LocalKind::Variable),
                ty: value_type,
                description: None,
                flags: SymbolFlags::empty(),
            };

            let id = if let Some(doc) = value.doc() {
                let ty = TypeWithRange(symbol.ty.clone(), value.syntax().text_range());
                self.symbol_with_comment(
                    env,
                    symbol,
                    &doc,
                    TypeCheckContext::Variable,
                    Some(ty),
                    None,
                )
            } else {
                self.symbol(env, symbol)
            };

            if body.is_some() {
                insert_symbol(&mut self.current_scope().locals, name, id);
            }
        }

        if let Some(body) = body {
            self.run_loop(env, range, |this, head| {
                let mut body_env = head.clone();
                this.enter_loop_scope();
                this.analyse_stmt(&mut body_env, &body);
                let LoopScope { breaks, continues } = this.exit_loop_scope();

                let mut back = body_env;
                for c in continues {
                    back = this.join(back, c);
                }
                let mut exit = head.clone();
                for b in breaks {
                    exit = this.join(exit, b);
                }
                LoopOutcome {
                    back_edge: back,
                    exit,
                }
            });

            self.exit_scope();
        }
    }

    fn analyse_for(&mut self, env: &mut Env, s: &ForStatement) {
        let mut range = s.syntax().text_range();
        self.enter_scope(range);
        if let Some(init) = s.initialiser() {
            match init.kind() {
                Some(ForInitialiserKind::LocalVariableDeclaration(d)) => {
                    self.analyse_local_statement(env, &d);
                }
                Some(ForInitialiserKind::LocalFunctionDeclaration(f)) => {
                    self.analyse_local_function(env, &f);
                }
                Some(ForInitialiserKind::Expression(e)) => {
                    self.analyse_expr(env, &e);
                }
                None => {}
            }
            // So it doesn't trigger purge_bookkeeping for the initialiser part
            range = TextRange::new(init.syntax().text_range().end(), range.end());
        }
        let cond = s.condition().and_then(|c| c.expression());
        let inc = s.increment().and_then(|c| c.expression());
        let body = s.body();
        let const_true = cond.as_ref().is_some_and(Analyser::is_const_true);

        self.run_loop(env, Some(range), |this, head| {
            let mut e = head.clone();
            if let Some(c) = &cond {
                this.analyse_expr(&mut e, c);
            }
            let mut body_env = e.clone();
            if let Some(c) = &cond {
                this.narrow(&mut body_env, c, true);
            }

            let LoopScope { breaks, continues } = body.as_ref().map_or_default(|b| {
                this.enter_loop_scope();
                this.analyse_stmt(&mut body_env, b);
                this.exit_loop_scope()
            });

            let mut back = body_env;
            for c in continues {
                back = this.join(back, c);
            }
            if let Some(i) = &inc {
                if back.reachable {
                    this.analyse_expr_inner::<true>(&mut back, i, None, None);
                } else {
                    this.analyse_expr_inner::<true>(&mut back.clone(), i, None, None);
                }
            }
            let mut exit = if const_true {
                Env::unreachable()
            } else {
                let mut x = e;
                if let Some(c) = &cond {
                    this.narrow(&mut x, c, false);
                }
                x
            };
            for b in breaks {
                exit = this.join(exit, b);
            }
            LoopOutcome {
                back_edge: back,
                exit,
            }
        });
        self.exit_scope();
    }

    fn analyse_switch(&mut self, env: &mut Env, s: &SwitchStatement) {
        let disc = s.discriminant();
        if let Some(d) = &disc {
            self.analyse_expr(env, d);
        }
        let entry = env.clone();
        self.enter_scope(s.syntax().text_range());
        self.enter_switch_scope();
        let mut fall = Env::unreachable();
        let mut has_default = false;

        for clause in s.clauses() {
            let mut e = entry.clone();
            let body;
            match &clause {
                SwitchClause::Case(c) => {
                    if let Some(t) = c.test() {
                        self.analyse_expr(&mut e, &t);
                        if let Some(d) = &disc {
                            self.narrow_equality(&mut e, d, &t, true);
                        }
                    }
                    body = c.body();
                }
                SwitchClause::Default(d) => {
                    has_default = true;
                    body = d.body();
                }
            }
            let mut e = self.join(e, fall);
            self.analyse_stmts(&mut e, body);
            fall = e;
        }

        self.exit_scope();
        let SwitchScope { breaks } = self.exit_switch_scope();

        let mut exit = fall;
        for b in breaks {
            exit = self.join(exit, b);
        }
        if !has_default {
            exit = self.join(exit, entry);
        }
        *env = exit;
    }

    fn analyse_try(&mut self, env: &mut Env, s: &TryStatement) {
        let pre = env.clone();

        let TryScope {
            throws,
            exception_ty,
        } = s.body().map_or_default(|b| {
            self.enter_try_scope();
            self.enter_scope(b.syntax().text_range());
            self.analyse_stmt(env, &b);
            self.exit_scope();
            self.exit_try_scope()
        });

        let Some(cc) = s.catch_clause() else {
            return;
        };

        let body = cc.body();
        if let Some(body) = &body {
            self.enter_scope(body.syntax().text_range());
        }

        if let Some(binding) = cc.binding()
            && let Some((name_range, name)) = get_name(&binding)
        {
            let symbol = Symbol {
                name: name.clone(),
                name_range,
                node: SyntaxNodePtr::new(binding.syntax()),
                kind: SymbolKind::Local(LocalKind::Exception),
                ty: exception_ty.clone(),
                description: None,
                flags: SymbolFlags::empty(),
            };

            let id = if let Some(doc) = binding.doc() {
                let ty = TypeWithRange(exception_ty, binding.syntax().text_range());
                self.symbol_with_comment(
                    env,
                    symbol,
                    &doc,
                    TypeCheckContext::Variable,
                    Some(ty),
                    None,
                )
            } else {
                self.symbol(env, symbol)
            };

            if body.is_some() {
                insert_symbol(&mut self.current_scope().locals, name, id);
            }
        }

        for t in throws {
            *env = self.join(env.clone(), t);
        }

        if let Some(body) = body {
            let mut catch_env = self.join(pre, env.clone());
            self.analyse_stmt(&mut catch_env, &body);
            self.exit_scope();
            *env = self.join(env.clone(), catch_env);
        }
    }

    fn analyse_return(&mut self, env: &mut Env, stmt: &ReturnStatement) {
        let value = stmt.value().map_or_else(
            || TypeWithRange(Type::NULL, stmt.syntax().text_range()),
            |v| {
                let value = self.analyse_expr(env, &v);
                if matches!(v, Expr::This(_)) {
                    TypeWithRange(Type::THIS, value.1)
                } else {
                    value
                }
            },
        );

        env.reachable = false;

        let Some(function) = self.current_function() else {
            if stmt.value().is_some() {
                self.diagnostics.push(Diagnostic {
                    message: "Value returned by the source file execution scope cannot be received in any way".to_owned(),
                    range: stmt.syntax().text_range(),
                    severity: DiagnosticSeverity::Warning,
                });
            }
            return;
        };

        // if self.arena[function].back.is_unresolved() {
        //     self.arena[function].back = FunctionBack::Return(value.0);
        //     return;
        // }
        let is_explicit = self
            .imp(function)
            .flags
            .intersects(FunctionFlags::RETURN_EXPLICIT);

        match self.arena[function].back.clone() {
            FunctionBack::Return(ret) => {
                let new = self.update_type(&ret, is_explicit, &value, TypeCheckContext::Return);

                self.arena[function].back = FunctionBack::Return(new);
            }
            FunctionBack::Generator(idx) => {
                let new = self.update_type(
                    &self.arena[idx].returning.clone(),
                    is_explicit,
                    &value,
                    TypeCheckContext::Yield,
                );

                self.arena[idx].returning = new;
            }
        }
    }

    fn analyse_yield(&mut self, env: &mut Env, stmt: &YieldStatement) {
        let Some(function) = self.current_function() else {
            self.diagnostics.push(Diagnostic {
                message: "Yielding outside of the function renders the file non-functional"
                    .to_owned(),
                range: stmt.syntax().text_range(),
                severity: DiagnosticSeverity::Error,
            });
            if let Some(value) = stmt.value() {
                self.analyse_expr(env, &value);
            }
            return;
        };

        let idx = match self.arena[function].back.clone() {
            FunctionBack::Return(ty) => {
                let gen_idx = self.arena.alloc(GeneratorData {
                    returning: ty,
                    yielding: Type::Never,
                });

                self.arena[function].back = FunctionBack::Generator(gen_idx);
                gen_idx
            }
            FunctionBack::Generator(idx) => idx,
        };

        let value = stmt.value().map_or_else(
            || TypeWithRange(Type::NULL, stmt.syntax().text_range()),
            |v| {
                let value = self.analyse_expr(env, &v);
                if matches!(v, Expr::This(_)) {
                    TypeWithRange(Type::THIS, value.1)
                } else {
                    value
                }
            },
        );

        let is_explicit = self
            .imp(function)
            .flags
            .intersects(FunctionFlags::YIELD_EXPLICIT);

        let new = self.update_type(
            &self.arena[idx].yielding.clone(),
            is_explicit,
            &value,
            TypeCheckContext::Yield,
        );

        self.arena[idx].yielding = new;
    }

    fn analyse_continue(&mut self, env: &mut Env, stmt: &ContinueStatement) {
        let target = self
            .special_scopes
            .iter_mut()
            .rev() // innermost first
            .find_map(|scope| match scope {
                SpecialScope::Loop(LoopScope { continues, .. }) => Some(continues),
                _ => None,
            });

        match target {
            Some(continues) => continues.push(env.clone()),
            None => self.diagnostics.push(Diagnostic {
                message: "'continue' has to be in a loop block".to_owned(),
                range: stmt.syntax().text_range(),
                ..Default::default()
            }),
        }

        env.reachable = false;
    }

    fn analyse_break(&mut self, env: &mut Env, stmt: &BreakStatement) {
        let target = self
            .special_scopes
            .iter_mut()
            .rev() // innermost first
            .find_map(|scope| match scope {
                SpecialScope::Loop(LoopScope { breaks, .. })
                | SpecialScope::Switch(SwitchScope { breaks, .. }) => Some(breaks),
                SpecialScope::Try(_) => None,
            });

        match target {
            Some(breaks) => breaks.push(env.clone()),
            None => self.diagnostics.push(Diagnostic {
                message: "'break' has to be in a loop or 'switch' block".to_owned(),
                range: stmt.syntax().text_range(),
                ..Default::default()
            }),
        }

        env.reachable = false;
    }

    fn analyse_throw(&mut self, env: &mut Env, stmt: &ThrowStatement) {
        // mark current function as exception throwing
        let value = stmt
            .value()
            .map_or(Type::ANY, |v| self.analyse_expr(env, &v).0);

        self.add_new_throw::<true>(env, TypeWithRange(value, stmt.syntax().text_range()));

        env.reachable = false;
    }

    fn analyse_expr(&mut self, env: &mut Env, expr: &Expr) -> TypeWithRange {
        self.analyse_expr_inner::<false>(env, expr, None, None)
    }

    fn analyse_expr_inner<const IS_STATEMENT: bool>(
        &mut self,
        env: &mut Env,
        expr: &Expr,
        this: Option<Type>,
        suggestion: Option<SymbolId>,
    ) -> TypeWithRange {
        let function_suggestion = || suggestion.and_then(|s| self.get(s).ty.to_function().ok());

        let ty = match expr {
            Expr::Literal(expr) => self.literal_expression(expr),
            Expr::TableLiteral(expr) => self.analyse_table(env, expr),
            Expr::Class(expr) => self.analyse_class_expression(env, expr),
            Expr::ArrayLiteral(expr) => self.array_literal_expression(env, expr),
            Expr::Name(expr) => self.analyse_name(env, expr),
            Expr::This(expr) => self.this_expression(expr),
            Expr::RootAccess(expr) => self.analyse_root_access(env, expr),
            Expr::Base(expr) => self.base_expression(expr),
            Expr::MemberAccess(expr) => self.analyse_member_access(env, expr),
            Expr::ElementAccess(expr) => self.analyse_element_access(env, expr),
            Expr::Call(expr) => {
                let ty = self.analyse_call(env, expr);
                if IS_STATEMENT && let Some(callee) = expr.callee().and_then(|c| c.expression()) {
                    self.check_no_discard(&callee);
                }
                ty
            }
            Expr::Clone(expr) => self.analyse_clone(env, expr),
            Expr::Binary(expr) => self.analyse_binary::<IS_STATEMENT>(env, expr),
            Expr::Conditional(expr) => self.analyse_conditional(env, expr),
            Expr::PrefixUnary(expr) => self.prefix_unary_expression(env, expr),
            Expr::PrefixUpdate(expr) => self.prefix_update_expression::<IS_STATEMENT>(env, expr),
            Expr::PostfixUpdate(expr) => self.postfix_update_expression::<IS_STATEMENT>(env, expr),
            Expr::Delete(expr) => self.analyse_delete(env, expr),
            Expr::TypeOf(expr) => self.analyse_type_of(env, expr),
            Expr::Resume(expr) => self.analyse_resume(env, expr),
            Expr::RawCall(expr) => self.analyse_raw_call(env, expr),
            Expr::File(_) => Type::STRING,
            Expr::Line(_) => Type::INTEGER,
            Expr::Parenthesised(expr) => {
                self.analyse_parenthesised::<IS_STATEMENT>(env, expr, this, suggestion)
            }
            Expr::Function(expr) => {
                self.function_expression_with_expected(env, expr, this, function_suggestion())
            }
            Expr::Lambda(expr) => {
                self.lambda_expression_with_expected(env, expr, this, function_suggestion())
            }
        };

        let ty = TypeWithRange(ty, expr.syntax().text_range());
        if let Some(suggestion) = suggestion {
            self.check_type(
                &self.get(suggestion).ty.clone(),
                &ty,
                TypeCheckContext::Suggestion,
            );
        }

        self.range_to_type.insert(ty.1, ty.0.clone());

        ty
    }

    fn integer_literal(
        &mut self,
        expr: &LiteralExpression,
        kind_name: &str,   // "Integer" / "Octal" / "Hex"
        signed_text: &str, // as written, with '-' if present
        parse_text: &str,  // digits only, with '-' if present
        radix: u32,
    ) -> Type {
        if let Ok(value) = i64::from_str_radix(parse_text, radix) {
            if i32::try_from(value).is_err() {
                #[allow(clippy::cast_possible_truncation)]
                let wrapped = value as i32;
                self.diagnostics.push(Diagnostic {
                    message: format!(
                        "{kind_name} literal '{signed_text}' overflows a 32-bit integer \
                        and will become {wrapped} (as a 64-bit integer it is {value})"
                    ),
                    range: expr.syntax().text_range(),
                    severity: DiagnosticSeverity::Warning,
                });
            }
            Type::Primitive(Primitive::Integer(IntValue::new(value)))
        } else {
            // Doesn't even fit in i64
            self.diagnostics.push(Diagnostic {
                message: format!(
                    "{kind_name} literal '{signed_text}' is out of range for a 64-bit integer"
                ),
                range: expr.syntax().text_range(),
                severity: DiagnosticSeverity::Warning,
            });

            Type::Primitive(Primitive::Integer(IntValue::UNKNOWN))
        }
    }

    fn literal_expression(&mut self, expr: &LiteralExpression) -> Type {
        let Some((kind, token)) = expr.token() else {
            return Type::ANY;
        };
        let is_negative = expr.minus().is_some();

        match kind {
            LiteralExpressionKind::DecimalInteger => {
                let text = token.text();

                if text.starts_with('0') && text.len() > 1 {
                    let start = token.text_range().start();
                    self.diagnostics.push(Diagnostic {
                        message: "Leading '0' can be removed".to_owned(),
                        range: TextRange::new(start, start + TextSize::new(1)),
                        severity: DiagnosticSeverity::Information,
                    });
                }

                let signed_text = if is_negative {
                    format!("-{text}")
                } else {
                    text.to_owned()
                };
                self.integer_literal(expr, "Integer", &signed_text, &signed_text, 10)
            }
            LiteralExpressionKind::OctalInteger => {
                let text = token.text();
                let (signed_text, parse_text) = if is_negative {
                    (format!("-{text}"), format!("-{}", &text[1..]))
                } else {
                    (text.to_owned(), text[1..].to_owned())
                };

                self.integer_literal(expr, "Octal", &signed_text, &parse_text, 8)
            }
            LiteralExpressionKind::HexInteger => {
                let text = token.text();
                let (signed_text, parse_text) = if is_negative {
                    (format!("-{text}"), format!("-{}", &text[2..]))
                } else {
                    (text.to_owned(), text[2..].to_owned())
                };

                self.integer_literal(expr, "Hex", &signed_text, &parse_text, 16)
            }
            LiteralExpressionKind::Character => {
                let text = token.text();
                let inner = text.strip_prefix('\'').unwrap_or(text);
                let inner = if inner.ends_with("\\'") {
                    inner
                } else {
                    inner.strip_suffix('\'').unwrap_or(inner)
                };

                let value = if inner.starts_with('\\') {
                    match inner.chars().nth(1) {
                        // \x is the only escape that names a raw byte rather than a codepoint,
                        // so it's the only one allowed to wrap 0x80-0xFF into a negative i8
                        Some('x') => {
                            let hex = &inner[2..];
                            #[allow(clippy::cast_possible_wrap)]
                            let wrapped =
                                u8::from_str_radix(hex, 16).ok().map(|b| i64::from(b as i8));
                            wrapped.unwrap_or(0)
                        }
                        Some('u' | 'U') => {
                            let hex = &inner[2..];
                            u32::from_str_radix(hex, 16).ok().map_or(0, i64::from)
                        }
                        Some('t') => i64::from(b'\t'),
                        Some('a') => 0x07,
                        Some('b') => 0x08,
                        Some('n') => i64::from(b'\n'),
                        Some('r') => i64::from(b'\r'),
                        Some('v') => 0x0b,
                        Some('f') => 0x0c,
                        Some('0') | None => 0,
                        Some('\\') => i64::from(b'\\'),
                        Some('"') => i64::from(b'"'),
                        Some('\'') => i64::from(b'\''),
                        Some(other) => {
                            self.diagnostics.push(Diagnostic {
                                message: format!("Unknown escape sequence '\\{other}'"),
                                range: token.text_range(),
                                severity: DiagnosticSeverity::Warning,
                            });
                            0
                        }
                    }
                } else {
                    let ch = inner.chars().next();
                    ch.and_then(|c| u8::try_from(c).ok()).map_or(0, i64::from)
                };

                Type::Primitive(Primitive::Integer(IntValue::new(value)))
            }
            LiteralExpressionKind::Float => {
                let text = token.text();
                let signed_text = if is_negative {
                    format!("-{text}")
                } else {
                    text.to_owned()
                };

                let value = signed_text.parse::<f64>().unwrap_or(0.0);

                #[allow(clippy::cast_possible_truncation)]
                if value.is_finite() && (value as f32).is_infinite() {
                    self.diagnostics.push(Diagnostic {
                        message: format!(
                            "Float literal '{signed_text}' overflows a 32-bit float and will become infinity"
                        ),
                        range: expr.syntax().text_range(),
                        severity: DiagnosticSeverity::Warning,
                    });
                }

                Type::Primitive(Primitive::Float(FloatValue::new(value)))
            }
            LiteralExpressionKind::String => {
                let string = self.string(&(StringNameKind::Normal, token));

                Type::Primitive(Primitive::String {
                    kind: StringKind::Arbitrary,
                    literal: Some(string),
                })
            }
            LiteralExpressionKind::VerbatimString => {
                let string = self.string(&(StringNameKind::Verbatim, token));

                Type::Primitive(Primitive::String {
                    kind: StringKind::Arbitrary,
                    literal: Some(string),
                })
            }
            LiteralExpressionKind::Null => Type::NULL,
            LiteralExpressionKind::True => Type::Primitive(Primitive::Bool(Some(true))),
            LiteralExpressionKind::False => Type::Primitive(Primitive::Bool(Some(false))),
        }
    }

    fn analyse_table(&mut self, env: &mut Env, expr: &TableLiteralExpression) -> Type {
        let table = TableId::new(self.file, self.arena.alloc(TableData::default()));

        for member in expr.members() {
            self.analyse_table_member(env, table.idx(), &member);
        }

        Type::Primitive(Primitive::Table(Some(table)))
    }

    fn analyse_class_expression(&mut self, env: &mut Env, expr: &ClassExpression) -> Type {
        let class = self.class(env, expr);

        for member in expr.members() {
            self.analyse_class_member(env, class.idx(), &member);
        }

        Type::Primitive(Primitive::Class(Some(class)))
    }

    fn array_literal_expression(&mut self, env: &mut Env, expr: &ArrayLiteralExpression) -> Type {
        let mut types: Vec<_> = expr
            .elements()
            .map(|element| self.analyse_expr(env, &element).0)
            .collect();

        let Some(mut ty) = types.pop() else {
            return Type::ARRAY;
        };

        for next_type in types {
            ty = ty.merge(&next_type);
        }

        Type::Primitive(Primitive::Array(Some(self.array(ty))))
    }

    fn symbol_value(&self, env: &Env, id: SymbolId) -> Type {
        env.narrowed
            .get(&id)
            .cloned()
            .unwrap_or_else(|| self.get(id).ty.clone())
    }

    fn analyse_name(&mut self, env: &Env, expr: &Name) -> Type {
        let Some(ident) = expr.identifier() else {
            return Type::ANY;
        };

        let text = ident.text();

        let offset = expr.syntax().text_range().end();
        let Some(id) = self.resolve_name(text, offset) else {
            return Type::ANY;
        };

        self.new_reference(ReferenceType::Read, ident.text_range(), id);
        let ty = self.symbol_value(env, id);
        if matches!(ty, Type::Enum(_))
            && expr
                .syntax()
                .parent()
                .is_some_and(|p| !ast::MemberAccessExpression::can_cast(p.kind()))
        {
            self.diagnostics.push(Diagnostic {
                message: "'enum' can only appear in property access expression".to_owned(),
                range: expr.syntax().text_range(),
                ..Default::default()
            });
        }
        ty
    }

    fn this_expression(&self, _expr: &ThisExpression) -> Type {
        self.current_this()
    }

    fn analyse_root_access(&mut self, env: &Env, expr: &RootAccessExpression) -> Type {
        let Some((name_range, name)) = get_name(expr) else {
            return Type::ANY;
        };

        let offset = expr.syntax().text_range().end();

        let Some(&id) = self
            .members_of_table(
                self.root_table(),
                FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                ImportMembers::Root,
                false,
            )
            .get(&name)
        else {
            return Type::ANY;
        };

        self.new_reference(ReferenceType::Read, name_range, id);
        self.symbol_value(env, id)
    }

    fn base_expression(&mut self, expr: &BaseExpression) -> Type {
        if let Ok(id) = self
            .current_this()
            .to_class()
            .or_else(|_| self.current_this().to_instance())
        {
            match self.get(id).inherits {
                Inherits::Yes(inherits) => Type::Primitive(Primitive::Class(Some(inherits))),
                Inherits::YesButUnknown => Type::ANY,
                Inherits::No => {
                    self.diagnostics.push(Diagnostic {
                        message: "Accessing 'base' in a class that doesn't have a superclass"
                            .to_owned(),
                        range: expr.syntax().text_range(),
                        severity: DiagnosticSeverity::Warning,
                    });
                    Type::NULL
                }
            }
        } else {
            self.diagnostics.push(Diagnostic {
                message: "Accessing 'base' inside non-class execution scope".to_owned(),
                range: expr.syntax().text_range(),
                severity: DiagnosticSeverity::Warning,
            });
            Type::NULL
        }
    }

    fn analyse_member_access(&mut self, env: &mut Env, expr: &MemberAccessExpression) -> Type {
        let Some(obj) = expr.object() else {
            return Type::ANY;
        };
        let ot = self.analyse_expr(env, &obj).0;
        let Some((name_range, name)) = expr.member_part().and_then(|m| get_name(&m)) else {
            return Type::ANY;
        };

        let offset = expr.syntax().text_range().end();

        let Some(&id) = self
            .members_of_type(
                &ot,
                FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                false,
            )
            .get(&name)
        else {
            self.no_member_error(&ot, &name, expr.syntax().text_range());
            return Type::ANY;
        };
        self.new_reference(ReferenceType::Read, name_range, id);
        self.symbol_value(env, id)
    }

    fn analyse_element_access(&mut self, env: &mut Env, expr: &ElementAccessExpression) -> Type {
        let Some(obj) = expr.object() else {
            return Type::ANY;
        };

        let ot = self.analyse_expr(env, &obj).0;
        let Some(index) = expr.index().and_then(|i| i.expression()) else {
            return Type::ANY;
        };

        let index_type = self.analyse_expr(env, &index).0;

        match index_type {
            Type::Primitive(Primitive::String {
                literal: Some(id), ..
            }) => {
                let string = self.get(id);
                let text = string.text.clone();

                let name_range = matches!(index, Expr::Literal(_)).then_some(string.unquoted_range);

                let offset = expr.syntax().text_range().end();

                let Some(&id) = self
                    .members_of_type(
                        &ot,
                        FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                        false,
                    )
                    .get(&text)
                else {
                    self.no_member_error(&ot, &text, expr.syntax().text_range());
                    return Type::ANY;
                };

                if let Some(range) = name_range {
                    self.new_reference(ReferenceType::Read, range, id);
                }
                self.symbol_value(env, id)
            }
            ty => {
                let index_flags = ty.type_flags();
                if index_flags.intersects(TypeFlags::STRING) {
                    return Type::ANY;
                }

                match ot.to_array() {
                    Ok(id) => {
                        if index_flags.intersects(TypeFlags::NUMBER) {
                            return self.get(id).kind.clone();
                        }

                        if index_flags.intersects(TypeFlags::ANY) {
                            return self.get(id).kind.add_any();
                        }
                    }
                    Err(ToPrimitiveError::NotSpecific) => {
                        if index_flags.intersects(TypeFlags::NUMBER_OR_ANY) {
                            return Type::ANY;
                        }
                    }
                    Err(ToPrimitiveError::WrongTypeWithAny | ToPrimitiveError::WrongType) => {
                        if ot.type_flags().intersects(TypeFlags::STRING) {
                            if index_flags.intersects(TypeFlags::NUMBER) {
                                return Type::INTEGER;
                            }

                            if index_flags.intersects(TypeFlags::ANY) {
                                return Type::INTEGER.add_any();
                            }
                        } else if index_flags.intersects(TypeFlags::ANY) {
                            return Type::ANY;
                        }
                    }
                }

                if !ot.type_flags().intersects(TypeFlags::HAS_MEMBERS_OR_ANY) {
                    // All ANY indices are handled in the match statement above
                    self.diagnostics.push(Diagnostic {
                        message: format!(
                            "Trying to index into '{}' using '{}'",
                            self.type_to_str(&ot, TypeFormatFlags::empty()),
                            self.type_to_str(&ty, TypeFormatFlags::empty())
                        ),
                        range: index.syntax().text_range(),
                        severity: DiagnosticSeverity::Error,
                    });
                }

                Type::ANY
            }
        }
    }

    fn special_context(&self, expr: &CallExpression) -> Option<Type> {
        match expr.callee()?.expression()? {
            Expr::MemberAccess(expr) => {
                let object = expr.object()?;
                self.type_at(object.syntax().text_range())
            }
            Expr::ElementAccess(expr) => {
                let object = expr.object()?;
                self.type_at(object.syntax().text_range())
            }
            Expr::RootAccess(_) => Some(Type::Primitive(Primitive::Table(Some(self.root_table())))),
            _ => None,
        }
    }

    fn analyse_expr_as_argument(
        &mut self,
        env: &mut Env,
        expr: &Expr,
        callee: FunctionId,
        arg_index: usize,
    ) -> TypeWithRange {
        let Some(&param_id) = self.get(callee).params.get(arg_index) else {
            return self.analyse_expr(env, expr);
        };

        let symbol = self.get(param_id);
        if !symbol.flags.intersects(SymbolFlags::TYPE_EXPLICIT) {
            return self.analyse_expr(env, expr);
        }

        let expected = symbol.ty.clone();
        let Ok(sig) = expected.to_function() else {
            return self.analyse_expr(env, expr);
        };

        let kind = match expr {
            Expr::Function(fexpr) => {
                self.function_expression_with_expected(env, fexpr, None, Some(sig))
            }
            Expr::Lambda(lexpr) => {
                self.lambda_expression_with_expected(env, lexpr, None, Some(sig))
            }
            _ => return self.analyse_expr(env, expr),
        };

        let range = expr.syntax().text_range();
        self.range_to_type.insert(range, kind.clone());

        TypeWithRange(kind, range)
    }

    fn analyse_call(&mut self, env: &mut Env, expr: &CallExpression) -> Type {
        let Some(callee) = expr.callee().and_then(|c| c.expression()) else {
            return Type::ANY;
        };

        let obj = self.analyse_expr(env, &callee);
        let arguments: Vec<TypeWithRange> = if let Ok(callee_id) = obj.0.to_function() {
            if let Some(range) = self.metadata_range(callee_id) {
                self.ensure_function_doc(env, range, obj.1.end());
            }

            expr.arguments()
                .enumerate()
                .map(|(i, arg)| self.analyse_expr_as_argument(env, &arg, callee_id, i))
                .collect()
        } else {
            expr.arguments()
                .map(|arg| self.analyse_expr(env, &arg))
                .collect()
        };

        let context = self
            .special_context(expr)
            .unwrap_or_else(|| self.current_this());

        self.callable(env, &context, &obj, &arguments)
            .unwrap_or(Type::ANY)
    }

    fn analyse_clone(&mut self, env: &mut Env, expr: &CloneExpression) -> Type {
        let Some(operand) = expr.operand() else {
            return Type::ANY;
        };

        self.analyse_expr(env, &operand).0
    }

    fn extract_lhs_and_rhs(
        &mut self,
        env: &mut Env,
        expr: &BinaryExpression,
    ) -> (Option<TypeWithRange>, Option<TypeWithRange>) {
        let right = expr.rhs().map(|r| self.analyse_expr(env, &r));
        let left = expr.lhs().map(|l| self.analyse_expr(env, &l));
        (left, right)
    }

    #[allow(clippy::too_many_lines)]
    fn assignment_lhs(&mut self, env: &mut Env, expr: &Expr) -> AssignmentLeftHandSide {
        match expr {
            Expr::Name(expr) => {
                let Some(name_token) = expr.identifier() else {
                    return AssignmentLeftHandSide::Invalid(Type::ANY);
                };

                let expr_range = expr.syntax().text_range();
                let offset = expr_range.end();
                let name = name_token.text();

                // (that's what makes reassigning them at container precedence illegal -
                // see the "Cannot create a new slot..." diagnostic elsewhere).
                let found = self
                    .local_members(offset)
                    .get(name)
                    .map(|&id| (id, None))
                    .or_else(|| {
                        self.members_of_table(
                            self.const_table(),
                            FindSymbol::OnlyBefore(offset),
                            ImportMembers::Const,
                            false,
                        )
                        .get(name)
                        .map(|&id| (id, None))
                    })
                    .or_else(|| {
                        self.members_of_type(
                            &self.current_this(),
                            FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                            false,
                        )
                        .get(name)
                        .map(|&id| (id, Some(self.current_this())))
                    })
                    .or_else(|| {
                        self.members_of_table(
                            self.root_table(),
                            FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                            ImportMembers::Root,
                            false,
                        )
                        .get(name)
                        .map(|&id| {
                            (
                                id,
                                Some(Type::Primitive(Primitive::Table(Some(self.root_table())))),
                            )
                        })
                    });

                if let Some((symbol_id, parent)) = found {
                    self.range_to_type
                        .insert(expr_range, self.symbol_value(env, symbol_id));
                    return AssignmentLeftHandSide::Exists {
                        parent,
                        symbol_id,
                        name_range: expr_range,
                        expr_range,
                    };
                }

                AssignmentLeftHandSide::CanCreate {
                    parent: self.current_this(),
                    new_key: name_token.text().into(),
                    name_range: expr_range,
                    expr_range,
                }
            }
            Expr::MemberAccess(expr) => {
                let Some(obj) = expr.object() else {
                    return AssignmentLeftHandSide::Invalid(Type::ANY);
                };

                let ty = self.analyse_expr(env, &obj).0;
                let Some((name_range, name)) = expr.member_part().and_then(|m| get_name(&m)) else {
                    return AssignmentLeftHandSide::Invalid(Type::ANY);
                };

                let expr_range = expr.syntax().text_range();
                let offset = expr_range.end();

                self.members_of_type(
                    &ty,
                    FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                    false,
                )
                .get(&name)
                .map_or_else(
                    || AssignmentLeftHandSide::CanCreate {
                        parent: ty.clone(),
                        new_key: name,
                        name_range,
                        expr_range,
                    },
                    |&symbol_id| {
                        self.range_to_type
                            .insert(expr_range, self.symbol_value(env, symbol_id));
                        AssignmentLeftHandSide::Exists {
                            parent: Some(ty.clone()),
                            symbol_id,
                            name_range,
                            expr_range,
                        }
                    },
                )
            }
            Expr::ElementAccess(expr) => {
                let Some(obj) = expr.object() else {
                    return AssignmentLeftHandSide::Invalid(Type::ANY);
                };

                let obj = self.analyse_expr(env, &obj).0;
                let Some(index) = expr.index().and_then(|i| i.expression()) else {
                    return AssignmentLeftHandSide::Invalid(Type::ANY);
                };

                let expr_range = expr.syntax().text_range();
                let kind = self.analyse_expr(env, &index).0;
                if !matches!(index, Expr::Literal(_)) {
                    return AssignmentLeftHandSide::Invalid(obj);
                }

                let Type::Primitive(Primitive::String {
                    literal: Some(id), ..
                }) = kind
                else {
                    return AssignmentLeftHandSide::NonStringName {
                        parent: obj,
                        name: TypeWithRange(kind, index.syntax().text_range()),
                        expr_range,
                    };
                };

                let string = self.get(id);
                let text = string.text.clone();
                let name_range = string.unquoted_range;
                let offset = expr_range.end();

                self.members_of_type(
                    &obj,
                    FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                    false,
                )
                .get(&text)
                .map_or_else(
                    || AssignmentLeftHandSide::CanCreate {
                        parent: obj.clone(),
                        new_key: text,
                        name_range,
                        expr_range,
                    },
                    |&symbol_id| {
                        self.range_to_type
                            .insert(expr_range, self.symbol_value(env, symbol_id));
                        AssignmentLeftHandSide::Exists {
                            parent: Some(obj.clone()),
                            symbol_id,
                            name_range,
                            expr_range,
                        }
                    },
                )
            }
            Expr::RootAccess(expr) => {
                let Some((name_range, name)) = get_name(expr) else {
                    return AssignmentLeftHandSide::Invalid(Type::ANY);
                };

                let expr_range = expr.syntax().text_range();
                let offset = expr_range.end();

                let root = self.root_table();
                self.members_of_table(
                    root,
                    FindSymbol::BeforeIfInExecutionRange(offset, self.scope),
                    ImportMembers::Root,
                    false,
                )
                .get(&name)
                .map_or_else(
                    || AssignmentLeftHandSide::CanCreate {
                        parent: Type::Primitive(Primitive::Table(Some(root))),
                        new_key: name,
                        name_range,
                        expr_range,
                    },
                    |&symbol_id| {
                        self.range_to_type
                            .insert(expr_range, self.symbol_value(env, symbol_id));
                        AssignmentLeftHandSide::Exists {
                            parent: Some(Type::Primitive(Primitive::Table(Some(root)))),
                            symbol_id,
                            name_range,
                            expr_range,
                        }
                    },
                )
            }
            _ => {
                let ty = self.analyse_expr(env, expr).0;
                AssignmentLeftHandSide::Invalid(ty)
            }
        }
    }

    fn analyse_binary<const IS_STATEMENT: bool>(
        &mut self,
        env: &mut Env,
        expr: &BinaryExpression,
    ) -> Type {
        let Some((operator, _)) = expr.operator() else {
            return Type::ANY;
        };
        match operator {
            BinaryOperator::NewSlot => self.new_slot_operator(env, expr),
            BinaryOperator::Assign => self.assign_operator(env, expr),
            BinaryOperator::Comma => self.comma_operator(env, expr),
            BinaryOperator::In => self.in_operator(env, expr),
            BinaryOperator::InstanceOf => self.instance_of_operator(env, expr),
            BinaryOperator::Equals | BinaryOperator::NotEquals => self.equality_operator(env, expr),
            BinaryOperator::Less
            | BinaryOperator::LessEqual
            | BinaryOperator::Greater
            | BinaryOperator::GreaterEqual
            | BinaryOperator::ThreeWay => {
                self.comparison_operator(env, expr);

                if operator == BinaryOperator::ThreeWay {
                    Type::INTEGER
                } else {
                    Type::BOOL
                }
            }
            BinaryOperator::BitwiseAnd
            | BinaryOperator::BitwiseOr
            | BinaryOperator::BitwiseXor
            | BinaryOperator::LeftShift
            | BinaryOperator::RightShift
            | BinaryOperator::UnsignedRightShift => self.bitwise_operator(env, expr),

            BinaryOperator::LogicalAnd | BinaryOperator::LogicalOr => {
                self.logical_operator(env, expr)
            }

            BinaryOperator::Add
            | BinaryOperator::Subtract
            | BinaryOperator::Multiply
            | BinaryOperator::Divide
            | BinaryOperator::Modulo => self.arithmetic_operator(env, expr, operator),

            BinaryOperator::AddAssign
            | BinaryOperator::SubtractAssign
            | BinaryOperator::MultiplyAssign
            | BinaryOperator::DivideAssign
            | BinaryOperator::ModuloAssign => {
                let right = expr.rhs().map(|r| self.analyse_expr(env, &r));
                let left = expr.lhs().map(|l| self.assignment_lhs(env, &l));

                self.arithmetic_assign_operator::<IS_STATEMENT>(
                    env,
                    left,
                    right.unwrap_or_else(|| TypeWithRange(Type::ANY, expr.syntax().text_range())),
                    operator,
                )
            }
        }
    }

    // Also used by class statement
    fn symbol_from_expr<const IS_CLASS: bool, T: HasDoc>(
        &mut self,
        env: &mut Env,
        expr: &T,
        name: AssignmentLeftHandSide,
        value: TypeWithRange,
    ) {
        match name {
            AssignmentLeftHandSide::CanCreate {
                parent,
                name_range,
                new_key,
                expr_range,
            } => {
                let (operand, arguments) =
                    to_operand_and_arguments(parent, expr_range, name_range, value.clone());

                let result = self.new_slot(env, &operand, &arguments);
                if matches!(result, NewSlotResult::NotAllowed) {
                    return;
                }

                let ty = if IS_CLASS {
                    value.0.clone()
                } else {
                    value.0.add_any()
                };

                let symbol = Symbol {
                    name: new_key.clone(),
                    name_range,
                    node: SyntaxNodePtr::new(expr.syntax()),
                    kind: SymbolKind::Property {
                        show_inlay_hint: !IS_CLASS,
                    },
                    ty,
                    description: None,
                    flags: SymbolFlags::empty(),
                };

                let id = if let Some(doc) = expr.doc() {
                    self.symbol_with_comment(
                        env,
                        symbol,
                        &doc,
                        TypeCheckContext::Variable,
                        Some(value),
                        None,
                    )
                } else {
                    self.symbol(env, symbol)
                };

                self.range_to_type
                    .insert(expr_range, self.symbol_value(env, id));

                if let NewSlotResult::CanAdd(ty) = result {
                    self.add_member_to_type(&ty, &new_key, id);
                }
            }
            AssignmentLeftHandSide::Exists {
                parent,
                symbol_id,
                name_range,
                expr_range,
            } => {
                if let Some(parent) = parent {
                    // Problematic: when we have something like
                    // ::a <- 1
                    // a <- 1
                    // The `parent` for the second assignment becomes the root which means that the code
                    // below will add the symbol to the root table instead of adding it to the current
                    // `this`, we also can't just map the root to `this` since it doesn't consider
                    // ::a <- 1
                    // ::a <- 1
                    // Where both symbols should go to the root
                    // to solve this we check if name_range == range which distinguishes plain name
                    // expressions from other expressions
                    let parent = if name_range == expr_range {
                        self.current_this()
                    } else {
                        parent
                    };

                    let (operand, arguments) =
                        to_operand_and_arguments(parent, expr_range, name_range, value.clone());

                    let result = self.new_slot(env, &operand, &arguments);
                    if matches!(result, NewSlotResult::NotAllowed) {
                        return;
                    }

                    let name = self.get(symbol_id).name.clone();
                    let ty = if IS_CLASS {
                        value.0.clone()
                    } else {
                        value.0.add_any()
                    };

                    let symbol = Symbol {
                        name: name.clone(),
                        name_range,
                        node: SyntaxNodePtr::new(expr.syntax()),
                        kind: SymbolKind::Property {
                            show_inlay_hint: !IS_CLASS,
                        },
                        ty,
                        description: None,
                        flags: SymbolFlags::empty(),
                    };

                    let id = if let Some(doc) = expr.doc() {
                        self.symbol_with_comment(
                            env,
                            symbol,
                            &doc,
                            TypeCheckContext::Variable,
                            Some(value),
                            None,
                        )
                    } else {
                        self.symbol(env, symbol)
                    };

                    self.range_to_type
                        .insert(expr_range, self.symbol_value(env, id));

                    if let NewSlotResult::CanAdd(ty) = result {
                        self.add_member_to_type(&ty, &name, id);
                    }
                } else {
                    self.new_reference(ReferenceType::Declaration, name_range, symbol_id);
                    // Parent is only None for locals and consts
                    // ```
                    // local a = 2
                    // a <- 1
                    // ```
                    // is illegal
                    self.diagnostics.push(Diagnostic {
                        message: "Cannot create a new slot with the same name as a local or constant due to the resolution precedence. Prepend variable name with `this.` if you wish to do that".to_owned(),
                        range: name_range,
                        ..Default::default()
                    });
                }
            }
            AssignmentLeftHandSide::NonStringName {
                parent,
                name,
                expr_range,
            } => {
                let arguments = [name, value];
                let operand = TypeWithRange(parent, expr_range);
                self.new_slot(env, &operand, &arguments);
            }
            AssignmentLeftHandSide::Invalid(_) => {}
        }
    }

    // Binds right hand side function expression to the variable on the left
    // local a = {}
    // a.func <- function() {
    // ...
    // }
    fn try_rebind_function_container(
        &mut self,
        right: &Expr,
        right_ty: &Type,
        left: &AssignmentLeftHandSide,
    ) {
        if let Some(this) = left.clone().this()
            && matches!(right, Expr::Function(_) | Expr::Lambda(_))
            && let Ok(id) = right_ty.to_function()
            && let Some(function) = self.get_mut(id)
            && let Some(imp) = function.imp.as_mut()
        {
            let class = this.primitives().iter().find_map(|&p| match p {
                Primitive::Class(id) => Some(id),
                _ => None,
            });
            if let Some(class) = class {
                imp.this = this.merge(&Type::Primitive(Primitive::Instance(class)));
            } else {
                imp.this = this;
            }
        }
    }

    fn new_slot_operator(&mut self, env: &mut Env, expr: &BinaryExpression) -> Type {
        let right = expr.rhs().map_or_else(
            || TypeWithRange(Type::ANY, expr.syntax().text_range()),
            |r| self.analyse_expr(env, &r),
        );
        let Some(left) = expr.lhs().map(|l| self.assignment_lhs(env, &l)) else {
            return right.0;
        };

        let ret = right.0.clone();

        if let Some(rhs) = expr.rhs() {
            self.try_rebind_function_container(&rhs, &right.0, &left);
        }
        self.symbol_from_expr::<false, _>(env, expr, left, right);

        ret
    }

    fn assign_operator(&mut self, env: &mut Env, expr: &BinaryExpression) -> Type {
        let right = expr.rhs().map_or_else(
            || TypeWithRange(Type::ANY, expr.syntax().text_range()),
            |r| self.analyse_expr(env, &r),
        );

        let Some(left) = expr.lhs().map(|l| self.assignment_lhs(env, &l)) else {
            return right.0;
        };

        let ret = right.0.clone();

        if let Some(rhs) = expr.rhs() {
            self.try_rebind_function_container(&rhs, &right.0, &left);
        }

        match left {
            AssignmentLeftHandSide::CanCreate {
                parent,
                expr_range,
                name_range,
                ..
            } => {
                let (operand, arguments) =
                    to_operand_and_arguments(parent, expr_range, name_range, right);

                self.set(env, &operand, &arguments);
            }
            AssignmentLeftHandSide::Exists {
                parent,
                symbol_id,
                expr_range,
                name_range,
            } => {
                self.new_reference(ReferenceType::Assignment, name_range, symbol_id);
                if self.get(symbol_id).flags.intersects(SymbolFlags::CONST) {
                    let name = &self.get(symbol_id).name;
                    self.diagnostics.push(Diagnostic {
                        message: format!("Symbol '{name}' is not modifiable"),
                        range: expr_range,
                        ..Default::default()
                    });
                    return ret;
                }

                if let Some(parent) = parent {
                    let (operand, arguments) =
                        to_operand_and_arguments(parent, expr_range, name_range, right.clone());
                    if self.set(env, &operand, &arguments).is_none() {
                        return ret;
                    }
                }

                self.assign_symbol(env, symbol_id, &right);
            }
            AssignmentLeftHandSide::NonStringName {
                parent,
                name,
                expr_range,
            } => {
                let arguments = [name, right];
                let operand = TypeWithRange(parent, expr_range);
                self.set(env, &operand, &arguments);
            }

            AssignmentLeftHandSide::Invalid(_) => {}
        }
        ret
    }

    fn comma_operator(&mut self, env: &mut Env, expr: &BinaryExpression) -> Type {
        let (_left, right) = self.extract_lhs_and_rhs(env, expr);
        right.map_or(Type::ANY, |r| r.0)
    }

    fn in_operator(&mut self, env: &mut Env, expr: &BinaryExpression) -> Type {
        let (left, Some(right)) = self.extract_lhs_and_rhs(env, expr) else {
            return Type::BOOL;
        };

        let flags = right.0.type_flags();

        if flags.intersects(TypeFlags::ARRAY_OR_STRING) {
            if let Some(with) = left
                && !with.0.type_flags().intersects(TypeFlags::NUMBER_OR_ANY)
            {
                self.diagnostics.push(Diagnostic {
                    message: format!(
                        "Trying to index into '{}' using '{}' (only integers are applicable)",
                        self.type_to_str(&right.0, TypeFormatFlags::empty()),
                        self.type_to_str(&with.0, TypeFormatFlags::empty())
                    ),
                    range: with.1,
                    severity: DiagnosticSeverity::Warning,
                });
            }
        } else if !flags.intersects(TypeFlags::HAS_MEMBERS_OR_ANY) {
            self.diagnostics.push(Diagnostic {
                message: format!(
                    "Indexing into '{}' will always return false",
                    self.type_to_str(&right.0, TypeFormatFlags::empty())
                ),
                range: right.1,
                severity: DiagnosticSeverity::Warning,
            });
        }

        Type::BOOL
    }

    fn instance_of_operator(&mut self, env: &mut Env, expr: &BinaryExpression) -> Type {
        let (left, right) = self.extract_lhs_and_rhs(env, expr);
        if let Some(left) = left
            && !left.0.type_flags().intersects(TypeFlags::INSTANCE_OR_ANY)
        {
            self.diagnostics.push(Diagnostic {
                message: format!(
                    "Using '{}' as left-hand side of 'instanceof' operator (only 'instance' is applicable)",
                    self.type_to_str(&left.0, TypeFormatFlags::empty())
                ),
                range: left.1,
                ..Default::default()
            });
        }

        if let Some(right) = right
            && !right.0.type_flags().intersects(TypeFlags::CLASS_OR_ANY)
        {
            self.diagnostics.push(Diagnostic {
                message: format!(
                    "Using '{}' as right-hand side of 'instanceof' operator (only 'class' is applicable)",
                    self.type_to_str(&right.0, TypeFormatFlags::empty())
                ),
                range: right.1,
                ..Default::default()
            });
        }

        Type::BOOL
    }

    fn equality_operator(&mut self, env: &mut Env, expr: &BinaryExpression) -> Type {
        let (_left_kind, _right_kind) = self.extract_lhs_and_rhs(env, expr);
        Type::BOOL
    }

    fn is_comparable(&mut self, comparable: &TypeWithRange) -> bool {
        let flags = comparable.0.type_flags();
        if flags.intersects(TypeFlags::CAN_COMPARE) {
            return true;
        }

        if !flags.intersects(TypeFlags::ANY) {
            self.diagnostics.push(Diagnostic {
                message: format!(
                    "'{}' does not support comparison",
                    self.type_to_str(&comparable.0, TypeFormatFlags::empty()),
                ),
                range: comparable.1,
                ..Default::default()
            });
        }

        false
    }

    fn comparison_operator(&mut self, env: &mut Env, expr: &BinaryExpression) {
        let (left, right) = match self.extract_lhs_and_rhs(env, expr) {
            (Some(left), Some(right)) => {
                let produce_right = self.is_comparable(&right);
                if !self.is_comparable(&left) {
                    return;
                }
                (left, if produce_right { Some(right) } else { None })
            }
            (None, Some(right)) => {
                self.is_comparable(&right);
                return;
            }
            (Some(left), None) => {
                if !self.is_comparable(&left) {
                    return;
                }
                (left, None)
            }
            (None, None) => return,
        };

        let left_flags = left.0.type_flags();

        if left_flags.intersects(TypeFlags::TABLE_OR_INSTANCE) {
            let arguments = [right
                .clone()
                .unwrap_or_else(|| TypeWithRange(Type::ANY, expr.syntax().text_range()))];

            if let Some(ret) =
                self.call_metamethod(env, &left, "_cmp", &arguments, true, "comparison")
            {
                if ret.type_flags().intersects(TypeFlags::NUMBER) {
                    self.diagnostics.push(Diagnostic {
                        message: "'_cmp' must return an integer".to_owned(),
                        range: left.1,
                        ..Default::default()
                    });
                }
            } else {
                self.diagnostics.push(Diagnostic {
                    message: if left_flags.intersects(TypeFlags::TABLE) {
                        "Comparing table with no '_cmp' delegate metamethod defined. The result is undetermenistic".to_owned()
                    } else {
                        "Comparing instance with no '_cmp' class metamethod defined. The result is undetermenistic".to_owned()
                    },
                    range: left.1,
                    severity: DiagnosticSeverity::Warning,
                });
            }
        }

        let Some(right) = right else {
            return;
        };

        let right_flags = right.0.type_flags();
        if left_flags.intersects(TypeFlags::NULL) || right_flags.intersects(TypeFlags::NULL) {
            return;
        }

        if left_flags.intersects(TypeFlags::NUMBER) || right_flags.intersects(TypeFlags::NUMBER) {
            return;
        }

        let intersect = left_flags.intersection(right_flags);
        if intersect.intersects(TypeFlags::CAN_COMPARE) {
            return;
        }

        self.diagnostics.push(Diagnostic {
            message: format!(
                "'{}' does not support comparison with '{}'",
                self.type_to_str(&left.0, TypeFormatFlags::empty()),
                self.type_to_str(&right.0, TypeFormatFlags::empty())
            ),
            range: right.1,
            ..Default::default()
        });
    }

    fn has_bitwise_operations(&mut self, operand: &TypeWithRange) -> bool {
        let flags = operand.0.type_flags();

        if flags.intersects(TypeFlags::INTEGER) {
            return true;
        }

        if !flags.intersects(TypeFlags::ANY) {
            self.diagnostics.push(Diagnostic {
                message: format!(
                    "'{}' does not support bitwise operations",
                    self.type_to_str(&operand.0, TypeFormatFlags::empty()),
                ),
                range: operand.1,
                ..Default::default()
            });
        }

        false
    }

    fn bitwise_operator(&mut self, env: &mut Env, expr: &BinaryExpression) -> Type {
        let (left, right) = self.extract_lhs_and_rhs(env, expr);
        if let Some(left) = left {
            self.has_bitwise_operations(&left);
        }

        if let Some(right) = right {
            self.has_bitwise_operations(&right);
        }

        Type::INTEGER
    }

    fn logical_operator(&mut self, env: &mut Env, expr: &BinaryExpression) -> Type {
        let is_and = matches!(expr.operator(), Some((BinaryOperator::LogicalAnd, _)));

        // lhs first: the rhs is only evaluated under the lhs's outcome.
        let left = expr.lhs().map(|l| self.analyse_expr(env, &l));
        let right = expr.rhs().map(|r| self.analyse_expr(env, &r));

        let left_kind = left.map_or(Type::ANY, |l| l.0);
        let right_kind = right.map_or(Type::ANY, |r| r.0);

        // Squirrel's `||` yields an operand, not a bool: `x || 5` is never null.
        let left_kind = if is_and {
            left_kind
        } else {
            remove_falsy_from_type(&left_kind)
        };

        left_kind.merge(&right_kind)
    }

    fn arithmetic_operator(
        &mut self,
        env: &mut Env,
        expr: &BinaryExpression,
        operator: BinaryOperator,
    ) -> Type {
        let (Some(left), right) = self.extract_lhs_and_rhs(env, expr) else {
            return Type::ANY;
        };

        self.arithmetic(
            env,
            &left,
            &right.unwrap_or_else(|| TypeWithRange(Type::ANY, expr.syntax().text_range())),
            operator,
        )
        .unwrap_or(Type::ANY)
    }

    // This signature is so weird because it is also used by increment / decrement operators
    fn arithmetic_assign_operator<const IS_STATEMENT: bool>(
        &mut self,
        env: &mut Env,
        left: Option<AssignmentLeftHandSide>,
        right: TypeWithRange,
        operator: BinaryOperator,
    ) -> Type {
        match left {
            Some(AssignmentLeftHandSide::CanCreate {
                parent,
                expr_range,
                name_range,
                ..
            }) => {
                let (operand, arguments) =
                    to_operand_and_arguments(parent, expr_range, name_range, right);
                self.set(env, &operand, &arguments);
                Type::ANY
            }
            Some(AssignmentLeftHandSide::Exists {
                parent,
                symbol_id,
                expr_range,
                name_range,
            }) => {
                self.new_reference(
                    if IS_STATEMENT {
                        ReferenceType::Assignment
                    } else {
                        ReferenceType::Read
                    },
                    name_range,
                    symbol_id,
                );
                let Some(ty) = self.arithmetic(
                    env,
                    &TypeWithRange(self.symbol_value(env, symbol_id), name_range),
                    &right,
                    operator,
                ) else {
                    return Type::ANY;
                };

                let ty = TypeWithRange(ty, expr_range);

                if self.get(symbol_id).flags.intersects(SymbolFlags::CONST) {
                    let name = &self.get(symbol_id).name;
                    self.diagnostics.push(Diagnostic {
                        message: format!("Symbol '{name}' is not modifiable"),
                        range: name_range,
                        ..Default::default()
                    });
                    return ty.0;
                }

                if let Some(parent) = parent {
                    let (operand, arguments) =
                        to_operand_and_arguments(parent, expr_range, name_range, ty.clone());
                    if self.set(env, &operand, &arguments).is_none() {
                        return ty.0;
                    }
                }

                self.assign_symbol(env, symbol_id, &ty);

                ty.0
            }
            Some(AssignmentLeftHandSide::NonStringName {
                parent,
                name,
                expr_range,
            }) => {
                let flags = parent.type_flags();
                let name_flags = name.0.type_flags();
                if !name_flags.intersects(TypeFlags::NUMBER)
                    || !flags.intersects(TypeFlags::ARRAY_OR_STRING)
                {
                    if !flags.intersects(TypeFlags::HAS_MEMBERS_OR_ANY)
                        && !name_flags.intersects(TypeFlags::ANY)
                    {
                        self.diagnostics.push(Diagnostic {
                            message: format!(
                                "Trying to index into '{}' using '{}'",
                                self.type_to_str(&parent, TypeFormatFlags::empty()),
                                self.type_to_str(&name.0, TypeFormatFlags::empty())
                            ),
                            range: expr_range,
                            severity: DiagnosticSeverity::Error,
                        });
                    }
                    return Type::ANY;
                }

                let Ok(id) = parent.to_array() else {
                    return Type::ANY;
                };

                let operand = TypeWithRange(self.get(id).kind.clone(), expr_range);
                let Some(ty) = self.arithmetic(env, &operand, &right, operator) else {
                    return Type::ANY;
                };

                let ty = TypeWithRange(ty, expr_range);

                let (operand, arguments) =
                    to_operand_and_arguments(parent, expr_range, name.1, ty.clone());
                self.set(env, &operand, &arguments);

                ty.0
            }

            _ => Type::ANY,
        }
    }

    fn analyse_conditional(&mut self, env: &mut Env, c: &ConditionalExpression) -> Type {
        let cond = c.condition();
        if let Some(cd) = &cond {
            self.analyse_expr(env, cd);
        }
        let mut then_env = env.clone();
        if let Some(cd) = &cond {
            self.narrow(&mut then_env, cd, true);
        }
        let tt = c
            .then_branch()
            .and_then(|b| b.expression())
            .map_or(Type::ANY, |e| self.analyse_expr(&mut then_env, &e).0);

        let mut else_env = env.clone();
        if let Some(cd) = &cond {
            self.narrow(&mut else_env, cd, false);
        }
        let et = c
            .else_branch()
            .and_then(|b| b.expression())
            .map_or(Type::ANY, |e| self.analyse_expr(&mut else_env, &e).0);
        // *env = self.join(then_env, else_env);
        tt.merge(&et)
    }

    fn prefix_unary_expression(&mut self, env: &mut Env, expr: &PrefixUnaryExpression) -> Type {
        let Some((operator, _)) = expr.operator() else {
            return Type::ANY;
        };

        match operator {
            PrefixUnaryOperator::Negation => self.negation_operator(env, expr),
            PrefixUnaryOperator::BitwiseNot => self.bitwise_not_operator(env, expr),
            PrefixUnaryOperator::LogicalNot => self.logical_not_operator(env, expr),
        }
    }

    fn negation_operator(&mut self, env: &mut Env, expr: &PrefixUnaryExpression) -> Type {
        let Some(operand_expr) = expr.operand() else {
            return Type::ANY;
        };

        let operand = self.analyse_expr(env, &operand_expr);

        match &operand.0 {
            Type::Primitive(Primitive::Integer(value)) if let Some(v) = value.get() => {
                Type::Primitive(Primitive::Integer(IntValue::new(-v)))
            }
            Type::Primitive(Primitive::Float(value)) if let Some(v) = value.get() => {
                Type::Primitive(Primitive::Float(FloatValue::new(-v)))
            }
            ty => {
                if ty.type_flags().intersects(TypeFlags::NUMBER) {
                    operand.0
                } else {
                    self.call_metamethod(env, &operand, "_unm", &Vec::new(), true, "negation")
                        .unwrap_or(Type::ANY)
                }
            }
        }
    }

    fn bitwise_not_operator(&mut self, env: &mut Env, expr: &PrefixUnaryExpression) -> Type {
        let Some(operand) = expr.operand() else {
            return Type::INTEGER;
        };
        let operand = self.analyse_expr(env, &operand);
        self.has_bitwise_operations(&operand);
        Type::INTEGER
    }

    fn logical_not_operator(&mut self, env: &mut Env, expr: &PrefixUnaryExpression) -> Type {
        let Some(operand) = expr.operand() else {
            return Type::BOOL;
        };
        self.analyse_expr(env, &operand);
        Type::BOOL
    }

    fn prefix_update_expression<const IS_STATEMENT: bool>(
        &mut self,
        env: &mut Env,
        expr: &PrefixUpdateExpression,
    ) -> Type {
        let Some((operator, _)) = expr.operator() else {
            return Type::ANY;
        };

        match operator {
            PrefixUpdateOperator::Increment => {
                self.prefix_increment_operator::<IS_STATEMENT>(env, expr)
            }
            PrefixUpdateOperator::Decrement => {
                self.prefix_decrement_operator::<IS_STATEMENT>(env, expr)
            }
        }
    }

    fn prefix_increment_operator<const IS_STATEMENT: bool>(
        &mut self,
        env: &mut Env,
        expr: &PrefixUpdateExpression,
    ) -> Type {
        let Some(operand) = expr.operand() else {
            return Type::ANY;
        };

        let operand = self.assignment_lhs(env, &operand);
        self.arithmetic_assign_operator::<IS_STATEMENT>(
            env,
            Some(operand),
            TypeWithRange(
                Type::Primitive(Primitive::Integer(IntValue::ONE)),
                expr.syntax().text_range(),
            ),
            BinaryOperator::AddAssign,
        )
    }

    fn prefix_decrement_operator<const IS_STATEMENT: bool>(
        &mut self,
        env: &mut Env,
        expr: &PrefixUpdateExpression,
    ) -> Type {
        let Some(operand) = expr.operand() else {
            return Type::ANY;
        };

        let operand = self.assignment_lhs(env, &operand);

        self.arithmetic_assign_operator::<IS_STATEMENT>(
            env,
            Some(operand),
            TypeWithRange(
                Type::Primitive(Primitive::Integer(IntValue::ONE)),
                expr.syntax().text_range(),
            ),
            BinaryOperator::SubtractAssign,
        )
    }

    fn postfix_update_expression<const IS_STATEMENT: bool>(
        &mut self,
        env: &mut Env,
        expr: &PostfixUpdateExpression,
    ) -> Type {
        let Some((operator, _)) = expr.operator() else {
            return Type::ANY;
        };

        match operator {
            PostfixUpdateOperator::Increment => {
                self.postfix_increment_operator::<IS_STATEMENT>(env, expr)
            }
            PostfixUpdateOperator::Decrement => {
                self.postfix_decrement_operator::<IS_STATEMENT>(env, expr)
            }
        }
    }

    fn postfix_increment_operator<const IS_STATEMENT: bool>(
        &mut self,
        env: &mut Env,
        expr: &PostfixUpdateExpression,
    ) -> Type {
        let Some(operand) = expr.operand() else {
            return Type::ANY;
        };

        let lhs = self.assignment_lhs(env, &operand);
        self.arithmetic_assign_operator::<IS_STATEMENT>(
            env,
            Some(lhs),
            TypeWithRange(
                Type::Primitive(Primitive::Integer(IntValue::ONE)),
                expr.syntax().text_range(),
            ),
            BinaryOperator::AddAssign,
        );
        self.type_at(operand.syntax().text_range())
            .unwrap_or(Type::ANY)
    }

    fn postfix_decrement_operator<const IS_STATEMENT: bool>(
        &mut self,
        env: &mut Env,
        expr: &PostfixUpdateExpression,
    ) -> Type {
        let Some(operand) = expr.operand() else {
            return Type::ANY;
        };

        let lhs = self.assignment_lhs(env, &operand);
        self.arithmetic_assign_operator::<IS_STATEMENT>(
            env,
            Some(lhs),
            TypeWithRange(
                Type::Primitive(Primitive::Integer(IntValue::ONE)),
                expr.syntax().text_range(),
            ),
            BinaryOperator::SubtractAssign,
        );
        self.type_at(operand.syntax().text_range())
            .unwrap_or(Type::ANY)
    }

    fn analyse_delete(&mut self, env: &mut Env, expr: &DeleteExpression) -> Type {
        let Some(operand) = expr.operand() else {
            return Type::ANY;
        };

        let lhs = self.assignment_lhs(env, &operand);
        let ty = self
            .type_at(operand.syntax().text_range())
            .unwrap_or(Type::ANY);

        match lhs {
            AssignmentLeftHandSide::CanCreate {
                parent,
                expr_range,
                name_range,
                ..
            } => {
                let delete_operand = TypeWithRange(parent, expr_range);
                let index = TypeWithRange(Type::STRING, name_range);
                self.delete(env, &delete_operand, &index);

                ty
            }
            AssignmentLeftHandSide::NonStringName {
                parent,
                expr_range,
                name: key,
                ..
            } => {
                let delete_operand = TypeWithRange(parent, expr_range);
                self.delete(env, &delete_operand, &key);

                ty
            }
            AssignmentLeftHandSide::Exists {
                parent,
                symbol_id,
                expr_range,
                name_range,
            } => {
                self.new_reference(ReferenceType::Assignment, name_range, symbol_id);
                if let Some(parent) = parent {
                    let delete_operand = TypeWithRange(parent, expr_range);
                    let index = TypeWithRange(Type::STRING, name_range);
                    self.delete(env, &delete_operand, &index);

                    return self.symbol_value(env, symbol_id);
                }
                // ```
                // local a = 2
                // delete a
                // ```
                // is illegal
                self.diagnostics.push(Diagnostic {
                    message: "Cannot delete a variable with the same name as a local or constant due to the resolution precedence. \
                        Prepend variable name with `this.` if you wish to do that".to_owned(),
                    range: name_range,
                    ..Default::default()
                });

                self.symbol_value(env, symbol_id)
            }
            AssignmentLeftHandSide::Invalid(ty) => ty,
        }
    }

    fn analyse_type_of(&mut self, env: &mut Env, expr: &TypeOfExpression) -> Type {
        let Some(operand) = expr.operand() else {
            return Type::STRING;
        };

        let ty = self.analyse_expr(env, &operand);
        self.call_metamethod(env, &ty, "_typeof", &Vec::new(), false, "'typeof' operator")
            .unwrap_or(Type::STRING)
    }

    fn analyse_resume(&mut self, env: &mut Env, expr: &ResumeExpression) -> Type {
        let Some(operand) = expr.operand() else {
            return Type::ANY;
        };
        let ty = self.analyse_expr(env, &operand).0;
        match ty.to_generator() {
            Ok(id) => {
                let data = self.get(id);
                data.yielding.merge(&data.returning)
            }
            Err(ToPrimitiveError::WrongType) => {
                self.diagnostics.push(Diagnostic {
                    message: "Only generators can be resumed".to_owned(),
                    range: expr.syntax().text_range(),
                    ..Default::default()
                });
                Type::ANY
            }
            Err(ToPrimitiveError::WrongTypeWithAny | ToPrimitiveError::NotSpecific) => Type::ANY,
        }
    }

    fn analyse_raw_call(&mut self, env: &mut Env, expr: &RawCallExpression) -> Type {
        let mut arguments: Vec<_> = expr
            .arguments()
            .map(|arg| self.analyse_expr(env, &arg))
            .collect();

        if arguments.len() < 2 {
            self.diagnostics.push(Diagnostic {
                message: "'rawcall' requires at least 2 parameters: function to call and context"
                    .to_owned(),
                range: expr.syntax().text_range(),
                ..Default::default()
            });
            return Type::ANY;
        }

        let function = arguments.remove(0);
        let context = arguments.remove(0);

        self.callable(env, &context.0, &function, &arguments)
            .unwrap_or(Type::ANY)
    }

    fn analyse_parenthesised<const IS_STATEMENT: bool>(
        &mut self,
        env: &mut Env,
        expr: &ParenthesisedExpression,
        this: Option<Type>,
        suggestion: Option<SymbolId>,
    ) -> Type {
        let Some(expr) = expr.inner() else {
            return Type::ANY;
        };

        self.analyse_expr_inner::<IS_STATEMENT>(env, &expr, this, suggestion)
            .0
    }

    fn function_expression_with_expected(
        &mut self,
        env: &mut Env,
        expr: &FunctionExpression,
        this: Option<Type>,
        expected: Option<FunctionId>,
    ) -> Type {
        let idx = self.collect_function(env, expr, this, expected);
        Type::Primitive(Primitive::Function(Some(FunctionId::new(self.file, idx))))
    }

    fn lambda_expression_with_expected(
        &mut self,
        env: &mut Env,
        expr: &LambdaExpression,
        this: Option<Type>,
        expected: Option<FunctionId>,
    ) -> Type {
        let idx = self.collect_function(env, expr, this, expected);
        Type::Primitive(Primitive::Function(Some(FunctionId::new(self.file, idx))))
    }

    fn set_delegate(&mut self, context: &Type, arguments: &[TypeWithRange]) {
        let Some(first) = arguments.first() else {
            return;
        };

        let Ok(for_table) = context.to_table() else {
            return;
        };
        let delegate = first.0.to_table().ok();

        if let Some(table) = self.get_mut(for_table) {
            table.delegate = delegate;
        }
    }

    fn bindenv(&mut self, context: &Type, arguments: &[TypeWithRange]) -> Type {
        let Some(first) = arguments.first() else {
            return context.clone();
        };

        if !first.0.intersects_flags(TypeFlags::HAS_MEMBERS) {
            return context.clone();
        }

        let Ok(id) = context.to_function() else {
            return context.clone();
        };

        let old = self.get(id);
        let new = FunctionId::new(
            self.file,
            self.arena.alloc(FunctionData {
                imp: None,
                ..old.clone()
            }),
        );

        Type::Primitive(Primitive::Function(Some(new)))
    }

    fn get_script_from_arguments(&mut self, arguments: &[TypeWithRange]) -> Option<File> {
        let path_string = arguments.first()?;

        let Ok((_, str)) = path_string.0.to_string() else {
            return None;
        };

        let Some(id) = str else {
            self.diagnostics.push(Diagnostic {
                message: "Could not resolve the path statically, symbols will not be included"
                    .to_owned(),
                range: path_string.1,
                severity: DiagnosticSeverity::Information,
            });
            return None;
        };

        self.db.get_script(&self.get(id).text).ok()
    }

    fn add_typed_import(&mut self, target: TableOrClass, script: File, range: TextRange) {
        if would_cycle(self.db, self.file, script) {
            self.diagnostics.push(Diagnostic {
                message:
                    "This script includes the current file (directly or through other scripts), \
                      so its symbols are not imported again here"
                        .to_owned(),
                range,
                severity: DiagnosticSeverity::Information,
            });
            return;
        }

        self.typed_imports.entry(target).or_default().push(script);
    }

    fn include_script(&mut self, arguments: &[TypeWithRange]) {
        let Some(script) = self.get_script_from_arguments(arguments) else {
            return;
        };

        let target = match arguments.get(1) {
            Some(expr) => {
                let target = TableOrClass::try_from_type(&expr.0).or_else(|| {
                    if expr.0.intersects_flags(TypeFlags::NULL) {
                        TableOrClass::try_from_type(&self.current_this())
                    } else {
                        None
                    }
                });
                if let Some(target) = target {
                    target
                } else {
                    self.diagnostics.push(Diagnostic {
                        message: format!(
                            "Type '{}' cannot receive new members",
                            self.type_to_str(&expr.0, TypeFormatFlags::empty())
                        ),
                        range: expr.1,
                        severity: DiagnosticSeverity::Warning,
                    });
                    return;
                }
            }

            None => match TableOrClass::try_from_type(&self.current_this()) {
                Some(i) => i,
                None => return,
            },
        };

        let range = arguments.first().map_or_else(TextRange::default, |a| a.1);
        self.add_typed_import(target, script, range);
    }

    fn do_include_script(&mut self, arguments: &[TypeWithRange]) {
        let Some(script) = self.get_script_from_arguments(arguments) else {
            return;
        };

        let Some(expr) = arguments.get(1) else {
            return;
        };

        let Some(target) = TableOrClass::try_from_type(&expr.0) else {
            self.diagnostics.push(Diagnostic {
                message: format!(
                    "Type '{}' cannot receive new members",
                    self.type_to_str(&expr.0, TypeFormatFlags::empty())
                ),
                range: expr.1,
                severity: DiagnosticSeverity::Warning,
            });
            return;
        };

        let range = arguments.first().map_or_else(TextRange::default, |a| a.1);
        self.add_typed_import(target, script, range);
    }

    fn create_entity(&self, arguments: &[TypeWithRange]) -> Option<Type> {
        let classname = arguments.first()?;

        let Ok((_, Some(literal))) = classname.0.to_string() else {
            return None;
        };

        let text = self.get(literal).text.to_lowercase();
        let class = CLASSNAMES_TO_CLASSES.get(&text)?;

        self.db.instance_from_vscript_lib(class)
    }

    fn find_entity(&self, arguments: &[TypeWithRange]) -> Option<Type> {
        let classname = arguments.get(1)?;

        let Ok((_, Some(literal))) = classname.0.to_string() else {
            return None;
        };

        let text = self.get(literal).text.to_lowercase();
        if let Some(class) = CLASSNAMES_TO_CLASSES.get(&text) {
            return self
                .db
                .instance_from_vscript_lib(class)
                .map(|t| t.add_null());
        }

        if !text.ends_with('*') {
            return None;
        }

        // All of this is prone to false positives since somebody can write "tf_weardjasgkdqwetqwewuqeq*"
        // and it would propely pass the tf_wearable condition, however it's probably not worth solving
        // this problem

        // tf_projectile_* | prop_* | item_*
        if text.starts_with("tf_pr") || text.starts_with("pr") || text.starts_with("it") {
            return self
                .db
                .instance_from_vscript_lib("CBaseAnimating")
                .map(|t| t.add_null());
        }

        // tf_weapon_* as CTFWeaponBase or tf_weaponbase_* as CBaseAnimating
        if text.starts_with("tf_weap") {
            return self
                .db
                .instance_from_vscript_lib(if text.starts_with("tf_weaponb") {
                    "CBaseAnimating"
                } else {
                    "CTFWeaponBase"
                })
                .map(|t| t.add_null());
        }

        // tf_wearable* | tf_weapon_*
        if text.starts_with("tf_w") {
            return self
                .db
                .instance_from_vscript_lib("CEconEntity")
                .map(|t| t.add_null());
        }

        // obj_*
        if text.starts_with('o') {
            return self
                .db
                .instance_from_vscript_lib("CBaseCombatCharacter")
                .map(|t| t.add_null());
        }

        // There are other patterns like logic_* or trigger_* ,but since they have
        // CBaseEntity class there's no reason to search for it, since it will
        // default to CBaseEntity|null either way

        None
    }

    fn unused_variables_diagnostics(&mut self) {
        for (id, references) in &self.references {
            if references.iter().any(|&(ty, _)| ty == ReferenceType::Read) {
                continue;
            }

            let symbol = self.get(*id);
            if self.get(*id).name.starts_with('_') {
                continue;
            }

            let message = match symbol.kind {
                SymbolKind::Local(LocalKind::Function | LocalKind::Variable) => {
                    format!(
                        "Local variable '{}' is never read. Prepend the name with '_' if it cannot be removed",
                        symbol.name
                    )
                }
                SymbolKind::Local(LocalKind::Parameter) => {
                    format!(
                        "Parameter '{}' is never read. Prepend the name with '_' if it cannot be removed",
                        symbol.name
                    )
                }
                _ => continue,
            };

            for &(_, range) in references {
                self.diagnostics.push(Diagnostic {
                    message: message.clone(),
                    range,
                    severity: if self.db.config().unused_variables == UnusedVariables::Hint {
                        DiagnosticSeverity::UnnecessaryHint
                    } else {
                        DiagnosticSeverity::UnnecessaryWarn
                    },
                });
            }
        }
    }
}

fn function_doc<T: IsFunction>(node: &T) -> Option<DocComment> {
    if let Some(doc) = node.doc() {
        return Some(doc);
    }

    let syntax = node.syntax();
    if !matches!(
        syntax.kind(),
        SyntaxKind::FunctionExpression | SyntaxKind::LambdaExpression
    ) {
        return None;
    }
    parent_doc(syntax)
}

fn parent_doc(node: &SyntaxNode) -> Option<DocComment> {
    let parent = node.parent()?;
    // /** ... */
    // new <- function() {}
    if let Some(bin) = BinaryExpression::cast(parent.clone()) {
        return bin.doc();
    }

    // class a = {
    //    /** ... */
    //    prop = function() {}
    // }
    if let Some(prop) = Property::cast(parent.clone()) {
        return prop.doc();
    }

    // Initially wrapped in 'Initialiser' node
    let parent = parent.parent()?;
    // local
    // /** ... */
    // a = function() {}
    let init = VariableDeclaration::cast(parent.clone())?;

    init.doc().or_else(|| {
        let local = LocalVariableDeclaration::cast(parent.parent()?)?;
        if local.declarations().next() != Some(init) {
            return None;
        }

        local.doc()
    })
}
