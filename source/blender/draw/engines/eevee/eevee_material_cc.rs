//! Material module behaviour: built-in materials, per-frame sync bookkeeping, pass selection with compile-status fallback, and slot/override resolution. GPU material compilation and node-tree construction are described, not executed.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_material.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 437;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live node-tree creation, GPU material compilation/status queries and pass submission omitted (described as descriptors/decisions)";

/// Pipeline kind (mirror of the shared header, kept local so this file
/// is self-contained).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MaterialPipeline {
    Deferred = 0, Forward = 1, PrepassDeferred = 2,
    PrepassDeferredVelocity = 3, PrepassForward = 4,
    PrepassForwardVelocity = 5, PrepassOverlap = 6, PrepassPlanar = 7,
    VolumeOccupancy = 8, VolumeMaterial = 9, Shadow = 10, Capture = 11,
}
impl MaterialPipeline {
    pub const ALL: [Self; 12] = [
        Self::Deferred, Self::Forward, Self::PrepassDeferred,
        Self::PrepassDeferredVelocity, Self::PrepassForward,
        Self::PrepassForwardVelocity, Self::PrepassOverlap,
        Self::PrepassPlanar, Self::VolumeOccupancy, Self::VolumeMaterial,
        Self::Shadow, Self::Capture,
    ];
    pub fn from_u32(v: u32) -> Option<Self> { Self::ALL.get(v as usize).copied() }
    pub fn is_volume(self) -> bool {
        matches!(self, Self::VolumeOccupancy | Self::VolumeMaterial)
    }
    pub fn is_forward_family(self) -> bool {
        matches!(self, Self::Forward | Self::PrepassForward
            | Self::PrepassForwardVelocity | Self::PrepassOverlap)
    }
}

/// Geometry kind (mirror of the shared header).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MaterialGeometry {
    Mesh = 0, Pointcloud = 1, Curves = 2, Gsplat = 3, Volume = 4, World = 5,
}
impl MaterialGeometry {
    pub const ALL: [Self; 6] = [Self::Mesh, Self::Pointcloud, Self::Curves,
        Self::Gsplat, Self::Volume, Self::World];
    pub fn from_u32(v: u32) -> Option<Self> { Self::ALL.get(v as usize).copied() }
    pub fn has_surface(self) -> bool { (self as u32) < (Self::Volume as u32) }
}
pub fn geometry_type_has_surface(g: MaterialGeometry) -> bool { g.has_surface() }

/// Description of a built-in material created at module construction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BuiltinMaterial {
    pub name: &'static str,
    pub node_kind: &'static str,
    pub base_color: [f32; 3],
    pub roughness: Option<f32>,
    pub forward_surface_method: bool,
}
/// Diffuse (18% middle gray), metallic (white, roughness 0) and the
/// magenta emission error material, in creation order.
pub const BUILTIN_MATERIALS: &[BuiltinMaterial] = &[
    BuiltinMaterial { name: "EEVEE default diffuse", node_kind: "diffuse_bsdf",
        base_color: [0.18, 0.18, 0.18], roughness: None,
        forward_surface_method: true },
    BuiltinMaterial { name: "EEVEE default metal", node_kind: "glossy_bsdf",
        base_color: [1.0, 1.0, 1.0], roughness: Some(0.0),
        forward_surface_method: true },
    BuiltinMaterial { name: "EEVEE default error", node_kind: "emission",
        base_color: [1.0, 0.0, 1.0], roughness: None,
        forward_surface_method: false },
];
/// Default/fallback materials copied (localized) at construction; the
/// fallback set is a second copy for thread safety.
pub const COPIED_DEFAULTS: &[&str] = &[
    "default_surface", "default_volume", "default_gsplat",
    "fallback_surface", "fallback_volume", "fallback_gsplat",
];

