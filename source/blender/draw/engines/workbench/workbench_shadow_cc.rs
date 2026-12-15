//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_shadow.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_shadow.cc";
pub const ORIGINAL_LINES: u32 = 508;
pub const STATUS: &str = "written-partial: stencil-volume/raytrace GPU submissions and visibility compute recorded as plans; extruded-frustum math implemented";

//! Stencil shadow volumes (depth-pass / depth-fail / forced-fail) with an
//! extruded-frustum visibility test, plus a ray-traced alternative.

pub const DEBUG_SHADOW_VOLUME: bool = false;
pub const EXTRUDE_DISTANCE: f32 = 1e4;
pub const SHADOW_FOCUS_MIN: f32 = 0.0001;
pub const SHADOW_FOCUS_MAX: f32 = 0.99999;

// Frustum plane indices.
pub const X_NEG: usize = 0;
pub const Y_NEG: usize = 1;
pub const Z_NEG: usize = 2;
pub const Y_POS: usize = 3;
pub const Z_POS: usize = 4;
pub const X_POS: usize = 5;

pub const CORNER_FACES: [[usize; 3]; 8] = [
    [X_NEG, Y_NEG, Z_POS], [X_NEG, Y_NEG, Z_NEG], [X_NEG, Y_POS, Z_NEG], [X_NEG, Y_POS, Z_POS],
    [X_POS, Y_NEG, Z_POS], [X_POS, Y_NEG, Z_NEG], [X_POS, Y_POS, Z_NEG], [X_POS, Y_POS, Z_POS],
];
pub const EDGE_FACES: [[usize; 2]; 12] = [
    [X_NEG, Y_NEG], [X_NEG, Z_NEG], [X_NEG, Y_POS], [X_NEG, Z_POS],
    [Y_NEG, X_POS], [Z_NEG, X_POS], [Y_POS, X_POS], [Z_POS, X_POS],
    [Y_NEG, Z_POS], [Z_NEG, Y_NEG], [Y_POS, Z_NEG], [Z_POS, Y_POS],
];
pub const EDGE_CORNERS: [[usize; 2]; 12] = [
    [0, 1], [1, 2], [2, 3], [3, 0], [4, 5], [5, 6],
    [6, 7], [7, 4], [0, 4], [1, 5], [2, 6], [3, 7],
];

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let l = dot3(v, v).sqrt();
    if l == 0.0 { v } else { [v[0] / l, v[1] / l, v[2] / l] }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtrudedFrustum {
    pub corners: Vec<[f32; 4]>, // w = 1
    pub planes: Vec<[f32; 4]>,  // xyz normal (outward), w = dot(normal, point)
}

/// Build the light-extruded frustum used for shadow-caster culling.
/// Unlit faces stay; silhouette edges extrude toward the light.
pub fn extrude_frustum(corners: &[[f32; 3]; 8], planes_in: &[[f32; 4]; 6],
                       light_direction: [f32; 3]) -> ExtrudedFrustum {
    let mut center = [0.0f32; 3];
    for c in corners { for i in 0..3 { center[i] += c[i] / 8.0; } }
    let mut planes = *planes_in;
    let mut face_lit = [false; 6];
    let mut out_planes = Vec::new();
    for i in 0..6 {
        planes[i] = [-planes[i][0], -planes[i][1], -planes[i][2], planes[i][3]];
        face_lit[i] = dot3([planes[i][0], planes[i][1], planes[i][2]], light_direction) < 0.0;
        if !face_lit[i] { out_planes.push(planes[i]); }
    }
    for e in 0..12 {
        let (a, b) = (EDGE_FACES[e][0], EDGE_FACES[e][1]);
        if face_lit[a] != face_lit[b] {
            let ca = corners[EDGE_CORNERS[e][0]];
            let cb = corners[EDGE_CORNERS[e][1]];
            let edge = normalize([cb[0] - ca[0], cb[1] - ca[1], cb[2] - ca[2]]);
            let mut normal = normalize(cross(light_direction, edge));
            let rel = [ca[0] - center[0], ca[1] - center[1], ca[2] - center[2]];
            if dot3(rel, normal) < 0.0 { normal = [-normal[0], -normal[1], -normal[2]]; }
            out_planes.push([normal[0], normal[1], normal[2], dot3(normal, ca)]);
        }
    }
    let mut out_corners = Vec::new();
    for (i, corner) in corners.iter().enumerate() {
        let lit = CORNER_FACES[i].iter().filter(|f| face_lit[**f]).count();
        if lit < 3 {
            out_corners.push([corner[0], corner[1], corner[2], 1.0]);
            if lit > 0 {
                out_corners.push([corner[0] - light_direction[0] * EXTRUDE_DISTANCE,
                                  corner[1] - light_direction[1] * EXTRUDE_DISTANCE,
                                  corner[2] - light_direction[2] * EXTRUDE_DISTANCE, 1.0]);
            }
        }
    }
    ExtrudedFrustum { corners: out_corners, planes: out_planes }
}

