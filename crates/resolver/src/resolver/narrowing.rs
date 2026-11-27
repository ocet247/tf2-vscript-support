use std::collections::HashSet;

use line_index::{TextRange, TextSize};
use rustc_hash::FxHashMap;
use sq_3_parser::{
    AstNode,
    ast::{BinaryExpression, BinaryOperator, Expr, HasOperand, PrefixUnaryOperator},
};

use crate::{
    HasTypeFlags, Primitive, Source, StringKind, SymbolId, Type, TypeWithRange,
    resolver::{Resolver, is_literal},
    symbol::Union,
};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct FlowTypes(FxHashMap<SymbolId, Vec<(TextSize, Type)>>);

impl FlowTypes {
    pub fn get_at(&self, symbol: SymbolId, offset: TextSize) -> Option<&Type> {
        let entries = self.0.get(&symbol)?;
        let at = entries.partition_point(|(o, _)| *o <= offset);
        at.checked_sub(1).map(|i| &entries[i].1)
    }

    pub fn last(&self, symbol: SymbolId) -> Option<&Type> {
        self.0.get(&symbol)?.last().map(|(_, ty)| ty)
    }

    pub fn changes_in(&self, range: TextRange) -> FxHashMap<SymbolId, Type> {
        self.0
            .iter()
            .filter_map(|(&symbol, entries)| {
                // TextRange is half-open: [start, end)
                let lo = entries.partition_point(|(o, _)| *o < range.start());
                let hi = entries.partition_point(|(o, _)| *o < range.end());
                entries[lo..hi].last().map(|(_, ty)| (symbol, ty.clone()))
            })
            .collect()
    }
}

