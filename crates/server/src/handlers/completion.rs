use ::line_index::LineIndex;
use analyser::{
    Analysable, AnalysisHost, DisplayType, FindSymbol, FunctionBack, FunctionId, HasTypeFlags,
    ImportMembers, ParamsState, Primitive, ScopeId, StringKind, Symbol, SymbolFlags, SymbolKind,
    Type, TypeFlags, TypeFormatFlags, VScriptDatabase, can_use_identifier, parse,
};
use lsp_types::{
    Command, CompletionItem, CompletionItemKind, CompletionItemTag, CompletionParams,
    CompletionResponse, CompletionTextEdit, Documentation, InsertTextFormat, MarkupContent,
    MarkupKind, TextEdit,
};
use sq_3_parser::{
    AstNode, SyntaxKind, SyntaxNode, TextRange, TextSize,
    ast::{self, HasName, IsClassMember},
};
use std::fmt::Write as _;

use crate::positions;

macro_rules! keyword_completion {
    ($kw:literal) => {
        CompletionItem {
            label: $kw.to_owned(),
            kind: Some(CompletionItemKind::KEYWORD),
            ..Default::default()
        }
    };
    ($kw:literal, Space) => {
        CompletionItem {
            label: $kw.to_owned(),
            kind: Some(CompletionItemKind::KEYWORD),
            insert_text: Some(concat!($kw, " ").to_owned()),
            insert_text_format: None,
            ..Default::default()
        }
    };
    ($kw:literal, Parentheses) => {
        CompletionItem {
            label: $kw.to_owned(),
            kind: Some(CompletionItemKind::KEYWORD),
            insert_text: Some(concat!($kw, "($1)").to_owned()),
            insert_text_format: Some(InsertTextFormat::SNIPPET),
            ..Default::default()
        }
    };
    ($kw:literal, ParenthesesSpace) => {
        CompletionItem {
            label: $kw.to_owned(),
            kind: Some(CompletionItemKind::KEYWORD),
            insert_text: Some(concat!($kw, " ($1)").to_owned()),
            insert_text_format: Some(InsertTextFormat::SNIPPET),
            ..Default::default()
        }
    };
}

fn statement_keywords() -> Vec<CompletionItem> {
    vec![
        keyword_completion!("base"),
        keyword_completion!("break"),
        keyword_completion!("class", Space),
        keyword_completion!("clone", Space),
        keyword_completion!("const", Space),
        keyword_completion!("continue"),
        keyword_completion!("delete", Space),
        keyword_completion!("do"),
        keyword_completion!("enum", Space),
        keyword_completion!("foreach", ParenthesesSpace),
        keyword_completion!("for", ParenthesesSpace),
        keyword_completion!("function", Space),
        keyword_completion!("if", ParenthesesSpace),
        keyword_completion!("local", Space),
        keyword_completion!("rawcall", Parentheses),
        keyword_completion!("resume", Space),
        keyword_completion!("return"),
        keyword_completion!("switch", ParenthesesSpace),
        keyword_completion!("this"),
        keyword_completion!("throw", Space),
        keyword_completion!("try"),
        keyword_completion!("while", ParenthesesSpace),
        keyword_completion!("yield", Space),
    ]
}

fn expression_keywords() -> Vec<CompletionItem> {
    vec![
        keyword_completion!("base"),
        keyword_completion!("class", Space),
        keyword_completion!("clone", Space),
        keyword_completion!("delete", Space),
        keyword_completion!("resume", Space),
        keyword_completion!("this"),
        keyword_completion!("function", Parentheses),
        keyword_completion!("null"),
        keyword_completion!("false"),
        keyword_completion!("true"),
        keyword_completion!("typeof", Space),
        keyword_completion!("__FILE__"),
        keyword_completion!("__LINE__"),
    ]
}

