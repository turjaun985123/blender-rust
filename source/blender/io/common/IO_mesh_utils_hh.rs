//! Rust equivalent of upstream Blender file `source/blender/io/common/IO_mesh_utils.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/IO_mesh_utils.hh";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written-partial: depsgraph/object/mesh types replaced by stand-in ids (see mesh_utils.cc)";

pub type MeshId = u64;
pub type ObjectId = u64;
pub type DepsgraphId = u64;

/// Conditionally coerced mesh for export, for formats that only
/// support meshes. `mesh` is what to read geometry from (evaluated,
/// pre-modified, or `owned`); `owned` holds a conversion from a
/// non-mesh and is freed on drop upstream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshCoerceForExport {
    pub mesh: Option<MeshId>,
    pub owned: Option<MeshId>,
}
impl MeshCoerceForExport {
    pub fn new() -> Self { Self::default() }
    /// Destructor equivalent: release the owned conversion, if any.
    pub fn release_owned(&mut self) -> Option<MeshId> {
        let owned = self.owned.take();
        if self.mesh == owned { self.mesh = None; }
        owned
    }
}
/// `mesh_coerce_for_export_setup` is defined in mesh_utils.cc.
