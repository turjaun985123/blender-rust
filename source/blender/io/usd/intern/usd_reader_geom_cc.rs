//! Rust counterpart of upstream `usd_reader_geom.cc`: cache and subdiv
//! modifier creation for geometry readers.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_geom.cc";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

pub const SUBSURF_TYPE_CATMULL_CLARK: i32 = 0;
pub const SUBSURF_TYPE_SIMPLE: i32 = 1;

#[derive(Debug, Clone, PartialEq)]
pub struct ModifierRecord {
    pub type_name: String,
    pub persistent_uid: u64,
    pub cache_file: Option<String>,
    pub read_flag: i32,
    pub object_path: String,
    pub subdiv_type: i32,
}

impl ModifierRecord {
    fn new(type_name: &str) -> Self {
        Self {
            type_name: type_name.into(),
            persistent_uid: 0,
            cache_file: None,
            read_flag: 0,
            object_path: String::new(),
            subdiv_type: SUBSURF_TYPE_CATMULL_CLARK,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GeomObject {
    pub name: String,
    pub modifiers: Vec<ModifierRecord>,
    next_uid: u64,
}

impl GeomObject {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), ..Default::default() }
    }
    fn add_modifier(&mut self, mut modifier: ModifierRecord) -> usize {
        self.next_uid += 1;
        modifier.persistent_uid = self.next_uid;
        self.modifiers.push(modifier);
        self.modifiers.len() - 1
    }
}

/// Cache-file registry standing in for Main's cache-file list; user
/// counts mirror ID user counting.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct CacheFiles {
    pub users: Vec<(String, i32)>,
}

impl CacheFiles {
    pub fn user_plus(&mut self, name: &str) {
        if let Some(entry) = self.users.iter_mut().find(|(n, _)| n == name) {
            entry.1 += 1;
        } else {
            self.users.push((name.into(), 1));
        }
    }
    pub fn user_count(&self, name: &str) -> i32 {
        self.users.iter().find(|(n, _)| n == name).map(|(_, c)| *c).unwrap_or(0)
    }
}

/// Geometry reader base state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GeomReader {
    pub prim_path: String,
    pub object: Option<GeomObject>,
    pub mesh_read_flag: i32,
    /// Lazily created cache file; `None` disables cache modifiers.
    pub cache_file: Option<String>,
}

impl GeomReader {
    /// Add a mesh-sequence-cache modifier bound to the cache file and
    /// this prim's path. No-op without a cache file.
    pub fn add_cache_modifier(&mut self, cache_files: &mut CacheFiles) {
        let Some(cache_file) = self.cache_file.clone() else { return };
        let Some(object) = self.object.as_mut() else { return };
        let mut modifier = ModifierRecord::new("MeshSequenceCache");
        modifier.cache_file = Some(cache_file.clone());
        modifier.read_flag = self.mesh_read_flag;
        modifier.object_path = self.prim_path.clone();
        object.add_modifier(modifier);
        cache_files.user_plus(&cache_file);
    }

    /// Add a subdivision-surface modifier (simple or Catmull-Clark).
    pub fn add_subdiv_modifier(&mut self, is_simple: bool) {
        let Some(object) = self.object.as_mut() else { return };
        let mut modifier = ModifierRecord::new("Subsurf");
        modifier.subdiv_type =
            if is_simple { SUBSURF_TYPE_SIMPLE } else { SUBSURF_TYPE_CATMULL_CLARK };
        object.add_modifier(modifier);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_modifier_needs_cache_file() {
        let mut reader = GeomReader {
            prim_path: "/Cube".into(),
            object: Some(GeomObject::new("Cube")),
            mesh_read_flag: 0b101111,
            cache_file: None,
        };
        let mut cache_files = CacheFiles::default();
        reader.add_cache_modifier(&mut cache_files);
        assert!(reader.object.as_ref().unwrap().modifiers.is_empty());

        reader.cache_file = Some("scene.usd".into());
        reader.add_cache_modifier(&mut cache_files);
        let modifier = &reader.object.as_ref().unwrap().modifiers[0];
        assert_eq!(modifier.type_name, "MeshSequenceCache");
        assert_eq!(modifier.object_path, "/Cube");
        assert_eq!(modifier.read_flag, 0b101111);
        assert_eq!(cache_files.user_count("scene.usd"), 1);
    }

    #[test]
    fn subdiv_modifier_type() {
        let mut reader = GeomReader { object: Some(GeomObject::new("Cube")), ..Default::default() };
        reader.add_subdiv_modifier(true);
        reader.add_subdiv_modifier(false);
        let modifiers = &reader.object.as_ref().unwrap().modifiers;
        assert_eq!(modifiers[0].subdiv_type, SUBSURF_TYPE_SIMPLE);
        assert_eq!(modifiers[1].subdiv_type, SUBSURF_TYPE_CATMULL_CLARK);
        assert!(modifiers[1].persistent_uid > modifiers[0].persistent_uid);
    }
}
