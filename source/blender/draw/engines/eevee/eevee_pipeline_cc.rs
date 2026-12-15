// Pipeline pass construction and render sequencing: background/world/shadow/prepass/forward/deferred/volume/probe/capture, with the branching decisions of each sync/render. GPU submission is described, not executed.
//
// Own-word Rust mirror: descriptors/tables plus CPU-side logic over
// plain stand-in types. No GPU calls are made here; a backend consumes
// these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_pipeline.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1786;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live GPU pass construction, binding and submission omitted (described as pass descriptors, binding tables and decision logic)";

/// One described pass: name, draw state, shader/material source,
/// bindings and barrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassDesc {
    pub name: &'static str,
    pub state: &'static str,
    pub shader: &'static str,
    pub bindings: &'static [&'static str],
    pub barrier: &'static str,
}
const fn pass(name: &'static str, state: &'static str,
              shader: &'static str, bindings: &'static [&'static str],
              barrier: &'static str) -> PassDesc {
    PassDesc { name, state, shader, bindings, barrier }
}

/// Resource groups bound by most shading passes.
pub const COMMON_SHADING_RESOURCES: &[&str] = &[
    "utility_tx", "uniform_data", "lights", "shadows", "volume_result",
    "sampling", "hiz_front", "volume_probes", "sphere_probes",
    "planar_probes",
];
pub const WORLD_RESOURCES: &[&str] = &[
    "utility_tx", "rp_color_img", "rp_value_img", "rp_cryptomatte_img",
    "cryptomatte", "uniform_data", "sampling", "sphere_probes",
    "volume_probes",
];

/// Background: clear render passes, then draw the world at depth-equal
/// with opacity fade and squared blur push constants.
pub const BACKGROUND_PASSES: &[PassDesc] = &[
    pass("World.Background.Clear", "write_color", "renderpass_clear",
         &["rp_color_img", "rp_value_img", "rp_cryptomatte_img",
           "cryptomatte", "uniform_data"], "shader_image_access"),
    pass("World.Background",
         "write_color|clip_control_unit_range|depth_equal", "material",
         WORLD_RESOURCES, "shader_image_access"),
];
pub fn background_push_constants(opacity: f32, blur: f32) -> [(&'static str, f32); 2] {
    [("world_opacity_fade", opacity),
     ("world_background_blur", blur * blur)]
}

/// World probe face: dummy 1x1 render-pass/AOV textures let the
/// background shader be reused without a variant.
pub const WORLD_PROBE_DUMMIES: &[(&str, &str, bool)] = &[
    // (name, format, is_array)
    ("dummy_cryptomatte_tx", "SFLOAT_32_32_32_32", false),
    ("dummy_renderpass_tx", "SFLOAT_16_16_16_16", false),
    ("dummy_aov_color_tx", "SFLOAT_16_16_16_16", true),
    ("dummy_aov_value_tx", "SFLOAT_16", true),
];
pub const WORLD_PROBE_PASS: PassDesc = pass(
    "World.Probe", "write_color|depth_always", "material",
    &["utility_tx", "rp_normal_img", "rp_light_img", "rp_diffuse_color_img",
      "rp_specular_color_img", "rp_emission_img", "rp_cryptomatte_img",
      "rp_color_img", "rp_value_img", "aov_color_img", "aov_value_img",
      "aov_buf", "cryptomatte", "uniform_data", "sampling",
      "sphere_probes", "volume_probes"], "none");

/// World volume is valid only with a compiled material that has a
/// volume output and yields a volume sub-pass; otherwise the five
/// property textures are cleared.
pub fn world_volume_valid(has_material: bool, compiled: bool,
                          has_volume_output: bool,
                          sub_pass_created: bool) -> bool {
    has_material && compiled && has_volume_output && sub_pass_created
}
pub const WORLD_VOLUME_CLEAR_TEXTURES: &[&str] = &[
    "prop_scattering_tx", "prop_extinction_tx", "prop_emission_tx",
    "prop_phase_tx", "prop_phase_weight_tx",
];

/// Shadow surface pass and its sidedness sub-passes.
pub const SHADOW_PASSES: &[PassDesc] = &[
    pass("Shadow.Surface", "write_depth|depth_less", "material",
         &["utility_tx", "shadow_render_view_buf", "shadow_atlas_img",
           "shadow_render_map_buf", "shadow_page_info",
           "uniform_data", "sampling"], "none"),
    pass("Shadow.Surface.Double-Sided", "write_depth|depth_less",
         "material", &[], "none"),
    pass("Shadow.Surface.Single-Sided",
         "write_depth|depth_less|cull_back", "material", &[], "none"),
];
pub fn shadow_subpass(cull_backface_shadow: bool) -> &'static str {
    if cull_backface_shadow { "Shadow.Surface.Single-Sided" }
    else { "Shadow.Surface.Double-Sided" }
}

/// Prepass setup-sub-pass state/attachments for one variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrepassVariant {
    pub cull_back: bool,
    pub write_color: bool,
    pub write_normal: bool,
    pub write_id: bool,
    pub write_motion: bool,
}
pub fn prepass_variant(double_sided: bool, hide_from_raycast: bool,
                       moving: bool, write_id: bool, has_raycast: bool,
                       supports_motion: bool) -> PrepassVariant {
    let write_raycast = has_raycast && !hide_from_raycast;
    let write_motion = supports_motion && moving;
    PrepassVariant {
        cull_back: !double_sided,
        write_color: write_raycast || write_motion,
        write_normal: write_raycast,
        write_id: write_raycast && write_id,
        write_motion,
    }
}
/// Raycast texture bound in a prepass material sub-pass: the real
/// buffer for hide-from-raycast materials, dummies otherwise.
pub fn prepass_raycast_binding(hide_from_raycast: bool) -> &'static str {
    if hide_from_raycast { "render_buffers" } else { "dummy" }
}
/// Prepass render sequence: main pass with raycast disabled, copy
/// depth to the raycast buffer, hide-from-raycast pass, restore.
pub const PREPASS_RENDER_SEQUENCE: &[&str] = &[
    "can_raycast=false", "submit Prepass",
    "copy depth to raycast_depth_tx (if raycast)",
    "can_raycast=arg, bind hide-from-raycast fb, submit",
    "restore framebuffer and can_raycast",
];

