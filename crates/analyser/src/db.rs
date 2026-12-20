use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Instant,
};

use db::{BaseDatabase, DashMap, File, Url};
use rustc_hash::FxHashMap;
use salsa::Setter;
use sq_3_parser::Parse;

use crate::{
    Analysable, Analysis, AnalysisHost, SymbolFlags,
    analyser::Analyser,
    arena::{ArenaId, FunctionId, SymbolId},
    imports::{Import, Workspace, import_list},
    symbol::{FlatSymbolTable, to_flat_symbol_table},
    types::{Primitive, Type},
};

#[derive(Debug, Default, Clone)]
enum ScriptsState {
    #[default]
    NoRootSpecified,
    InvalidRoot,
    Specified {
        scripts_url: Option<Url>,
        custom_urls: Option<Vec<Url>>,
        downloads_url: Option<Url>,
    },
}

#[salsa::db]
#[derive(Default, Clone)]
pub struct Database {
    storage: salsa::Storage<Self>,
    config: VScriptDbConfig,
    files: Arc<DashMap<Url, File>>,
    urls: Arc<DashMap<File, Url>>,
    builtins: Option<Arc<Builtins>>,
    workspace: Option<Workspace>,
    scripts_state: ScriptsState,
    builtints_lib: Option<File>,
    squirrel_lib: Option<File>,
    vscript_lib: Option<File>,
    folded_lib: Option<File>,
    native_functions: Arc<FxHashMap<FunctionId, NativeFunction>>,
}

impl salsa::Database for Database {}
impl std::panic::RefUnwindSafe for Database {}

#[salsa::db]
impl BaseDatabase for Database {
    fn get_files(&self) -> &DashMap<Url, File> {
        &self.files
    }

    fn get_urls(&self) -> &DashMap<File, Url> {
        &self.urls
    }
}

#[derive(Debug, Clone)]
pub struct Builtin {
    pub symbol: SymbolId,
    pub members: FlatSymbolTable,
}

#[derive(Debug, Clone)]
pub struct Builtins {
    pub integer: Builtin,
    pub float: Builtin,
    pub boolean: Builtin,
    pub string: Builtin,
    pub array: Builtin,
    pub table: Builtin,
    pub function: Builtin,
    pub class: Builtin,
    pub instance: Builtin,
    pub generator: Builtin,
    pub thread: Builtin,
    pub weakref: Builtin,
    pub null: Builtin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeFunction {
    GetRootTable,
    GetConstTable,
    Type,
    SetDelegate,
    Bindenv,
    NewThread,
    // CopySelf,
    Array,
    ArrayExtend,
    ArrayReturnItem,
    // VScript
    IncludeScript,
    DoIncludeScript,
    CreateEntity,
    FindEntity,
}

#[salsa::db]
pub trait VScriptDatabase: BaseDatabase {
    fn builtins(&self) -> Option<&Builtins>;
    fn builtins_lib(&self) -> Option<File>;
    fn squirrel_lib(&self) -> Option<File>;
    fn vscript_lib(&self) -> Option<File>;
    fn folded_lib(&self) -> Option<File>;

    fn workspace(&self) -> Workspace;
    fn sync_workspace(&mut self);

    fn check_native(&self, id: FunctionId) -> Option<NativeFunction>;
    fn instance_from_vscript_lib(&self, text: &str) -> Option<Type>;

    fn config(&self) -> &VScriptDbConfig;
    fn update_config(&mut self, config: VScriptDbConfig);
    fn update_tf2_root(&mut self);

    /// # Errors
    /// If the script path is absent, has a bad extension, or can't be opened.
    fn get_script(&self, path: &str) -> Result<File, String>;
    fn script_literals(&self) -> Vec<String>;
}

fn path_to_url(base: &Url, path: &Path) -> Option<Url> {
    let mut url = base.clone();
    let mut segments = url.path_segments_mut().ok()?;

    segments.pop_if_empty();

    for component in path.components() {
        let std::path::Component::Normal(part) = component else {
            return None;
        };

        segments.push(part.to_str()?);
    }

    drop(segments);

    Some(url)
}

#[allow(clippy::unwrap_used, clippy::missing_panics_doc)]
#[salsa::db]
impl VScriptDatabase for Database {
    fn builtins_lib(&self) -> Option<File> {
        self.builtints_lib
    }

