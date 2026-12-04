use std::collections::HashMap;

use analyser::{
    Analysable, AnalysisHost, LocalKind, SymbolKind, Type, VScriptDatabase, can_use_identifier,
    parse, token_name_range,
};
use db::file_iter;
use line_index::TextRange;
use lsp_types::{RenameParams, TextEdit, Url, WorkspaceEdit};
use smallvec::{SmallVec, smallvec};
use sq_3_parser::{
    AstNode, SyntaxKind, SyntaxToken,
    ast::{self, IsFunction},
};

use crate::positions;

pub fn handle_rename<Db: VScriptDatabase>(
    db: &Db,
    params: RenameParams,
) -> anyhow::Result<Option<WorkspaceEdit>> {
    let uri = params.text_document_position.text_document.uri;
    let file = db
        .get_file(&uri)
        .ok_or_else(|| anyhow::format_err!("File not found in workspace"))?;
    let host = AnalysisHost::new(db, file);

    let line_idx = positions::line_index(db, file);
    let offset = positions::text_size(line_idx, params.text_document_position.position)
        .ok_or_else(|| anyhow::format_err!("Position is out of bounds"))?;

    let syntax = parse(db, file).syntax();
    let token = syntax
        .token_at_offset(offset)
        .right_biased()
        .ok_or_else(|| anyhow::format_err!("No token found"))?;

    let range = token_name_range(&token);

    let Some(symbol_id) = host.symbol_at(range) else {
        return Ok(None);
    };

    if host.get(symbol_id).kind == SymbolKind::Local(LocalKind::VariedArgs) {
        return Ok(None);
    }

    let name = file.text(db)[range.start().into()..range.end().into()].to_string();
    let new_name = params.new_name;
    let is_identifier = can_use_identifier(&new_name);

    let mut changes: HashMap<Url, Vec<TextEdit>> = HashMap::new();

    let symbol = host.get(symbol_id);

    if matches!(symbol.kind, SymbolKind::Local(_)) {
        if !is_identifier {
            return Err(anyhow::format_err!(
                "Name of local variables must only contain alphanumeric characters and no numbers at the start"
            ));
        }

        if let Some(ranges) = host.symbol_to_ranges().get(&symbol_id) {
            for &text_range in ranges {
                let range = positions::range(line_idx, text_range).ok_or_else(|| {
                    anyhow::format_err!("Couldn't convert text range to lsp range")
                })?;

                changes.entry(uri.clone()).or_default().push(TextEdit {
                    range,
                    new_text: new_name.clone(),
                });
            }
        }

        if changes.is_empty() {
            return Ok(None);
        }

        return Ok(Some(WorkspaceEdit {
            changes: Some(changes),
            ..Default::default()
        }));
    }

    if (matches!(symbol.kind, SymbolKind::Constant) || matches!(symbol.ty, Type::Enum(_)))
        && !is_identifier
    {
        return Err(anyhow::format_err!(
            "Enum names/members and constants must only contain alphanumeric characters and no numbers at the start to be able to access them at the compile time"
        ));
    }

    for (uri, candidate_file) in file_iter(db) {
        let text = candidate_file.text(db);
        if !text.contains(&*name) {
            continue;
        }

        let candidate_host = AnalysisHost::new(db, candidate_file);

        let Some(ranges) = candidate_host.symbol_to_ranges().get(&symbol_id) else {
            continue;
        };

        let candidate_syntax = parse(db, candidate_file).syntax();
        let candidate_line_idx = positions::line_index(db, candidate_file);
        // bidirectional

        // abc <- 1
        // this["abc"]

        // smth.abc
        // smth["abc"]

        // in case smth uses ["abc"] access already, skip identifier -> identifier renames

        // ::abc <- 1
        // getroottable()["abc"]

        // {
        //   abc = 1
        // }
        // {
        //   "abc": 1
        // }

        // class A {
        //   abc = 1
        // }
        // class A {
        //   ["abc"] = 1
        // }

        for &text_range in ranges {
            let Some(token) = candidate_syntax
                .token_at_offset(text_range.start())
                .right_biased()
            else {
                return Err(anyhow::format_err!("Couldn't find token at the text range"));
            };

            let edits = if is_identifier {
                rename_edit_identifier(&token, text_range, &new_name)
            } else {
                rename_edit_non_identifier(&token, text_range, &new_name)
            };

            let Some(edits) = edits else {
                continue;
            };

            for (edit_range, new_text) in edits {
                let range = positions::range(candidate_line_idx, edit_range).ok_or_else(|| {
                    anyhow::format_err!("Couldn't convert text range to lsp range")
                })?;

                changes
                    .entry(uri.clone())
                    .or_default()
                    .push(TextEdit { range, new_text });
            }
        }
    }

    if changes.is_empty() {
        Ok(None)
    } else {
        Ok(Some(WorkspaceEdit {
            changes: Some(changes),
            ..Default::default()
        }))
    }
}

