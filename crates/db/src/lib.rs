pub use dashmap::DashMap;
pub use lsp_types::Url;

#[salsa::input]
#[derive(Debug)]
pub struct File {
    #[returns(ref)]
    pub text: String,
}

pub fn file_iter<Db: BaseDatabase>(db: &Db) -> impl Iterator<Item = (Url, File)> {
    db.get_urls().iter().map(|entry| {
        let (file, url) = entry.pair();
        (url.clone(), *file)
    })
}

#[salsa::db]
pub trait BaseDatabase: salsa::Database {
    fn get_files(&self) -> &DashMap<Url, File>;
    fn get_urls(&self) -> &DashMap<File, Url>;

    fn get_file(&self, url: &Url) -> Option<File> {
        self.get_files().get(url).map(|f| *f)
    }

    fn get_url(&self, file: &File) -> Option<Url> {
        self.get_urls().get(file).map(|u| u.clone())
    }

    fn open_file(&self, url: Url, text: String) -> File {
        let file = File::new(self, text);
        self.get_files().insert(url.clone(), file);
        self.get_urls().insert(file, url);
        file
    }

    fn delete_file(&self, url: &Url) -> Option<File> {
        let file = self.get_file(url)?;
        self.get_urls().remove(&file);
        self.get_files().remove(url);
        Some(file)
    }
}
