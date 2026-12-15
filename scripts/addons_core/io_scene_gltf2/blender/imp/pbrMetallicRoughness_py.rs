//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! pbrMetallicRoughness material node graph construction.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/pbrMetallicRoughness.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1039;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy Principled node-tree creation omitted (full block layout, factor/texture wiring plan, defaults, channels and socket-info keys modelled over plain data)";

pub const GLTF_IOR: f64 = 1.5;
pub const BLENDER_COAT_ROUGHNESS: f64 = 0.03;
pub const PBR_NODE_LOCATION: (i32, i32) = (10, 300);
pub const OUTPUT_NODE_LOCATION: (i32, i32) = (300, 300);
pub const SETTINGS_NODE_LOCATION: (i32, i32) = (40, -370);
pub const SETTINGS_NODE_WIDTH: i32 = 180;
pub const BLOCK_HEIGHT: i32 = 460;
pub const BLOCK_X: i32 = -200;

/// Which texture-bearing blocks exist; drives vertical layout. Order is
/// the original top-to-bottom block order.
#[derive(Debug, Clone, Copy, Default)]
pub struct BlockPresence {
    pub base_color_texture: bool,
    pub vertex_color: bool,
    pub metallic_roughness_texture: bool,
    pub transmission_texture: bool,
    pub normal_texture: bool,
    pub specular_texture: bool,
    pub specular_color_texture: bool,
    pub anisotropy_texture: bool,
    pub sheen_roughness_texture: bool,
    pub sheen_color_texture: bool,
    pub clearcoat_texture: bool,
    pub clearcoat_roughness_texture: bool,
    pub clearcoat_normal_texture: bool,
    pub emissive_texture: bool,
    pub iridescence_texture: bool,
    pub occlusion_texture: bool,
    pub thickness_texture: bool,
}
pub const BLOCK_ORDER: &[&str] = &[
    "base_color", "metallic_roughness", "transmission", "normal",
    "specularTexture", "specularColorTexture", "anisotropy",
    "sheenRoughnessTexture", "sheenColorTexture", "clearcoat",
    "clearcoat_roughness", "clearcoat_normal", "emission",
    "iridescence", "occlusion", "volume_thickness",
];

/// Block locations: stacked downward by BLOCK_HEIGHT for each block
/// that actually has a texture, then centred (offset total/2 - 20).
pub fn calc_locations(p: &BlockPresence) -> Vec<(&'static str, (i32, i32))> {
    let present = [
        p.base_color_texture || p.vertex_color,
        p.metallic_roughness_texture, p.transmission_texture,
        p.normal_texture, p.specular_texture, p.specular_color_texture,
        p.anisotropy_texture, p.sheen_roughness_texture,
        p.sheen_color_texture, p.clearcoat_texture,
        p.clearcoat_roughness_texture, p.clearcoat_normal_texture,
        p.emissive_texture, p.iridescence_texture, p.occlusion_texture,
        p.thickness_texture,
    ];
    let mut y = 0i32;
    let mut locs = Vec::new();
    for (name, has) in BLOCK_ORDER.iter().zip(present) {
        locs.push((*name, (BLOCK_X, y)));
        if has { y -= BLOCK_HEIGHT; }
    }
    let y_offset = (-y) / 2 - 20;
    for (_, loc) in locs.iter_mut() { loc.1 += y_offset; }
    locs
}

/// Settings/volume node requirements from extension values, before
/// KHR_animation_pointer forcing (animated volume/dispersion/
/// iridescence also force them).
#[derive(Debug, Clone, Copy, Default)]
pub struct NodeRequirements { pub settings: bool, pub volume: bool }
pub fn node_requirements(has_occlusion_texture: bool,
                         thickness_factor: f64, dispersion: f64,
                         iridescence_factor: f64,
                         iridescence_thickness: f64) -> NodeRequirements {
    let mut req = NodeRequirements::default();
    if has_occlusion_texture { req.settings = true; }
    if thickness_factor != 0.0 { req.volume = true; req.settings = true; }
    if dispersion != 0.0 { req.settings = true; }
    if iridescence_factor != 0.0 || iridescence_thickness != 0.0 {
        req.settings = true;
    }
    req
}
pub fn volume_node_location(need_settings: bool) -> (i32, i32) {
    (40, if need_settings { -520 } else { -370 })
}