    fn builtins(&self) -> Option<&Builtins> {
        self.builtins.as_deref()
    }

    fn squirrel_lib(&self) -> Option<File> {
        self.squirrel_lib
    }

    fn vscript_lib(&self) -> Option<File> {
        self.vscript_lib
    }

    fn folded_lib(&self) -> Option<File> {
        self.folded_lib
    }

    fn workspace(&self) -> Workspace {
        // dbg!(&self.workspace);
        self.workspace
            .expect("workspace is created in Database::new")
    }

    fn sync_workspace(&mut self) {
        let mut entries: Vec<(Url, File)> = self
            .get_files()
            .iter()
            .map(|e| (e.key().clone(), *e.value()))
            .collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0)); // deterministic: DashMap order isn't
        let files = entries.into_iter().map(|(_, f)| f).collect();
        let ws = self.workspace();
        ws.set_files(self).to(files);
    }

    fn check_native(&self, id: FunctionId) -> Option<NativeFunction> {
        self.native_functions.get(&id).copied()
    }

    fn config(&self) -> &VScriptDbConfig {
        &self.config
    }

    fn update_config(&mut self, config: VScriptDbConfig) {
        if config.tf2_root_url == self.config.tf2_root_url {
            self.config = config;
        } else {
            self.config = config;
            self.update_tf2_root();
            self.sync_workspace();
        }
    }

    fn update_tf2_root(&mut self) {
        self.load_all_scripts();
    }

    fn get_script(&self, path_text: &str) -> Result<File, String> {
        let (scripts_url, custom_urls, downloads_url) = match &self.scripts_state {
            ScriptsState::NoRootSpecified => {
                return Err("No tf2 root installation directory specified".to_owned());
            }
            ScriptsState::InvalidRoot => {
                return Err("Invalid tf2 root installation directory".to_owned());
            }
            ScriptsState::Specified {
                scripts_url,
                custom_urls,
                downloads_url,
            } => (scripts_url, custom_urls, downloads_url),
        };

        let path = path_text.replace('\\', "/");

        let mut normalised = Vec::new();

        for part in path.split('/') {
            match part {
                "" => {}
                "." => return Err("`.` segments not allowed".into()),
                ".." => return Err("`..` segments not allowed".into()),
                part => normalised.push(part),
            }
        }

        if normalised.is_empty() {
            return Err("Empty script path".into());
        }

        let mut path = normalised.join("/");

        if let Some((_, ext)) = path.rsplit_once('.') {
            if ext != "nut" {
                return Err("Script path must either have no or '.nut' extension".into());
            }
        } else {
            path.push_str(".nut");
        }

        for scripts_url in custom_urls
            .iter()
            .flatten()
            .chain(scripts_url.iter())
            .chain(downloads_url.iter())
        {
            let Ok(url) = scripts_url.join(&path) else {
                continue;
            };

            if let Some(entry) = self.get_files().get(&url) {
                return Ok(*entry.value());
            }
        }

        Err(format!("Script not found: {path}"))
    }

    fn script_literals(&self) -> Vec<String> {
        let ScriptsState::Specified {
            scripts_url,
            custom_urls,
            downloads_url,
        } = &self.scripts_state
        else {
            return Vec::new();
        };

        let mut literals = Vec::new();

        for prefix in custom_urls
            .iter()
            .flatten()
            .chain(scripts_url.iter())
            .chain(downloads_url.iter())
        {
            for entry in self.get_files().iter() {
                let url = entry.key();
                let Some(relative) = url.path().strip_prefix(prefix.path()) else {
                    continue;
                };

                if !std::path::Path::new(relative)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("nut"))
                {
                    continue;
                }

                literals.push(relative[..relative.len() - 4].to_owned());
            }
        }

        literals.sort();
        literals.dedup();
        literals
    }

    fn instance_from_vscript_lib(&self, class: &str) -> Option<Type> {
        let vscript_lib = self.vscript_lib()?;

        let symbol = self.find_symbol(vscript_lib, &[class])?;
        let ty = &symbol.get_data(self).ty;

        let Ok(id) = ty.to_class() else {
            log::warn!("Trying to get type of '{class}' but it doesn't point to a class");
            return None;
        };

        Some(Type::Primitive(Primitive::Instance(Some(id))))
    }
}

