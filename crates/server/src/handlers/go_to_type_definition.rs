use analyser::{Analysable, AnalysisHost, ArenaId, VScriptDatabase, parse, token_name_range};
use lsp_types::{
    Location,
    request::{GotoTypeDefinitionParams, GotoTypeDefinitionResponse},
};

use crate::positions;

pub fn handle_go_to_type_definition<Db: VScriptDatabase>(
    db: &Db,
    params: GotoTypeDefinitionParams,
) -> anyhow::Result<Option<GotoTypeDefinitionResponse>> {
    let uri = params.text_document_position_params.text_document.uri;
    let file = db
        .get_file(&uri)
        .ok_or_else(|| anyhow::format_err!("File not found in workspace"))?;
    let host = AnalysisHost::new(db, file);

    let line_idx = positions::line_index(db, file);
    let offset = positions::text_size(line_idx, params.text_document_position_params.position)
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

    let symbol = host.get(symbol_id);
    let locations: Vec<Location> = host
        .type_to_symbols(&symbol.ty)
        .into_iter()
        .filter_map(|id| {
            let file = id.file();
            let line_idx = positions::line_index(db, file);
            let name_range = host.get(id).name_range;

            let uri = db.get_url(&file)?;
            // .ok_or_else(|| anyhow::format_err!("Definition file wasn't found in workspace"))?;
            Some(Location {
                uri,
                range: positions::range(line_idx, name_range)?,
            })
        })
        .collect();

    Ok(match locations.len() {
        0 => None,
        1 => Some(GotoTypeDefinitionResponse::Scalar(
            locations.into_iter().next().expect("Length is 1"),
        )),
        _ => Some(GotoTypeDefinitionResponse::Array(locations)),
    })
}
