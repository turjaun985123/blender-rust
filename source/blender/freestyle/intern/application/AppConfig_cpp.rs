//! AppConfig.cpp: Config::Path singleton construction and env lookup.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/application/AppConfig.cpp";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written";
use std::sync::Mutex;
pub const DIR_SEP: &str = if cfg!(windows) { "\\" } else { "/" };
/// Path state; field layout and derivation mirror the upstream class.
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
    /// Upstream ctor: root is the system-scripts folder when available,
    /// otherwise the program directory; construction registers the singleton.
    pub fn new(system_scripts: Option<&str>, program_dir: &str) -> Self {
        let mut p = Self::default();
        p.set_root_dir(system_scripts.unwrap_or(program_dir));
        register_instance(p.clone());
        p
    }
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
    /// `getenv` with warning + "." fallback when unset.
    pub fn get_env_var(name: &str) -> String {
        match std::env::var(name) {
            Ok(v) => v,
            Err(_) => {
                eprintln!("Warning: You may want to set the ${name} environment variable \
                           to use Freestyle.\n         Otherwise, the current directory \
                           will be used instead.");
                ".".to_string()
            }
        }
    }
}
static INSTANCE: Mutex<Option<Path>> = Mutex::new(None);
fn register_instance(p: Path) { *INSTANCE.lock().unwrap() = Some(p); }
/// `Path::getInstance()` — None before construction / after destruction.
pub fn get_instance() -> Option<Path> { INSTANCE.lock().unwrap().clone() }
/// Destructor effect: clears the singleton pointer.
pub fn destroy_instance() { *INSTANCE.lock().unwrap() = None; }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn ctor_prefers_system_scripts() {
        let p = Path::new(Some("/sys/scripts"), "/prog");
        assert!(p.project_dir().starts_with("/sys/scripts"));
        assert_eq!(get_instance().unwrap().project_dir(), p.project_dir());
        let q = Path::new(None, "/prog");
        assert!(q.project_dir().starts_with("/prog"));
        destroy_instance();
        assert!(get_instance().is_none()); }
    #[test] fn derived_dirs() {
        let mut p = Path::default();
        p.set_root_dir("root");
        let sep = DIR_SEP;
        assert_eq!(p.env_map_dir(),
                   format!("root{sep}freestyle{sep}data{sep}env_map{sep}"));
        assert_eq!(p.models_path(), ""); } }