#[derive(Debug, Default, Clone)]
pub struct VScriptDbInitConfig {
    pub std_lib_url: Option<Url>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum UnusedVariables {
    Warn,
    #[default]
    Hint,
    Off,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum UnreachableCode {
    #[default]
    Warn,
    Hint,
    Off,
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Default, Clone)]
pub struct VScriptDbConfig {
    pub tf2_root_url: Option<Url>,
    pub unused_variables: UnusedVariables,
    pub unreachable_code: UnreachableCode,
    pub type_hints: bool,
    pub parameter_hints: bool,
    pub enum_member_value_hints: bool,
    pub return_value_hints: bool,
    pub workspace_diagnostics: bool,
}

impl Database {
    #[must_use]
    pub fn new(config: VScriptDbInitConfig) -> Self {
        let mut this = Self::default();
        this.workspace = Some(Workspace::new(&this, Vec::new()));

        let mut native_functions = FxHashMap::default();
        let Some(lib_path) = config.std_lib_url else {
            log::error!("Missing stdLibPath initialization option");
            return this;
        };

        match this.init_builtins(&lib_path, "builtins.nut") {
            Some(builtins) => this.fill_builtins_native_functions(builtins, &mut native_functions),
            None => log::error!("Missing 'builtins.nut' in the standard library directory"),
        }

        match this.init_lib_file(&lib_path, "squirrel.nut") {
            Some(lib) => {
                this.squirrel_lib = Some(lib);
                this.fill_squirrel_native_functions(lib, &mut native_functions);
            }
            None => log::error!("Missing 'squirrel.nut' in the standard library directory"),
        }

        match this.init_lib_file(&lib_path, "vscript.nut") {
            Some(lib) => {
                this.vscript_lib = Some(lib);
                this.fill_vscript_native_functions(lib, &mut native_functions);
            }
            None => log::error!("Missing 'vscript.nut' in the standard library directory"),
        }

        this.native_functions = Arc::new(native_functions);

        match this.init_lib_file(&lib_path, "folded.nut") {
            Some(file) => this.folded_lib = Some(file),
            None => log::error!("Missing 'folded.nut' in the standard library directory"),
        }

        this
    }

    fn load_script_dir(&mut self, scripts_dir: &Path, scripts_url: &Url) {
        for entry in walkdir::WalkDir::new(scripts_dir)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file())
            .filter(|e| e.path().extension().and_then(|e| e.to_str()) == Some("nut"))
        {
            let path = entry.path();

            let Ok(relative_path) = path.strip_prefix(scripts_dir) else {
                continue;
            };

            let Some(url) = path_to_url(scripts_url, relative_path) else {
                continue;
            };

            let Ok(text) = std::fs::read_to_string(path) else {
                continue;
            };

            self.open_file(url, text);
        }
    }