/// Forward pipeline passes.
pub const FORWARD_PASSES: &[PassDesc] = &[
    pass("Shading", "write_color|clip_control_unit_range|depth_equal",
         "material", COMMON_SHADING_RESOURCES, "none"),
    pass("Forward.Transparent.ResourceBind", "sortable:-inf", "material",
         COMMON_SHADING_RESOURCES, "none"),
    pass("Forward.Resolve", "write_color|blend_custom",
         "transparency_resolve",
         &["transparency_r_tx", "transparency_g_tx", "transparency_b_tx",
           "transparency_a_tx", "rp_color_img", "rp_value_img",
           "uniform_data"], "none"),
];
/// Transparent sorting key: distance along camera forward.
pub fn transparent_sorting_value(object_location: [f32; 3],
                                 camera_forward: [f32; 3]) -> f32 {
    object_location[0] * camera_forward[0]
        + object_location[1] * camera_forward[1]
        + object_location[2] * camera_forward[2]
}
/// Previous-layer HiZ/radiance binding for transparent materials.
pub fn forward_bind_previous_layer(is_transparent: bool,
                                   has_raycast: bool) -> bool {
    is_transparent || has_raycast
}
/// Transparency buffer channel formats: monochromatic packs RGBA in
/// the r channel with 1x1 dummies; colored splits into RG pairs + RG8.
pub fn transparency_buffer_formats(colored: bool)
    -> [(&'static str, bool); 4] {
    // (format, full_extent)
    if colored {
        [("SFLOAT_16_16", true), ("SFLOAT_16_16", true),
         ("SFLOAT_16_16", true), ("UNORM_8_8", true)]
    } else {
        [("SFLOAT_16_16_16_16", true), ("UNORM_8_8_8_8", false),
         ("UNORM_8_8_8_8", false), ("UNORM_8_8_8_8", false)]
    }
}
pub fn use_colored_transparency(has_colored: bool, has_holdout: bool)
    -> bool {
    has_colored || has_holdout
}
/// Forward render is skipped only with nothing to draw and no
/// transparent render pass requested.
pub fn forward_render_skipped(has_transparent: bool, has_opaque: bool,
                              transparent_pass_id: i32) -> bool {
    !has_transparent && !has_opaque && transparent_pass_id == -1
}
pub const FORWARD_RENDER_SEQUENCE: &[&str] = &[
    "swap hiz layer", "acquire transparency buffer",
    "prepass opaque", "shading opaque (if any)",
    "transparent sorted pass (if any)", "resolve transparency",
    "release transparency buffer",
];

/// Closure bits (subset for deferred decisions).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClosureBits(pub u32);
impl ClosureBits {
    pub const NONE: Self = Self(0);
    pub const DIFFUSE: Self = Self(1 << 0);
    pub const SSS: Self = Self(1 << 1);
    pub const REFLECTION: Self = Self(1 << 2);
    pub const REFRACTION: Self = Self(1 << 3);
    pub const TRANSLUCENT: Self = Self(1 << 4);
    pub const TRANSPARENCY: Self = Self(1 << 8);
    pub const EMISSION: Self = Self(1 << 9);
    pub const SHADER_TO_RGBA: Self = Self(1 << 13);
    pub const TRANSMISSION: Self = Self((1 << 1) | (1 << 3) | (1 << 4));
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
    pub fn intersects(self, o: Self) -> bool { self.0 & o.0 != 0 }
    pub fn count(self) -> u32 { self.0.count_ones() }
}
impl std::ops::BitOr for ClosureBits {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitOrAssign for ClosureBits {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}

/// Material registration into a deferred layer: an empty closure set
/// forces emission so the layer is not disabled entirely.
pub fn deferred_register_closures(current: ClosureBits,
                                  material: ClosureBits,
                                  current_count: i32)
    -> (ClosureBits, i32) {
    let material = if material == ClosureBits::NONE {
        ClosureBits::EMISSION } else { material };
    (current | material,
     current_count.max(material.count() as i32))
}

/// Deferred layer feature decisions at end-sync.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeferredLayerDecisions {
    pub use_raytracing: bool,
    pub use_split_radiance: bool,
    pub use_screen_transmission: bool,
    pub use_screen_reflection: bool,
    pub use_feedback_output: bool,
    pub clear_aovs: bool,
}
pub fn deferred_layer_decisions(
    bits: ClosureBits, raytracing_enabled: bool,
    split_direct_indirect: bool, is_first_pass: bool, is_last_pass: bool,
    next_layer_has_transmission: bool, aov_color_len: i32,
) -> DeferredLayerDecisions {
    let has_any = bits != ClosureBits::NONE;
    let layer_refracted = next_layer_has_transmission && has_any;
    let has_transmit = bits.intersects(
        ClosureBits::REFRACTION | ClosureBits::TRANSLUCENT);
    let has_reflect = bits.intersects(
        ClosureBits::REFLECTION | ClosureBits::DIFFUSE);
    let transparent_rgba = bits.contains(ClosureBits::TRANSPARENCY)
        && bits.contains(ClosureBits::SHADER_TO_RGBA);
    let use_raytracing = (has_transmit || has_reflect) && raytracing_enabled;
    let use_screen_reflection = use_raytracing && has_reflect;
    DeferredLayerDecisions {
        use_raytracing,
        use_split_radiance: use_raytracing || split_direct_indirect,
        use_screen_transmission: use_raytracing
            && (has_transmit || transparent_rgba) && !is_first_pass,
        use_screen_reflection,
        use_feedback_output: (use_raytracing || layer_refracted)
            && (!is_last_pass || use_screen_reflection),
        clear_aovs: aov_color_len > 0 && !is_first_pass,
    }
}
/// Direct/indirect merge and radiance-modification predicates.
pub fn do_merge_direct_indirect_eval(raytracing_enabled: bool) -> bool {
    !raytracing_enabled
}
pub fn do_modify_radiance(clamp_direct: bool, clamp_indirect: bool,
                          direct_scale: bool, indirect_scale: bool) -> bool {
    clamp_direct || clamp_indirect || direct_scale || indirect_scale
}
pub fn do_split_direct_indirect_radiance(raytracing_enabled: bool,
                                         modify_radiance: bool) -> bool {
    do_merge_direct_indirect_eval(raytracing_enabled) && modify_radiance
}

/// Deferred end-sync sub-pass shaders in order.
pub const DEFERRED_END_SYNC_SHADERS: &[&str] = &[
    "deferred_aov_clear", "deferred_stencil_classify",
    "deferred_thickness_amend (transmission only)",
    "deferred_eval_lights (per closure, reverse order)",
    "deferred_combine",
];
/// Combine specialization constants driven by render-pass ids.
pub fn combine_specializations(
    diffuse_light_id: i32, diffuse_color_id: i32,
    denoising_diffuse_albedo_id: i32, use_split_radiance: bool,
    use_feedback_output: bool, modify_radiance: bool,
) -> [(&'static str, bool); 4] {
    [("render_pass_diffuse_light_enabled",
      diffuse_light_id != -1 || diffuse_color_id != -1),
     ("render_passes_denoising_diffuse_albedo_enabled",
      denoising_diffuse_albedo_id != -1),
     ("use_split_radiance", use_split_radiance),
     ("use_radiance_feedback", use_feedback_output && modify_radiance)]
}
/// Direct radiance array layers: at most three closures are written.
pub fn direct_radiance_layers(closure_count: i32) -> i32 {
    closure_count.min(3).max(0)
}
pub const DEFERRED_RENDER_SEQUENCE: &[&str] = &[
    "empty layer: return radiance behind",
    "clear AOVs (if pass non-empty)", "prepass", "g-buffer shading",
    "swap hiz layer", "acquire direct radiance array",
    "raytrace or split-radiance indirect", "eval lights", "combine",
    "feedback output for next layer (if enabled)",
];

/// Deferred material routing: screen-space refraction materials go to
/// the refraction layer, everything else to the opaque layer.
pub fn deferred_layer_for_material(ss_refraction_flag: bool) -> &'static str {
    if ss_refraction_flag { "refraction_layer" } else { "opaque_layer" }
}
pub const DEFERRED_DEBUG_MODES: &[&str] =
    &["DEBUG_GBUFFER_EVALUATION", "DEBUG_GBUFFER_STORAGE"];

/// Volume layer passes and occupancy choice. Fast occupancy for real
/// volume objects; otherwise the hit-list path is required.
pub const VOLUME_LAYER_PASSES: &[PassDesc] = &[
    pass("Volume.Layer.occupancy_ps", "write_depth", "material",
         &["occupancy_tx"], "none"),
    pass("Volume.Layer.material_ps", "write_stencil|stencil_nequal",
         "material", &["volume_properties"], "none"),
];
pub fn volume_use_fast_occupancy(is_volume_object: bool,
                                 has_volume_output: bool) -> bool {
    is_volume_object || has_volume_output
}
/// Projected volume bounds: perspective corners behind/at the camera
/// plane make screen bounds the full [-1, 1] square.
pub fn volume_screen_bounds(corners_ss: &[[f32; 2]],
                            corners_vs_z: &[f32],
                            is_perspective: bool)
    -> Option<([f32; 2], [f32; 2])> {
    if is_perspective && corners_vs_z.iter().any(|z| *z >= 1.0e-8) {
        return Some(([-1.0, -1.0], [1.0, 1.0]));
    }
    let mut bounds: Option<([f32; 2], [f32; 2])> = None;
    for corner in corners_ss {
        bounds = Some(match bounds {
            None => (*corner, *corner),
            Some((min, max)) => (
                [min[0].min(corner[0]), min[1].min(corner[1])],
                [max[0].max(corner[0]), max[1].max(corner[1])]),
        });
    }
    bounds
}
/// Degenerate screen bounds are rejected from layer registration.
pub fn volume_bounds_degenerate(bounds: Option<([f32; 2], [f32; 2])>)
    -> bool {
    match bounds {
        None => true,
        Some((min, max)) => (max[0] - min[0]).max(max[1] - min[1]) < 1e-5,
    }
}

/// Probe/planar capture eval passes.
pub const PROBE_EVAL_PASS: PassDesc = pass(
    "EvalLights", "depth_less|write_color|blend_add_full",
    "deferred_capture_eval", COMMON_SHADING_RESOURCES, "none");
pub const PLANAR_EVAL_PASS: PassDesc = pass(
    "EvalLights", "write_color|blend_add_full|depth_less",
    "deferred_planar_eval", COMMON_SHADING_RESOURCES, "none");
pub const PLANAR_RENDER_SEQUENCE: &[&str] = &[
    "prepass (can_raycast)", "hiz source = depth layer",
    "g-buffer shading", "eval lights into combined",
];

/// Capture pipeline: GSplats are not captured; double-sidedness is a
/// push constant.
pub const CAPTURE_PASS: PassDesc = pass(
    "Capture.Surface", "write_stencil", "material",
    &["uniform_data", "sampling"], "none");
pub fn capture_material_accepted(is_gsplat: bool) -> bool { !is_gsplat }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decisions() {
        assert_eq!(background_push_constants(0.5, 2.0)[1].1, 4.0);
        assert_eq!(shadow_subpass(true), "Shadow.Surface.Single-Sided");
        let v = prepass_variant(false, false, true, true, true, true);
        assert!(v.cull_back && v.write_color && v.write_id && v.write_motion);
        assert!(forward_render_skipped(false, false, -1));
        assert!(!forward_render_skipped(false, false, 0));
        let (bits, count) = deferred_register_closures(
            ClosureBits::NONE, ClosureBits::NONE, 0);
        assert_eq!(bits, ClosureBits::EMISSION);
        assert_eq!(count, 1);
        let d = deferred_layer_decisions(
            ClosureBits::DIFFUSE | ClosureBits::REFRACTION,
            true, false, false, false, false, 0);
        assert!(d.use_raytracing && d.use_screen_transmission
            && d.use_screen_reflection && d.use_feedback_output);
        assert_eq!(direct_radiance_layers(5), 3);
        assert!(volume_bounds_degenerate(Some(([0.0, 0.0], [0.0, 0.0]))));
        // Upstream VolumeObjectBounds: only a perspective corner with
        // vs_corner.z >= 1.0e-8 (crossing the z=0 plane) forces the
        // full-screen bounds; z == 0.0 keeps the projected point bounds.
        assert_eq!(volume_screen_bounds(&[[0.0, 0.0]], &[0.0], true),
                   Some(([0.0, 0.0], [0.0, 0.0])));
        assert_eq!(volume_screen_bounds(&[[0.0, 0.0]], &[1.0e-8], true),
                   Some(([-1.0, -1.0], [1.0, 1.0])));
        assert!(!capture_material_accepted(true));
    }
}
