//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_customdata.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_customdata.h";
pub const ORIGINAL_LINES: u32 = 136;
pub const STATUS: &str = "written-partial: Alembic compound/geom-param properties behind CustomDataProvider trait; config and function declarations preserved";

use std::collections::BTreeMap;
#[derive(Clone, Debug, Default)]
pub struct UvSample {
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AbcUvScope {
    None = 0,
    Loop = 1,
    Vertex = 2,
}
pub const ABC_UV_SCOPE_NONE: i32 = 0;
pub const ABC_UV_SCOPE_LOOP: i32 = 1;
pub const ABC_UV_SCOPE_VERTEX: i32 = 2;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryScope {
    Constant,
    Uniform,
    Varying,
    Vertex,
    FaceVarying,
}
/// Streaming configuration shared by custom-data read/write.
#[derive(Clone, Debug, Default)]
pub struct CdStreamConfig {
    pub corner_verts: Vec<i32>,
    pub totloop: i32,
    pub face_offsets: Vec<i32>,
    pub faces_num: i32,
    pub positions: Vec<[f32; 3]>,
    pub totvert: i32,
    pub uv_map: Vec<[f32; 2]>,
    pub pack_uvs: bool,
    pub mesh_id: Option<u64>,
    pub time: f64,
    pub timesample_index: i32,
    pub modifier_error_message: Option<String>,
    /// UV map name -> Alembic geom-param path.
    pub abc_uv_maps: BTreeMap<String, String>,
    pub abc_orco_path: Option<String>,
    pub uv_scope: Option<AbcUvScope>,
    pub uvs: Option<Vec<[f32; 2]>>,
    pub uvs_indices: Option<Vec<u32>>,
}
/// Stand-in mesh summary.
#[derive(Clone, Debug, Default)]
pub struct MeshSummary {
    pub vert_count: usize,
    pub loop_count: usize,
    pub uv_layer_names: Vec<String>,
    pub active_color_attribute: Option<String>,
    pub default_color_attribute: Option<String>,
}
pub trait CustomDataProvider {
    fn write_generated_coordinates(&mut self, compound: &str, config: &CdStreamConfig);
    fn write_uv_maps(&mut self, compound: &str, config: &CdStreamConfig, mesh: &MeshSummary);
    fn read_custom_data(&mut self, object_full_name: &str, compound: &str, config: &CdStreamConfig, selector_time: f64);
    fn read_generated_coordinates(&mut self, compound: &str, config: &CdStreamConfig, selector_time: f64);
    fn read_color_attribute_names(&mut self, compound: &str, selector_time: f64) -> (Option<String>, Option<String>);
}
/// Map an Alembic scope to a UV scope given index presence.
pub fn get_uv_scope(scope: GeometryScope, has_indices: bool) -> AbcUvScope {
    match scope {
        GeometryScope::FaceVarying => AbcUvScope::Loop,
        GeometryScope::Vertex | GeometryScope::Varying => {
            if has_indices { AbcUvScope::Loop } else { AbcUvScope::Vertex }
        }
        _ => AbcUvScope::None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uv_scope_mapping() {
        assert_eq!(get_uv_scope(GeometryScope::FaceVarying, false), AbcUvScope::Loop);
        assert_eq!(get_uv_scope(GeometryScope::Vertex, false), AbcUvScope::Vertex);
        assert_eq!(get_uv_scope(GeometryScope::Vertex, true), AbcUvScope::Loop);
        assert_eq!(get_uv_scope(GeometryScope::Constant, false), AbcUvScope::None);
        assert_eq!(AbcUvScope::Loop as i32, ABC_UV_SCOPE_LOOP);
    }
}