pub fn handle_completion<Db: VScriptDatabase>(
    db: &Db,
    params: CompletionParams,
) -> anyhow::Result<Option<CompletionResponse>> {
    let uri = params.text_document_position.text_document.uri;
    let file = db
        .get_file(&uri)
        .ok_or_else(|| anyhow::format_err!("File not found in workspace"))?;
    let host = AnalysisHost::new(db, file);

    let line_idx = positions::line_index(db, file);
    let offset = positions::text_size(line_idx, params.text_document_position.position)
        .ok_or_else(|| anyhow::format_err!("Position is out of bounds"))?;
    let syntax = parse(db, file).syntax();

    let scope = host.scope(offset);
    let trigger_char = params.context.and_then(|c| c.trigger_character);

    Ok(Some(CompletionResponse::Array(
        match context_completions(&host, &syntax, offset, trigger_char.as_deref()) {
            Some(ContextCompletions::Statement) => {
                let mut completions = completions_flat(&host, &syntax, offset);
                completions.extend(statement_keywords());
                completions
            }
            Some(ContextCompletions::Expression) => {
                let mut completions = completions_flat(&host, &syntax, offset);
                completions.extend(expression_keywords());
                completions
            }
            Some(ContextCompletions::FromObject { typ, prefix_range }) => {
                completions_from_object(line_idx, &host, &syntax, offset, scope, typ, prefix_range)
            }
            Some(ContextCompletions::FromQualifiedName { typ }) => {
                completions_from_qualified_name(&host, offset, scope, typ)
            }
            Some(ContextCompletions::FromObjectAsString { typ, replace_range }) => {
                completions_from_object_as_string(
                    line_idx,
                    &host,
                    &syntax,
                    offset,
                    scope,
                    typ,
                    replace_range,
                )
            }
            Some(ContextCompletions::InsideString {
                kind,
                replace_range,
            }) => completions_inside_string(line_idx, &host, kind, replace_range),
            Some(ContextCompletions::Root) => completions_root(&host, &syntax, offset, scope),
            Some(ContextCompletions::AfterLocal | ContextCompletions::Table) => {
                vec![keyword_completion!("function", Space)]
            }
            Some(ContextCompletions::AfterForeachValue) => {
                vec![keyword_completion!("in", Space)]
            }
            Some(ContextCompletions::ForInitialiser) => {
                let mut completions = completions_flat(&host, &syntax, offset);
                completions.extend(expression_keywords());
                completions.push(keyword_completion!("local", Space));
                completions
            }
            Some(ContextCompletions::Class) => {
                vec![
                    keyword_completion!("function", Space),
                    keyword_completion!("constructor", Parentheses),
                    keyword_completion!("static", Space),
                ]
            }
            Some(ContextCompletions::ClassAfterStatic) => {
                vec![
                    keyword_completion!("function", Space),
                    keyword_completion!("constructor", Parentheses),
                ]
            }
            Some(ContextCompletions::Switch) => {
                let mut completions = completions_flat(&host, &syntax, offset);
                completions.extend(statement_keywords());
                completions.push(keyword_completion!("case", Space));
                completions.push(keyword_completion!("default"));
                completions
            }
            Some(ContextCompletions::DocTag { replace_range }) => {
                completion_doc_tag(line_idx, replace_range)
            }
            Some(ContextCompletions::DocType) => completions_doc_type(&host, offset),
            Some(ContextCompletions::DocParamNames { id }) => {
                completions_doc_param_names(id, &host)
            }
            Some(ContextCompletions::DocVarNames) => {
                let names = ["self", "activator", "caller"];
                names
                    .into_iter()
                    .map(|name| CompletionItem {
                        label: name.to_owned(),
                        kind: Some(CompletionItemKind::VARIABLE),
                        ..Default::default()
                    })
                    .collect()
            }
            Some(ContextCompletions::DocAutoGenerated { typ, replace_range }) => {
                completion_doc_auto_generated(line_idx, &host, &typ, replace_range)
            }
            None => return Ok(None),
        },
    )))
}

#[derive(Debug)]
enum ContextCompletions {
    Statement,
    Expression,
    Root,
    FromQualifiedName {
        typ: Option<Type>,
    },
    FromObject {
        typ: Type,
        prefix_range: TextRange,
    },
    FromObjectAsString {
        typ: Type,
        replace_range: TextRange,
    },
    InsideString {
        kind: StringKind,
        replace_range: TextRange,
    },
    AfterLocal,
    AfterForeachValue,
    ForInitialiser,
    Table,
    Class,
    ClassAfterStatic,
    Switch,
    DocTag {
        replace_range: Option<TextRange>,
    },
    DocType,
    DocParamNames {
        id: FunctionId,
    },
    DocVarNames,
    DocAutoGenerated {
        typ: Type,
        replace_range: TextRange,
    },
}

fn doc_tag_name(host: &AnalysisHost<'_>, parent: &SyntaxNode) -> Option<ContextCompletions> {
    let Some(parent) = parent.parent() else {
        return Some(ContextCompletions::DocTag {
            replace_range: None,
        });
    };

    match parent.kind() {
        SyntaxKind::ParamTag => {}
        SyntaxKind::VarTag => {
            return Some(ContextCompletions::DocVarNames);
        }
        _ => {
            return Some(ContextCompletions::DocTag {
                replace_range: None,
            });
        }
    }

    let comment = parent.parent()?;
    if !ast::DocComment::can_cast(comment.kind()) {
        return None;
    }
    let range = comment.text_range();
    let symbol = host.doc_to_symbol().get(&range)?;
    let Ok(id) = host.get(*symbol).ty.to_function() else {
        return None;
    };

    Some(ContextCompletions::DocParamNames { id })
}

