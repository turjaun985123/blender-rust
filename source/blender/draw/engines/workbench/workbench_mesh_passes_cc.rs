// Port of upstream Blender `source/blender/draw/engines/workbench/workbench_mesh_passes.cc` (commit 7d892b4e).
// Self-contained stand-ins; GPU work is recorded as plans, not executed.
// Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_mesh_passes.cc";
pub const ORIGINAL_LINES: u32 = 387;
pub const STATUS: &str = "written-partial: GPU pass/framebuffer submissions recorded as ordered plans";

// Mesh, opaque, transparent (OIT) and transparent-depth passes.
// State bits and stencil values mirror upstream exactly as named flags.

pub const STENCIL_BACKGROUND: u8 = 0;
pub const STENCIL_OBJECT: u8 = 1 << 0;
pub const STENCIL_OBJECT_IN_FRONT: u8 = 1 << 1;
pub const IMAGE_ALPHA_CUTOFF: f32 = 0.1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawState {
    pub write_color: bool,
    pub write_depth: bool,
    pub depth_less_equal: bool,
    pub depth_less: bool,
    pub write_stencil: bool,
    pub stencil_always: bool,
    pub stencil_nequal: bool,
    pub stencil_equal: bool,
    pub cull_back: bool,
    pub blend_oit: bool,
    pub blend_alpha: bool,
    pub clip_planes: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StencilState { pub write_mask: u8, pub compare_mask: u8, pub reference: u8 }

#[derive(Clone, Debug, PartialEq)]
pub struct PassPlan {
    pub name: String,
    pub state: DrawState,
    pub stencil: Option<StencilState>,
    pub bindings: Vec<&'static str>,
    pub clear_color: Option<[f32; 4]>,
    pub pipeline: &'static str,
    pub lighting: &'static str,
    pub clip: bool,
}

pub const GEOMETRY_NAMES: [&str; 4] = ["Mesh", "Curves", "PointCloud", "GSplat"];
pub const SHADER_NAMES: [&str; 2] = ["Material", "Texture"];

#[derive(Clone, Debug)]
pub struct MeshPass {
    pub name: &'static str,
    pub is_empty: bool,
    pub pipeline: &'static str,
    pub lighting: &'static str,
    pub clip: bool,
    pub subpasses: [[Option<String>; 2]; 4],
    pub texture_subpasses: Vec<(u64, u32, usize, String)>, // tex, sampler, geom, name
}
impl MeshPass {
    pub fn new(name: &'static str) -> Self {
        Self { name, is_empty: true, pipeline: "opaque", lighting: "studio", clip: false,
               subpasses: Default::default(), texture_subpasses: Vec::new() }
    }
    pub fn init_pass(&mut self) -> Vec<&'static str> {
        self.is_empty = true;
        vec!["matcap_tx", "dummy_texture", "dummy_tile_array", "dummy_tile_data",
             "material_buf(ssbo)", "world_buf(ubo)", "clip_planes_buf(ubo)"]
    }
    pub fn init_subpasses(&mut self, pipeline: &'static str, lighting: &'static str, clip: bool) {
        self.texture_subpasses.clear();
        self.pipeline = pipeline; self.lighting = lighting; self.clip = clip;
        self.subpasses = Default::default();
    }
    pub fn get_subpass(&mut self, geom: usize, shader: usize) -> &str {
        if self.subpasses[geom][shader].is_none() {
            self.subpasses[geom][shader] =
                Some(format!("{}{}", GEOMETRY_NAMES[geom], SHADER_NAMES[shader]));
        }
        self.subpasses[geom][shader].as_deref().unwrap()
    }
    /// Texture sub-pass, deduplicated by (texture, sampler, geometry).
    /// Returns (subpass name, alpha cutoff constant, is_image_tile).
    pub fn get_texture_subpass(&mut self, geom: usize, texture: Option<(u64, u32, &str, bool, bool)>)
        -> (String, f32, bool)
    {
        self.is_empty = false;
        let Some((tex_id, sampler, name, tile_mapping, alpha_cutoff)) = texture else {
            return (self.get_subpass(geom, 0).to_string(), f32::NEG_INFINITY, false);
        };
        if let Some(found) = self.texture_subpasses.iter()
            .find(|(t, s, g, _)| *t == tex_id && *s == sampler && *g == geom) {
            return (found.3.clone(), cutoff(alpha_cutoff), tile_mapping);
        }
        let sub = format!("{}{}/{}", GEOMETRY_NAMES[geom], SHADER_NAMES[1], name);
        self.texture_subpasses.push((tex_id, sampler, geom, sub.clone()));
        (sub, cutoff(alpha_cutoff), tile_mapping)
    }
}
fn cutoff(alpha_cutoff: bool) -> f32 {
    if alpha_cutoff { IMAGE_ALPHA_CUTOFF } else { f32::NEG_INFINITY } // -FLT_MAX upstream
}

