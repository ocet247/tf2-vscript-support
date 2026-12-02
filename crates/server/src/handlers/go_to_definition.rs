use analyser::{
    Analysable, AnalysisHost, ArenaId, Primitive, StringKind, Type, VScriptDatabase, parse,
    token_name_range,
};
use lsp_types::{GotoDefinitionParams, GotoDefinitionResponse, Location, Range};
use sq_3_parser::SyntaxKind;

use crate::positions;

pub fn handle_go_to_definition<Db: VScriptDatabase>(
    db: &Db,
    params: GotoDefinitionParams,
) -> anyhow::Result<Option<GotoDefinitionResponse>> {
    let uri = params.text_document_position_params.text_document.uri;
    dbg!(&uri);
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

    // Bru?
    if matches!(
        token.kind(),
        SyntaxKind::String | SyntaxKind::VerbatimString
    ) && let Some(Type::Primitive(Primitive::String {
        kind,
        literal: Some(literal),
    })) = host.type_at(token.text_range())
        && kind == StringKind::Script
        && let Ok(script) = host.db().get_script(&host.get(literal).text)
    {
        let uri = db
            .get_url(&script)
            .ok_or_else(|| anyhow::format_err!("Definition file wasn't found in workspace"))?;

        return Ok(Some(GotoDefinitionResponse::Scalar(Location {
            range: Range::default(),
            uri,
        })));
    }

    let range = token_name_range(&token);
    let Some(id) = host.symbol_at(range) else {
        return Ok(None);
    };

    let file = id.file();
    let line_idx = positions::line_index(db, file);
    let symbol = host.get(id);

    let uri = db
        .get_url(&file)
        .ok_or_else(|| anyhow::format_err!("Definition file wasn't found in workspace"))?;

    let range = positions::range(line_idx, symbol.name_range).ok_or_else(|| {
        anyhow::format_err!("Couldn't convert text range to lsp range for definition file")
    })?;

    dbg!(&uri);

    Ok(Some(GotoDefinitionResponse::Scalar(Location {
        range,
        uri,
    })))
}