impl Resolver<'_> {
    pub(crate) fn erase_changes(
        &mut self,
        flow_stack_index: usize,
        range: TextRange,
    ) -> FxHashMap<SymbolId, Type> {
        let changed_symbols: HashSet<SymbolId> = self
            .flow_stack
            .split_off(flow_stack_index)
            .into_iter()
            .collect();

        let mut changes = FxHashMap::default();

        for symbol in changed_symbols {
            let Some(initial_type) = self.flow_types.get_at(symbol, range.start()).cloned() else {
                continue;
            };

            let Some(current_type) = self.flow_types.get_at(symbol, range.end()).cloned() else {
                continue;
            };

            self.apply_narrowing_no_stack(symbol, range.end(), initial_type);

            changes.insert(symbol, current_type);
        }

        changes
    }

    pub(crate) fn enter_function_flow(&mut self, range: TextRange) -> FxHashMap<SymbolId, Type> {
        let mut changes = FxHashMap::default();

        let resets: Vec<(SymbolId, Type, Type)> = self
            .flow_types
            .0
            .iter()
            .filter_map(|(&symbol, entries)| {
                if entries.first()?.0 >= range.start() {
                    return None;
                }
                let at = entries.partition_point(|(o, _)| *o <= range.start());
                let current = entries[at - 1].1.clone();
                Some((symbol, self.get(symbol).typ.clone(), current))
            })
            .collect();

        for (symbol, declared, current) in resets {
            self.apply_narrowing_no_stack(symbol, range.start(), declared);

            changes.insert(symbol, current);
        }

        changes
    }

    pub(crate) fn apply_narrowing_no_stack(&mut self, symbol: SymbolId, from: TextSize, ty: Type) {
        let entries = self.flow_types.0.entry(symbol).or_default();
        let at = entries.partition_point(|(o, _)| *o <= from);

        if at > 0 && entries[at - 1].0 == from {
            entries[at - 1].1 = ty;
        } else {
            entries.insert(at, (from, ty));
        }
    }

    pub(crate) fn apply_narrowing(&mut self, symbol: SymbolId, from: TextSize, ty: Type) {
        self.apply_narrowing_no_stack(symbol, from, ty);
        self.flow_stack.push(symbol);
    }

    pub(super) fn narrow_to_assigned(&self, declared: &Type, assigned: &Type) -> Type {
        let Type::Union(union) = declared else {
            return declared.clone();
        };
        if !assigned.is_strict() {
            return declared.clone();
        }
        let assigned: Vec<Primitive> = match assigned {
            Type::Primitive(p) => vec![*p],
            Type::Union(u) => u.primitives.iter().copied().collect(),
            Type::Enum(_) | Type::Never => return declared.clone(),
        };
        let kept: Vec<Primitive> = union
            .primitives
            .iter()
            .copied()
            .filter(|d| assigned.iter().any(|a| self.primitive_accepts(*d, *a)))
            .collect();

        if kept.is_empty() {
            declared.clone()
        } else {
            rebuild_union(kept)
        }
    }

    pub(super) fn narrowed_expr(
        &mut self,
        condition: Option<&Expr>,
        truthy: bool,
        expr: &Expr,
    ) -> TypeWithRange {
        let range = expr.syntax().text_range();
        if let Some(condition) = condition {
            self.apply_condition_narrowing(condition, truthy, range.start());
        }
        let typ = self.expr_to_type_with_range(expr);
        // Expressions never diverge; don't let exit_scope clear a pending flag.
        typ
    }

    pub(super) fn apply_condition_narrowing(
        &mut self,
        condition: &Expr,
        truthy: bool,
        from: TextSize,
    ) {
        match condition {
            Expr::Parenthesised(expr) => {
                if let Some(inner) = expr.inner() {
                    self.apply_condition_narrowing(&inner, truthy, from);
                }
            }

            // !x -> flip truthiness and recurse into the operand
            Expr::PrefixUnary(expr) => {
                if let Some((PrefixUnaryOperator::LogicalNot, _)) = expr.operator()
                    && let Some(operand) = expr.operand()
                {
                    self.apply_condition_narrowing(&operand, !truthy, from);
                }
            }

            Expr::Binary(expr) => {
                let Some((operator, _)) = expr.operator() else {
                    return;
                };

                match operator {
                    // a && b: only the *truthy* branch is safe to narrow conjunctively.
                    // If it's false we don't know which operand failed.
                    BinaryOperator::LogicalAnd if truthy => {
                        if let Some(lhs) = expr.lhs() {
                            self.apply_condition_narrowing(&lhs, true, from);
                        }
                        if let Some(rhs) = expr.rhs() {
                            self.apply_condition_narrowing(&rhs, true, from);
                        }
                    }
                    // a || b: mirror image, only the falsy branch (both false) is safe.
                    BinaryOperator::LogicalOr if !truthy => {
                        if let Some(lhs) = expr.lhs() {
                            self.apply_condition_narrowing(&lhs, false, from);
                        }
                        if let Some(rhs) = expr.rhs() {
                            self.apply_condition_narrowing(&rhs, false, from);
                        }
                    }
                    BinaryOperator::Equals | BinaryOperator::NotEquals => {
                        self.apply_equality_narrowing(expr, operator, truthy, from);
                    }
                    BinaryOperator::InstanceOf => {
                        self.apply_instanceof_narrowing(expr, truthy, from);
                    }
                    BinaryOperator::Assign | BinaryOperator::NewSlot => {
                        if let Some(lhs) = expr.lhs() {
                            self.apply_condition_narrowing(&lhs, truthy, from);
                        }
                    }
                    _ => {}
                }
            }

            // Bare `if (x)` / leaf of `&&`/`||` recursion — plain truthiness check
            _ => self.apply_truthy_narrowing(condition, truthy, from),
        }
    }

    fn apply_equality_narrowing(
        &mut self,
        expr: &BinaryExpression,
        operator: BinaryOperator,
        truthy: bool,
        from: TextSize,
    ) {
        let (Some(lhs), Some(rhs)) = (expr.lhs(), expr.rhs()) else {
            return;
        };
        let is_eq = (operator == BinaryOperator::Equals) == truthy;

        self.apply_literal_narrowing(&lhs, &rhs, is_eq, from);
        self.apply_typeof_narrowing(lhs, rhs, is_eq, from);
    }

    fn apply_literal_narrowing(&mut self, lhs: &Expr, rhs: &Expr, is_eq: bool, from: TextSize) {
        let is_lhs_literal = is_literal(lhs);
        if !is_lhs_literal && !is_literal(rhs) {
            return;
        }

        let (literal_expr, symbol_expr) = if is_lhs_literal {
            (lhs, rhs)
        } else {
            (rhs, lhs)
        };
        let Some(symbol) = self.condition_symbol(symbol_expr) else {
            return;
        };

        let current = self.symbol_type_at(symbol, symbol_expr.syntax().text_range().end());
        let literal = self.type_at(literal_expr.syntax().text_range());

        let narrowed = if is_eq {
            literal
        } else {
            let Type::Primitive(primitive) = literal else {
                unreachable!()
            };

            remove_primitive_from_type(&current, primitive)
        };
        self.apply_narrowing(symbol, from, narrowed);
    }

    fn apply_typeof_narrowing(&mut self, lhs: Expr, rhs: Expr, is_eq: bool, from: TextSize) {
        let Some((operand, text_expr)) = typeof_pair(lhs, rhs) else {
            return;
        };

        let Some(symbol) = self.condition_symbol(&operand) else {
            return;
        };

        let Some(text) = self.literal_string_text(&text_expr) else {
            return;
        };
        let current = self.symbol_type_at(symbol, operand.syntax().text_range().end());

        let narrowed = if is_eq {
            add_typeof_to_type(&current, &text)
        } else {
            remove_typeof_from_type(&current, &text)
        };
        self.apply_narrowing(symbol, from, narrowed);
    }

    fn apply_instanceof_narrowing(
        &mut self,
        expr: &BinaryExpression,
        truthy: bool,
        from: TextSize,
    ) {
        // Falsy branch of `instanceof` doesn't pin down a precise type generically so
        // only narrow the truthy side.
        if !truthy {
            return;
        }
        let (Some(lhs), Some(rhs)) = (expr.lhs(), expr.rhs()) else {
            return;
        };
        let Some(symbol) = self.condition_symbol(&lhs) else {
            return;
        };

        let class_type = self.type_at(rhs.syntax().text_range());
        let Ok(class_id) = class_type.to_class() else {
            return;
        };

        self.apply_narrowing(
            symbol,
            from,
            Type::Primitive(Primitive::Instance(Some(class_id))),
        );
    }

    fn apply_truthy_narrowing(&mut self, expr: &Expr, truthy: bool, from: TextSize) {
        let Some(symbol) = self.condition_symbol(expr) else {
            return;
        };
        let current = self.symbol_type_at(symbol, expr.syntax().text_range().end());

        let narrowed = if truthy {
            remove_falsy_from_type(&current)
        } else {
            remove_truthy_from_type(&current)
        };
        self.apply_narrowing(symbol, from, narrowed);
    }
}