#[allow(clippy::too_many_lines)]
fn context_completions(
    host: &AnalysisHost,
    syntax: &SyntaxNode,
    offset: TextSize,
    trigger_char: Option<&str>,
) -> Option<ContextCompletions> {
    let Some(mut token) = syntax.token_at_offset(offset).left_biased() else {
        return Some(ContextCompletions::Statement);
    };

    // Inherently trigger char is None when this is true since we cannot have space between the cursor
    // and the character the cursor just wrote
    let touching = token.kind() != SyntaxKind::Whitespace;
    if !touching {
        let Some(prev_token) = token.prev_token() else {
            return Some(ContextCompletions::Statement);
        };

        token = prev_token;
    }

    match token.kind() {
        SyntaxKind::LineComment | SyntaxKind::BlockComment if touching => None,
        SyntaxKind::ColonColon => {
            let parent = token.parent()?;

            // e.g.
            // ::|
            // ::   |
            if ast::RootAccessExpression::can_cast(parent.kind()) {
                return Some(ContextCompletions::Root);
            }

            // e.g.
            // function abc::|
            // function abc::   |
            let part = ast::QualifiedNamePart::cast(parent)?;
            let name = part.name()?;
            let symbol = host.range_to_symbol().get(&name.syntax().text_range())?;

            Some(ContextCompletions::FromQualifiedName {
                typ: Some(host.get(*symbol).ty.clone()),
            })
        }
        SyntaxKind::String => {
            if !touching {
                return Some(ContextCompletions::Expression);
            }

            // if !matches!(trigger_char, None | Some("\"")) {
            //     return None;
            // }

            let Some(Type::Primitive(Primitive::String {
                kind,
                literal: Some(literal),
            })) = host.type_at(token.text_range())
            else {
                return None;
            };

            let expr = token.parent()?;
            if !ast::LiteralExpression::can_cast(expr.kind()) {
                let replace_range = TextRange::new(
                    host.get(literal).unquoted_range.start(),
                    token.text_range().end(),
                );
                return Some(ContextCompletions::InsideString {
                    kind,
                    replace_range,
                });
            }

            let index = expr.parent()?;
            if !ast::Index::can_cast(index.kind()) {
                let replace_range = TextRange::new(
                    host.get(literal).unquoted_range.start(),
                    token.text_range().end(),
                );
                return Some(ContextCompletions::InsideString {
                    kind,
                    replace_range,
                });
            }

            let parent = index.parent()?;
            if let Some(node) = ast::ElementAccessExpression::cast(parent) {
                let typ = host.type_at(node.object()?.syntax().text_range())?;
                let unquoted_range = host.get(literal).unquoted_range;
                let replace_range =
                    TextRange::new(unquoted_range.start(), index.text_range().end());

                Some(ContextCompletions::FromObjectAsString { typ, replace_range })
            } else {
                let replace_range = TextRange::new(
                    host.get(literal).unquoted_range.start(),
                    token.text_range().end(),
                );
                Some(ContextCompletions::InsideString {
                    kind,
                    replace_range,
                })
            }
        }
        SyntaxKind::Dot => {
            let parent = token.parent()?;

            let node = ast::MemberAccessExpression::cast(parent)?;

            let typ = host.type_at(node.object()?.syntax().text_range())?;
            Some(ContextCompletions::FromObject {
                typ,
                prefix_range: token.text_range().cover_offset(offset),
            })
        }
        SyntaxKind::FunctionKeyword if !touching => {
            let parent = token.parent()?;
            // function |
            if ast::FunctionStatement::can_cast(parent.kind()) {
                return Some(ContextCompletions::FromQualifiedName { typ: None });
            }

            // The rest are
            // local function |
            // (method) function |
            // (expression) function |
            // These should not have any completions since we're writing out the name
            None
        }
        SyntaxKind::LocalKeyword if !touching => Some(ContextCompletions::AfterLocal),
        SyntaxKind::StaticKeyword if !touching => Some(ContextCompletions::ClassAfterStatic),
        SyntaxKind::EnumKeyword | SyntaxKind::ConstKeyword if !touching => None,

        SyntaxKind::BaseKeyword
        | SyntaxKind::BreakKeyword
        | SyntaxKind::CaseKeyword
        | SyntaxKind::CatchKeyword
        | SyntaxKind::ClassKeyword
        | SyntaxKind::CloneKeyword
        | SyntaxKind::ConstKeyword
        | SyntaxKind::ContinueKeyword
        | SyntaxKind::DefaultKeyword
        | SyntaxKind::DeleteKeyword
        | SyntaxKind::DoKeyword
        | SyntaxKind::ElseKeyword
        | SyntaxKind::EnumKeyword
        | SyntaxKind::ExtendsKeyword
        | SyntaxKind::FalseKeyword
        | SyntaxKind::ForEachKeyword
        | SyntaxKind::ForKeyword
        | SyntaxKind::FunctionKeyword
        | SyntaxKind::IfKeyword
        | SyntaxKind::InKeyword
        | SyntaxKind::InstanceOfKeyword
        | SyntaxKind::LocalKeyword
        | SyntaxKind::NullKeyword
        | SyntaxKind::RawCallKeyword
        | SyntaxKind::ResumeKeyword
        | SyntaxKind::ReturnKeyword
        | SyntaxKind::StaticKeyword
        | SyntaxKind::SwitchKeyword
        | SyntaxKind::ThisKeyword
        | SyntaxKind::ThrowKeyword
        | SyntaxKind::TrueKeyword
        | SyntaxKind::TryKeyword
        | SyntaxKind::TypeOfKeyword
        | SyntaxKind::WhileKeyword
        | SyntaxKind::YieldKeyword
        | SyntaxKind::FileKeyword
        | SyntaxKind::LineKeyword
        | SyntaxKind::Identifier => {
            let mut parent = token.parent()?;
            if matches!(parent.kind(), SyntaxKind::Name | SyntaxKind::Error) {
                parent = parent.parent()?;
            }

            if !touching {
                if ast::ForEachValue::can_cast(parent.kind()) {
                    return Some(ContextCompletions::AfterForeachValue);
                }
                return Some(ContextCompletions::Expression);
            }

            // local a = {
            //    fun|
            // }
            if ast::SimpleName::can_cast(parent.kind()) {
                let property = ast::Property::cast(parent.parent()?)?;
                return match property.syntax().parent()?.kind() {
                    SyntaxKind::TableLiteralExpression => Some(ContextCompletions::Table),
                    SyntaxKind::ClassStatement | SyntaxKind::ClassExpression => {
                        if property.static_keyword().is_none() {
                            Some(ContextCompletions::Class)
                        } else {
                            Some(ContextCompletions::ClassAfterStatic)
                        }
                    }
                    _ => None,
                };
            }

            // const b| = 1;
            // local b = {
            //    function ab|
            // }
            if matches!(
                parent.kind(),
                SyntaxKind::LocalFunctionDeclaration
                    | SyntaxKind::Method
                    | SyntaxKind::Constructor
                    | SyntaxKind::ForeachKey
                    | SyntaxKind::ForeachValue
                    | SyntaxKind::ConstStatement
                    | SyntaxKind::EnumStatement
            ) {
                return None;
            }

            // local a| = 1
            // function abc(a|)
            if let Some(var) = ast::VariableDeclaration::cast(parent.clone()) {
                let local_decl = ast::LocalVariableDeclaration::cast(parent.parent()?)?;
                let first = local_decl.declarations().next()?;
                if first == var {
                    return Some(ContextCompletions::AfterLocal);
                }
                return None;
            }

            // ::  a|
            if ast::RootAccessExpression::can_cast(parent.kind()) {
                return Some(ContextCompletions::Root);
            }

            // function abc::wow::new|
            // function new|
            if let Some(qualified_name) = ast::QualifiedName::cast(parent.clone()) {
                if let Some(last) = qualified_name.parts().last() {
                    let name = last.name()?;
                    let symbol = host.range_to_symbol().get(&name.syntax().text_range())?;

                    return Some(ContextCompletions::FromQualifiedName {
                        typ: Some(host.get(*symbol).ty.clone()),
                    });
                }

                return Some(ContextCompletions::FromQualifiedName { typ: None });
            }

            // function abc::wow|::new
            if let Some(part) = ast::QualifiedNamePart::cast(parent.clone()) {
                let qualified_name = ast::QualifiedName::cast(part.syntax().parent()?)?;
                let mut last = None;
                for part in qualified_name.parts() {
                    if part.syntax().text_range().end() < offset {
                        last = Some(part);
                    } else {
                        break;
                    }
                }

                let name = last?.name()?;
                let symbol = host.range_to_symbol().get(&name.syntax().text_range())?;

                return Some(ContextCompletions::FromQualifiedName {
                    typ: Some(host.get(*symbol).ty.clone()),
                });
            }

            if ast::ForInitialiser::can_cast(parent.kind()) {
                return Some(ContextCompletions::ForInitialiser);
            }

            if ast::Stmt::can_cast(parent.kind()) {
                return Some(match parent.parent().map(|p| p.kind()) {
                    Some(SyntaxKind::SwitchStatement | SyntaxKind::CaseClause) => {
                        ContextCompletions::Switch
                    }
                    // Some(SyntaxKind::ForInitialiser) => ContextCompletions::ForInitialiser,
                    _ => ContextCompletions::Statement,
                });
            }

            if !ast::MemberPart::can_cast(parent.kind()) {
                return Some(ContextCompletions::Expression);
            }

            let Some(member_access) = parent.parent() else {
                return Some(ContextCompletions::Expression);
            };

            Some(
                if let Some(node) = ast::MemberAccessExpression::cast(member_access) {
                    let object_range = node.object()?.syntax().text_range();
                    let typ = host.type_at(object_range)?;
                    let prefix_range = node.dot_token().map_or_else(
                        || TextRange::new(object_range.end(), parent.text_range().start()),
                        |dot| TextRange::new(dot.text_range().start(), parent.text_range().start()),
                    );
                    ContextCompletions::FromObject { typ, prefix_range }
                } else {
                    ContextCompletions::Expression
                },
            )
        }
        SyntaxKind::CloseBrace | SyntaxKind::CloseParenthesis => {
            if trigger_char.is_some() {
                return None;
            }

            let parent = token.parent()?;

            // if (...) |
            if ast::Stmt::can_cast(parent.kind()) {
                Some(ContextCompletions::Statement)
            } else {
                // a = [wow() |]
                Some(ContextCompletions::Expression)
            }
        }
        SyntaxKind::Comma => match token.parent()?.kind() {
            SyntaxKind::TableLiteralExpression => Some(ContextCompletions::Table),
            SyntaxKind::ClassStatement | SyntaxKind::ClassExpression => {
                Some(ContextCompletions::Class)
            }
            SyntaxKind::ForEachStatement => Some(ContextCompletions::AfterForeachValue),
            SyntaxKind::ParameterList
            | SyntaxKind::LocalVariableDeclaration
            | SyntaxKind::EnumStatement => None,
            _ => Some(ContextCompletions::Expression),
        },

        SyntaxKind::OpenParenthesis => {
            match token.parent()?.kind() {
                // for (|)
                SyntaxKind::ForStatement => Some(ContextCompletions::ForInitialiser),
                // function a(|)
                SyntaxKind::ParameterList => None,
                _ => Some(ContextCompletions::Expression),
            }
        }

        SyntaxKind::LineFeed | SyntaxKind::Semicolon => {
            match token.parent()?.kind() {
                SyntaxKind::TableLiteralExpression => Some(ContextCompletions::Table),
                SyntaxKind::ClassStatement | SyntaxKind::ClassExpression => {
                    Some(ContextCompletions::Class)
                }
                //no default clause because no clauses below it make sense?
                SyntaxKind::SwitchStatement | SyntaxKind::CaseClause // | SyntaxKind::DefaultClause
                    => Some(ContextCompletions::Switch),
                SyntaxKind::ForEachStatement => Some(ContextCompletions::AfterForeachValue),
                SyntaxKind::EnumStatement => None,
                SyntaxKind::ForStatement => Some(ContextCompletions::Expression),
                _ => Some(ContextCompletions::Statement),
            }
        }

        SyntaxKind::DocOpenBracket
        | SyntaxKind::DocCloseBracket
        | SyntaxKind::DocOpenBrace
        | SyntaxKind::DocPipe => Some(ContextCompletions::DocType),
        SyntaxKind::DocCloseBrace => {
            let Some(parent) = token.parent() else {
                return Some(ContextCompletions::DocTag {
                    replace_range: None,
                });
            };

            if !ast::DocTagType::can_cast(parent.kind()) {
                return Some(ContextCompletions::DocTag {
                    replace_range: None,
                });
            }

            // e.g.
            // @param {type} |
            doc_tag_name(host, &parent)
        }
        SyntaxKind::DocText | SyntaxKind::DocAsterisk => {
            if trigger_char.is_some() {
                return None;
            }

            Some(ContextCompletions::DocTag {
                replace_range: None,
            })
        }
        SyntaxKind::DocAt => {
            // e.g
            // @| -> show
            // @  | -> don't show
            if !touching {
                return Some(ContextCompletions::DocTag {
                    replace_range: None,
                });
            }

            Some(ContextCompletions::DocTag {
                replace_range: token
                    .parent()
                    .and_then(ast::DocTagItem::cast)
                    .map(|i| i.syntax().text_range()),
            })
        }
        SyntaxKind::DocIdentifier => {
            let Some(parent) = token.parent() else {
                return Some(ContextCompletions::DocTag {
                    replace_range: None,
                });
            };

            // @param name| -> show names
            // @param name  | -> show tags
            if ast::DocName::can_cast(parent.kind()) {
                if !touching {
                    return Some(ContextCompletions::DocTag {
                        replace_range: None,
                    });
                }

                return doc_tag_name(host, &parent);
            }

            if !touching
                && ast::DocTagItem::can_cast(parent.kind())
                && let Some(completions) = doc_tag_name(host, &parent)
            {
                return Some(completions);
            }

            if ast::DocTypeName::can_cast(parent.kind()) {
                return Some(ContextCompletions::DocType);
            }

            Some(ContextCompletions::DocTag {
                replace_range: ast::DocTagItem::cast(parent).map(|i| i.syntax().text_range()),
            })
        }
        SyntaxKind::DocAsteriskSlash if !touching => Some(ContextCompletions::Statement),
        SyntaxKind::DocAsteriskSlash | SyntaxKind::DocSlashAsteriskAsterisk => {
            let tag =
                // We don't want to show tags after writing * in /**| */
                // since this will prevent the user from pressing enter to expand
                // the doc to the next line
                trigger_char
                    .is_none()
                    .then_some(ContextCompletions::DocTag {
                        replace_range: None,
                    });

            let Some(parent) = token.parent() else {
                return tag;
            };

            if !ast::DocComment::can_cast(parent.kind()) {
                return tag;
            }

            let range = parent.text_range();
            let Some(symbol) = host.doc_to_symbol().get(&range) else {
                return tag;
            };

            Some(ContextCompletions::DocAutoGenerated {
                typ: host.get(*symbol).ty.clone(),
                replace_range: range,
            })
        }

        _ => {
            if trigger_char.is_some() {
                return None;
            }

            Some(ContextCompletions::Expression)
        }
    }
}

