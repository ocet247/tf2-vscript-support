use sq_3_parser::{
    AstNode,
    ast::{BinaryExpression, BinaryOperator, Expr, HasOperand, PrefixUnaryOperator},
};

use crate::{
    Analysable,
    analyser::{Analyser, Env, TypeWithRange},
    symbol::StringKind,
    types::{FloatValue, HasTypeFlags, IntValue, Primitive, Type, Union},
};

impl Analyser<'_> {
    pub(super) fn narrow_to_assigned(
        // &self,
        declared: &Type,
        is_explicit: bool,
        assigned: &Type,
    ) -> Type {
        if !is_explicit {
            return assigned.clone();
        }
        if !assigned.is_strict() {
            return declared.clone();
        }
        // let assigned: Vec<Primitive> = match assigned {
        //     Type::Primitive(p) => vec![*p],
        //     Type::Union(u) => u.primitives.iter().copied().collect(),
        //     Type::Enum(_) | Type::Never => return declared.clone(),
        // };
        // let kept: Vec<Primitive> = union
        //     .primitives
        //     .iter()
        //     .copied()
        //     .filter(|d| assigned.iter().any(|a| self.primitive_accepts(*d, *a)))
        //     .collect();

        // dbg!(&kept);

        // if kept.is_empty() {
        //     declared.clone()
        // } else {
        //     rebuild_union(kept)
        // }
        assigned.clone()
    }

    pub(super) fn narrowed_expr(
        &mut self,
        env: &mut Env,
        condition: Option<&Expr>,
        truthy: bool,
        expr: &Expr,
    ) -> TypeWithRange {
        if let Some(condition) = condition {
            self.narrow(env, condition, truthy);
        }
        self.analyse_expr_with_range(env, expr)
    }

    pub(super) fn narrow(&mut self, env: &mut Env, cond: &Expr, truthy: bool) {
        match cond {
            Expr::Parenthesised(expr) => {
                if let Some(inner) = expr.inner() {
                    self.narrow(env, &inner, truthy);
                }
            }

            // !x -> flip truthiness and recurse into the operand
            Expr::PrefixUnary(expr) => {
                if let Some((PrefixUnaryOperator::LogicalNot, _)) = expr.operator()
                    && let Some(operand) = expr.operand()
                {
                    self.narrow(env, &operand, !truthy);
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
                            self.narrow(env, &lhs, true);
                        }
                        if let Some(rhs) = expr.rhs() {
                            self.narrow(env, &rhs, true);
                        }
                    }
                    // a || b: mirror image, only the falsy branch (both false) is safe.
                    BinaryOperator::LogicalOr if !truthy => {
                        if let Some(lhs) = expr.lhs() {
                            self.narrow(env, &lhs, false);
                        }
                        if let Some(rhs) = expr.rhs() {
                            self.narrow(env, &rhs, false);
                        }
                    }
                    BinaryOperator::Equals | BinaryOperator::NotEquals => {
                        let (Some(lhs), Some(rhs)) = (expr.lhs(), expr.rhs()) else {
                            return;
                        };
                        let is_eq = (operator == BinaryOperator::Equals) == truthy;
                        self.narrow_equality(env, &lhs, &rhs, is_eq);
                    }
                    BinaryOperator::InstanceOf => {
                        self.narrow_instanceof(env, expr, truthy);
                    }
                    BinaryOperator::Assign | BinaryOperator::NewSlot => {
                        if let Some(lhs) = expr.lhs() {
                            self.narrow(env, &lhs, truthy);
                        }
                    }
                    _ => {}
                }
            }

            // Bare `if (x)` / leaf of `&&`/`||` recursion — plain truthiness check
            _ => self.narrow_truthy(env, cond, truthy),
        }
    }

    pub(super) fn narrow_equality(&self, env: &mut Env, lhs: &Expr, rhs: &Expr, is_eq: bool) {
        self.narrow_literal(env, lhs, rhs, is_eq);
        self.narrow_typeof(env, lhs, rhs, is_eq);
    }

    fn narrow_literal(&self, env: &mut Env, lhs: &Expr, rhs: &Expr, is_eq: bool) {
        let (other, literal) = match (lhs, rhs) {
            (Expr::Literal(_), Expr::Literal(_)) => return,
            (Expr::Literal(literal), other) | (other, Expr::Literal(literal)) => (other, literal),
            _ => return,
        };

        let Some(id) = self.condition_symbol(other) else {
            return;
        };

        let current = self.symbol_value(env, id);
        let literal = self
            .type_at(literal.syntax().text_range())
            .unwrap_or(Type::ANY);

        let narrowed = if is_eq {
            literal
        } else {
            let Type::Primitive(primitive) = literal else {
                unreachable!()
            };

            remove_primitive_from_type(&current, primitive)
        };

        env.narrowed.insert(id, narrowed);
    }

    fn narrow_typeof(&self, env: &mut Env, lhs: &Expr, rhs: &Expr, is_eq: bool) {
        let (literal, operand) = match (lhs, rhs) {
            (Expr::TypeOf(type_of), Expr::Literal(other))
            | (Expr::Literal(other), Expr::TypeOf(type_of)) => {
                let Some(operand) = type_of.operand() else {
                    return;
                };
                (other, operand)
            }
            _ => return,
        };

        let Some(id) = self.condition_symbol(&operand) else {
            return;
        };

        let ty = self.type_at(literal.syntax().text_range());
        let Some(Type::Primitive(Primitive::String {
            kind: _,
            literal: Some(literal),
        })) = ty
        else {
            return;
        };
        let text = self.get(literal).text.as_ref();

        let current = self.symbol_value(env, id);

        let narrowed = if is_eq {
            add_typeof_to_type(&current, text)
        } else {
            remove_typeof_from_type(&current, text)
        };

        env.narrowed.insert(id, narrowed);
    }

    fn narrow_instanceof(&self, env: &mut Env, expr: &BinaryExpression, truthy: bool) {
        // Falsy branch of `instanceof` doesn't pin down a precise type generically so
        // only narrow the truthy side.
        if !truthy {
            return;
        }
        let (Some(lhs), Some(rhs)) = (expr.lhs(), expr.rhs()) else {
            return;
        };
        let Some(id) = self.condition_symbol(&lhs) else {
            return;
        };

        let Some(class_type) = self.type_at(rhs.syntax().text_range()) else {
            return;
        };
        let Ok(class_id) = class_type.to_class() else {
            return;
        };

        env.narrowed
            .insert(id, Type::Primitive(Primitive::Instance(Some(class_id))));
    }

    fn narrow_truthy(&self, env: &mut Env, expr: &Expr, truthy: bool) {
        let Some(id) = self.condition_symbol(expr) else {
            return;
        };
        let current = self.symbol_value(env, id);

        let narrowed = if truthy {
            remove_falsy_from_type(&current)
        } else {
            remove_truthy_from_type(&current)
        };

        env.narrowed.insert(id, narrowed);
    }
}