    fn load_all_scripts(&mut self) {
        let Some(root_url) = self.config.tf2_root_url.as_ref() else {
            self.scripts_state = ScriptsState::NoRootSpecified;
            return;
        };

        let Ok(scripts_url) = root_url.join("tf/scripts/vscripts/") else {
            self.scripts_state = ScriptsState::InvalidRoot;
            return;
        };

        let Ok(downloads_url) = root_url.join("tf/download/scripts/vscripts/") else {
            self.scripts_state = ScriptsState::InvalidRoot;
            return;
        };

        let Ok(custom_url) = root_url.join("tf/custom/") else {
            self.scripts_state = ScriptsState::InvalidRoot;
            return;
        };

        let Ok(scripts_dir) = scripts_url.to_file_path() else {
            self.scripts_state = ScriptsState::InvalidRoot;
            return;
        };

        let Ok(downloads_dir) = downloads_url.to_file_path() else {
            self.scripts_state = ScriptsState::InvalidRoot;
            return;
        };

        let Ok(custom_dir) = custom_url.to_file_path() else {
            self.scripts_state = ScriptsState::InvalidRoot;
            return;
        };

        let mut custom_urls = Vec::new();
        if custom_dir.exists()
            && let Ok(entries) = std::fs::read_dir(&custom_dir)
        {
            let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
            entries.sort_by_key(|entry| entry.file_name());

            for entry in entries {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }

                let relative_path = PathBuf::from(entry.file_name()).join("scripts/vscripts");

                let Some(mut custom_scripts_url) = path_to_url(&custom_url, &relative_path) else {
                    continue;
                };
                if let Ok(mut segments) = custom_scripts_url.path_segments_mut() {
                    segments.pop_if_empty();
                    segments.push("");
                }
                let custom_scripts_dir = custom_scripts_url.to_file_path().ok();

                if let Some(custom_scripts_dir) = custom_scripts_dir
                    && custom_scripts_dir.is_dir()
                {
                    custom_urls.push(custom_scripts_url);
                }
            }
        }

        let scripts_url = scripts_dir.is_dir().then_some(scripts_url);
        if let Some(scripts_url) = &scripts_url {
            self.load_script_dir(&scripts_dir, &scripts_url);
        }
        for custom_url in &custom_urls {
            let Ok(custom_scripts_dir) = custom_url.to_file_path() else {
                continue;
            };
            self.load_script_dir(&custom_scripts_dir, custom_url);
        }

        let downloads_url = downloads_dir.is_dir().then_some(downloads_url);
        if let Some(downloads_url) = &downloads_url {
            self.load_script_dir(&downloads_dir, downloads_url);
        }

