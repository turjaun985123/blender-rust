//! AppConfig.h: Freestyle::Config::Path declaration and config constants.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/application/AppConfig.h";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written";
pub const MEM_TAG: &str = "Freestyle:Config:Path";
pub const APPLICATION_NAME: &str = "APPNAME";
pub const APPLICATION_VERSION: &str = "APPVERSION";
pub const VIEWMAP_EXTENSION: &str = "vm";
pub const VIEWMAP_MAGIC: &str = "ViewMap File";
pub const VIEWMAP_VERSION: &str = "1.9";
pub const STYLE_MODULE_EXTENSION: &str = "py";
pub const STYLE_MODULES_LIST_EXTENSION: &str = "sml";
/// `"." + APPLICATION_NAME` upstream.
pub const OPTIONS_DIR: &str = ".APPNAME";
pub const OPTIONS_FILE: &str = "options.xml";
pub const OPTIONS_CURRENT_DIRS_FILE: &str = "current_dirs.xml";
pub const OPTIONS_QGLVIEWER_FILE: &str = "qglviewer.xml";
/// Directory separator (FreestyleConfig.h): backslash on Windows, else slash.
pub const DIR_SEP: &str = if cfg!(windows) { "\\" } else { "/" };
/// Path holder: project/models/patterns/brushes/env-map/maps/home dirs.
/// Upstream this is a singleton (`_pInstance`); here the instance is an
/// explicit value the caller owns, with the same field semantics.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Path {
    project_dir: String,
    models_path: String,
    patterns_path: String,
    brushes_path: String,
    env_map_dir: String,
    maps_dir: String,
    home_dir: String,
}
impl Path {
    pub fn new() -> Self { Self::default() }
    /// Derive every sub-directory from the root (see AppConfig.cpp).
    pub fn set_root_dir(&mut self, root_dir: &str) {
        let sep = DIR_SEP;
        self.project_dir = format!("{root_dir}{sep}freestyle");
        self.models_path = String::new();
        self.patterns_path = format!(
            "{}{sep}data{sep}textures{sep}variation_patterns{sep}", self.project_dir);
        self.brushes_path = format!(
            "{}{sep}data{sep}textures{sep}brushes{sep}", self.project_dir);
        self.env_map_dir = format!("{}{sep}data{sep}env_map{sep}", self.project_dir);
        self.maps_dir = format!("{}{sep}data{sep}maps{sep}", self.project_dir);
    }
    pub fn set_home_dir(&mut self, home_dir: &str) { self.home_dir = home_dir.to_string(); }
    pub fn project_dir(&self) -> &str { &self.project_dir }
    pub fn models_path(&self) -> &str { &self.models_path }
    pub fn patterns_path(&self) -> &str { &self.patterns_path }
    pub fn brushes_path(&self) -> &str { &self.brushes_path }
    pub fn env_map_dir(&self) -> &str { &self.env_map_dir }
    pub fn maps_dir(&self) -> &str { &self.maps_dir }
    pub fn home_dir(&self) -> &str { &self.home_dir }
    /// Environment lookup with the upstream fallback: warn and use ".".
    pub fn get_env_var(name: &str) -> String {
        Self::get_env_var_with(name, |n| std::env::var(n).ok())
    }
    pub fn get_env_var_with(name: &str, lookup: impl Fn(&str) -> Option<String>) -> String {
        match lookup(name) {
            Some(v) => v,
            None => {
                eprintln!("Warning: You may want to set the ${name} environment variable \
                           to use Freestyle.\n         Otherwise, the current directory \
                           will be used instead.");
                ".".to_string()
            }
        }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn constants() {
        assert_eq!(VIEWMAP_MAGIC, "ViewMap File");
        assert_eq!(VIEWMAP_VERSION, "1.9");
        assert_eq!(OPTIONS_DIR, ".APPNAME");
        assert_eq!(STYLE_MODULE_EXTENSION, "py"); }
    #[test] fn root_dir_layout() {
        let mut p = Path::new();
        p.set_root_dir("/scripts");
        let sep = DIR_SEP;
        assert_eq!(p.project_dir(), format!("/scripts{sep}freestyle"));
        assert_eq!(p.models_path(), "");
        assert!(p.patterns_path().ends_with(&format!("variation_patterns{sep}")));
        assert!(p.brushes_path().contains(&format!("textures{sep}brushes")));
        assert!(p.maps_dir().ends_with(&format!("maps{sep}")));
        p.set_home_dir("/home/u");
        assert_eq!(p.home_dir(), "/home/u"); }
    #[test] fn env_fallback() {
        assert_eq!(Path::get_env_var_with("X", |_| None), ".");
        assert_eq!(Path::get_env_var_with("X", |_| Some("v".into())), "v"); } }