/// Per-frame sync state reset by `begin_sync`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BeginSyncState {
    pub material_frame: f32,
    pub material_time: f32,
    pub material_time_changed: bool,
    pub queued_shaders_count: i64,
    pub queued_textures_count: i64,
    pub queued_optimize_shaders_count: i64,
    pub gpu_pass_last_update: u64,
    pub gpu_pass_next_update: u64,
    pub caches_cleared: bool,
}
/// `frame_to_time` converts a frame number to scene seconds.
pub fn begin_sync(prev: BeginSyncState, frame: f32, frame_to_time: f32,
                  gpu_pass_compilation_count: u64) -> BeginSyncState {
    let time = frame * frame_to_time;
    BeginSyncState {
        material_frame: frame,
        material_time: time,
        material_time_changed: prev.material_frame != frame
            || prev.material_time != time,
        queued_shaders_count: 0,
        queued_textures_count: 0,
        queued_optimize_shaders_count: 0,
        gpu_pass_last_update: prev.gpu_pass_next_update,
        gpu_pass_next_update: gpu_pass_compilation_count,
        caches_cleared: true,
    }
}

/// Compile status of a requested GPU material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuMaterialStatus { Success, Queued, Failed }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptimizationStatus { Queued, Done }

/// Which material actually gets drawn for a pass request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassMaterialChoice { Requested, Default, Error }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassDecision {
    pub choice: PassMaterialChoice,
    pub count_queued_shader: bool,
    pub count_queued_optimize: bool,
    /// Volume and forward-transparent passes get a per-object sub-pass
    /// later, so no shared sub-pass is created now.
    pub defer_sub_pass: bool,
    /// Deferred compilation is disabled for viewport image renders.
    pub use_deferred_compilation: bool,
}
pub fn material_pass_decision(
    status: GpuMaterialStatus, optimization: OptimizationStatus,
    pipeline: MaterialPipeline, is_transparent: bool,
    is_viewport_image_render: bool,
) -> PassDecision {
    let (choice, queued, optimize) = match status {
        GpuMaterialStatus::Success => (PassMaterialChoice::Requested, false,
            optimization == OptimizationStatus::Queued),
        GpuMaterialStatus::Queued => (PassMaterialChoice::Default, true, false),
        GpuMaterialStatus::Failed => (PassMaterialChoice::Error, false, false),
    };
    PassDecision {
        choice,
        count_queued_shader: queued,
        count_queued_optimize: optimize,
        defer_sub_pass: pipeline.is_volume()
            || (pipeline.is_forward_family() && is_transparent),
        use_deferred_compilation: !is_viewport_image_render,
    }
}

/// Default material substituted for a pipeline family.
pub fn default_material_for(pipeline: MaterialPipeline) -> &'static str {
    if pipeline.is_volume() { "default_volume" } else { "default_surface" }
}

/// Side effects when a freshly compiled pass appears in the viewport:
/// sampling always resets; shadows reset when a transparent/displaced
/// shadow pass or any volume output could leave lingering shadows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PassUpdatedEffects { pub reset_sampling: bool, pub reset_shadows: bool }
pub fn pass_updated_effects(
    is_viewport: bool, use_deferred_compilation: bool, pass_updated: bool,
    pipeline: MaterialPipeline, is_transparent: bool,
    has_displacement: bool, has_volume: bool,
) -> PassUpdatedEffects {
    if !(is_viewport && use_deferred_compilation && pass_updated) {
        return PassUpdatedEffects::default();
    }
    PassUpdatedEffects {
        reset_sampling: true,
        reset_shadows: (pipeline == MaterialPipeline::Shadow
            && (is_transparent || has_displacement)) || has_volume,
    }
}

/// Surface + prepass pipelines chosen for a material. The prepass pipe
/// (not the surface pipe) keys the cache because it encodes velocity.
pub fn surface_pipelines(forward_method: bool, has_motion: bool)
    -> (MaterialPipeline, MaterialPipeline) {
    if forward_method {
        (MaterialPipeline::Forward,
         if has_motion { MaterialPipeline::PrepassForwardVelocity }
         else { MaterialPipeline::PrepassForward })
    } else {
        (MaterialPipeline::Deferred,
         if has_motion { MaterialPipeline::PrepassDeferredVelocity }
         else { MaterialPipeline::PrepassDeferred })
    }
}

