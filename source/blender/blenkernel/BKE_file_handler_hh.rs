//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_file_handler.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! File handlers: import/export format registry (USD, glTF, Alembic...)
/// with extension parsing, path filtering, glob filters and drop polls.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_file_handler.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 105;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const FH_MAX_FILE_EXTENSIONS_STR: usize = 512;

#[derive(Clone, Debug, PartialEq)]
pub struct FileHandlerType {
    pub idname: String,
    pub label: String,
    pub import_operator: String,
    pub export_operator: String,
    pub file_extensions_str: String,
    pub file_extensions: Vec<String>,
    pub collection_import_enabled: bool,
    /// Drop poll result supplied by the registrant (context-dependent
    /// upstream).
    pub poll_drop: bool,
}
impl FileHandlerType {
    pub fn new(idname: &str, label: &str, extensions_str: &str) -> Self {
        let mut handler = Self {
            idname: idname.into(), label: label.into(),
            import_operator: String::new(), export_operator: String::new(),
            file_extensions_str: extensions_str.chars()
                .take(FH_MAX_FILE_EXTENSIONS_STR - 1).collect(),
            file_extensions: Vec::new(),
            collection_import_enabled: false, poll_drop: true,
        };
        handler.load_extensions();
        handler
    }
    fn load_extensions(&mut self) {
        self.file_extensions = self.file_extensions_str.split(';')
            .map(|ext| ext.trim().to_lowercase())
            .filter(|ext| ext.starts_with('.') && ext.len() > 1)
            .collect();
    }
    pub fn supports_path(&self, path: &str) -> bool {
        let lower = path.to_lowercase();
        self.file_extensions.iter().any(|ext| lower.ends_with(ext.as_str()))
    }
    pub fn filter_supported_paths(&self, paths: &[String]) -> Vec<usize> {
        paths.iter().enumerate()
            .filter(|(_, path)| self.supports_path(path))
            .map(|(i, _)| i).collect()
    }
    pub fn get_default_filename(&self, name: &str) -> String {
        match self.file_extensions.first() {
            Some(ext) if !name.to_lowercase().ends_with(ext.as_str()) => {
                format!("{name}{ext}")
            }
            _ => name.into(),
        }
    }
    pub fn label_with_extensions(&self) -> String {
        if self.file_extensions.is_empty() {
            self.label.clone()
        } else {
            format!("{} ({})", self.label, self.file_extensions.join(", "))
        }
    }
    pub fn filter_glob_from_extensions(&self) -> Option<String> {
        if self.file_extensions.is_empty() { return None; }
        Some(self.file_extensions.iter()
            .map(|ext| format!("*{ext}")).collect::<Vec<_>>().join(";"))
    }
}

#[derive(Clone, Debug, Default)]
pub struct FileHandlerRegistry {
    handlers: Vec<FileHandlerType>,
}
impl FileHandlerRegistry {
    pub fn add(&mut self, handler: FileHandlerType) -> bool {
        if self.find(&handler.idname).is_some() { return false; }
        self.handlers.push(handler);
        true
    }
    pub fn find(&self, idname: &str) -> Option<&FileHandlerType> {
        self.handlers.iter().find(|h| h.idname == idname)
    }
    pub fn remove(&mut self, idname: &str) -> bool {
        let n = self.handlers.len();
        self.handlers.retain(|h| h.idname != idname);
        self.handlers.len() != n
    }
    pub fn handlers(&self) -> &[FileHandlerType] { &self.handlers }
    /// Handlers that accept any of `paths` and pass the drop poll.
    pub fn poll_file_drop(&self, paths: &[String]) -> Vec<&FileHandlerType> {
        self.handlers.iter()
            .filter(|h| h.poll_drop && !h.import_operator.is_empty()
                && paths.iter().any(|p| h.supports_path(p)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handlers() {
        let mut registry = FileHandlerRegistry::default();
        let mut usd = FileHandlerType::new("USD", "Universal Scene Description",
                                           ".usd;.usda;.usdc;.usdz");
        usd.import_operator = "wm.usd_import".into();
        assert_eq!(usd.filter_glob_from_extensions().unwrap(),
                   "*.usd;*.usda;*.usdc;*.usdz");
        assert_eq!(usd.get_default_filename("scene"), "scene.usd");
        assert!(usd.label_with_extensions().contains(".usd"));
        assert!(registry.add(usd));
        assert!(!registry.add(FileHandlerType::new("USD", "dup", ".usd")));
        let paths = vec!["a.usdz".to_string(), "b.blend".to_string()];
        assert_eq!(registry.find("USD").unwrap().filter_supported_paths(&paths), vec![0]);
        assert_eq!(registry.poll_file_drop(&paths).len(), 1);
        assert!(registry.remove("USD"));
    }
}