fn remove_primitive_from_type(typ: &Type, remove_primitive: Primitive) -> Type {
    match typ {
        Type::Primitive(prim) if *prim == remove_primitive =>
        // Type::Never,
        {
            Type::ANY
        }
        Type::Union(union) => {
            let mut primitives = Vec::with_capacity(union.primitives.len());
            for primitive in union.primitives.iter() {
                if *primitive != remove_primitive || *primitive == Primitive::Any {
                    primitives.push(*primitive);
                }
            }

            match primitives.as_slice() {
                // [] => Type::Never,
                [] => Type::ANY,
                [primitive] => Type::Primitive(*primitive),
                _ => Type::Union(Union {
                    primitives: primitives.into(),
                }),
            }
        }
        _ => typ.clone(),
    }
}

fn map_type(typ: &Type, f: impl Fn(&Primitive) -> Option<Primitive>) -> Type {
    match typ {
        //                                          Type::Never
        Type::Primitive(prim) => f(prim).map_or(Type::ANY, Type::Primitive),
        Type::Union(union) => rebuild_union(union.primitives.iter().filter_map(f).collect()),
        Type::Enum(_) | Type::Never => typ.clone(),
    }
}

fn primitive_for_typeof(text: &str) -> Option<Primitive> {
    Some(match text {
        "null" => Primitive::Null,
        "integer" => Primitive::Integer(IntValue::UNKNOWN),
        "float" => Primitive::Float(FloatValue::UNKNOWN),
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

const fn to_truthy_primitive(prim: &Primitive) -> Option<Primitive> {
    match prim {
        Primitive::Null
        | Primitive::Bool(Some(false))
        | Primitive::Integer(IntValue::ZERO)
        | Primitive::Float(FloatValue::ZERO | FloatValue::NEGATIVE_ZERO) => None,
        Primitive::Bool(None | Some(true)) => Some(Primitive::Bool(Some(true))),
        other => Some(*other),
    }
}

const fn to_falsy_primitive(prim: &Primitive) -> Option<Primitive> {
    match prim {
        Primitive::Null => Some(Primitive::Null),
        Primitive::Bool(None | Some(false)) => Some(Primitive::Bool(Some(false))),
        Primitive::Integer(IntValue::UNKNOWN | IntValue::ZERO) => {
            Some(Primitive::Integer(IntValue::ZERO))
        }
        Primitive::Float(FloatValue::UNKNOWN | FloatValue::ZERO) => {
            Some(Primitive::Float(FloatValue::ZERO))
        }
        Primitive::Float(FloatValue::NEGATIVE_ZERO) => {
            Some(Primitive::Float(FloatValue::NEGATIVE_ZERO))
        }
        // Primitive::Bool(Some(true)) | Primitive::Integer(Some(_)) => None,
        _ => None,
    }
}

fn rebuild_union(primitives: Vec<Primitive>) -> Type {
    let mut iter = primitives.into_iter().map(Type::Primitive);
    let Some(first) = iter.next() else {
        return Type::ANY;
    };

    iter.fold(first, |acc, next| acc.merge(&next))
}

pub(super) fn remove_falsy_from_type(typ: &Type) -> Type {
    map_type(typ, to_truthy_primitive)
}

pub(super) fn remove_truthy_from_type(typ: &Type) -> Type {
    map_type(typ, to_falsy_primitive)
}
