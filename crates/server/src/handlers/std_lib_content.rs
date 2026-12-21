use analyser::{BUILTINS, FOLDED, SQUIRREL, VSCRIPT, VScriptDatabase};

use crate::StdlibContentParams;

pub fn handle_stdlib_content<Db: VScriptDatabase>(
    _db: &Db,
    params: StdlibContentParams,
) -> anyhow::Result<Option<String>> {
    let content = match params.url.path() {
        "/builtins.nut" => Some(BUILTINS),
        "/squirrel.nut" => Some(SQUIRREL),
        "/vscript.nut" => Some(VSCRIPT),
        "/folded.nut" => Some(FOLDED),
        _ => None,
    };

    Ok((params.url.scheme() == "squirrel-stdlib")
        .then_some(content)
        .flatten()
        .map(str::to_owned))
}