#[derive(Debug, Default)]
struct FunctionCompletion {
    label: String,
    insert_text: Option<String>,
    insert_text_format: Option<InsertTextFormat>,
    command: Option<Command>,
}

fn modify_if_function(
    host: &AnalysisHost,
    syntax: &SyntaxNode,
    offset: TextSize,
    symbol: &Symbol,
    label: String,
    insert_text: Option<String>,
) -> FunctionCompletion {
    if has_parentheses_after(syntax, offset) {
        return FunctionCompletion {
            label,
            insert_text,
            ..Default::default()
        };
    }
    // we don't use host.to_function_id since
    // we don't want () autocompletion on classes and such
    let Ok(Primitive::Function(Some(id))) = Primitive::try_from(&symbol.ty) else {
        return FunctionCompletion {
            label,
            insert_text,
            ..Default::default()
        };
    };

    let modify = |mut label: String,
                  mut insert_text: Option<String>,
                  label_addition,
                  insert_text_addition| {
        if let Some(mut insert_text) = insert_text {
            label.push_str(label_addition);
            insert_text.push_str(insert_text_addition);
            (label, Some(insert_text))
        } else {
            insert_text = Some(format!("{label}{insert_text_addition}"));
            label.push_str(label_addition);
            (label, insert_text)
        }
    };

    let func = &host.get(id);

    if func.params.is_empty() && !matches!(func.params_state, ParamsState::VarArgs(_, _)) {
        let (label, insert_text) = modify(label, insert_text, "()", "()");
        return FunctionCompletion {
            label,
            insert_text,
            ..Default::default()
        };
    }

    let (label, insert_text) = modify(label, insert_text, "(…)", "($1)");

    FunctionCompletion {
        label,
        insert_text,
        insert_text_format: Some(InsertTextFormat::SNIPPET),
        // VSChode only
        command: Some(Command {
            title: "Trigger Signature Help".to_owned(),
            command: "editor.action.triggerParameterHints".to_owned(),
            arguments: None,
        }),
    }
}