        self.scripts_state = ScriptsState::Specified {
            scripts_url,
            custom_urls: (!custom_urls.is_empty()).then_some(custom_urls),
            downloads_url,
        };
    }

    fn init_builtins(&mut self, lib_url: &Url, relative_path_str: &str) -> Option<File> {
        let relative_path = PathBuf::from(relative_path_str);
        let url = path_to_url(lib_url, &relative_path)?;
        let path = url.to_file_path().ok()?;
        let text = std::fs::read_to_string(path).ok()?;
        let builtins = self.open_file(url, text);

        builtins
            .set_text(self)
            .with_durability(salsa::Durability::HIGH);

        self.builtints_lib = Some(builtins);

        self.builtins = Some(Arc::new(Builtins {
            integer: self.init_builtin(builtins, "integer"),
            float: self.init_builtin(builtins, "float"),
            boolean: self.init_builtin(builtins, "bool"),
            string: self.init_builtin(builtins, "string"),
            array: self.init_builtin(builtins, "array"),
            table: self.init_builtin(builtins, "table"),
            function: self.init_builtin(builtins, "function_"),
            class: self.init_builtin(builtins, "class_"),
            instance: self.init_builtin(builtins, "instance"),
            generator: self.init_builtin(builtins, "generator"),
            thread: self.init_builtin(builtins, "thread"),
            weakref: self.init_builtin(builtins, "weakref"),
            null: self.init_builtin(builtins, "null_"),
        }));

        Some(builtins)
    }

    fn init_builtin(&self, file: File, name: &'static str) -> Builtin {
        let symbol = self
            .find_symbol(file, &[name])
            .unwrap_or_else(|| panic!("Builtin '{name}' not found"));

        let source = analysis(self, file);
        let ty = &source.arena[symbol.idx()].ty;

        let Ok(id) = ty.to_class() else {
            panic!("'{name}' member is not of type 'class', {ty:?}");
        };

        Builtin {
            symbol,
            members: to_flat_symbol_table(id.get_data(self).members.clone()),
        }
    }

    fn init_lib_file(&mut self, lib_url: &Url, relative_path_str: &str) -> Option<File> {
        let relative_path = PathBuf::from(relative_path_str);
        let url = path_to_url(lib_url, &relative_path)?;
        let path = url.to_file_path().ok()?;
        let text = std::fs::read_to_string(path).ok()?;
        let lib = self.open_file(url, text);
        lib.set_text(self).with_durability(salsa::Durability::HIGH);
        Some(lib)
    }

    fn fill_builtins_native_functions(
        &self,
        builtins: File,
        map: &mut FxHashMap<FunctionId, NativeFunction>,
    ) {
        for (native_function, sym_path) in [
            (
                NativeFunction::SetDelegate,
                ["table", "setdelegate"].as_slice(),
            ),
            (NativeFunction::Bindenv, ["function_", "bindenv"].as_slice()),
            (NativeFunction::ArrayExtend, ["array", "extend"].as_slice()),
            (NativeFunction::ArrayReturnItem, ["array", "pop"].as_slice()),
            (
                NativeFunction::ArrayReturnItem,
                ["array", "remove"].as_slice(),
            ),
            // (NativeFunction::CopySelf, ["array", "filter"].as_slice()),
            // (NativeFunction::CopySelf, ["array", "map"].as_slice()),
            // (NativeFunction::CopySelf, ["array", "slice"].as_slice()),
        ] {
            let Some(symbol) = self.find_symbol(builtins, sym_path) else {
                continue;
            };

            let Ok(function_id) = analysis(self, builtins).arena[symbol.idx()]
                .ty
                .to_function()
            else {
                log::warn!(
                    "Standard library symbol '{sym_path:?}' has a wrong type. (Expected 'function')"
                );
                continue;
            };

            map.insert(function_id, native_function);
        }
    }

    fn fill_squirrel_native_functions(
        &self,
        lib: File,
        map: &mut FxHashMap<FunctionId, NativeFunction>,
    ) {
        for (native_function, sym_path) in [
            (NativeFunction::Array, ["array"].as_slice()),
            (NativeFunction::NewThread, ["newthread"].as_slice()),
            (NativeFunction::GetRootTable, ["getroottable"].as_slice()),
            (NativeFunction::GetConstTable, ["getconsttable"].as_slice()),
            (NativeFunction::Type, ["type"].as_slice()),
        ] {
            let Some(symbol) = self.find_symbol(lib, sym_path) else {
                continue;
            };

            let Ok(id) = analysis(self, lib).arena[symbol.idx()].ty.to_function() else {
                log::warn!(
                    "Standard library symbol '{sym_path:?}' has a wrong type. (Expected 'function')"
                );
                continue;
            };

            map.insert(id, native_function);
        }
    }

    fn fill_vscript_native_functions(
        &self,
        lib: File,
        map: &mut FxHashMap<FunctionId, NativeFunction>,
    ) {
        for (native_function, sym_path) in [
            (NativeFunction::IncludeScript, ["IncludeScript"].as_slice()),
            (
                NativeFunction::DoIncludeScript,
                ["DoIncludeScript"].as_slice(),
            ),
            (
                NativeFunction::CreateEntity,
                ["SpawnEntityFromTable"].as_slice(),
            ),
            (NativeFunction::CreateEntity, ["CreateProp"].as_slice()),
            (
                NativeFunction::CreateEntity,
                ["CEntities", "CreateByClassname"].as_slice(),
            ),
            (
                NativeFunction::FindEntity,
                ["CEntities", "FindByClassname"].as_slice(),
            ),
            (
                NativeFunction::FindEntity,
                ["CEntities", "FindByClassnameNearest"].as_slice(),
            ),
            (
                NativeFunction::FindEntity,
                ["CEntities", "FindByClassnameWithin"].as_slice(),
            ),
        ] {
            let Some(symbol) = self.find_symbol(lib, sym_path) else {
                continue;
            };

            let Ok(id) = analysis(self, lib).arena[symbol.idx()].ty.to_function() else {
                log::warn!(
                    "Standard library symbol '{sym_path:?}' has a wrong type. (Expected 'function')"
                );
                continue;
            };

            map.insert(id, native_function);
        }
    }

    fn find_symbol(&self, file: File, path: &[&str]) -> Option<SymbolId> {
        let source = analysis(self, file);

        let mut last: Option<SymbolId> = None;
        'inner: for part in path {
            let members = match last {
                Some(id) => {
                    let Ok(class_id) = source.arena[id.idx()].ty.to_class() else {
                        log::warn!(
                            "Symbol '{}' in '{path:?}' is not of type 'class'",
                            source.arena[id.idx()].name
                        );
                        return None;
                    };
                    if class_id.file() != file {
                        log::warn!("Standard library symbol in '{path:?}' is defined externally");
                        return None;
                    }
                    &source.arena[class_id.idx()].members
                }
                None => &source.arena[source.source_table].members,
            };

            for (name, ids) in members {
                if name.as_ref() != *part {
                    continue;
                }

                if ids.len() > 1 {
                    log::warn!("Multiple definitions for the standard library symbol '{name}'");
                }

                let id = ids
                    .last()
                    .expect("SymbolTable vector contains at least 1 symbol");

                if id.file() != file {
                    log::warn!("Standard library symbol '{name}' is defined externally");
                    return None;
                }

                last = Some(*id);
                continue 'inner;
            }

            log::warn!("Couldn't find '{part}' in '{path:?}'");
            return None;
        }

        last
    }
}

