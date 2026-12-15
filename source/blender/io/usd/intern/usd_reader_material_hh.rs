//! Rust counterpart of upstream `usd_reader_material.hh`: material
//! reader declarations, node-placement context and lookup helpers.
//!
//! Conversion summary (upstream behavior): `UsdPreviewSurface` becomes a
//! Principled BSDF, `UsdUVTexture` an image texture (plus normal map when
//! feeding a Normal socket), `UsdPrimvarReader_float2` a UV Map node and
//! other primvar readers an Attribute node. Arbitrary primvar readers in
//! other roles and `UsdTransform2d` scale/bias beyond the mapping node are
//! only partially supported upstream.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_material.hh";
pub const ORIGINAL_LINES: u32 = 238;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Material name-collision modes (`usd.hh`).
pub const MTL_NAME_COLLISION_MAKE_UNIQUE: i32 = 0;
pub const MTL_NAME_COLLISION_REFERENCE_EXISTING: i32 = 1;
/// Material purpose values (`usd.hh`).
pub const MTL_PURPOSE_ALL: i32 = 0;
pub const MTL_PURPOSE_PREVIEW: i32 = 1;
pub const MTL_PURPOSE_FULL: i32 = 2;
/// `MA_DISPLACEMENT_BOTH` / `MA_SURFACE_METHOD_FORWARD`
/// (`DNA_material_types.h`).
pub const MA_DISPLACEMENT_BOTH: i32 = 2;
pub const MA_SURFACE_METHOD_FORWARD: i32 = 1;
/// Image extension modes (`DNA_node_types.h`).
pub const SHD_IMAGE_EXTENSION_REPEAT: i32 = 0;
pub const SHD_IMAGE_EXTENSION_EXTEND: i32 = 1;
pub const SHD_IMAGE_EXTENSION_CLIP: i32 = 2;
pub const SHD_IMAGE_EXTENSION_MIRROR: i32 = 3;

/// Socket value kinds the converter writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketKind {
    Float,
    Rgba,
    Vector,
    Other,
}

/// One shader node in a stand-in material node tree.
#[derive(Debug, Clone, PartialEq)]
pub struct ShaderNode {
    pub node_type: String,
    pub location: [f32; 2],
    /// Input socket name -> (kind, default value).
    pub inputs: Vec<(String, SocketKind, [f32; 4])>,
    pub output_names: Vec<String>,
    pub custom1: i32,
    pub image_path: Option<String>,
    pub image_extension: i32,
    pub image_colorspace: Option<String>,
    pub udim_tiles: Vec<i32>,
    /// UV-map / attribute name storage.
    pub storage_name: Option<String>,
    pub is_active_output: bool,
}

impl ShaderNode {
    pub fn new(node_type: &str, location: [f32; 2]) -> Self {
        Self {
            node_type: node_type.into(),
            location,
            inputs: Vec::new(),
            output_names: Vec::new(),
            custom1: 0,
            image_path: None,
            image_extension: SHD_IMAGE_EXTENSION_REPEAT,
            image_colorspace: None,
            udim_tiles: Vec::new(),
            storage_name: None,
            is_active_output: false,
        }
    }
    pub fn input_mut(&mut self, name: &str) -> Option<&mut [f32; 4]> {
        self.inputs.iter_mut().find(|(n, _, _)| n == name).map(|(_, _, v)| v)
    }
    pub fn input_value(&self, name: &str) -> Option<[f32; 4]> {
        self.inputs.iter().find(|(n, _, _)| n == name).map(|(_, _, v)| *v)
    }
    pub fn input_kind(&self, name: &str) -> Option<SocketKind> {
        self.inputs.iter().find(|(n, _, _)| n == name).map(|(_, k, _)| *k)
    }
}

/// Stand-in material node tree.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterialNodeTree {
    pub nodes: Vec<ShaderNode>,
    /// (from node, out socket, to node, in socket)
    pub links: Vec<(usize, String, usize, String)>,
}

impl MaterialNodeTree {
    pub fn add_node(&mut self, node: ShaderNode) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }
    pub fn socket_link_count(&self, node: usize, socket: &str) -> usize {
        self.links.iter().filter(|(_, _, to, sock)| *to == node && sock == socket).count()
    }
}

/// Stand-in Blender material.
#[derive(Debug, Clone, PartialEq)]
pub struct BlenderMaterial {
    pub name: String,
    pub viewport_color: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
    pub displacement_method: i32,
    pub surface_render_method: i32,
    pub node_tree: MaterialNodeTree,
    pub custom_properties: Vec<(String, String)>,
    pub users: i32,
}

impl BlenderMaterial {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            viewport_color: [0.8, 0.8, 0.8],
            metallic: 0.0,
            roughness: 0.5,
            displacement_method: 0,
            surface_render_method: 0,
            node_tree: MaterialNodeTree::default(),
            custom_properties: Vec::new(),
            users: 0,
        }
    }
}

/// Value carried by a USD shader input.
#[derive(Debug, Clone, PartialEq)]
pub enum ShadeValue {
    Float(f32),
    Vec2([f32; 2]),
    Vec3([f32; 3]),
    Vec4([f32; 4]),
    Token(String),
    AssetPath { asset: String, resolved: String },
    Text(String),
}