fn has_parentheses_after(syntax: &SyntaxNode, offset: TextSize) -> bool {
    let Some(token) = syntax.token_at_offset(offset).left_biased() else {
        return false;
    };

    let Some(token) = token.next_token() else {
        return false;
    };

    match token.kind() {
        SyntaxKind::OpenParenthesis => true,
        SyntaxKind::Whitespace => {
            let Some(token) = token.next_token() else {
                return false;
            };

            token.kind() == SyntaxKind::OpenParenthesis
        }
        _ => false,
    }
}

fn symbol_tags(symbol: &Symbol) -> Option<Vec<CompletionItemTag>> {
    symbol
        .flags
        .contains(SymbolFlags::DEPRECATED)
        .then(|| vec![CompletionItemTag::DEPRECATED])
}

fn to_completion_kind(symbol: &Symbol) -> CompletionItemKind {
    match DisplayType::from(symbol) {
        DisplayType::Function => CompletionItemKind::FUNCTION,
        DisplayType::Class => CompletionItemKind::CLASS,
        DisplayType::Variable => CompletionItemKind::VARIABLE,
        DisplayType::Constant => CompletionItemKind::CONSTANT,
        DisplayType::Field => CompletionItemKind::FIELD,
        DisplayType::Enum => CompletionItemKind::ENUM,
        DisplayType::EnumMember => CompletionItemKind::ENUM_MEMBER,
    }
}

