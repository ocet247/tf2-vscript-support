use analyser::{
    Analysable, AnalysisHost, ArenaId, Primitive, SymbolKind, Type, VScriptDatabase, parse,
    token_name_range,
};
use db::file_iter;
use lsp_types::{Location, ReferenceParams};

use crate::positions;

pub fn handle_references<Db: VScriptDatabase>(
    db: &Db,
    params: ReferenceParams,
) -> anyhow::Result<Option<Vec<Location>>> {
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

    let Some(reference_id) = host.symbol_at(range) else {
        return Ok(None);
    };
    let reference = host.get(reference_id);
    // can't do token.text() if the token is a string that got unquoted
    let name_range = reference.name_range;

    let mut all_locations = Vec::new();
    if matches!(reference.kind, SymbolKind::Local(_)) {
        if let Some(ranges) = host.symbol_to_ranges().get(&reference_id) {
            for text_range in ranges {
                if *text_range == name_range {
                    continue;
                }

                let Some(range) = positions::range(line_idx, *text_range) else {
                    continue;
                };

                all_locations.push(Location {
                    range,
                    uri: uri.clone(),
                });
            }
        }

        if all_locations.is_empty() {
            return Ok(None);
        }

        return Ok(Some(all_locations));
    }

    let name = reference.name.as_ref();
    let class_name = if name == "constructor" {
        reference.ty.to_function().ok().and_then(|function_id| {
            match host.get(function_id).imp.as_ref().map(|i| &i.this) {
                Some(
                    Type::Primitive(Primitive::Class(Some(class_id)))
                    | Type::Primitive(Primitive::Instance(Some(class_id))),
                ) => host
                    .get(*class_id)
                    .symbol
                    .map(|s| host.get(s).name.as_ref()),
                _ => None,
            }
        })
    } else {
        None
    };

    for (uri, candidate_file) in file_iter(db) {
        let text = candidate_file.text(db);
        if !text.contains(name) && class_name.is_none_or(|name| !text.contains(name)) {
            continue;
        }

        let candidate_analysis = AnalysisHost::new(db, candidate_file);

        let Some(ranges) = candidate_analysis.symbol_to_ranges().get(&reference_id) else {
            continue;
        };

        let line_idx = positions::line_index(db, candidate_file);

        for &text_range in ranges {
            if candidate_file == reference_id.file() && text_range == name_range {
                continue;
            }

            let Some(range) = positions::range(line_idx, text_range) else {
                continue;
            };

            all_locations.push(Location {
                range,
                uri: uri.clone(),
            });
        }
    }

    if all_locations.is_empty() {
        Ok(None)
    } else {
        Ok(Some(all_locations))
    }
}
