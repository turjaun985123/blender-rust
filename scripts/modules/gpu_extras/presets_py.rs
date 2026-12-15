//! Rust conversion of upstream Blender file `scripts/modules/gpu_extras/presets.py`.
//!
//! Module API (2 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/gpu_extras/presets.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 102;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: gpu module drawing (batch creation, shader binding, draw calls) omitted; geometry generation implemented over stand-ins";

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('draw_circle_2d', 'draw_texture_2d')"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("draw_circle_2d", "position, color, radius, segments"),
    ("draw_texture_2d", "texture, position, width, height, is_scene_linear_with_rec709_srgb_target"),
];

/// A generated 2D primitive: vertex positions plus triangle indices,
/// ready to hand to a (here omitted) gpu batch.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Primitive2d {
    pub positions: Vec<(f32, f32)>,
    pub indices: Vec<(u32, u32, u32)>,
    pub color: (f32, f32, f32, f32),
}

/// Vertices of a filled circle fan, mirroring `draw_circle_2d`'s
/// segment generation (center first, then rim vertices).
pub fn circle_2d(center: (f32, f32), radius: f32, segments: u32) -> Primitive2d {
    let segments = segments.max(3);
    let mut positions = vec![center];
    for i in 0..=segments {
        let angle = (i as f32 / segments as f32) * std::f32::consts::TAU;
        positions.push((center.0 + radius * angle.cos(), center.1 + radius * angle.sin()));
    }
    let indices = (0..segments).map(|i| (0, i + 1, i + 2)).collect();
    Primitive2d { positions, indices, color: (1.0, 1.0, 1.0, 1.0) }
}

/// Textured quad geometry mirroring `draw_texture_2d`: position rect and
/// matching UV rect (returned as positions + uv pairs).
pub fn texture_quad_2d(
    position: (f32, f32),
    width: f32,
    height: f32,
) -> (Primitive2d, Vec<(f32, f32)>) {
    let (x, y) = position;
    let positions = vec![(x, y), (x + width, y), (x + width, y + height), (x, y + height)];
    let uvs = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let prim = Primitive2d { positions, indices: vec![(0, 1, 2), (0, 2, 3)], color: (1.0, 1.0, 1.0, 1.0) };
    (prim, uvs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circle_fan_has_center_plus_rim() {
        let c = circle_2d((0.0, 0.0), 2.0, 8);
        assert_eq!(c.positions.len(), 10);
        assert_eq!(c.indices.len(), 8);
        assert_eq!(c.positions[0], (0.0, 0.0));
    }

    #[test]
    fn texture_quad_covers_rect() {
        let (quad, uvs) = texture_quad_2d((1.0, 2.0), 3.0, 4.0);
        assert_eq!(quad.positions[2], (4.0, 6.0));
        assert_eq!(uvs.len(), 4);
    }
}
