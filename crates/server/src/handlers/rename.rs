use std::collections::HashMap;

use analyser::{
    Analysable, AnalysisHost, LocalKind, SymbolKind, Type, VScriptDatabase, can_use_identifier,
    parse, token_name_range,
};
use db::file_iter;
use lsp_types::{RenameParams, TextEdit, Url, WorkspaceEdit};
use sq_3_parser::SyntaxKind;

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

    let indexed_text = format!("[\"{new_name}\"]");

    for (uri, candidate_file) in file_iter(db) {
        let text = candidate_file.text(db);
        if !text.contains(&*name) {
            continue;
        }

        let candidate_host = AnalysisHost::new(db, candidate_file);

        let Some(ranges) = candidate_host.symbol_to_ranges().get(&symbol_id) else {
            continue;
        };

        let candidate_syntax = parse(db, file).syntax();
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

            let new_text = if token.kind() == SyntaxKind::Identifier && !is_identifier {
                indexed_text.clone()
            } else {
                new_name.clone()
            };

            let range = positions::range(candidate_line_idx, text_range)
                .ok_or_else(|| anyhow::format_err!("Couldn't convert text range to lsp range"))?;

            changes
                .entry(uri.clone())
                .or_default()
                .push(TextEdit { range, new_text });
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