/// Separating-axis test of world-space bounds corners against the frustum.
pub fn bounds_culled(frustum: &ExtrudedFrustum, world_corners: &[[f32; 3]]) -> bool {
    frustum.planes.iter().any(|plane| {
        world_corners.iter().all(|c| dot3(*c, [plane[0], plane[1], plane[2]]) - plane[3] > 0.0)
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PassType { Pass = 0, Fail, ForcedFail, Max }

#[derive(Clone, Debug, PartialEq)]
pub struct VisibilityPlan {
    pub words_len: u32,
    pub clear_value: u32,
    pub compute_shader: Option<&'static str>,
    pub dispatch_groups: u32,
    pub buffers: Vec<&'static str>,
    pub already_computed: bool,
}

pub fn visibility_plan(pass_type: PassType, view_len: u32, resource_len: u32,
                       word_per_draw: u32, do_visibility: bool,
                       group_size: u32) -> VisibilityPlan {
    let mut words = if view_len == 1 { resource_len.div_ceil(32) }
                    else { resource_len * word_per_draw };
    words = words.max(1).div_ceil(4) * 4;
    if pass_type == PassType::Fail {
        return VisibilityPlan { words_len: words, clear_value: 0xFFFF_FFFF,
            compute_shader: None, dispatch_groups: 0, buffers: Vec::new(),
            already_computed: true };
    }
    let (shader, buffers) = if pass_type == PassType::ForcedFail {
        ("workbench_shadow_visibility_compute_static_pass_type", vec!["visibility_buf"])
    } else {
        ("workbench_shadow_visibility_compute_dynamic_pass_type",
         vec!["pass_visibility_buf", "fail_visibility_buf"])
    };
    VisibilityPlan { words_len: words, clear_value: 0xFFFF_FFFF,
        compute_shader: do_visibility.then_some(shader),
        dispatch_groups: if do_visibility { resource_len.div_ceil(group_size.max(1)) } else { 0 },
        buffers, already_computed: false }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ShadowInitInput {
    pub draw_shadows: bool,
    pub shadows_use_rt: bool,
    pub scene_updated: bool,
    pub has_tlas: bool,
    pub light_direction_display: [f32; 3],
    pub far_plane: [f32; 4],
    pub shadow_focus: f32,
    pub shadow_shift: f32,
    pub shadow_intensity: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowInitPlan {
    pub enabled: bool,
    pub use_raytracing: bool,
    pub needs_rt_update: bool,
    pub alloc_tlas: bool,   // "WorkbenchShadowTLAS"
    pub free_tlas: bool,
    pub light_direction_ws: [f32; 3],
    pub far_plane: [f32; 4],
    pub shadow_focus: f32,
    pub shadow_shift: f32,
    pub shadow_mul: f32,
    pub shadow_add: f32,
}

pub fn shadow_init(input: &ShadowInitInput) -> ShadowInitPlan {
    let needs_rt = input.shadows_use_rt && (!input.has_tlas || input.scene_updated);
    if !input.draw_shadows {
        return ShadowInitPlan { enabled: false, use_raytracing: input.shadows_use_rt,
            needs_rt_update: needs_rt, alloc_tlas: false, free_tlas: !input.shadows_use_rt,
            light_direction_ws: [0.0; 3], far_plane: [0.0; 4],
            shadow_focus: 0.0, shadow_shift: 0.0, shadow_mul: 0.0, shadow_add: 1.0 };
    }
    // User-friendly remap: swap Y/Z, negate X and Z.
    let d = input.light_direction_display;
    let direction_ws = [-d[0], d[2], -d[1]];
    let focus = input.shadow_focus.clamp(SHADOW_FOCUS_MIN, SHADOW_FOCUS_MAX);
    ShadowInitPlan { enabled: true, use_raytracing: input.shadows_use_rt,
        needs_rt_update: needs_rt, alloc_tlas: needs_rt, free_tlas: !input.shadows_use_rt,
        light_direction_ws: direction_ws,
        far_plane: [-input.far_plane[0], -input.far_plane[1],
                    -input.far_plane[2], input.far_plane[3]],
        shadow_focus: 1.0 - focus * (1.0 - input.shadow_shift),
        shadow_shift: input.shadow_shift,
        shadow_mul: input.shadow_intensity,
        shadow_add: 1.0 - input.shadow_intensity }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShadowSubPass { pub name: String, pub shader: String, pub pass_type: PassType }

pub fn shadow_sync_plan(enabled: bool, use_raytracing: bool) -> Vec<ShadowSubPass> {
    if !enabled { return Vec::new(); }
    if use_raytracing {
        return vec![ShadowSubPass { name: "Shadow.RayQuery".into(),
            shader: "workbench_shadow_rt_raytrace".into(), pass_type: PassType::Pass }];
    }
    let mut out = Vec::new();
    for manifold in [false, true] {
        let m = if manifold { "manifold" } else { "non_manifold" };
        out.push(ShadowSubPass { name: m.into(),
            shader: format!("workbench_shadow_pass_{m}"), pass_type: PassType::Pass });
        for fail_type in [PassType::Fail, PassType::ForcedFail] {
            out.push(ShadowSubPass { name: format!("NoCaps.{m}"),
                shader: format!("workbench_shadow_fail_{m}_no_caps"), pass_type: fail_type });
            out.push(ShadowSubPass { name: format!("Caps.{m}"),
                shader: format!("workbench_shadow_fail_{m}_caps"), pass_type: fail_type });
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShadowObjectPlan {
    pub add_tlas_instances: usize,
    pub force_fail: bool,
    pub tri_len: i32, // expanded triangles per edge: manifold 2, else 4
    pub draws: Vec<(&'static str, PassType, i32)>, // (geometry, pass, tri_len)
}

pub fn shadow_object_sync(enabled: bool, use_raytracing: bool, needs_rt_update: bool,
                          has_blas: bool, instances: usize, has_edge_detection: bool,
                          is_manifold: bool, has_transparent_material: bool,
                          cull_state_set: bool) -> Option<ShadowObjectPlan> {
    if !enabled { return None; }
    if use_raytracing {
        return Some(ShadowObjectPlan {
            add_tlas_instances: if needs_rt_update && has_blas { instances } else { 0 },
            force_fail: false, tri_len: 0, draws: Vec::new() });
    }
    if !has_edge_detection { return None; }
    // PASS technique needs fully opaque, manifold (or uncullled) geometry.
    let force_fail = has_transparent_material || (!is_manifold && cull_state_set);
    let fail_type = if force_fail { PassType::ForcedFail } else { PassType::Fail };
    let tri_len = if is_manifold { 2 } else { 4 };
    let mut draws = Vec::new();
    if !force_fail { draws.push(("edge_detection", PassType::Pass, tri_len)); }
    draws.push(("surface_caps", fail_type, 2));
    draws.push(("edge_detection_sides", fail_type, tri_len));
    Some(ShadowObjectPlan { add_tlas_instances: 0, force_fail, tri_len, draws })
}

pub fn shadow_draw_order(enabled: bool, use_raytracing: bool) -> Vec<&'static str> {
    if !enabled { Vec::new() }
    else if use_raytracing { vec!["Shadow.RayQuery"] }
    else { vec!["Shadow.Pass", "Shadow.Fail", "Shadow.ForcedFail"] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn init_math() {
        let input = ShadowInitInput { draw_shadows: true,
            light_direction_display: [1.0, 2.0, 3.0], shadow_focus: 2.0,
            shadow_shift: 0.5, shadow_intensity: 0.25, ..Default::default() };
        let plan = shadow_init(&input);
        assert_eq!(plan.light_direction_ws, [-1.0, 3.0, -2.0]);
        assert!((plan.shadow_focus - (1.0 - SHADOW_FOCUS_MAX * 0.5)).abs() < 1e-6);
        assert_eq!((plan.shadow_mul, plan.shadow_add), (0.25, 0.75));
        let off = shadow_init(&ShadowInitInput::default());
        assert_eq!((off.shadow_mul, off.shadow_add), (0.0, 1.0));
    }
    #[test] fn object_routing() {
        let p = shadow_object_sync(true, false, false, false, 0, true, false, false, true).unwrap();
        assert!(p.force_fail && p.tri_len == 4 && p.draws.len() == 2);
        let p = shadow_object_sync(true, false, false, false, 0, true, true, false, true).unwrap();
        assert!(!p.force_fail && p.tri_len == 2 && p.draws.len() == 3);
        assert_eq!(shadow_sync_plan(true, false).len(), 10);
    }
    #[test] fn visibility_words() {
        let v = visibility_plan(PassType::Pass, 1, 100, 1, true, 64);
        assert_eq!(v.words_len, 4);
        assert!(visibility_plan(PassType::Fail, 1, 100, 1, true, 64).already_computed);
    }
}