fn remove_primitive_from_type(typ: &Type, remove_primitive: Primitive) -> Type {
    match typ {
        Type::Primitive(prim) if *prim == remove_primitive => Type::Never,
        Type::Union(union) => {
            let mut primitives = Vec::with_capacity(union.primitives.len());
            for primitive in union.primitives.iter() {
                if *primitive != remove_primitive || *primitive == Primitive::Any {
                    primitives.push(*primitive);
                }
            }

            match primitives.as_slice() {
                [] => Type::Never,
                [primitive] => Type::Primitive(*primitive),
                _ => Type::Union(Union {
                    primitives: primitives.into(),
                }),
            }
        }
        _ => typ.clone(),
    }
}

fn unwrap_parens(mut expr: Expr) -> Expr {
    while let Expr::Parenthesised(paren) = &expr {
        let Some(inner) = paren.inner() else { break };
        expr = inner;
    }
    expr
}

/// If either side of an equality is `typeof <operand>`, returns `(operand, other_side)`.
fn typeof_pair(lhs: Expr, rhs: Expr) -> Option<(Expr, Expr)> {
    if let Expr::TypeOf(t) = unwrap_parens(lhs.clone()) {
        return Some((t.operand()?, rhs));
    }
    if let Expr::TypeOf(t) = unwrap_parens(rhs) {
        return Some((t.operand()?, lhs));
    }
    None
}

