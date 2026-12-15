//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_engine.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_engine.cc";
pub const ORIGINAL_LINES: u32 = 852;
pub const STATUS: &str = "written-partial: engine orchestration and render-output conversion as plans; GPU/DNA access via stand-in inputs";

//! Workbench engine instance: sync routing per object type, draw order,
//! image-render sample loop, and render pass registration/output conversion.

pub const ENGINE_IDNAME: &str = "BLENDER_WORKBENCH";
pub const ENGINE_NAME: &str = "Workbench";
pub const BACKGROUND_DEPTH: f32 = 1e10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind { Mesh, PointCloud, Curves, Volume, Other }

#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectSyncInput {
    pub render_finished: bool,
    pub renderable: bool,
    pub kind: Option<ObjectKind>,
    pub sculpt_pbvh: bool,
    pub visible_self: bool,
    pub draw_type_solid_or_above: bool,
    pub is_scene_render: bool,
    pub from_dupli: bool,
    pub has_fluid_modifier: bool,
    pub fluid_enabled_realtime: bool,
    pub fluid_has_domain: bool,
    pub fluid_is_gas: bool,
    pub shading_is_wire: bool,
    pub has_modifiers: bool,
    pub particle_hair_visible: bool,
    pub particle_draw_as_path: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjectSyncPlan {
    pub steps: Vec<&'static str>,
    pub object_data_visible: bool,
}

pub fn object_sync(input: &ObjectSyncInput) -> ObjectSyncPlan {
    let mut plan = ObjectSyncPlan::default();
    if input.render_finished || !input.renderable { return plan; }
    let mut visible = input.visible_self
        && (input.draw_type_solid_or_above || input.is_scene_render);
    if !input.from_dupli && input.has_fluid_modifier && input.fluid_enabled_realtime
        && input.fluid_has_domain {
        plan.steps.push("volume.object_sync_modifier");
        if input.fluid_is_gas { visible = false; } // do not draw solid
    }
    plan.object_data_visible = visible;
    if visible {
        if input.sculpt_pbvh { plan.steps.push("sculpt_sync"); }
        else {
            match input.kind {
                Some(ObjectKind::Mesh) => plan.steps.push("mesh_sync"),
                Some(ObjectKind::PointCloud) => plan.steps.push("pointcloud_sync"),
                Some(ObjectKind::Curves) => plan.steps.push("curves_sync"),
                Some(ObjectKind::Volume) => {
                    if !input.shading_is_wire { plan.steps.push("volume.object_sync_volume"); }
                }
                _ => {}
            }
        }
    }
    if input.kind == Some(ObjectKind::Mesh) && input.has_modifiers
        && input.particle_hair_visible && input.particle_draw_as_path {
        plan.steps.push("hair_sync");
    }
    plan
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorType { Object, Random, Single, Vertex, Texture, Material, Default }

pub fn material_source(color_type: ColorType, has_material_slot: bool) -> &'static str {
    match color_type {
        ColorType::Object => "object_color",
        ColorType::Random => "random_color",
        ColorType::Single => "material_override",
        ColorType::Vertex => "material_attribute_color",
        ColorType::Texture | ColorType::Material if has_material_slot => "material_slot",
        _ => "default_empty_material",
    }
}