fn completions_flat(
    host: &AnalysisHost<'_>,
    syntax: &SyntaxNode,
    offset: TextSize,
) -> Vec<CompletionItem> {
    host.symbols_at(offset, true)
        .into_iter()
        .map(|(name, id)| {
            let label = name.into_string();
            let symbol = host.get(id);
            let kind = Some(to_completion_kind(symbol));
            let insert_text = None;
            let FunctionCompletion {
                label,
                insert_text,
                insert_text_format,
                command,
            } = modify_if_function(host, syntax, offset, symbol, label, insert_text);

            CompletionItem {
                label,
                kind,
                insert_text,
                command,
                insert_text_format,
                tags: symbol_tags(symbol),
                detail: Some(host.symbol_detail(id, offset)),
                documentation: Some(Documentation::MarkupContent(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: host.symbol_markdown(id, symbol.ty.clone()),
                })),
                ..Default::default()
            }
        })
        .collect()
}

fn completions_from_object(
    line_idx: &LineIndex,
    host: &AnalysisHost<'_>,
    syntax: &SyntaxNode,
    offset: TextSize,
    scope: ScopeId,
    typ: Type,
    prefix_range: TextRange,
) -> Vec<CompletionItem> {
    host.members_of_type(
        typ,
        FindSymbol::BeforeIfInExecutionRange(offset, scope),
        true,
    )
    .into_iter()
    .filter_map(|(name, id)| {
        let label = name.into_string();
        let symbol = host.get(id);
        let kind = Some(to_completion_kind(symbol));
        let tags = symbol_tags(symbol);
        let documentation = Some(Documentation::MarkupContent(MarkupContent {
            kind: MarkupKind::Markdown,
            value: host.symbol_markdown(id, symbol.ty.clone()),
        }));
        let detail = Some(host.symbol_detail(id, offset));

        if can_use_identifier(&label) {
            let insert_text = None;
            let FunctionCompletion {
                label,
                insert_text,
                insert_text_format,
                command,
            } = modify_if_function(host, syntax, offset, symbol, label, insert_text);

            return Some(CompletionItem {
                label,
                kind,
                insert_text,
                command,
                insert_text_format,
                tags,
                documentation,
                detail,
                ..Default::default()
            });
        }

        let insert_text = Some(format!("[\"{label}\"]"));
        let additional_text_edits = Some(vec![TextEdit {
            range: positions::range(line_idx, prefix_range)?,
            new_text: String::new(),
        }]);

        let FunctionCompletion {
            label,
            insert_text,
            insert_text_format,
            command,
        } = modify_if_function(host, syntax, offset, symbol, label, insert_text);

        Some(CompletionItem {
            label,
            kind,
            insert_text,
            command,
            insert_text_format,
            additional_text_edits,
            tags,
            documentation,
            detail,
            ..Default::default()
        })
    })
    .collect()
}