/// One scalar factor/texture wiring into a Principled socket.
#[derive(Debug, Clone, PartialEq)]
pub struct ScalarWiring {
    pub label: &'static str,
    pub socket: &'static str,
    pub factor: f64,
    pub texture_key: Option<&'static str>,
    pub channel: u8, // 0=R 1=G 2=B 4=alpha
    pub socket_info_key: &'static str,
    pub texture_socket_info_key: &'static str,
}

/// Clearcoat: weight (R), roughness (G, Blender coat default when no
/// texture), normal map.
pub fn clearcoat_wirings(factor: f64, roughness_factor: Option<f64>,
                         has_roughness_texture: bool) -> Vec<ScalarWiring> {
    vec![
        ScalarWiring { label: "Clearcoat", socket: "Coat Weight", factor,
            texture_key: Some("clearcoatTexture"), channel: 0,
            socket_info_key: "Coat Weight",
            texture_socket_info_key: "Coat Weight Texture" },
        ScalarWiring { label: "Clearcoat Roughness", socket: "Coat Roughness",
            factor: roughness_factor.unwrap_or(
                if has_roughness_texture { 0.0 } else { BLENDER_COAT_ROUGHNESS }),
            texture_key: Some("clearcoatRoughnessTexture"), channel: 1,
            socket_info_key: "Coat Roughness",
            texture_socket_info_key: "Coat Roughness Texture" },
    ]
}

pub fn transmission_wiring(factor: f64) -> ScalarWiring {
    ScalarWiring { label: "Transmission", socket: "Transmission Weight", factor,
        texture_key: Some("transmissionTexture"), channel: 0,
        socket_info_key: "Transmission Weight",
        texture_socket_info_key: "Transmission Texture" }
}
/// Eevee screen refraction is enabled when transmission is active or
/// animated.
pub fn use_raytrace_refraction(factor: f64, animated: bool) -> bool {
    factor > 0.0 || animated
}

/// Volume absorption: colour (alpha 1) and density = 1/distance
/// (infinite distance -> 0). Thickness is a G-channel scalar wiring
/// into the settings node.
pub fn volume_density(attenuation_distance: Option<f64>) -> f64 {
    1.0 / attenuation_distance.unwrap_or(f64::INFINITY)
}
pub fn thickness_wiring(factor: f64) -> ScalarWiring {
    ScalarWiring { label: "Thickness", socket: "Thickness", factor,
        texture_key: Some("thicknessTexture"), channel: 1,
        socket_info_key: "Thickness",
        texture_socket_info_key: "Thickness Texture" }
}

/// Specular: Blender IOR level is half the glTF specular factor,
/// texture in alpha; colour factor multiplies the tint.
pub fn specular_wiring(specular_factor: Option<f64>) -> ScalarWiring {
    ScalarWiring { label: "Specular", socket: "Specular IOR Level",
        factor: 0.5 * specular_factor.unwrap_or(1.0),
        texture_key: Some("specularTexture"), channel: 4,
        socket_info_key: "Specular IOR Level",
        texture_socket_info_key: "Specular IOR Level Texture" }
}

