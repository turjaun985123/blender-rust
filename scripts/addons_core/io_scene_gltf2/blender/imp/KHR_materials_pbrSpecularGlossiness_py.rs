//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! KHR_materials_pbrSpecularGlossiness import: Principled graph
//! plan, block layout calculation, glossiness-to-roughness baking
//! math. bpy node/image creation is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/imp/KHR_materials_pbrSpecularGlossiness.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 212;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy node/image creation omitted (graph plan, layout calculation and roughness bake math modelled over plain data)";

pub const EXTENSION: &str = "KHR_materials_pbrSpecularGlossiness";
/// IOR forced so the specular F0 factor is approximately 1.
pub const FORCED_IOR: f32 = 1000.0;
pub const BLOCK_HEIGHT: i32 = 460;
pub const BLOCK_X: i32 = -200;

/// Inputs to `calc_locations`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LayoutInputs {
    pub has_occlusion_texture: bool,
    pub has_diffuse_texture: bool,
    pub vertex_color: bool,
    pub has_specular_glossiness_texture: bool,
    pub glossiness_factor: f32,
    pub has_normal_texture: bool,
    pub has_emissive_texture: bool,
}

/// Block locations top-to-bottom, right-aligned, then centred.
/// Order: occlusion, diffuse, glossiness, normal, specular,
/// emission; a block consumes height only when it has content.
pub fn calc_locations(input: &LayoutInputs) -> Vec<(&'static str, (i32, i32))> {
    let x = BLOCK_X;
    let mut y = 0;
    let mut locs: Vec<(&'static str, (i32, i32))> = Vec::new();
    let mut push = |name: &'static str, consumes: bool, locs: &mut Vec<(&'static str, (i32, i32))>, y: &mut i32| {
        locs.push((name, (x, *y)));
        if consumes {
            *y -= BLOCK_HEIGHT;
        }
    };
    push("occlusion", input.has_occlusion_texture, &mut locs, &mut y);
    push("diffuse", input.has_diffuse_texture || input.vertex_color, &mut locs, &mut y);
    push(
        "glossiness",
        input.has_specular_glossiness_texture && input.glossiness_factor != 0.0,
        &mut locs,
        &mut y,
    );
    push("normal", input.has_normal_texture, &mut locs, &mut y);
    push("specular", input.has_specular_glossiness_texture, &mut locs, &mut y);
    push("emission", input.has_emissive_texture, &mut locs, &mut y);
    let total_height = -y;
    let y_offset = total_height / 2 - 20;
    for (_, loc) in locs.iter_mut() {
        loc.1 += y_offset;
    }
    locs
}

/// Glossiness outcome: scalar roughness, or a baked roughness
/// texture (a 1-X node would not export, hence the bake).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GlossinessOutcome {
    ScalarRoughness(f32),
    BakedTexture,
}

pub fn glossiness_outcome(has_texture: bool, factor: f32) -> GlossinessOutcome {
    if !has_texture || factor == 0.0 {
        GlossinessOutcome::ScalarRoughness(1.0 - factor)
    } else {
        GlossinessOutcome::BakedTexture
    }
}

/// `make_roughness_image` pixel math on RGBA rows: alpha becomes
/// roughness = 1 - glossinessFactor * alpha; other channels kept.
pub fn bake_roughness_pixels(pixels: &mut [[f32; 4]], glossiness_factor: f32) {
    for px in pixels.iter_mut() {
        if glossiness_factor != 1.0 {
            px[3] *= glossiness_factor;
        }
        px[3] = 1.0 - px[3];
    }
}

/// Principled graph plan constants.
#[derive(Debug, Clone, PartialEq)]
pub struct SpecGlossGraph {
    pub principled_location: (i32, i32),
    pub output_location: (i32, i32),
    pub settings_node_location: (i32, i32),
    pub settings_node_width: i32,
    pub forced_ior: f32,
    pub specular_label: &'static str,
    pub specular_default_factor: [f32; 3],
    pub roughness_texture_label: &'static str,
    /// (helper, socket) wiring into the Principled node.
    pub wiring: Vec<(&'static str, &'static str)>,
}

pub fn spec_gloss_graph(has_occlusion: bool) -> SpecGlossGraph {
    let mut wiring = vec![
        ("base_color", "Base Color"),
        ("base_color_alpha", "Alpha"),
        ("emission", "Emission Color"),
        ("emission_strength", "Emission Strength"),
        ("normal", "Normal"),
        ("specular", "Specular Tint"),
        ("glossiness", "Roughness"),
    ];
    if has_occlusion {
        wiring.push(("occlusion", "Occlusion"));
    }
    SpecGlossGraph {
        principled_location: (10, 300),
        output_location: (300, 300),
        settings_node_location: (10, 425),
        settings_node_width: 240,
        forced_ior: FORCED_IOR,
        specular_label: "Specular Color",
        specular_default_factor: [1.0, 1.0, 1.0],
        roughness_texture_label: "ROUGHNESS",
        wiring,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_centring() {
        let input = LayoutInputs {
            has_diffuse_texture: true,
            has_specular_glossiness_texture: true,
            glossiness_factor: 1.0,
            ..Default::default()
        };
        let locs = calc_locations(&input);
        // diffuse, glossiness, specular consume: total 1380, offset 670.
        assert_eq!(locs[0], ("occlusion", (-200, 670)));
        assert_eq!(locs[1], ("diffuse", (-200, 670)));
        assert_eq!(locs[2], ("glossiness", (-200, 210)));
        assert_eq!(locs[5], ("emission", (-200, -710)));
    }

    #[test]
    fn bake_math() {
        let mut px = [[0.1, 0.2, 0.3, 0.8]];
        bake_roughness_pixels(&mut px, 0.5);
        assert!((px[0][3] - 0.6).abs() < 1e-6);
        assert_eq!(glossiness_outcome(false, 0.25), GlossinessOutcome::ScalarRoughness(0.75));
    }
}