/// One USD shader input: authored value and/or connected source.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShadeInput {
    pub name: String,
    pub value: Option<ShadeValue>,
    pub has_authored_value: bool,
    /// Colorspace authored on the producing attribute.
    pub colorspace: Option<String>,
    /// Connected source: (shader path, output name, is_output).
    pub connected_source: Option<(String, String, bool)>,
}

/// Stand-in USD shader prim.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsdShader {
    pub path: String,
    pub shader_id: Option<String>,
    pub inputs: Vec<ShadeInput>,
    /// True when this prim is a node graph whose output resolves to a
    /// shader; `graph_output_sources` maps output name to shader path.
    pub is_node_graph: bool,
    pub graph_output_sources: Vec<(String, String)>,
}

impl UsdShader {
    pub fn input(&self, name: &str) -> Option<&ShadeInput> {
        self.inputs.iter().find(|i| i.name == name)
    }
}

/// Stand-in USD material prim.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsdMaterial {
    pub path: String,
    pub name: String,
    pub valid: bool,
    pub surface_source: Option<String>,
    pub displacement_source: Option<String>,
    pub custom_properties: Vec<(String, String)>,
}

/// Node-placement bookkeeping: column occupancy plus shader->node cache.
#[derive(Debug, Clone, PartialEq)]
pub struct NodePlacementContext {
    pub orig_x: f32,
    pub orig_y: f32,
    pub horizontal_step: f32,
    pub vertical_step: f32,
    pub column_offsets: Vec<f32>,
    /// Cache key (shader path + optional tag) -> node index.
    pub node_cache: HashMap<String, usize>,
}

impl NodePlacementContext {
    pub fn new(orig_x: f32, orig_y: f32) -> Self {
        Self::with_steps(orig_x, orig_y, 300.0, 300.0)
    }
    pub fn with_steps(orig_x: f32, orig_y: f32, horizontal_step: f32, vertical_step: f32) -> Self {
        Self {
            orig_x,
            orig_y,
            horizontal_step,
            vertical_step,
            column_offsets: vec![0.0; 8],
            node_cache: HashMap::new(),
        }
    }
    /// Location for a new node in `column`, reserving its slot.
    pub fn compute_node_loc(&mut self, column: usize) -> [f32; 2] {
        if column >= self.column_offsets.len() {
            self.column_offsets.resize(column + 4, 0.0);
        }
        let loc = [
            self.orig_x - column as f32 * self.horizontal_step,
            self.orig_y - self.column_offsets[column],
        ];
        self.column_offsets[column] += self.vertical_step + 10.0;
        loc
    }
    pub fn get_key(&self, shader_path: &str, tag: &str) -> String {
        if tag.is_empty() {
            shader_path.to_string()
        } else {
            format!("{shader_path}:{tag}")
        }
    }
    pub fn get_cached_node(&self, shader_path: &str, tag: &str) -> Option<usize> {
        self.node_cache.get(&self.get_key(shader_path, tag)).copied()
    }
    pub fn cache_node(&mut self, shader_path: &str, node: usize, tag: &str) {
        self.node_cache.insert(self.get_key(shader_path, tag), node);
    }
}

/// Extra information carried while linking nodes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ExtraLinkInfo {
    pub is_color_corrected: bool,
    /// Value is inverted relative to Blender (opacity <-> transmission).
    pub is_inverted: bool,
    pub opacity_threshold: f32,
}

/// Import switches consulted by the material reader.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialImportParams {
    pub import_usd_preview: bool,
    pub set_material_blend: bool,
    pub mtl_name_collision_mode: i32,
    /// 0 = none, 1 = pack, 2 = copy.
    pub import_textures_mode: i32,
    pub import_textures_dir: String,
    pub tex_name_collision_mode: i32,
}

impl Default for MaterialImportParams {
    fn default() -> Self {
        Self {
            import_usd_preview: true,
            set_material_blend: true,
            mtl_name_collision_mode: MTL_NAME_COLLISION_MAKE_UNIQUE,
            import_textures_mode: 0,
            import_textures_dir: String::new(),
            tex_name_collision_mode: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn placement_columns_stack_downwards() {
        let mut ctx = NodePlacementContext::new(0.0, 300.0);
        assert_eq!(ctx.compute_node_loc(0), [0.0, 300.0]);
        assert_eq!(ctx.compute_node_loc(0), [0.0, -10.0]);
        assert_eq!(ctx.compute_node_loc(2), [-600.0, 300.0]);
        // Column beyond the initial eight grows the offset table.
        let loc = ctx.compute_node_loc(9);
        assert_eq!(loc[0], -2700.0);
        assert!(ctx.column_offsets.len() >= 13);
    }
    #[test]
    fn cache_keys_with_tags() {
        let mut ctx = NodePlacementContext::new(0.0, 0.0);
        ctx.cache_node("/Mat/Tex", 3, "");
        ctx.cache_node("/Mat/Tex", 4, "scale_bias");
        assert_eq!(ctx.get_cached_node("/Mat/Tex", ""), Some(3));
        assert_eq!(ctx.get_cached_node("/Mat/Tex", "scale_bias"), Some(4));
        assert_eq!(ctx.get_cached_node("/Mat/Tex", "other"), None);
    }
}