/// Sheen: weight forced to 1 when the extension exists; colour default
/// black, roughness texture in alpha.
pub fn sheen_roughness_wiring(factor: Option<f64>) -> ScalarWiring {
    ScalarWiring { label: "Sheen Roughness", socket: "Sheen Roughness",
        factor: factor.unwrap_or(0.0),
        texture_key: Some("sheenRoughnessTexture"), channel: 4,
        socket_info_key: "Sheen Roughness",
        texture_socket_info_key: "Sheen Roughness Texture" }
}
pub const SHEEN_WEIGHT: f64 = 1.0;
pub const SHEEN_COLOR_DEFAULT: [f64; 3] = [0.0, 0.0, 0.0];
pub const SPECULAR_COLOR_DEFAULT: [f64; 3] = [1.0, 1.0, 1.0];

/// Emission: greyscale factor folds into strength.
pub fn emission_factor_strength(factor: Option<[f64; 3]>,
                                emissive_strength: Option<f64>)
    -> ([f64; 3], f64) {
    let mut factor = factor.unwrap_or([0.0, 0.0, 0.0]);
    let mut strength = emissive_strength.unwrap_or(1.0);
    if factor[0] == factor[1] && factor[1] == factor[2] {
        strength *= factor[0];
        factor = [1.0, 1.0, 1.0];
    }
    (factor, strength)
}

#[derive(Debug, Clone, PartialEq)]
pub enum AlphaPlan {
    /// Opaque: alpha socket forced to 1 and disconnected from chain.
    Opaque,
    /// Factor only, resolved against the cutoff.
    Constant(f64),
    /// Node chain: 1 - (alpha < cutoff) inside an "Alpha Clip" frame.
    ClipNodes { cutoff: f64 },
    /// Plain alpha chain (BLEND).
    Chain,
}
pub fn alpha_plan(alpha_mode: Option<&str>, alpha_factor: f64,
                  alpha_cutoff: Option<f64>, has_texture_or_vcolor: bool)
    -> AlphaPlan {
    let cutoff = alpha_cutoff.unwrap_or(0.5);
    match alpha_mode.unwrap_or("OPAQUE") {
        "OPAQUE" => if has_texture_or_vcolor { AlphaPlan::Opaque }
                    else { AlphaPlan::Constant(1.0) },
        "MASK" => if has_texture_or_vcolor { AlphaPlan::ClipNodes { cutoff } }
                  else { AlphaPlan::Constant(if alpha_factor >= cutoff { 1.0 } else { 0.0 }) },
        _ => if has_texture_or_vcolor { AlphaPlan::Chain }
             else { AlphaPlan::Constant(alpha_factor) },
    }
}

/// Base-colour chain node labels in creation order (right to left):
/// alpha clip, colour/alpha factor, vertex-colour mix, attribute,
/// texture. Only the needed ones are planned.
pub fn base_color_chain(has_texture: bool, vertex_color: bool,
                        color_factor: [f64; 3], alpha_factor: f64,
                        alpha: &AlphaPlan, force_factor_nodes: bool)
    -> Vec<&'static str> {
    if !has_texture && !vertex_color { return vec![]; }
    let mut nodes = Vec::new();
    if matches!(alpha, AlphaPlan::ClipNodes { .. }) {
        nodes.push("Alpha Clip:Subtract");
        nodes.push("Alpha Clip:LessThan");
    }
    let needs_color = color_factor != [1.0, 1.0, 1.0] || force_factor_nodes;
    let needs_alpha = (alpha_factor != 1.0 || force_factor_nodes)
        && !matches!(alpha, AlphaPlan::Opaque);
    if needs_color { nodes.push("Color Factor"); }
    if needs_alpha { nodes.push("Alpha Factor"); }
    if has_texture && vertex_color {
        nodes.push("Mix Vertex Color");
        if !matches!(alpha, AlphaPlan::Opaque) { nodes.push("Mix Vertex Alpha"); }
    }
    if vertex_color { nodes.push("ShaderNodeAttribute"); }
    if has_texture { nodes.push("ShaderNodeTexImage"); }
    nodes
}