fn map_type(typ: &Type, f: impl Fn(&Primitive) -> Option<Primitive>) -> Type {
    match typ {
        Type::Primitive(prim) => f(prim).map_or(Type::Never, Type::Primitive),
        Type::Union(union) => rebuild_union(union.primitives.iter().filter_map(f).collect()),
        Type::Enum(_) | Type::Never => typ.clone(),
    }
}

fn primitive_for_typeof(text: &str) -> Option<Primitive> {
    Some(match text {
        "null" => Primitive::Null,
        "integer" => Primitive::Integer(None),
        "float" => Primitive::Float(None),
        "bool" => Primitive::Bool(None),
        "string" => Primitive::String {
            literal: None,
            kind: StringKind::Arbitrary,
        },
        "table" => Primitive::Table(None),
        "array" => Primitive::Array(None),
        "class" => Primitive::Class(None),
        "instance" => Primitive::Instance(None),
        "generator" => Primitive::Generator(None),
        "thread" => Primitive::Thread(None),
        "weakref" => Primitive::Weakref,
        "function" | "nativefunction" => Primitive::Function(None),
        _ => return None,
    })
}

fn primitive_matches_typeof(prim: &Primitive, text: &str) -> bool {
    matches!(
        (prim, text),
        (Primitive::Null, "null")
            | (Primitive::Integer(_), "integer")
            | (Primitive::Float(_), "float")
            | (Primitive::String { .. }, "string")
            | (Primitive::Bool(_), "bool")
            | (Primitive::Table(_), "table")
            | (Primitive::Array(_), "array")
            | (Primitive::Class(_), "class")
            | (Primitive::Instance(_), "instance")
            | (Primitive::Generator(_), "generator")
            | (Primitive::Thread(_), "thread")
            | (Primitive::Weakref, "weakref")
            | (Primitive::Function(_), "nativefunction" | "function")
    )
}

fn add_typeof_to_type(typ: &Type, text: &str) -> Type {
    // `any` (alone or inside a union) could be anything, so it becomes the checked type.
    let any_replacement = primitive_for_typeof(text);

    let keep = |p: &Primitive| -> Option<Primitive> {
        if *p == Primitive::Any {
            any_replacement
        } else if primitive_matches_typeof(p, text) {
            Some(*p)
        } else {
            None
        }
    };

    map_type(typ, keep)
}

fn remove_typeof_from_type(typ: &Type, text: &str) -> Type {
    map_type(typ, |p| (!primitive_matches_typeof(p, text)).then_some(*p))
}

fn to_truthy_primitive(prim: &Primitive) -> Option<Primitive> {
    match prim {
        Primitive::Null
        | Primitive::Bool(Some(false))
        | Primitive::Integer(Some(0))
        | Primitive::Float(Some(0.0)) => None,
        Primitive::Bool(None | Some(true)) => Some(Primitive::Bool(Some(true))),
        other => Some(*other),
    }
}

fn to_falsy_primitive(prim: &Primitive) -> Option<Primitive> {
    match prim {
        Primitive::Null => Some(Primitive::Null),
        Primitive::Bool(None | Some(false)) => Some(Primitive::Bool(Some(false))),
        Primitive::Integer(None | Some(0)) => Some(Primitive::Integer(Some(0))),
        Primitive::Float(None | Some(0.0)) => Some(Primitive::Float(Some(0.0))),
        Primitive::Bool(Some(true)) | Primitive::Integer(Some(_)) => None,
        other => Some(*other),
    }
}

fn rebuild_union(primitives: Vec<Primitive>) -> Type {
    match primitives.as_slice() {
        [] => Type::Never,
        [p] => Type::Primitive(*p),
        _ => Type::Union(Union {
            primitives: primitives.into(),
        }),
    }
}

pub(super) fn remove_falsy_from_type(typ: &Type) -> Type {
    map_type(typ, to_truthy_primitive)
}

pub(super) fn remove_truthy_from_type(typ: &Type) -> Type {
    map_type(typ, to_falsy_primitive)
}
