//! Rust port of `source/blender/nodes/shader/node_shader_util.hh`: shader node utility declarations.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/node_shader_util.hh";
pub const ORIGINAL_LINES: u32 = 101;
pub const STATUS: &str = "written";

/// Whether MaterialX support is compiled in; without it the MaterialX
/// function pointer of a node type is null and the macros expand to that.
pub const WITH_MATERIALX_DEFAULT: bool = false;
pub fn materialx_fn_present(with_materialx: bool) -> bool { with_materialx }

/// Transposed XYZ-to-RGB matrix, passed as three vec3 rows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct XyzToRgb { pub r: [f32; 3], pub g: [f32; 3], pub b: [f32; 3] }
impl XyzToRgb {
    /// Build from a column-major 3x3 matrix (columns are X, Y, Z).
    pub fn from_columns(m: [[f32; 3]; 3]) -> Self {
        Self { r: [m[0][0], m[1][0], m[2][0]],
               g: [m[0][1], m[1][1], m[2][1]],
               b: [m[0][2], m[1][2], m[2][2]] }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderFrom { Object, LineStyle, World }
#[derive(Clone, Debug, PartialEq)]
pub struct NodeTypeBase {
    pub idname: String,
    pub legacy_type: Option<i16>,
    pub poll: &'static str,
    pub insert_link: &'static str,
    pub gather_link_search_ops: &'static str,
}
pub const DECLARED_FUNCTIONS: &[&str] = &[
    "sh_node_poll_default", "sh_node_type_base", "sh_geo_node_type_base",
    "common_node_type_base", "line_style_shader_nodes_poll",
    "world_shader_nodes_poll", "object_shader_nodes_poll",
    "object_cycles_shader_nodes_poll", "object_eevee_shader_nodes_poll",
    "node_gpu_stack_from_data", "node_data_from_gpu_stack",
    "node_shader_gpu_bump_tex_coord", "node_shader_gpu_default_tex_coord",
    "node_shader_gpu_tex_mapping", "ntreeShaderBeginExecTree_internal",
    "ntreeShaderEndExecTree_internal", "ntreeExecGPUNodes",
    "get_XYZ_to_RGB_for_gpu", "search_link_ops_for_shader_bsdf_node",
    "search_link_ops_for_shader_material_lighting_node",
];
/// Sockets ignored by the BSDF link-search callback.
pub const BSDF_SKIP_SOCKETS: &[&str] = &["Weight"];
/// Sockets ignored by the material-lighting link-search callback.
pub const MATERIAL_LIGHTING_SKIP_SOCKETS: &[&str] =
    &["LightIndex", "ShaderZoneIO", "Weight"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn xyz_transpose() {
        let m = XyzToRgb::from_columns([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]]);
        assert_eq!(m.r, [1.0, 4.0, 7.0]);
        assert_eq!(m.b, [3.0, 6.0, 9.0]);
    }
}