fn completions_from_qualified_name(
    host: &AnalysisHost<'_>,
    offset: TextSize,
    scope: ScopeId,
    typ: Option<Type>,
) -> Vec<CompletionItem> {
    let all_members = typ.map_or_else(
        || host.symbols_at(offset, false),
        |typ| {
            host.members_of_type(
                typ,
                FindSymbol::BeforeIfInExecutionRange(offset, scope),
                true,
            )
        },
    );

    all_members
        .into_iter()
        .filter_map(|(name, id)| {
            let symbol = host.get(id);
            if matches!(
                symbol.kind,
                SymbolKind::Local(_) | SymbolKind::Constant | SymbolKind::EnumMember
            ) {
                return None;
            }

            if !symbol.ty.intersects_flags(TypeFlags::HAS_MEMBERS) {
                return None;
            }

            Some(CompletionItem {
                label: format!("{name}::"),
                kind: Some(to_completion_kind(symbol)),
                ..Default::default()
            })
        })
        .collect()
}

fn completions_from_object_as_string(
    line_idx: &LineIndex,
    host: &AnalysisHost<'_>,
    syntax: &SyntaxNode,
    offset: TextSize,
    scope: ScopeId,
    typ: Type,
    replace_range: TextRange,
) -> Vec<CompletionItem> {
    host.members_of_type(
        typ,
        FindSymbol::BeforeIfInExecutionRange(offset, scope),
        true,
    )
    .into_iter()
    .filter_map(|(name, id)| {
        let label = name.into_string();
        let symbol = host.get(id);
        let kind = Some(to_completion_kind(symbol));

        let insert_text = Some(format!("{label}\"]"));
        let FunctionCompletion {
            label,
            insert_text,
            insert_text_format,
            command,
        } = modify_if_function(host, syntax, offset, symbol, label, insert_text);

        let text_edit = Some(CompletionTextEdit::Edit(TextEdit {
            range: positions::range(line_idx, replace_range)?,
            new_text: insert_text.expect("modify_if_function cannot convert Some to None"),
        }));

        Some(CompletionItem {
            label,
            kind,
            text_edit,
            command,
            insert_text_format,
            tags: symbol_tags(symbol),
            detail: Some(host.symbol_detail(id, offset)),
            documentation: Some(Documentation::MarkupContent(MarkupContent {
                kind: MarkupKind::Markdown,
                value: host.symbol_markdown(id, symbol.ty.clone()),
            })),
            ..Default::default()
        })
    })
    .collect()
}

fn completions_inside_string(
    line_idx: &LineIndex,
    host: &AnalysisHost,
    kind: StringKind,
    replace_range: TextRange,
) -> Vec<CompletionItem> {
    let Some(range) = positions::range(line_idx, replace_range) else {
        return Vec::new();
    };

    match kind {
        StringKind::Script => host
            .db()
            .script_literals()
            .iter()
            .map(|value| CompletionItem {
                label: value.clone(),
                kind: Some(CompletionItemKind::VALUE),
                text_edit: Some(CompletionTextEdit::Edit(TextEdit {
                    range,
                    new_text: format!("{value}\""),
                })),
                ..Default::default()
            })
            .collect(),

        _ => kind.values().map_or(vec![], |sets| {
            sets.iter()
                .flat_map(|set| set.1.iter())
                .map(|&value| CompletionItem {
                    label: value.to_owned(),
                    kind: Some(CompletionItemKind::VALUE),
                    text_edit: Some(CompletionTextEdit::Edit(TextEdit {
                        range,
                        new_text: format!("{value}\""),
                    })),
                    ..Default::default()
                })
                .collect()
        }),
    }
}

fn completions_root(
    host: &AnalysisHost<'_>,
    syntax: &SyntaxNode,
    offset: TextSize,
    scope: ScopeId,
) -> Vec<CompletionItem> {
    host.members_of_table(
        host.root_table(),
        FindSymbol::BeforeIfInExecutionRange(offset, scope),
        ImportMembers::Root,
        true,
    )
    .into_iter()
    .map(|(name, id)| {
        let label = name.into_string();
        let symbol = host.get(id);
        let kind = Some(to_completion_kind(symbol));
        let insert_text = None;
        let FunctionCompletion {
            label,
            insert_text,
            insert_text_format,
            command,
        } = modify_if_function(host, syntax, offset, symbol, label, insert_text);

        CompletionItem {
            label,
            kind,
            insert_text,
            command,
            insert_text_format,
            tags: symbol_tags(symbol),
            detail: Some(host.symbol_detail(id, offset)),
            documentation: Some(Documentation::MarkupContent(MarkupContent {
                kind: MarkupKind::Markdown,
                value: host.symbol_markdown(id, symbol.ty.clone()),
            })),
            ..Default::default()
        }
    })
    .collect()
}

