//! Rust counterpart of upstream `usd_reader_geom.hh`: base geometry
//! reader declaration (cache/subdiv modifier helpers).

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_geom.hh";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";

/// Modifier type values (`DNA_modifier_types.h`).
pub const MODIFIER_TYPE_SUBSURF: i32 = 1;
/// Mesh-sequence-cache modifier; value checked against the enum order in
/// `DNA_modifier_types.h` is not needed by name-based stand-ins, so the
/// record carries the type name as well.
pub const MODIFIER_TYPE_MESH_SEQUENCE_CACHE_NAME: &str = "MeshSequenceCache";
pub const MODIFIER_TYPE_NODES_NAME: &str = "Nodes";

/// Subdiv types (`DNA_modifier_types.h`).
pub const SUBSURF_TYPE_CATMULL_CLARK: i32 = 0;
pub const SUBSURF_TYPE_SIMPLE: i32 = 1;

/// Mesh read flags (`MeshSeqCacheModifierReadFlag`).
pub const MOD_MESHSEQ_READ_VERT: i32 = 1 << 0;
pub const MOD_MESHSEQ_READ_POLY: i32 = 1 << 1;
pub const MOD_MESHSEQ_READ_UV: i32 = 1 << 2;
pub const MOD_MESHSEQ_READ_COLOR: i32 = 1 << 3;
pub const MOD_MESHSEQ_READ_ATTRIBUTES: i32 = 1 << 5;
pub const MOD_MESHSEQ_READ_ALL: i32 = MOD_MESHSEQ_READ_VERT
    | MOD_MESHSEQ_READ_POLY
    | MOD_MESHSEQ_READ_UV
    | MOD_MESHSEQ_READ_COLOR
    | MOD_MESHSEQ_READ_ATTRIBUTES;

/// Parameters for a geometry read (cache-modifier evaluation).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UsdMeshReadParams {
    pub motion_sample_time: f64,
    pub read_flags: i32,
}

impl Default for UsdMeshReadParams {
    fn default() -> Self {
        Self { motion_sample_time: 0.0, read_flags: MOD_MESHSEQ_READ_ALL }
    }
}

/// One modifier on a stand-in object.
#[derive(Debug, Clone, PartialEq)]
pub struct ModifierRecord {
    pub type_name: String,
    pub persistent_uid: u64,
    // Mesh-sequence-cache fields.
    pub cache_file: Option<String>,
    pub cache_file_users: i32,
    pub read_flag: i32,
    pub object_path: String,
    // Subsurf fields.
    pub subdiv_type: i32,
    pub uv_smooth: i32,
    pub boundary_smooth: i32,
    // Nodes fields.
    pub node_group: Option<String>,
}

impl ModifierRecord {
    pub fn new(type_name: &str) -> Self {
        Self {
            type_name: type_name.into(),
            persistent_uid: 0,
            cache_file: None,
            cache_file_users: 0,
            read_flag: 0,
            object_path: String::new(),
            subdiv_type: SUBSURF_TYPE_CATMULL_CLARK,
            uv_smooth: 4,
            boundary_smooth: 0,
            node_group: None,
        }
    }
}

/// Stand-in object receiving modifiers.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GeomObject {
    pub name: String,
    pub object_type: i32,
    pub modifiers: Vec<ModifierRecord>,
    pub active_modifier_index: Option<usize>,
    next_uid: u64,
}

impl GeomObject {
    pub fn new(name: &str, object_type: i32) -> Self {
        Self { name: name.into(), object_type, ..Default::default() }
    }
    /// Append a modifier and assign its persistent UID.
    pub fn add_modifier(&mut self, mut modifier: ModifierRecord) -> usize {
        self.next_uid += 1;
        modifier.persistent_uid = self.next_uid;
        self.modifiers.push(modifier);
        self.modifiers.len() - 1
    }
    pub fn find_modifier(&self, type_name: &str) -> Option<usize> {
        self.modifiers.iter().position(|m| m.type_name == type_name)
    }
}

/// Base-reader state shared by geometry readers.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GeomReaderBase {
    pub prim_path: String,
    pub name: String,
    pub object: Option<GeomObject>,
    pub mesh_read_flag: i32,
    /// Lazily created cache file name, when cache reading is enabled.
    pub cache_file: Option<String>,
}

/// Geometry-reader behavior declared by the header.
pub trait GeomReader {
    fn base(&mut self) -> &mut GeomReaderBase;
    /// Read geometry at the sample time; error string on failure.
    fn read_geometry(&mut self, params: UsdMeshReadParams) -> Result<(), String>;
    /// Default upstream answer: topology is assumed changed.
    fn topology_changed(&self, _existing_verts: usize, _time: f64) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modifier_uids_increase() {
        let mut ob = GeomObject::new("Cube", 1);
        let a = ob.add_modifier(ModifierRecord::new("Subsurf"));
        let b = ob.add_modifier(ModifierRecord::new("Nodes"));
        assert!(ob.modifiers[b].persistent_uid > ob.modifiers[a].persistent_uid);
        assert_eq!(ob.find_modifier("Nodes"), Some(b));
        assert_eq!(MOD_MESHSEQ_READ_ALL, 0b101111);
    }
}
