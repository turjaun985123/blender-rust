//! Rust counterpart of upstream `usd_light_convert.hh`: dome-light data
//! record and world-material conversion declarations.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_light_convert.hh";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";

/// Everything needed to build a world environment from a dome light.
#[derive(Debug, Clone, PartialEq)]
pub struct UsdImportDomeLightData {
    pub intensity: f32,
    pub color: [f32; 3],
    /// Asset path plus its resolved form (empty when unresolved).
    pub tex_asset_path: String,
    pub tex_resolved_path: String,
    /// Pole axis token: `scene`, `Y` or `Z`.
    pub pole_axis: String,
    pub has_color: bool,
    pub has_tex: bool,
}

impl Default for UsdImportDomeLightData {
    fn default() -> Self {
        Self {
            intensity: 1.0,
            color: [1.0, 1.0, 1.0],
            tex_asset_path: String::new(),
            tex_resolved_path: String::new(),
            pole_axis: "scene".into(),
            has_color: false,
            has_tex: false,
        }
    }
}

/// One shader node in a stand-in world node tree.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldNode {
    pub node_type: String,
    pub location: [f32; 2],
    /// Socket name -> default value (scalar or vec3 packed in first slots).
    pub inputs: Vec<(String, [f32; 4])>,
    pub image_path: Option<String>,
    pub custom1: i32,
    pub is_active_output: bool,
}

impl WorldNode {
    pub fn new(node_type: &str, location: [f32; 2]) -> Self {
        Self {
            node_type: node_type.into(),
            location,
            inputs: Vec::new(),
            image_path: None,
            custom1: 0,
            is_active_output: false,
        }
    }
    pub fn input(&self, name: &str) -> Option<[f32; 4]> {
        self.inputs.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }
    pub fn set_input(&mut self, name: &str, value: [f32; 4]) {
        if let Some(slot) = self.inputs.iter_mut().find(|(n, _)| n == name) {
            slot.1 = value;
        } else {
            self.inputs.push((name.into(), value));
        }
    }
}

/// Stand-in world node tree: nodes plus links (from, out, to, in) by index.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldNodeTree {
    pub nodes: Vec<WorldNode>,
    pub links: Vec<(usize, String, usize, String)>,
}

/// Stand-in scene/world.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneWorld {
    pub has_world: bool,
    pub horizon_color: [f32; 3],
    pub node_tree: WorldNodeTree,
}

/// Parameters consulted by the conversions.
#[derive(Debug, Clone, PartialEq)]
pub struct LightConvertParams {
    pub root_prim_path: String,
    pub export_textures: bool,
    pub overwrite_textures: bool,
    pub light_intensity_scale: f32,
    /// 0 = none, 1 = pack, 2 = copy.
    pub import_textures_mode: i32,
    pub import_textures_dir: String,
    pub tex_name_collision_mode: i32,
}

impl Default for LightConvertParams {
    fn default() -> Self {
        Self {
            root_prim_path: String::new(),
            export_textures: false,
            overwrite_textures: true,
            light_intensity_scale: 1.0,
            import_textures_mode: 0,
            import_textures_dir: String::new(),
            tex_name_collision_mode: 0,
        }
    }
}

/// Interface declared by the upstream header; body in the `_cc` counterpart.
pub trait DomeLightConvert {
    /// Export the scene world environment as a USD dome light record.
    /// Returns the authored dome-light prim description, if any.
    fn world_material_to_dome_light(
        &self,
        params: &LightConvertParams,
        scene: &SceneWorld,
    ) -> Option<DomeLightPrim>;

    /// Import dome-light data into the scene world material.
    fn dome_light_to_world_material(
        &self,
        params: &LightConvertParams,
        scene: &mut SceneWorld,
        data: &UsdImportDomeLightData,
        prim_world_matrix: &[[f64; 4]; 4],
        stage_up_axis: &str,
        time: f64,
    ) -> Vec<String>;
}

/// Authored dome-light prim (export result).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DomeLightPrim {
    pub path: String,
    pub intensity: Option<f32>,
    pub color: Option<[f32; 3]>,
    pub texture_file: Option<String>,
    /// XYZ Euler rotation in degrees.
    pub rotate_xyz_degrees: Option<[f32; 3]>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn node_inputs_round_trip() {
        let mut node = WorldNode::new("ShaderNodeBackground", [0.0, 0.0]);
        node.set_input("Strength", [2.0, 0.0, 0.0, 0.0]);
        node.set_input("Strength", [3.0, 0.0, 0.0, 0.0]);
        assert_eq!(node.input("Strength").unwrap()[0], 3.0);
        assert_eq!(node.inputs.len(), 1);
    }
}