fn completion_doc_tag(
    line_idx: &LineIndex,
    replace_range: Option<TextRange>,
) -> Vec<CompletionItem> {
    let tags = [
        "@param ",
        "@returns ",
        "@throws ",
        "@yields ",
        "@type ",
        "@varargs ",
        "@deprecated",
        "@hide",
        "@native",
        "@var ",
        "@const",
        "@extends ",
        "@static",
        "@this ",
        "@override",
        "@nodiscard",
    ];
    let range = replace_range.and_then(|r| positions::range(line_idx, r));
    tags.into_iter()
        .map(|name| CompletionItem {
            label: name.to_owned(),
            kind: Some(CompletionItemKind::KEYWORD),
            text_edit: range.map(|range| {
                CompletionTextEdit::Edit(TextEdit {
                    range,
                    new_text: name.to_owned(),
                })
            }),
            ..Default::default()
        })
        .collect()
}

fn completions_doc_type(host: &AnalysisHost<'_>, offset: TextSize) -> Vec<CompletionItem> {
    let tags = [
        "any",
        "integer",
        "float",
        "string",
        "bool",
        "table",
        "array",
        "class",
        "instance",
        "function",
        "null",
        "generator",
        "thread",
        "weakref",
        "this",
        // string literals
        "script",
        "attribute",
        "input",
        "output",
        "classname",
        "convar",
        "client_convar",
        "integer_property",
        "integer_array_property",
        "float_property",
        "float_array_property",
        "entity_property",
        "entity_array_property",
        "bool_property",
        "bool_array_property",
        "string_property",
        "string_array_property",
        "vector_property",
        "vector_array_property",
        "property",
        "property_array",
    ];

    let symbols = host.symbols_at(offset, false);

    tags.into_iter()
        .map(|name| CompletionItem {
            label: name.to_owned(),
            kind: Some(CompletionItemKind::KEYWORD),
            ..Default::default()
        })
        .chain(symbols.into_iter().filter_map(|(name, id)| {
            if !matches!(
                Primitive::try_from(&host.get(id).ty),
                Ok(Primitive::Class(_))
            ) {
                return None;
            }
            Some(CompletionItem {
                label: name.into_string(),
                kind: Some(CompletionItemKind::CLASS),
                ..Default::default()
            })
        }))
        .collect()
}

fn completions_doc_param_names(id: FunctionId, host: &AnalysisHost) -> Vec<CompletionItem> {
    host.get(id)
        .params
        .iter()
        .map(|id| {
            let label = host.get(*id).name.to_string();
            CompletionItem {
                label,
                kind: Some(CompletionItemKind::VARIABLE),
                ..Default::default()
            }
        })
        .collect()
}

fn completion_doc_auto_generated(
    line_idx: &LineIndex,
    host: &AnalysisHost<'_>,
    typ: &Type,
    replace_range: TextRange,
) -> Vec<CompletionItem> {
    let mut text = "/** ".to_owned();
    if let Ok(id) = typ.to_function() {
        let _ = write!(
            text,
            "\n * @type {{${{1:{}}}}}",
            host.type_to_str(
                typ.null_to_any(),
                TypeFormatFlags::NO_LITERALS_AND_FUNCTIONS
            ),
        );
        let mut stop_idx = 1u16;
        let func = host.get(id);

        for param in &func.params {
            stop_idx += 1;

            let symbol = host.get(*param);

            let _ = write!(
                text,
                "\n * @param {{${{{stop_idx}:{}}}}} {}",
                host.type_to_str(symbol.ty.null_to_any(), TypeFormatFlags::NO_LITERALS),
                symbol.name
            );
        }

        match &func.back {
            FunctionBack::Return(typ) => {
                if *typ != Type::NULL {
                    stop_idx += 1;

                    let _ = write!(
                        text,
                        "\n * @returns {{${{{stop_idx}:{}}}}}",
                        host.type_to_str(typ.null_to_any(), TypeFormatFlags::NO_LITERALS)
                    );
                }
            }
            FunctionBack::Yield(typ) => {
                stop_idx += 1;

                let _ = write!(
                    text,
                    "\n * @yields {{${{{stop_idx}:{}}}}}",
                    host.type_to_str(typ.null_to_any(), TypeFormatFlags::NO_LITERALS)
                );
            }
        }

        if let Some(throws) = &func.throws {
            stop_idx += 1;

            let _ = write!(
                text,
                "\n * @throws {{${{{stop_idx}:{}}}}}",
                host.type_to_str(throws, TypeFormatFlags::all())
            );
        }

        let _ = write!(text, "\n */");
    } else {
        let _ = write!(
            text,
            "@type {{${{1:{}}}}} */",
            host.type_to_str(typ.null_to_any(), TypeFormatFlags::NO_LITERALS),
        );
    }

    let additional_text_edits = positions::range(line_idx, replace_range).map(|range| {
        vec![TextEdit {
            range,
            new_text: String::new(),
        }]
    });

    vec![CompletionItem {
        label: "Autogenerated Type Doc Comment ...".to_owned(),
        kind: Some(CompletionItemKind::TEXT),
        insert_text: Some(text),
        insert_text_format: Some(InsertTextFormat::SNIPPET),
        additional_text_edits,
        ..Default::default()
    }]
}