/// Which mesh pass(es) a draw lands in: transparent/xray draws go to both
/// accumulation and transparent-depth; opaque to the gbuffer.
pub fn draw_to_mesh_pass(xray_mode: bool, is_transparent: bool, in_front: bool)
    -> Vec<&'static str>
{
    if xray_mode || is_transparent {
        if in_front { vec!["Transparent.AccumulationInFront", "TransparentDepth.InFront"] }
        else { vec!["Transparent.Accumulation", "TransparentDepth.Main"] }
    } else if in_front { vec!["Opaque.GbufferInFront"] }
    else { vec!["Opaque.Gbuffer"] }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MeshSyncInput {
    pub use_per_material_batches: bool,
    pub texture_color: bool,
    pub vertex_color: bool,
    pub vertex_paint_mode: bool,
    pub material_count: usize,
    pub batches_present: Vec<bool>,
    pub single_batch_present: bool,
    pub draw_shadow: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshSyncPlan {
    pub batch_source: &'static str,
    pub drawn_slots: Vec<usize>,
    pub shadow_sync: bool,
}

pub fn mesh_sync(input: &MeshSyncInput) -> MeshSyncPlan {
    let mut plan = MeshSyncPlan { shadow_sync: input.draw_shadow, ..Default::default() };
    if input.use_per_material_batches {
        plan.batch_source = if input.texture_color { "texpaint_batches" }
                            else { "surface_material_batches" };
        plan.drawn_slots = (0..input.material_count)
            .filter(|i| input.batches_present.get(*i).copied().unwrap_or(false)).collect();
    } else {
        plan.batch_source = if input.texture_color { "texpaint_single" }
            else if input.vertex_color {
                if input.vertex_paint_mode { "vertpaint" } else { "sculptcolors" }
            } else { "surface" };
        if input.single_batch_present { plan.drawn_slots = vec![0]; }
    }
    plan
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DrawInput {
    pub render_finished: bool,
    pub sample: i32,
    pub transparent_in_front_empty: bool,
    pub opaque_in_front_empty: bool,
    pub draw_object_id: bool,
    pub draw_shadows: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DrawPlan {
    pub needs_depth_in_front: bool,
    pub clear_in_front: bool,
    pub steps: Vec<&'static str>,
}

pub fn draw_plan(input: &DrawInput) -> DrawPlan {
    let needs_dif = !input.transparent_in_front_empty
        || (!input.opaque_in_front_empty && input.sample == 0);
    let clear_in_front = !needs_dif || input.opaque_in_front_empty;
    if input.render_finished {
        return DrawPlan { needs_depth_in_front: needs_dif, clear_in_front,
                          steps: vec!["anti_aliasing.draw(copyback)"] };
    }
    let mut steps = vec!["anti_aliasing.setup_view", "gsplat.ensure_radiance"];
    if input.draw_object_id { steps.push("acquire_object_id_tx(UINT_16)"); }
    steps.push("clear(color=background, object_id=0, depth=1, stencil=0)");
    steps.push(if input.draw_shadows { "opaque.draw(+shadow)" } else { "opaque.draw" });
    steps.extend(["transparent.draw", "transparent_depth.draw", "volume.draw",
                  "outline.draw", "dof.draw", "anti_aliasing.draw",
                  "release_object_id_tx"]);
    DrawPlan { needs_depth_in_front: needs_dif, clear_in_front, steps }
}

pub fn viewport_redraw_needed(sample: i32, samples_len: i32) -> bool {
    sample + 1 < samples_len
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageRenderPlan {
    pub samples: Vec<i32>,
    pub resync_per_sample: bool, // resources + dof + AA sync for sample > 0
    pub flush_between_samples: bool, // Metal/Vulkan
    pub error_message: Option<&'static str>,
}

pub fn image_render_plan(render_finished: bool, samples_len: i32, break_at: Option<i32>,
                         backend_metal_or_vulkan: bool,
                         hair_overflow: bool) -> ImageRenderPlan {
    if render_finished {
        return ImageRenderPlan { samples: vec![0], resync_per_sample: false,
            flush_between_samples: false, error_message: None };
    }
    let mut samples = Vec::new();
    for i in 0..samples_len.max(0) {
        if break_at == Some(i) { break; }
        samples.push(i);
    }
    ImageRenderPlan { samples, resync_per_sample: true,
        flush_between_samples: backend_metal_or_vulkan,
        error_message: hair_overflow.then_some("hair_buffer_overflow") }
}

/// Render framebuffer allocation plan (multi-view reuses first allocation).
#[derive(Clone, Debug, PartialEq)]
pub struct RenderFbPlan {
    pub allocate: Vec<(&'static str, &'static str)>,
    pub framebuffers: Vec<&'static str>,
}

pub fn render_framebuffers_init(already_allocated: bool) -> RenderFbPlan {
    RenderFbPlan {
        allocate: if already_allocated { Vec::new() } else { vec![
            ("txl.color", "SFLOAT_16_16_16_16"),
            ("txl.depth", "SFLOAT_32_DEPTH_UINT_8"),
            ("txl.depth_in_front", "SFLOAT_32_DEPTH_UINT_8")] },
        framebuffers: vec!["default_fb(depth+color)", "depth_only_fb", "color_only_fb"],
    }
}

/// GPU depth [0..1] to view Z. `winmat` column-major [col][row].
pub fn depth_to_view_z(depth: f32, is_persp: bool, winmat: &[[f32; 4]; 4],
                       near: f32, far: f32) -> f32 {
    if depth == 1.0 { return BACKGROUND_DEPTH; }
    if is_persp {
        let z = depth * 2.0 - 1.0;
        winmat[3][2] / (z + winmat[2][2])
    } else {
        depth * (far - near).abs() - near
    }
}

pub fn render_passes(combined: bool, depth: bool) -> Vec<(&'static str, i32, &'static str)> {
    let mut out = Vec::new();
    if combined { out.push(("Combined", 4, "RGBA")); }
    if depth { out.push(("Depth", 1, "Z")); }
    out
}

#[derive(Clone, Debug, Default)]
pub struct Instance {
    pub depsgraph_last_update: u64,
    pub dummy_gpu_materials: usize,
    pub hair_buffer_overflow_error: Option<String>,
}
impl Instance {
    pub fn name_get(&self) -> &'static str { ENGINE_NAME }
    /// Dummy material pointer array grows to fit, never shrinks.
    pub fn dummy_materials_len(&mut self, material_count: usize) -> usize {
        if material_count > self.dummy_gpu_materials {
            self.dummy_gpu_materials = material_count;
        }
        material_count
    }
    pub fn init(&mut self, update_count: u64) -> bool {
        let updated = self.depsgraph_last_update != update_count;
        self.depsgraph_last_update = update_count;
        updated
    }
    pub fn begin_sync_steps(&mut self) -> Vec<&'static str> {
        self.hair_buffer_overflow_error = None;
        vec!["material_buf.clear_and_trim", "opaque.sync", "transparent.sync",
             "transparent_depth.sync", "shadow.sync", "volume.sync", "outline.sync",
             "dof.sync", "anti_aliasing.sync"]
    }
    pub fn end_sync_steps(&self) -> Vec<&'static str> {
        vec!["material_buf.push_update", "shadow.end_sync"]
    }
    pub fn init_steps(&self) -> Vec<&'static str> {
        vec!["scene_state.init", "shadow.init", "resources.init",
             "outline.init", "dof.init", "anti_aliasing.init"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn routing() {
        let input = ObjectSyncInput { renderable: true, kind: Some(ObjectKind::Mesh),
            visible_self: true, draw_type_solid_or_above: true, has_modifiers: true,
            particle_hair_visible: true, particle_draw_as_path: true, ..Default::default() };
        assert_eq!(object_sync(&input).steps, vec!["mesh_sync", "hair_sync"]);
        let gas = ObjectSyncInput { has_fluid_modifier: true, fluid_enabled_realtime: true,
            fluid_has_domain: true, fluid_is_gas: true, ..input };
        let plan = object_sync(&gas);
        assert!(!plan.object_data_visible);
        assert_eq!(plan.steps[0], "volume.object_sync_modifier");
    }
    #[test] fn passes_and_depth() {
        assert_eq!(draw_to_mesh_pass(false, true, true).len(), 2);
        assert_eq!(draw_to_mesh_pass(false, false, false), vec!["Opaque.Gbuffer"]);
        let winmat = [[0.0; 4]; 4];
        assert_eq!(depth_to_view_z(1.0, true, &winmat, 0.1, 100.0), BACKGROUND_DEPTH);
        assert!((depth_to_view_z(0.5, false, &winmat, -0.1, -100.0) - 50.045).abs() < 0.01);
        assert_eq!(render_passes(true, true).len(), 2);
    }
    #[test] fn draw_order() {
        let plan = draw_plan(&DrawInput { transparent_in_front_empty: true,
            opaque_in_front_empty: true, ..Default::default() });
        assert!(!plan.needs_depth_in_front && plan.clear_in_front);
        assert_eq!(plan.steps.last(), Some(&"release_object_id_tx"));
        assert!(viewport_redraw_needed(0, 8) && !viewport_redraw_needed(7, 8));
    }
}