/// Which passes `material_sync` requests for one object/material pair.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaterialSyncPlan {
    pub volume_occupancy: bool,
    pub volume_material: bool,
    pub capture: bool,
    pub prepass: bool,
    pub shading: bool,
    pub shading_sub_pass_nulled: bool,
    pub lightprobe_sphere: bool,
    pub planar_probe: bool,
    pub shadow: bool,
    pub is_alpha_blend_transparent: bool,
    pub has_transparent_shadows: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct MaterialSyncInputs {
    pub geometry: MaterialGeometry,
    pub forward_method: bool,
    pub is_baking: bool,
    pub hide_camera: bool,
    pub hide_shadow: bool,
    pub hide_probe_cubemap: bool,
    pub hide_probe_planar: bool,
    pub hide_probe_volume: bool,
    pub needs_lightprobe_sphere: bool,
    pub needs_planar_probe: bool,
    pub has_volume_output: bool,
    pub is_transparent: bool,
    pub transparent_shadow_flag: bool,
}
impl Default for MaterialGeometry {
    fn default() -> Self { Self::Mesh }
}
pub fn material_sync_plan(input: &MaterialSyncInputs) -> MaterialSyncPlan {
    if input.geometry == MaterialGeometry::Volume {
        return MaterialSyncPlan { volume_occupancy: true,
            volume_material: true, ..Default::default() };
    }
    let mut plan = MaterialSyncPlan::default();
    if input.is_baking {
        plan.capture = !input.hide_probe_volume;
        plan.shading = true; // still needed for attribute extraction
    } else {
        plan.prepass = !input.hide_camera;
        plan.shading = true;
        plan.shading_sub_pass_nulled = input.hide_camera;
        plan.lightprobe_sphere = input.needs_lightprobe_sphere
            && !input.hide_probe_cubemap;
        plan.planar_probe = input.needs_planar_probe && !input.hide_probe_planar;
        if input.has_volume_output && !input.hide_camera {
            plan.volume_occupancy = true;
            plan.volume_material = true;
        }
    }
    plan.shadow = !input.hide_shadow;
    plan.is_alpha_blend_transparent = input.is_transparent && input.forward_method;
    plan.has_transparent_shadows = input.is_transparent
        && input.transparent_shadow_flag;
    plan
}

/// Fallback for an empty material slot, by object kind.
pub fn fallback_for_slot(object_is_volume: bool, object_is_gsplat: bool)
    -> &'static str {
    if object_is_volume { "fallback_volume" }
    else if object_is_gsplat { "fallback_gsplat" }
    else { "fallback_surface" }
}

/// Resolve one slot: view-layer override wins over the slot material.
pub fn resolve_slot_material(override_id: u64, slot_id: u64) -> u64 {
    if override_id != 0 { override_id } else { slot_id }
}

/// Default-material load: ready only when every requested shader
/// compiled; async requests allow deferred compilation, the blocking
/// variant does not.
pub fn default_materials_load(statuses: &[GpuMaterialStatus],
                              block_until_ready: bool) -> (bool, bool) {
    let ready = statuses.iter().all(|s| *s == GpuMaterialStatus::Success);
    (ready, !block_until_ready)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decisions() {
        assert_eq!(BUILTIN_MATERIALS[0].base_color, [0.18; 3]);
        let d = material_pass_decision(GpuMaterialStatus::Queued,
            OptimizationStatus::Done, MaterialPipeline::Forward, true, false);
        assert_eq!(d.choice, PassMaterialChoice::Default);
        assert!(d.count_queued_shader && d.defer_sub_pass);
        let (surface, prepass) = surface_pipelines(false, true);
        assert_eq!(surface, MaterialPipeline::Deferred);
        assert_eq!(prepass, MaterialPipeline::PrepassDeferredVelocity);
        let plan = material_sync_plan(&MaterialSyncInputs {
            hide_camera: true, has_volume_output: true, ..Default::default() });
        assert!(!plan.prepass && plan.shading_sub_pass_nulled);
        assert!(!plan.volume_material);
        assert_eq!(resolve_slot_material(9, 3), 9);
        assert_eq!(fallback_for_slot(false, true), "fallback_gsplat");
    }
}