fn gbuffer_state(cull_back: bool, clip_planes: i32) -> DrawState {
    DrawState { write_color: true, write_depth: true, depth_less_equal: true,
                write_stencil: true, cull_back, clip_planes, ..Default::default() }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpaqueSyncPlan { pub in_front: PassPlan, pub main: PassPlan, pub deferred: PassPlan }
impl Default for PassPlan {
    fn default() -> Self { Self { name: String::new(), state: DrawState::default(),
        stencil: None, bindings: Vec::new(), clear_color: None,
        pipeline: "opaque", lighting: "studio", clip: false } }
}

pub fn opaque_sync(lighting: &'static str, cull_back: bool, clip_planes: i32,
                   cavity: bool, curvature: bool, shadows: bool) -> OpaqueSyncPlan {
    let clip = clip_planes > 0;
    let mut in_front_state = gbuffer_state(cull_back, clip_planes);
    in_front_state.stencil_always = true;
    let mut main_state = gbuffer_state(cull_back, clip_planes);
    main_state.stencil_nequal = true;
    let _ = (cavity, curvature, shadows); // select resolve shader permutation
    OpaqueSyncPlan {
        in_front: PassPlan { name: "Opaque.GbufferInFront".into(), state: in_front_state,
            stencil: Some(StencilState { write_mask: STENCIL_OBJECT_IN_FRONT,
                                         compare_mask: 0xFF, reference: 0x00 }),
            pipeline: "opaque", lighting, clip, ..Default::default() },
        main: PassPlan { name: "Opaque.Gbuffer".into(), state: main_state,
            stencil: Some(StencilState { write_mask: STENCIL_OBJECT, compare_mask: 0xFF,
                                         reference: STENCIL_OBJECT_IN_FRONT }),
            pipeline: "opaque", lighting, clip, ..Default::default() },
        deferred: PassPlan { name: "Opaque.Deferred".into(),
            state: DrawState { write_color: true, ..Default::default() },
            bindings: vec!["world_buf", "matcap_tx", "normal_tx", "material_tx",
                           "depth_tx", "stencil_tx"],
            lighting, ..Default::default() },
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawStep { pub action: &'static str, pub target: &'static str }

pub fn opaque_draw_plan(gbuffer_empty: bool, in_front_empty: bool, object_id_valid: bool,
                        depth_in_front_valid: bool, has_shadow: bool,
                        shadow_debug: bool) -> Vec<DrawStep> {
    if gbuffer_empty && in_front_empty { return Vec::new(); }
    let mut steps = vec![DrawStep { action: "acquire", target: "gbuffer_material_tx(SFLOAT_16x4)" },
                         DrawStep { action: "acquire", target: "gbuffer_normal_tx(SFLOAT_16x2)" }];
    if object_id_valid { steps.push(DrawStep { action: "attach", target: "object_id_tx" }); }
    if !in_front_empty {
        steps.push(DrawStep { action: "submit", target: "Opaque.GbufferInFront" });
        if depth_in_front_valid {
            steps.push(DrawStep { action: "copy_depth", target: "depth_in_front_tx" });
        }
    }
    if !gbuffer_empty { steps.push(DrawStep { action: "submit", target: "Opaque.Gbuffer" }); }
    if has_shadow {
        steps.push(DrawStep { action: "copy_depth_clear_stencil", target: "shadow_depth_stencil_tx" });
        steps.push(DrawStep { action: "submit", target: "ShadowPass" });
    }
    if !has_shadow || !shadow_debug {
        steps.push(DrawStep { action: "submit", target: "Opaque.Deferred" });
    }
    steps.push(DrawStep { action: "release", target: "gbuffer_normal_tx" });
    steps.push(DrawStep { action: "release", target: "gbuffer_material_tx" });
    steps
}

pub fn transparent_sync(lighting: &'static str, cull_back: bool, clip_planes: i32)
    -> (PassPlan, PassPlan, PassPlan)
{
    let clip = clip_planes > 0;
    let base = DrawState { write_color: true, depth_less_equal: true, blend_oit: true,
                           cull_back, clip_planes, ..Default::default() };
    let mut main_state = base; main_state.stencil_nequal = true;
    let clear = Some([0.0, 0.0, 0.0, 1.0]);
    (PassPlan { name: "Transparent.Accumulation".into(), state: main_state,
        stencil: Some(StencilState { write_mask: STENCIL_OBJECT, compare_mask: 0xFF,
                                     reference: STENCIL_OBJECT_IN_FRONT }),
        clear_color: clear, pipeline: "transparent", lighting, clip, ..Default::default() },
     PassPlan { name: "Transparent.AccumulationInFront".into(), state: base,
        clear_color: clear, pipeline: "transparent", lighting, clip, ..Default::default() },
     PassPlan { name: "Transparent.Resolve".into(),
        state: DrawState { write_color: true, blend_alpha: true, ..Default::default() },
        bindings: vec!["transparent_accum", "transparent_revealage"],
        lighting, ..Default::default() })
}

pub fn transparent_draw_plan(main_empty: bool, in_front_empty: bool) -> Vec<DrawStep> {
    if main_empty && in_front_empty { return Vec::new(); }
    let mut steps = vec![DrawStep { action: "acquire", target: "accumulation_tx(SFLOAT_16x4)" },
                         DrawStep { action: "acquire", target: "reveal_tx(SFLOAT_16)" }];
    if !main_empty {
        steps.push(DrawStep { action: "submit", target: "Transparent.Accumulation" });
        steps.push(DrawStep { action: "submit", target: "Transparent.Resolve" });
    }
    if !in_front_empty {
        steps.push(DrawStep { action: "submit", target: "Transparent.AccumulationInFront" });
        steps.push(DrawStep { action: "submit", target: "Transparent.Resolve" });
    }
    steps.push(DrawStep { action: "release", target: "accumulation_tx" });
    steps.push(DrawStep { action: "release", target: "reveal_tx" });
    steps
}

pub fn transparent_depth_sync(cull_back: bool, clip_planes: i32) -> (PassPlan, PassPlan, PassPlan) {
    let clip = clip_planes > 0;
    let mut in_front_state = gbuffer_state(cull_back, clip_planes);
    in_front_state.stencil_always = true;
    let mut main_state = gbuffer_state(cull_back, clip_planes);
    main_state.stencil_nequal = true;
    // Flat lighting, opaque pipeline for the depth pre-pass.
    (PassPlan { name: "TransparentDepth.InFront".into(), state: in_front_state,
        stencil: Some(StencilState { write_mask: STENCIL_OBJECT_IN_FRONT,
                                     compare_mask: 0xFF, reference: 0x00 }),
        pipeline: "opaque", lighting: "flat", clip, ..Default::default() },
     PassPlan { name: "TransparentDepth.Merge".into(),
        state: DrawState { write_depth: true, depth_less: true, write_stencil: true,
                           stencil_equal: true, ..Default::default() },
        stencil: Some(StencilState { write_mask: STENCIL_OBJECT_IN_FRONT, compare_mask: 0xFF,
                                     reference: STENCIL_OBJECT_IN_FRONT }),
        bindings: vec!["depth_tx(depth_in_front)"], lighting: "flat", ..Default::default() },
     PassPlan { name: "TransparentDepth.Main".into(), state: main_state,
        stencil: Some(StencilState { write_mask: STENCIL_OBJECT, compare_mask: 0xFF,
                                     reference: STENCIL_OBJECT_IN_FRONT }),
        pipeline: "opaque", lighting: "flat", clip, ..Default::default() })
}

pub fn transparent_depth_draw_plan(main_empty: bool, in_front_empty: bool) -> Vec<DrawStep> {
    if main_empty && in_front_empty { return Vec::new(); }
    let mut steps = Vec::new();
    if !in_front_empty {
        steps.push(DrawStep { action: "submit", target: "TransparentDepth.InFront" });
        steps.push(DrawStep { action: "submit", target: "TransparentDepth.Merge" });
    }
    if !main_empty { steps.push(DrawStep { action: "submit", target: "TransparentDepth.Main" }); }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn subpass_dedupe() {
        let mut pass = MeshPass::new("Opaque.Gbuffer");
        pass.init_subpasses("opaque", "studio", false);
        let (a, cut, tile) = pass.get_texture_subpass(0, Some((7, 1, "img", false, true)));
        let (b, _, _) = pass.get_texture_subpass(0, Some((7, 1, "img", false, true)));
        assert_eq!(a, b);
        assert_eq!(cut, 0.1);
        assert!(!tile && !pass.is_empty);
        assert_eq!(pass.get_subpass(2, 0), "PointCloudMaterial");
    }
    #[test] fn plans() {
        let sync = opaque_sync("studio", true, 0, false, false, true);
        assert!(sync.in_front.state.stencil_always && sync.main.state.stencil_nequal);
        assert!(opaque_draw_plan(true, true, false, false, false, false).is_empty());
        let steps = transparent_draw_plan(false, true);
        // Upstream TransparentPass::draw with only the main accumulation pass
        // non-empty: acquire accumulation_tx + reveal_tx (2), submit
        // accumulation_ps_ then resolve_ps_ (2), release both textures (2) = 6.
        assert_eq!(steps.len(), 6);
        assert_eq!(steps[2].target, "Transparent.Accumulation");
        assert_eq!(steps[3].target, "Transparent.Resolve");
        let td = transparent_depth_draw_plan(false, false);
        assert_eq!(td[1].target, "TransparentDepth.Merge");
    }
}
