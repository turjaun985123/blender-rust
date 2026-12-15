//! Rust counterpart of upstream `usd_light_convert.cc`: converts between
//! the Blender world material and a USD dome light, both directions.
//!
//! Rotation matrices are plain 3x3 records; Euler decomposition uses the
//! convention R = Rx * Ry * Rz for XYZ order (and the mirrored product
//! for ZYX), matching how the angles are consumed here.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_light_convert.cc";
pub const ORIGINAL_LINES: u32 = 489;
pub const STATUS: &str =
    "written-partial: image file load/copy/pack and solid-color EXR cache substituted by path records";

pub type Mat3 = [[f64; 3]; 3];

pub const MAT3_IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

pub fn mat3_rotation(axis: [f64; 3], degrees: f64) -> Mat3 {
    let [x, y, z] = axis;
    let angle = degrees.to_radians();
    let (s, c) = angle.sin_cos();
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

/// Decompose into XYZ Euler angles in degrees for R = Rx * Ry * Rz.
pub fn decompose_euler_xyz_degrees(m: &Mat3) -> [f64; 3] {
    // m[0][2] = sin(y)
    let y = m[0][2].clamp(-1.0, 1.0).asin();
    let (x, z) = if y.cos().abs() > 1e-9 {
        ((-m[1][2]).atan2(m[2][2]), (-m[0][1]).atan2(m[0][0]))
    } else {
        (m[2][1].atan2(m[1][1]), 0.0)
    };
    [x.to_degrees(), y.to_degrees(), z.to_degrees()]
}

/// Decompose into ZYX Euler angles in degrees for R = Rz * Ry * Rx,
/// returned as (z, y, x) to mirror the upstream axis argument order.
pub fn decompose_euler_zyx_degrees(m: &Mat3) -> [f64; 3] {
    let y = (-m[2][0]).clamp(-1.0, 1.0).asin();
    let (z, x) = if y.cos().abs() > 1e-9 {
        (m[1][0].atan2(m[0][0]), m[2][1].atan2(m[2][2]))
    } else {
        ((-m[0][1]).atan2(m[1][1]), 0.0)
    };
    [z.to_degrees(), y.to_degrees(), x.to_degrees()]
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorldNode {
    pub node_type: String,
    pub location: [f32; 2],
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

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldNodeTree {
    pub nodes: Vec<WorldNode>,
    pub links: Vec<(usize, String, usize, String)>,
}

impl WorldNodeTree {
    fn add_node(&mut self, node: WorldNode) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }
    fn link(&mut self, from: usize, out: &str, to: usize, input: &str) {
        self.links.push((from, out.into(), to, input.into()));
    }
    fn find_by_type(&self, node_type: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.node_type == node_type)
    }
    /// Nodes reachable upstream of `node`, in chain order.
    fn upstream_chain(&self, node: usize) -> Vec<usize> {
        let mut chain = Vec::new();
        let mut seen = vec![false; self.nodes.len()];
        let mut stack = vec![node];
        while let Some(current) = stack.pop() {
            for (from, _, to, _) in &self.links {
                if *to == current && !seen[*from] {
                    seen[*from] = true;
                    chain.push(*from);
                    stack.push(*from);
                }
            }
        }
        chain
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneWorld {
    pub has_world: bool,
    pub horizon_color: [f32; 3],
    pub node_tree: WorldNodeTree,
}

/// Result of scanning the world node tree for export.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldToDomeLight {
    pub color_found: bool,
    pub color: [f32; 4],
    pub intensity: f32,
    pub image_path: Option<String>,
    pub mult_found: bool,
    pub color_mult: [f32; 3],
    pub transform: Mat3,
}

impl Default for WorldToDomeLight {
    fn default() -> Self {
        Self {
            color_found: false,
            color: [0.0; 4],
            intensity: 1.0,
            image_path: None,
            mult_found: false,
            color_mult: [1.0; 3],
            transform: MAT3_IDENTITY,
        }
    }
}

pub const NODE_VECTOR_MATH_MULTIPLY: i32 = 2;

/// Scan the active world output's upstream chain (background color,
/// environment texture, vector-multiply tint, mapping rotation).
pub fn scan_world_material(scene: &SceneWorld) -> WorldToDomeLight {
    let mut res = WorldToDomeLight::default();
    let tree = &scene.node_tree;
    let Some(output) = tree
        .nodes
        .iter()
        .position(|n| n.node_type == "ShaderNodeOutputWorld" && n.is_active_output)
    else {
        return res;
    };
    for index in tree.upstream_chain(output) {
        let node = &tree.nodes[index];
        match node.node_type.as_str() {
            "ShaderNodeBackground" if !res.color_found => {
                if let Some(color) = node.input("Color") {
                    res.color = [color[0], color[1], color[2], 1.0];
                }
                if let Some(strength) = node.input("Strength") {
                    res.intensity = strength[0];
                }
                res.color_found = true;
            }
            "ShaderNodeTexEnvironment" if res.image_path.is_none() => {
                res.image_path = node.image_path.clone();
                // Rotational frame difference between Blender and USD.
                res.transform = mat3_mul(
                    &mat3_rotation([1.0, 0.0, 0.0], 90.0),
                    &mat3_rotation([0.0, 0.0, 1.0], 90.0),
                );
            }
            "ShaderNodeVectorMath"
                if res.image_path.is_none()
                    && !res.mult_found
                    && node.custom1 == NODE_VECTOR_MATH_MULTIPLY =>
            {
                res.mult_found = true;
                // Second Vector socket carries the tint.
                let vectors: Vec<[f32; 4]> = node
                    .inputs
                    .iter()
                    .filter(|(n, _)| n.starts_with("Vector"))
                    .map(|(_, v)| *v)
                    .collect();
                if vectors.len() > 1 {
                    res.color_mult = [vectors[1][0], vectors[1][1], vectors[1][2]];
                }
            }
            "ShaderNodeMapping" if res.image_path.is_some() => {
                if let Some(rotation) = node.input("Rotation") {
                    let rot = [
                        rotation[0].to_degrees(),
                        rotation[1].to_degrees(),
                        rotation[2].to_degrees(),
                    ];
                    let mapping = mat3_mul(
                        &mat3_mul(
                            &mat3_rotation([0.0, 0.0, 1.0], -rot[2] as f64),
                            &mat3_rotation([0.0, 1.0, 0.0], -rot[1] as f64),
                        ),
                        &mat3_rotation([1.0, 0.0, 0.0], -rot[0] as f64),
                    );
                    res.transform = mat3_mul(&res.transform, &mapping);
                }
            }
            _ => {}
        }
    }
    res
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DomeLightPrim {
    pub path: String,
    pub intensity: Option<f32>,
    pub color: Option<[f32; 3]>,
    pub texture_file: Option<String>,
    pub rotate_xyz_degrees: Option<[f32; 3]>,
    pub color_space_tagged: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightConvertParams {
    pub root_prim_path: String,
    pub export_textures: bool,
    pub light_intensity_scale: f32,
    pub import_textures_mode: i32,
    pub import_textures_dir: String,
    pub tex_name_collision_mode: i32,
    /// Existing prim paths, for unique naming of `env_light`.
    pub existing_prim_paths: Vec<String>,
    /// Directory of the stage root layer (solid-color texture target).
    pub stage_dir: String,
}

impl Default for LightConvertParams {
    fn default() -> Self {
        Self {
            root_prim_path: String::new(),
            export_textures: false,
            light_intensity_scale: 1.0,
            import_textures_mode: 0,
            import_textures_dir: String::new(),
            tex_name_collision_mode: 0,
            existing_prim_paths: Vec::new(),
            stage_dir: String::new(),
        }
    }
}

fn unique_path(existing: &[String], path: &str) -> String {
    if !existing.iter().any(|p| p == path) {
        return path.into();
    }
    for i in 1.. {
        let candidate = format!("{path}_{i:03}");
        if !existing.iter().any(|p| p == &candidate) {
            return candidate;
        }
    }
    unreachable!()
}

/// Cache-file name for a solid color, as upstream names the 1x1 EXR.
pub fn color_cache_file_name(color: [f32; 4]) -> String {
    format!(
        "color_{:02X}{:02X}{:02X}.exr",
        (color[0] * 255.0) as i32,
        (color[1] * 255.0) as i32,
        (color[2] * 255.0) as i32
    )
}

/// Export direction. `image_asset_path` resolves the environment image
/// to its exported asset path (empty aborts, as upstream).
pub fn world_material_to_dome_light(
    params: &LightConvertParams,
    scene: &SceneWorld,
    image_asset_path: &dyn Fn(&str) -> String,
) -> Option<DomeLightPrim> {
    if !scene.has_world {
        return None;
    }
    let res = scan_world_material(scene);
    if !res.color_found && res.image_path.is_none() {
        return None;
    }
    let mut prim = DomeLightPrim {
        path: unique_path(
            &params.existing_prim_paths,
            &format!("{}/env_light", params.root_prim_path),
        ),
        color_space_tagged: true,
        ..Default::default()
    };
    if let Some(image) = &res.image_path {
        let filepath = image_asset_path(image);
        if filepath.is_empty() {
            return None;
        }
        prim.texture_file = Some(filepath);
        if res.mult_found {
            prim.color = Some(res.color_mult);
        }
        let angles = decompose_euler_zyx_degrees(&res.transform);
        prim.rotate_xyz_degrees =
            Some([angles[2] as f32, angles[1] as f32, angles[0] as f32]);
    } else if res.color_found {
        prim.intensity = Some(res.intensity);
        // Solid color becomes a cached 1x1 texture beside the stage.
        prim.texture_file = Some(format!(
            "./textures/{}",
            color_cache_file_name(res.color)
        ));
    }
    Some(prim)
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsdImportDomeLightData {
    pub intensity: f32,
    pub color: [f32; 3],
    pub tex_asset_path: String,
    pub tex_resolved_path: String,
    pub pole_axis: String,
    pub has_color: bool,
    pub has_tex: bool,
}

/// Create a node upstream of `dst`, linked out->in, offset to the left.
fn append_node(
    tree: &mut WorldNodeTree,
    dst: usize,
    node_type: &str,
    out_socket: &str,
    in_socket: &str,
    offset: f32,
) -> usize {
    let location = [tree.nodes[dst].location[0] - offset, tree.nodes[dst].location[1]];
    let src = tree.add_node(WorldNode::new(node_type, location));
    tree.link(src, out_socket, dst, in_socket);
    src
}

/// Import direction: rebuild the world node chain from dome-light data.
/// `prim_rotation` is the dome light's local-to-world rotation.
/// Returns warnings.
pub fn dome_light_to_world_material(
    params: &LightConvertParams,
    scene: &mut SceneWorld,
    data: &UsdImportDomeLightData,
    prim_rotation: &Mat3,
    stage_up_axis: &str,
) -> Vec<String> {
    let mut warnings = Vec::new();
    if !scene.has_world {
        return warnings;
    }
    let tree = &mut scene.node_tree;

    // Reuse output/background nodes; move everything else out of the way.
    let mut output = None;
    let mut background = None;
    for (index, node) in tree.nodes.iter_mut().enumerate() {
        match node.node_type.as_str() {
            "ShaderNodeOutputWorld" => output = Some(index),
            "ShaderNodeBackground" => background = Some(index),
            _ => node.location[1] += 300.0,
        }
    }
    let output = match output {
        Some(index) => index,
        None => tree.add_node(WorldNode::new("ShaderNodeOutputWorld", [300.0, 300.0])),
    };
    let background = match background {
        Some(index) => index,
        None => {
            let index = append_node(
                tree,
                output,
                "ShaderNodeBackground",
                "Background",
                "Surface",
                200.0,
            );
            let horizon = scene.horizon_color;
            tree.nodes[index].set_input("Color", [horizon[0], horizon[1], horizon[2], 1.0]);
            index
        }
    };
    // Disconnect whatever fed the background color.
    tree.links.retain(|(_, _, to, socket)| !(*to == background && socket == "Color"));

    let intensity = data.intensity * params.light_intensity_scale;
    tree.nodes[background].set_input("Strength", [intensity, 0.0, 0.0, 0.0]);

    if !data.has_tex {
        if data.has_color {
            tree.nodes[background]
                .set_input("Color", [data.color[0], data.color[1], data.color[2], 1.0]);
        }
        tree.nodes[output].is_active_output = true;
        return warnings;
    }

    let mut mult = None;
    if data.has_color {
        let index = append_node(
            tree,
            background,
            "ShaderNodeVectorMath",
            "Vector",
            "Color",
            200.0,
        );
        tree.nodes[index].custom1 = NODE_VECTOR_MATH_MULTIPLY;
        tree.nodes[index].set_input("Vector", [0.0; 4]);
        tree.nodes[index]
            .set_input("Vector_001", [data.color[0], data.color[1], data.color[2], 0.0]);
        mult = Some(index);
    }
    let tex = match mult {
        Some(mult_index) => append_node(
            tree,
            mult_index,
            "ShaderNodeTexEnvironment",
            "Color",
            "Vector",
            400.0,
        ),
        None => append_node(tree, background, "ShaderNodeTexEnvironment", "Color", "Color", 400.0),
    };
    let mapping = append_node(tree, tex, "ShaderNodeMapping", "Vector", "Vector", 200.0);
    append_node(tree, mapping, "ShaderNodeTexCoord", "Generated", "Vector", 200.0);

    if data.tex_resolved_path.is_empty() {
        warnings.push(format!(
            "Couldn't get resolved path for asset {}",
            data.tex_asset_path
        ));
        return warnings;
    }
    tree.nodes[tex].image_path = Some(data.tex_resolved_path.clone());

    // Pole-axis / stage-up adjustments, then into Blender's frame.
    let mut xf = *prim_rotation;
    let needs_z_adjust =
        stage_up_axis == "Z" && (data.pole_axis == "Z" || data.pole_axis == "scene");
    let needs_y_adjust = stage_up_axis == "Y" && data.pole_axis == "Z";
    if needs_z_adjust || needs_y_adjust {
        xf = mat3_mul(&xf, &mat3_rotation([0.0, 1.0, 0.0], 90.0));
    } else if stage_up_axis == "Y" {
        xf = mat3_mul(&xf, &mat3_rotation([1.0, 0.0, 0.0], 90.0));
    }
    xf = mat3_mul(
        &mat3_mul(
            &mat3_rotation([0.0, 0.0, 1.0], -90.0),
            &mat3_rotation([1.0, 0.0, 0.0], -90.0),
        ),
        &xf,
    );
    let angles = decompose_euler_xyz_degrees(&xf);
    let rotation = [
        (-angles[0]).to_radians() as f32,
        (-angles[1]).to_radians() as f32,
        (-angles[2]).to_radians() as f32,
        0.0,
    ];
    tree.nodes[mapping].set_input("Rotation", rotation);
    tree.nodes[output].is_active_output = true;
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world_with_env() -> SceneWorld {
        let mut tree = WorldNodeTree::default();
        let output = tree.add_node(WorldNode::new("ShaderNodeOutputWorld", [300.0, 300.0]));
        tree.nodes[output].is_active_output = true;
        let bg = tree.add_node(WorldNode::new("ShaderNodeBackground", [100.0, 300.0]));
        tree.nodes[bg].set_input("Color", [0.1, 0.2, 0.3, 1.0]);
        tree.nodes[bg].set_input("Strength", [1.5, 0.0, 0.0, 0.0]);
        tree.link(bg, "Background", output, "Surface");
        let tex = tree.add_node(WorldNode::new("ShaderNodeTexEnvironment", [-300.0, 300.0]));
        tree.nodes[tex].image_path = Some("/assets/env.exr".into());
        tree.link(tex, "Color", bg, "Color");
        SceneWorld { has_world: true, horizon_color: [0.05; 3], node_tree: tree }
    }

    #[test]
    fn export_env_texture() {
        let scene = world_with_env();
        let params = LightConvertParams { root_prim_path: "/root".into(), ..Default::default() };
        let prim = world_material_to_dome_light(&params, &scene, &|_| {
            "./textures/env.exr".into()
        })
        .unwrap();
        assert_eq!(prim.path, "/root/env_light");
        assert_eq!(prim.texture_file.as_deref(), Some("./textures/env.exr"));
        assert!(prim.rotate_xyz_degrees.is_some());
        assert!(prim.color_space_tagged);
    }

    #[test]
    fn export_solid_color() {
        let mut scene = world_with_env();
        scene.node_tree.nodes.retain(|n| n.node_type != "ShaderNodeTexEnvironment");
        scene.node_tree.links.retain(|(from, _, _, _)| *from < 2);
        let params = LightConvertParams::default();
        let prim = world_material_to_dome_light(&params, &scene, &|_| String::new()).unwrap();
        assert_eq!(prim.intensity, Some(1.5));
        assert_eq!(prim.texture_file.as_deref(), Some("./textures/color_19334C.exr"));
    }

    #[test]
    fn import_color_only() {
        let mut scene = SceneWorld { has_world: true, ..Default::default() };
        let data = UsdImportDomeLightData {
            intensity: 2.0,
            color: [1.0, 0.5, 0.25],
            tex_asset_path: String::new(),
            tex_resolved_path: String::new(),
            pole_axis: "Y".into(),
            has_color: true,
            has_tex: false,
        };
        let warnings = dome_light_to_world_material(
            &LightConvertParams::default(),
            &mut scene,
            &data,
            &MAT3_IDENTITY,
            "Y",
        );
        assert!(warnings.is_empty());
        let bg = scene
            .node_tree
            .nodes
            .iter()
            .find(|n| n.node_type == "ShaderNodeBackground")
            .unwrap();
        assert_eq!(bg.input("Strength").unwrap()[0], 2.0);
        assert_eq!(bg.input("Color").unwrap(), [1.0, 0.5, 0.25, 1.0]);
    }

    #[test]
    fn import_texture_builds_chain() {
        let mut scene = SceneWorld { has_world: true, ..Default::default() };
        let data = UsdImportDomeLightData {
            intensity: 1.0,
            color: [0.5, 0.5, 0.5],
            tex_asset_path: "env.exr".into(),
            tex_resolved_path: "/assets/env.exr".into(),
            pole_axis: "scene".into(),
            has_color: true,
            has_tex: true,
        };
        let warnings = dome_light_to_world_material(
            &LightConvertParams::default(),
            &mut scene,
            &data,
            &MAT3_IDENTITY,
            "Z",
        );
        assert!(warnings.is_empty());
        let types: Vec<&str> =
            scene.node_tree.nodes.iter().map(|n| n.node_type.as_str()).collect();
        assert!(types.contains(&"ShaderNodeTexEnvironment"));
        assert!(types.contains(&"ShaderNodeMapping"));
        assert!(types.contains(&"ShaderNodeTexCoord"));
        assert!(types.contains(&"ShaderNodeVectorMath"));
    }

    #[test]
    fn euler_round_trip() {
        let m = mat3_mul(
            &mat3_rotation([1.0, 0.0, 0.0], 30.0),
            &mat3_mul(
                &mat3_rotation([0.0, 1.0, 0.0], -20.0),
                &mat3_rotation([0.0, 0.0, 1.0], 45.0),
            ),
        );
        let angles = decompose_euler_xyz_degrees(&m);
        assert!((angles[0] - 30.0).abs() < 1e-9);
        assert!((angles[1] + 20.0).abs() < 1e-9);
        assert!((angles[2] - 45.0).abs() < 1e-9);
    }
}