#[salsa::tracked(returns(ref))]
pub fn parse(db: &dyn BaseDatabase, file: File) -> Parse {
    let now = Instant::now();
    log::info!("Started parsing");
    let result = Parse::new(file.text(db));
    // eprintln!("{:#?}", result.syntax());
    log::info!("Parsing took {:?}", now.elapsed());
    result
}

#[salsa::tracked(returns(ref))]
pub fn analysis(db: &dyn VScriptDatabase, file: File) -> Analysis {
    let now = Instant::now();
    log::info!("Started source symbol");
    let p = parse(db, file);
    let analysis = Analyser::analyse_source_file(db, file, &p.source_file());
    log::info!("Source symbol took {:?}", now.elapsed());
    analysis
}

#[salsa::tracked]
pub fn top_root_members(db: &dyn VScriptDatabase, file: File) -> FlatSymbolTable {
    let host = AnalysisHost::new(db, file);
    to_flat_symbol_table(host.additional_table_members(host.root_table()))
}

#[salsa::tracked]
pub fn top_source_members(db: &dyn VScriptDatabase, file: File) -> FlatSymbolTable {
    let host = AnalysisHost::new(db, file);
    to_flat_symbol_table(host.additional_table_members(host.source_table()))
}

#[salsa::tracked]
pub fn top_const_members(db: &dyn VScriptDatabase, file: File) -> FlatSymbolTable {
    let host = AnalysisHost::new(db, file);
    to_flat_symbol_table(host.additional_table_members(host.const_table()))
}

#[salsa::tracked]
pub fn top_source_and_root_members(db: &dyn VScriptDatabase, file: File) -> FlatSymbolTable {
    top_source_members(db, file)
        .into_iter()
        .chain(top_root_members(db, file))
        .collect()
}

#[salsa::tracked]
pub fn top_source_and_const_members(db: &dyn VScriptDatabase, file: File) -> FlatSymbolTable {
    top_source_members(db, file)
        .into_iter()
        .chain(top_const_members(db, file))
        .collect()
}

#[salsa::tracked(returns(ref))]
pub fn table_suggestions(db: &dyn VScriptDatabase, file: File) -> FlatSymbolTable {
    let mut out = FlatSymbolTable::default();

    for &Import { file, .. } in import_list(db, file) {
        for (idx, symbol) in analysis(db, file).arena.all_symbols() {
            if symbol.flags.intersects(SymbolFlags::TABLE_SUGGESTION) {
                out.insert(symbol.name.clone(), SymbolId::new(file, idx));
            }
        }
    }

    out
}

#[salsa::tracked(returns(ref))]
pub fn class_suggestions(db: &dyn VScriptDatabase, file: File) -> FlatSymbolTable {
    let mut out = FlatSymbolTable::default();

    for &Import { file, .. } in import_list(db, file) {
        for (idx, symbol) in analysis(db, file).arena.all_symbols() {
            if symbol.flags.intersects(SymbolFlags::CLASS_SUGGESTION) {
                out.insert(symbol.name.clone(), SymbolId::new(file, idx));
            }
        }
    }

    out
}