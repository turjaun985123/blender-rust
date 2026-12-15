//! Rust stand-in conversion of upstream Blender test `tests/python/bl_ocio_config_tests.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_ocio_config_tests.py";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written-partial: opening blend files/projects replaced by project-discovery stand-in";

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
#[derive(Clone, Debug, PartialEq)]
pub struct Project { pub name: String, pub ocio_config: Option<String>, pub root: PathBuf }
/// Discover a project by walking parent directories looking for
/// `.blender_project/project.toml` in the virtual file map.
pub fn discover_project(blend: &Path, files: &BTreeMap<PathBuf,String>)
    -> Option<Project> {
    let mut dir = blend.parent();
    while let Some(d) = dir {
        let toml = d.join(".blender_project").join("project.toml");
        if let Some(text) = files.get(&toml) {
            let mut name = String::new(); let mut ocio = None;
            for line in text.lines() {
                if let Some(v) = line.strip_prefix("name = ") {
                    name = v.trim_matches('"').into();
                }
                if let Some(v) = line.strip_prefix("ocio_config = ") {
                    ocio = Some(v.trim_matches('\'').trim_matches('"').into());
                }
            }
            return Some(Project { name, ocio_config: ocio, root: d.to_path_buf() });
        }
        dir = d.parent();
    }
    None
}
pub struct Session { pub blender_config_path: String, pub project: Option<Project> }
impl Session {
    pub fn open_blend(&mut self, blend: &Path, files: &BTreeMap<PathBuf,String>)
        -> (String,String) {
        self.project = discover_project(blend, files);
        match &self.project {
            Some(p) => match &p.ocio_config {
                Some(cfg) => ("PROJECT".into(), cfg.clone()),
                None => ("BLENDER".into(), self.blender_config_path.clone()),
            },
            None => ("BLENDER".into(), self.blender_config_path.clone()),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn make_project(files:&mut BTreeMap<PathBuf,String>, root:&str,
                    name:&str, ocio:Option<&str>, blend_subdir:&str) -> PathBuf {
        let mut text = format!("schema_version = 1\nname = \"{name}\"\n");
        if let Some(cfg) = ocio { text += &format!("ocio_config = '{cfg}'\n"); }
        files.insert(PathBuf::from(root).join(".blender_project/project.toml"), text);
        PathBuf::from(root).join(blend_subdir).join("shot.blend")
    }
    #[test] fn test_project_config_in_nested_blend_dir() {
        let mut files = BTreeMap::new();
        let blend = make_project(&mut files,"/tmp/proj-nested","proj-nested",
                                 Some("ocio://default"),"sequences/010/shots");
        let mut s = Session { blender_config_path:"/blender/config.ocio".into(), project:None };
        assert_eq!(s.open_blend(&blend,&files),
                   ("PROJECT".to_string(),"ocio://default".to_string()));
    }
    #[test] fn test_project_without_ocio_config_key_still_loads() {
        let mut files = BTreeMap::new();
        let blend = make_project(&mut files,"/tmp/proj-old","proj-old",None,"");
        let mut s = Session { blender_config_path:"/blender/config.ocio".into(), project:None };
        assert_eq!(s.open_blend(&blend,&files),
                   ("BLENDER".to_string(),"/blender/config.ocio".to_string()));
        assert!(s.project.is_some());
        assert_eq!(s.project.as_ref().unwrap().name,"proj-old");
    }
    #[test] fn test_config_switches_between_projects_in_one_session() {
        let mut files = BTreeMap::new();
        let a = make_project(&mut files,"/tmp/proj-a","proj-a",Some("ocio://default"),"");
        let b = make_project(&mut files,"/tmp/proj-b","proj-b",
                             Some("/blender/config.ocio"),"");
        let none = PathBuf::from("/tmp/no-project/loose.blend");
        let mut s = Session { blender_config_path:"/blender/config.ocio".into(), project:None };
        assert_eq!(s.open_blend(&a,&files).0,"PROJECT");
        assert_eq!(s.open_blend(&b,&files),
                   ("PROJECT".to_string(),"/blender/config.ocio".to_string()));
        assert_eq!(s.open_blend(&none,&files),
                   ("BLENDER".to_string(),"/blender/config.ocio".to_string()));
    }
}