/// Metallic (B) / roughness (G) from one texture, factors default 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetallicRoughnessPlan {
    pub metallic_factor: f64,
    pub roughness_factor: f64,
    pub metallic_factor_node: bool,
    pub roughness_factor_node: bool,
    pub separate_color: bool,
}
pub fn metallic_roughness_plan(metallic: Option<f64>, roughness: Option<f64>,
                               has_texture: bool, force_factor_nodes: bool)
    -> MetallicRoughnessPlan {
    let metallic_factor = metallic.unwrap_or(1.0);
    let roughness_factor = roughness.unwrap_or(1.0);
    MetallicRoughnessPlan {
        metallic_factor, roughness_factor,
        metallic_factor_node: has_texture && (metallic_factor != 1.0 || force_factor_nodes),
        roughness_factor_node: has_texture && (roughness_factor != 1.0 || force_factor_nodes),
        separate_color: has_texture,
    }
}

/// Occlusion: strength mixes white with the R channel into the
/// settings node (no Principled socket in Blender).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OcclusionPlan { pub strength: f64, pub mix_node: bool,
                           pub separate_color: bool }
pub fn occlusion_plan(strength: Option<f64>, has_texture: bool) -> OcclusionPlan {
    OcclusionPlan { strength: strength.unwrap_or(1.0),
                    mix_node: has_texture, separate_color: has_texture }
}

/// IOR socket value and whether the extension dict must be back-linked
/// for animation-pointer use.
pub fn ior_value(ior_ext: Option<f64>) -> f64 { ior_ext.unwrap_or(GLTF_IOR) }

/// Socket-info keys recorded for animation-pointer lookup, in the
/// order blocks run: emission, base colour, metallic/roughness,
/// normal, occlusion, clearcoat, transmission, dispersion, volume,
/// specular, anisotropy, sheen, iridescence, IOR.
pub const SOCKET_INFO_KEYS: &[&str] = &[
    "Emission Color", "Emission Strength", "Emission Texture",
    "Base Color", "Base Color Alpha", "Base Color Texture", "AlphaCutoff",
    "Metallic", "Roughness", "Normal", "Normal Texture", "Occlusion",
    "Coat Weight", "Coat Weight Texture", "Coat Roughness",
    "Coat Roughness Texture", "Coat Normal", "Coat Normal Texture",
    "Transmission Weight", "Transmission Texture", "Dispersion",
    "Volume Color", "Volume Density", "Thickness", "Thickness Texture",
    "Specular IOR Level", "Specular IOR Level Texture", "Specular Tint",
    "Specular Tint Texture", "Sheen Color", "Sheen Color Texture",
    "Sheen Roughness", "Sheen Roughness Texture", "IOR",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_centres_blocks() {
        let p = BlockPresence { base_color_texture: true, ..Default::default() };
        let locs = calc_locations(&p);
        // One textured block: total height 460, offset 210.
        assert_eq!(locs[0], ("base_color", (-200, 210)));
        assert_eq!(locs[1].1, (-200, -250));
    }
    #[test]
    fn emission_greyscale_folds() {
        assert_eq!(emission_factor_strength(Some([0.5, 0.5, 0.5]), Some(2.0)),
                   ([1.0, 1.0, 1.0], 1.0));
        assert_eq!(emission_factor_strength(Some([1.0, 0.0, 0.0]), None).1, 1.0);
    }
    #[test]
    fn alpha_modes() {
        assert_eq!(alpha_plan(Some("MASK"), 0.4, None, false), AlphaPlan::Constant(0.0));
        assert_eq!(alpha_plan(Some("MASK"), 0.4, None, true),
                   AlphaPlan::ClipNodes { cutoff: 0.5 });
        assert_eq!(alpha_plan(None, 0.4, None, true), AlphaPlan::Opaque);
    }
    #[test]
    fn volume_density_infinite() {
        assert_eq!(volume_density(None), 0.0);
        assert_eq!(volume_density(Some(2.0)), 0.5);
    }
}
