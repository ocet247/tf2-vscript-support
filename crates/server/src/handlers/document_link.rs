use analyser::{Analysable, AnalysisHost, Primitive, StringKind, Type, VScriptDatabase};
use lsp_types::{DocumentLink, DocumentLinkParams};

use crate::positions;

pub fn handle_document_link<Db: VScriptDatabase>(
    db: &Db,
    params: DocumentLinkParams,
) -> anyhow::Result<Option<Vec<DocumentLink>>> {
    let uri = params.text_document.uri;
    let file = db
        .get_file(&uri)
        .ok_or_else(|| anyhow::format_err!("File not found in workspace"))?;
    let host = AnalysisHost::new(db, file);

    let line_idx = positions::line_index(db, file);

    let links: Vec<_> = host
        .range_to_type()
        .values()
        .filter_map(|ty| {
            let Type::Primitive(Primitive::String {
                kind,
                literal: Some(literal),
            }) = ty
            else {
                return None;
            };

            if *kind != StringKind::Script {
                return None;
            }

            let literal = host.get(*literal);
            let script = host.db().get_script(&literal.text).ok()?;
            let url = db.get_url(&script)?;

            Some(DocumentLink {
                range: positions::range(line_idx, literal.unquoted_range)?,
                target: Some(url),
                tooltip: Some("Open file".to_owned()),
                data: None,
            })
        })
        .collect();

    if links.is_empty() {
        Ok(None)
    } else {
        Ok(Some(links))
    }
}