// Todo: change non identifier -> identifier sites?
#[allow(clippy::unnecessary_wraps)]
fn rename_edit_identifier(
    #[allow(unused_variables)] token: &SyntaxToken,
    text_range: TextRange,
    new_name: &str,
) -> Option<SmallVec<[(TextRange, String); 2]>> {
    Some(smallvec![(text_range, new_name.to_owned())])
}

fn rename_edit_non_identifier(
    token: &SyntaxToken,
    text_range: TextRange,
    new_name: &str,
) -> Option<SmallVec<[(TextRange, String); 2]>> {
    if token.kind() == SyntaxKind::String {
        return Some(smallvec![(text_range, new_name.to_owned())]);
    }

    let name = token.parent()?;
    if !ast::Name::can_cast(name.kind()) {
        return None;
    }

    let simple = name.parent()?;
    if ast::MemberPart::can_cast(simple.kind())
        && let Some(member_access) = ast::MemberAccessExpression::cast(simple.parent()?)
    {
        let mut result = smallvec![(text_range, format!("[\"{new_name}\"]"))];
        if let Some(dot) = member_access.dot_token() {
            result.push((dot.text_range(), String::new()));
        }
        return Some(result);
    }

    if let Some(method) = ast::Method::cast(simple.clone()) {
        let mut result = smallvec![(text_range, String::new())];

        let container = simple.parent()?;

        let before_function = TextRange::empty(method.function_token()?.text_range().start());
        if ast::TableLiteralExpression::can_cast(container.kind()) {
            result.push((before_function, format!("\"{new_name}\": ")));
        } else {
            result.push((before_function, format!("[\"{new_name}\"] = ")));
        }
        return Some(result);
    }

    if let Some(root) = ast::RootAccessExpression::cast(simple.clone()) {
        let mut result = smallvec![(text_range, format!("[\"{new_name}\"]"))];

        if let Some(colon_colon) = root.colon_colon_token() {
            result.push((colon_colon.text_range(), "getroottable()".to_owned()));
        }

        return Some(result);
    }

    if !ast::SimpleName::can_cast(simple.kind()) {
        // Todo: There's no guaranteee that the symbol came from `this`
        // it needs to check whether it came from getroottable or delegates
        return Some(smallvec![(text_range, format!("this[\"{new_name}\"]"))]);
    }

    let property = ast::Property::cast(simple.parent()?)?;

    let container = property.syntax().parent()?;

    if ast::TableLiteralExpression::can_cast(container.kind()) {
        // { abc = 1 }  ->  { "new name": 1 }
        let mut result = smallvec![(text_range, format!("\"{new_name}\""))];
        if let Some(eq) = property.equals_token() {
            result.push((eq.text_range(), ":".to_owned()));
        }
        return Some(result);
    }
    // class A { abc = 1 }  ->  class A { ["new name"] = 1 }
    Some(smallvec![(text_range, format!("[\"{new_name}\"]"))])
}
