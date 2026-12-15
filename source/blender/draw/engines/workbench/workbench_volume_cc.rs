//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_volume.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_volume.cc";
pub const ORIGINAL_LINES: u32 = 266;
pub const STATUS: &str = "written-partial: volume/fluid grid texture loading and GPU submissions recorded as plans";

//! Volume pass: object volumes and fluid-domain modifiers, drawn as a
//! unit cube with slice or ray-marched sampling, sorted back-to-front.

pub const VOLUME_SLICE_MULTIPLIER: f32 = 5.0;
pub const SLICE_STEP_FRACTION: f32 = 0.05;
pub const MODIFIER_DENSITY_FACTOR: f32 = 10.0;
pub const MIN_SLICE_PER_VOXEL: f32 = 0.001;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VolumeSyncPlan {
    pub active_reset: bool,
    pub resource_bindings_first: bool, // dummy sub-pass sorted at FLT_MIN
    pub dummy_textures: Vec<(&'static str, [f32; 4])>,
}

pub fn volume_sync() -> VolumeSyncPlan {
    VolumeSyncPlan { active_reset: true, resource_bindings_first: true,
        dummy_textures: vec![("dummy_shadow", [1.0; 4]), ("dummy_volume", [0.0; 4]),
                             ("dummy_coba", [0.0; 4]), ("dummy_flag", [0.0; 4])] }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VolumeDrawPlan {
    pub subpass_name: &'static str,
    pub sort_depth: f32,
    pub smoke: bool,
    pub interpolation: i32,
    pub coba: bool,
    pub slice: bool,
    pub do_depth_test: bool,
    pub density_fac: f32,
    pub bindings: Vec<&'static str>,
    pub constants: Vec<(&'static str, f32)>,
}

pub fn sort_depth(location: [f32; 3], view_forward: [f32; 3]) -> f32 {
    location[0] * view_forward[0] + location[1] * view_forward[1] + location[2] * view_forward[2]
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectVolumeInput {
    pub has_grid: bool,
    pub use_slice: bool,
    pub interpolation: i32,
    pub shading_solid_or_above: bool,
    pub display_density: f32,
    pub density_scale: f32,
    pub color: [f32; 3],
    pub resolution: [i32; 3],
}

pub fn object_sync_volume(input: &ObjectVolumeInput, depth: f32) -> Option<VolumeDrawPlan> {
    if !input.has_grid { return None; }
    Some(VolumeDrawPlan {
        subpass_name: "Volume Object SubPass", sort_depth: depth,
        smoke: false, interpolation: input.interpolation, coba: false, slice: input.use_slice,
        do_depth_test: input.shading_solid_or_above,
        density_fac: input.display_density * input.density_scale,
        bindings: vec!["depth_buffer", "stencil_tx", "density_tx", "shadow_tx(dummy)"],
        constants: vec![("active_color_r", input.color[0])],
    })
}

pub fn object_slice_count(resolution: [i32; 3]) -> [f32; 3] {
    [resolution[0] as f32 * VOLUME_SLICE_MULTIPLIER,
     resolution[1] as f32 * VOLUME_SLICE_MULTIPLIER,
     resolution[2] as f32 * VOLUME_SLICE_MULTIPLIER]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CobaField { Flags, Pressure, Phi, PhiIn, PhiOut, PhiObstacle, Other }

#[derive(Clone, Copy, Debug, Default)]
pub struct ModifierVolumeInput {
    pub has_fluid: bool,
    pub use_coba: bool,
    pub is_gas: bool,
    pub has_field_texture: bool,
    pub has_density_or_color: bool,
    pub use_slice: bool,
    pub interpolation: i32,
    pub shading_solid_or_above: bool,
    pub coba_field: Option<CobaField>,
    pub grid_scale: f32,
    pub has_flame: bool,
    pub active_colors: bool,
    pub active_color_set: bool,
    pub active_color: [f32; 3],
    pub has_color_texture: bool,
    pub display_thickness: f32,
    pub res: [i32; 3],
    pub slice_per_voxel: f32,
}

pub fn modifier_can_load(input: &ModifierVolumeInput) -> bool {
    if input.use_coba { input.has_field_texture }
    else if input.is_gas { input.has_density_or_color }
    else { false }
}

pub fn object_sync_modifier(input: &ModifierVolumeInput, depth: f32) -> Option<VolumeDrawPlan> {
    if !input.has_fluid || !modifier_can_load(input) { return None; }
    let mut bindings = vec!["depth_buffer", "stencil_tx",
        if input.has_flame { "flame_tx" } else { "flame_tx(dummy)" },
        if input.has_flame { "flame_color_tx" } else { "flame_color_tx(dummy_coba)" }];
    let mut constants = Vec::new();
    if input.use_coba {
        let field = input.coba_field.unwrap_or(CobaField::Other);
        let show_flags = field == CobaField::Flags;
        let show_pressure = field == CobaField::Pressure;
        let show_phi = matches!(field, CobaField::Phi | CobaField::PhiIn
                                       | CobaField::PhiOut | CobaField::PhiObstacle);
        constants.push(("show_flags", show_flags as i32 as f32));
        constants.push(("show_pressure", show_pressure as i32 as f32));
        constants.push(("show_phi", show_phi as i32 as f32));
        constants.push(("grid_scale", input.grid_scale));
        bindings.push(if show_flags { "flag_tx(field)" } else { "flag_tx(dummy)" });
        bindings.push(if show_flags { "density_tx(dummy)" } else { "density_tx(field)" });
        bindings.push(if !show_flags && !show_pressure && !show_phi {
            "transfer_tx(coba)" } else { "transfer_tx(dummy_coba)" });
    } else {
        let constant = !input.active_colors && input.active_color_set;
        constants.push(("active_color_r", if constant { input.active_color[0] } else { 1.0 }));
        bindings.push(if input.has_color_texture { "density_tx(color)" } else { "density_tx(density)" });
        bindings.push("shadow_tx");
    }
    Some(VolumeDrawPlan {
        subpass_name: "Volume Modifier SubPass", sort_depth: depth,
        smoke: true, interpolation: input.interpolation, coba: input.use_coba,
        slice: input.use_slice, do_depth_test: input.shading_solid_or_above,
        density_fac: MODIFIER_DENSITY_FACTOR * input.display_thickness,
        bindings, constants,
    })
}

pub fn modifier_slice_count(res: [i32; 3], slice_per_voxel: f32) -> [f32; 3] {
    let f = slice_per_voxel.max(MIN_SLICE_PER_VOXEL);
    [res[0] as f32 * f, res[1] as f32 * f, res[2] as f32 * f]
}

/// Slice axis: AUTO (0) picks the dominant view axis; else enum - 1.
pub fn slice_axis(slice_axis_enum: i32, view_inv_z: [f32; 3]) -> usize {
    if slice_axis_enum != 0 { return (slice_axis_enum - 1).max(0) as usize; }
    let a = [view_inv_z[0].abs(), view_inv_z[1].abs(), view_inv_z[2].abs()];
    if a[0] >= a[1] && a[0] >= a[2] { 0 } else if a[1] >= a[2] { 1 } else { 2 }
}

pub fn slice_step_length(dimensions: [f32; 3], axis: usize) -> f32 {
    (dimensions[axis] * SLICE_STEP_FRACTION).max(1e-16)
}

/// Halton(3) noise offset for the TAA sample.
pub fn halton_3(index: u32) -> f64 {
    let (mut f, mut r, mut i) = (1.0f64, 0.0f64, index);
    while i > 0 { f /= 3.0; r += f * (i % 3) as f64; i /= 3; }
    r
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumeMarchParams { pub samples_len: i32, pub step_length: f32, pub noise_ofs: f32 }

pub fn draw_volume_params(taa_sample: i32, slice_count: [f32; 3],
                          world_size: [f32; 3]) -> VolumeMarchParams {
    let max_slice = slice_count[0].max(slice_count[1]).max(slice_count[2]) as i32;
    let step = [world_size[0] / slice_count[0], world_size[1] / slice_count[1],
                world_size[2] / slice_count[2]];
    VolumeMarchParams { samples_len: max_slice,
        step_length: (step[0] * step[0] + step[1] * step[1] + step[2] * step[2]).sqrt(),
        noise_ofs: halton_3(taa_sample.max(0) as u32) as f32 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn object_volume() {
        let input = ObjectVolumeInput { has_grid: true, display_density: 2.0,
            density_scale: 0.5, resolution: [10, 20, 30], ..Default::default() };
        let plan = object_sync_volume(&input, -3.0).unwrap();
        assert_eq!(plan.density_fac, 1.0);
        assert_eq!(object_slice_count(input.resolution), [50.0, 100.0, 150.0]);
        assert!(object_sync_volume(&ObjectVolumeInput::default(), 0.0).is_none());
    }
    #[test] fn modifier_and_march() {
        let input = ModifierVolumeInput { has_fluid: true, use_coba: true,
            has_field_texture: true, coba_field: Some(CobaField::Flags),
            display_thickness: 0.1, ..Default::default() };
        let plan = object_sync_modifier(&input, 0.0).unwrap();
        assert_eq!(plan.density_fac, 1.0);
        assert!(plan.bindings.contains(&"flag_tx(field)"));
        assert_eq!(slice_axis(0, [0.1, -0.9, 0.2]), 1);
        assert_eq!(slice_axis(3, [1.0, 0.0, 0.0]), 2);
        let m = draw_volume_params(1, [10.0, 20.0, 5.0], [1.0, 1.0, 1.0]);
        assert_eq!(m.samples_len, 20);
        assert!((m.noise_ofs - 1.0 / 3.0).abs() < 1e-6);
    }
}
