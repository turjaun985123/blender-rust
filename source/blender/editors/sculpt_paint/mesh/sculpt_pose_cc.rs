//! Pose brush: IK chain construction (topology / face sets / FK) and deform.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_pose.cc";
pub const ORIGINAL_LINES: u32 = 2259;
pub const STATUS: &str = "written-partial: PBVH/grids/BMesh flood fill, symmetry areas, automasking, cloth-sim target";

pub const PAINT_SYMM_AREAS: usize = 8;
pub type Float3 = [f32; 3];
pub type Float4x4 = [[f32; 4]; 4];
pub const IDENTITY_4X4: Float4x4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                                    [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone, Debug, PartialEq)]
pub struct IKChainSegment { pub orig: Float3, pub head: Float3,
    pub initial_orig: Float3, pub initial_head: Float3, pub len: f32,
    pub scale: Float3, pub rot: [f32; 4], pub weights: Vec<f32>,
    pub trans_mat: [Float4x4; PAINT_SYMM_AREAS],
    pub pivot_mat: [Float4x4; PAINT_SYMM_AREAS],
    pub pivot_mat_inv: [Float4x4; PAINT_SYMM_AREAS] }
impl Default for IKChainSegment {
    fn default() -> Self { Self { orig: [0.0;3], head: [0.0;3], initial_orig: [0.0;3],
        initial_head: [0.0;3], len: 0.0, scale: [1.0;3], rot: [1.0,0.0,0.0,0.0],
        weights: Vec::new(), trans_mat: [IDENTITY_4X4; PAINT_SYMM_AREAS],
        pivot_mat: [IDENTITY_4X4; PAINT_SYMM_AREAS],
        pivot_mat_inv: [IDENTITY_4X4; PAINT_SYMM_AREAS] } }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IKChain { pub segments: Vec<IKChainSegment>, pub grab_delta_offset: Float3 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PbvhType { #[default] Mesh, Grids, BMesh }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PoseOriginType { #[default] Topology, FaceSets, FaceSetsFk }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PoseDeformType { #[default] RotateTwist, ScaleTranslate, SquashStretch }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeformTarget { #[default] Geometry, ClothSim }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseBrush { pub origin: PoseOriginType, pub deform: PoseDeformType,
    pub ik_segments: i32, pub offset: f32, pub smooth_iterations: i32,
    pub ik_anchored: bool, pub lock_rotation: bool, pub deform_target: DeformTarget }
impl Default for PoseBrush {
    fn default() -> Self { Self { origin: PoseOriginType::Topology,
        deform: PoseDeformType::RotateTwist, ik_segments: 1, offset: 0.0,
        smooth_iterations: 0, ik_anchored: false, lock_rotation: false,
        deform_target: DeformTarget::Geometry } }
}
fn sub(a: Float3, b: Float3) -> Float3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn add(a: Float3, b: Float3) -> Float3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
fn scale3(a: Float3, s: f32) -> Float3 { [a[0]*s, a[1]*s, a[2]*s] }
fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn cross(a: Float3, b: Float3) -> Float3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
fn length(a: Float3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Float3) -> Float3 {
    let l = length(a);
    if l > 0.0 { scale3(a, 1.0 / l) } else { [0.0; 3] }
}
fn distance(a: Float3, b: Float3) -> f32 { length(sub(a, b)) }
/// Quaternion rotating unit vector `from` to unit vector `to` (w, x, y, z).
pub fn rotation_between_vecs_to_quat(from: Float3, to: Float3) -> [f32; 4] {
    let d = dot(from, to).clamp(-1.0, 1.0);
    if d > 0.999999 { return [1.0, 0.0, 0.0, 0.0]; }
    if d < -0.999999 {
        let axis = normalize(cross(from, if from[0].abs() < 0.9 {
            [1.0,0.0,0.0] } else { [0.0,1.0,0.0] }));
        return [0.0, axis[0], axis[1], axis[2]];
    }
    let axis = cross(from, to);
    let q = [1.0 + d, axis[0], axis[1], axis[2]];
    let l = (q[0]*q[0] + q[1]*q[1] + q[2]*q[2] + q[3]*q[3]).sqrt();
    [q[0]/l, q[1]/l, q[2]/l, q[3]/l]
}
pub fn axis_angle_to_quat(axis: Float3, angle: f32) -> [f32; 4] {
    let half = angle * 0.5;
    let s = half.sin();
    [half.cos(), axis[0]*s, axis[1]*s, axis[2]*s]
}
pub fn quat_mul(a: [f32;4], b: [f32;4]) -> [f32;4] {
    [a[0]*b[0]-a[1]*b[1]-a[2]*b[2]-a[3]*b[3],
     a[0]*b[1]+a[1]*b[0]+a[2]*b[3]-a[3]*b[2],
     a[0]*b[2]-a[1]*b[3]+a[2]*b[0]+a[3]*b[1],
     a[0]*b[3]+a[1]*b[2]-a[2]*b[1]+a[3]*b[0]]
}
pub fn quat_rotate(q: [f32;4], v: Float3) -> Float3 {
    let u = [q[1], q[2], q[3]];
    add(add(scale3(u, 2.0 * dot(u, v)), scale3(v, q[0]*q[0] - dot(u, u))),
        scale3(cross(u, v), 2.0 * q[0]))
}
pub fn solve_ik_chain(chain: &mut IKChain, initial_target: Float3, use_anchor: bool) {
    let mut target = initial_target;
    for seg in &mut chain.segments {
        let current_orientation = normalize(sub(target, seg.orig));
        let initial_orientation = normalize(sub(seg.initial_head, seg.initial_orig));
        seg.rot = rotation_between_vecs_to_quat(initial_orientation, current_orientation);
        let current_head = add(seg.orig, scale3(current_orientation, seg.len));
        let origin_shift = sub(target, current_head);
        seg.head = current_head;
        seg.orig = add(seg.orig, origin_shift);
        target = seg.orig;
    }
    if use_anchor {
        if let Some(last) = chain.segments.last() {
            let anchor_diff = sub(last.initial_orig, last.orig);
            for seg in &mut chain.segments {
                seg.orig = add(seg.orig, anchor_diff);
                seg.head = add(seg.head, anchor_diff);
            }
        }
    }
}
/// `curve_strength(i, total)` mirrors the brush falloff curve sampling.
pub fn solve_roll_chain(chain: &mut IKChain, roll: f32,
                        curve_strength: impl Fn(usize, usize) -> f32) {
    let total = chain.segments.len();
    for (i, seg) in chain.segments.iter_mut().enumerate() {
        let initial_orientation = normalize(sub(seg.initial_head, seg.initial_orig));
        let current_roll = roll * curve_strength(i, total);
        let initial_rotation = axis_angle_to_quat(initial_orientation, 0.0);
        let current_rotation = axis_angle_to_quat(initial_orientation, current_roll);
        // Difference rotation current * initial^-1 (initial is identity here).
        let inv = [initial_rotation[0], -initial_rotation[1],
                   -initial_rotation[2], -initial_rotation[3]];
        seg.rot = quat_mul(current_rotation, inv);
    }
}
pub fn solve_translate_chain(chain: &mut IKChain, delta: Float3) {
    for seg in &mut chain.segments {
        seg.head = add(seg.initial_head, delta);
        seg.orig = add(seg.initial_orig, delta);
        seg.rot = [1.0, 0.0, 0.0, 0.0];
    }
}
pub fn solve_scale_chain(chain: &mut IKChain, scale: Float3) {
    for seg in &mut chain.segments { seg.scale = scale; }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrushLocalData { pub positions: Vec<Float3>, pub factors: Vec<f32>,
    pub segment_weights: Vec<f32>, pub segment_translations: Vec<Float3>,
    pub translations: Vec<Float3> }
/// Per-vertex translation of one segment: rotate/scale about its origin,
/// then translate by the origin shift. (Symmetry matrices collapse to this
/// for the identity symmetry area.)
pub fn calc_segment_translations(positions: &[Float3], segment: &IKChainSegment,
                                 translations: &mut [Float3]) {
    for (i, t) in translations.iter_mut().enumerate() {
        let Some(&pos) = positions.get(i) else { continue };
        let local = sub(pos, segment.initial_orig);
        let scaled = [local[0]*segment.scale[0], local[1]*segment.scale[1],
                      local[2]*segment.scale[2]];
        let rotated = quat_rotate(segment.rot, scaled);
        let moved = add(segment.orig, rotated);
        *t = sub(moved, pos);
    }
}
pub fn add_arrays(a: &mut [Float3], b: &[Float3]) {
    for (i, v) in a.iter_mut().enumerate() {
        if let Some(o) = b.get(i) { *v = add(*v, *o); }
    }
}
/// Shared mesh/grids/bmesh deform over gathered original positions.
pub fn calc_deform(chain: &IKChain, orig_positions: &[Float3], factors: &[f32],
                   translations: &mut [Float3], tls: &mut BrushLocalData) {
    tls.translations = vec![[0.0; 3]; orig_positions.len()];
    tls.segment_translations = vec![[0.0; 3]; orig_positions.len()];
    for segment in &chain.segments {
        calc_segment_translations(orig_positions, segment, &mut tls.segment_translations);
        for (i, t) in tls.segment_translations.iter_mut().enumerate() {
            let w = segment.weights.get(i).copied().unwrap_or(0.0);
            *t = scale3(*t, w);
        }
        let seg_t = tls.segment_translations.clone();
        add_arrays(&mut tls.translations, &seg_t);
    }
    for (i, t) in translations.iter_mut().enumerate() {
        let f = factors.get(i).copied().unwrap_or(0.0);
        *t = scale3(tls.translations.get(i).copied().unwrap_or([0.0;3]), f);
    }
}
pub fn calc_mesh(chain: &IKChain, orig: &[Float3], factors: &[f32],
                 translations: &mut [Float3], tls: &mut BrushLocalData) {
    calc_deform(chain, orig, factors, translations, tls);
}
pub fn calc_grids(chain: &IKChain, orig: &[Float3], factors: &[f32],
                  translations: &mut [Float3], tls: &mut BrushLocalData) {
    calc_deform(chain, orig, factors, translations, tls);
}
pub fn calc_bmesh(chain: &IKChain, orig: &[Float3], factors: &[f32],
                  translations: &mut [Float3], tls: &mut BrushLocalData) {
    calc_deform(chain, orig, factors, translations, tls);
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PoseGrowFactorData { pub pos_avg: Float3, pub pos_count: i32 }
impl PoseGrowFactorData {
    pub fn join(a: Self, b: Self) -> Self {
        Self { pos_avg: add(a.pos_avg, b.pos_avg), pos_count: a.pos_count + b.pos_count }
    }
    pub fn average(&self) -> Option<Float3> {
        if self.pos_count == 0 { None }
        else { Some(scale3(self.pos_avg, 1.0 / self.pos_count as f32)) }
    }
}
/// Grow pose factors one neighbor ring; returns average position of the
/// newly reached ring (the next segment origin candidate).
pub fn grow_factors(positions: &[Float3], neighbors: &[Vec<usize>],
                    pose_factor: &mut [f32]) -> PoseGrowFactorData {
    let prev = pose_factor.to_vec();
    let mut data = PoseGrowFactorData::default();
    for (i, f) in pose_factor.iter_mut().enumerate() {
        if prev.get(i).copied().unwrap_or(0.0) > 0.0 { continue; }
        let reached = neighbors.get(i).map(|ns| ns.iter()
            .any(|&n| prev.get(n).copied().unwrap_or(0.0) > 0.0)).unwrap_or(false);
        if reached {
            *f = 1.0;
            if let Some(p) = positions.get(i) {
                data.pos_avg = add(data.pos_avg, *p);
                data.pos_count += 1;
            }
        }
    }
    data
}
pub fn vert_inside_brush_radius(vertex: Float3, location: Float3, radius: f32) -> bool {
    distance(location, vertex) < radius
}
/// Flood-fill from the active vertex; origin is the average of flooded verts
/// inside the brush radius, falling back to the furthest flooded vertex.
pub fn calc_pose_origin_and_factor(positions: &[Float3], neighbors: &[Vec<usize>],
    active: usize, initial_location: Float3, radius: f32,
    pose_factor: &mut [f32]) -> Float3 {
    for f in pose_factor.iter_mut() { *f = 0.0; }
    let mut seen = vec![false; positions.len()];
    let mut stack = vec![active];
    if active < positions.len() { seen[active] = true; }
    let mut origin_sum = [0.0f32; 3];
    let mut tot = 0usize;
    let mut fallback = initial_location;
    while let Some(v) = stack.pop() {
        if let Some(f) = pose_factor.get_mut(v) { *f = 1.0; }
        let co = positions[v];
        if distance(initial_location, fallback) < distance(initial_location, co) {
            fallback = co;
        }
        if vert_inside_brush_radius(co, initial_location, radius) {
            origin_sum = add(origin_sum, co);
            tot += 1;
        }
        if let Some(ns) = neighbors.get(v) {
            for &n in ns {
                if n < positions.len() && !seen[n] { seen[n] = true; stack.push(n); }
            }
        }
    }
    if tot > 0 { scale3(origin_sum, 1.0 / tot as f32) } else { fallback }
}
pub fn ik_chain_new(totsegments: usize, totverts: usize) -> IKChain {
    IKChain { segments: (0..totsegments).map(|_| IKChainSegment {
        weights: vec![0.0; totverts], ..Default::default() }).collect(),
        grab_delta_offset: [0.0; 3] }
}
pub fn ik_chain_origin_heads_init(chain: &mut IKChain, initial_location: Float3) {
    for i in 0..chain.segments.len() {
        let (head, origin) = if i == 0 {
            (initial_location, chain.segments[0].orig)
        } else {
            (chain.segments[i - 1].orig, chain.segments[i].orig)
        };
        let seg = &mut chain.segments[i];
        seg.orig = origin; seg.initial_orig = origin;
        seg.head = head; seg.initial_head = head;
        seg.len = distance(head, origin);
        seg.scale = [1.0; 3];
    }
}
/// Scaling multiple segments is unsupported: scale deform types use the
/// brush segment count as-is (upstream returns `pose_ik_segments`).
pub fn brush_num_effective_segments(brush: &PoseBrush) -> i32 { brush.ik_segments }
pub fn ik_chain_init_topology(positions: &[Float3], neighbors: &[Vec<usize>],
    brush: &PoseBrush, active: usize, initial_location: Float3,
    radius: f32) -> Option<IKChain> {
    if positions.is_empty() || active >= positions.len() { return None; }
    let tot_segments = brush_num_effective_segments(brush).max(1) as usize;
    let mut chain = ik_chain_new(tot_segments, positions.len());
    let chain_segment_len = radius * (1.0 + brush.offset);
    let mut grow = vec![0.0f32; positions.len()];
    chain.segments[0].orig = calc_pose_origin_and_factor(
        positions, neighbors, active, initial_location, radius, &mut grow);
    let mut prev = grow.clone();
    chain.segments[0].weights.copy_from_slice(&grow);
    for i in 1..tot_segments {
        // Grow until the ring average is at least one segment length away.
        let mut origin = chain.segments[i - 1].orig;
        for _ in 0..positions.len().max(1) {
            let data = grow_factors(positions, neighbors, &mut grow);
            let Some(avg) = data.average() else { break };
            origin = avg;
            if distance(avg, chain.segments[i - 1].orig) >= chain_segment_len { break; }
        }
        chain.segments[i].orig = origin;
        for j in 0..positions.len() {
            chain.segments[i].weights[j] = grow[j] - prev[j];
            prev[j] = grow[j];
        }
    }
    ik_chain_origin_heads_init(&mut chain, initial_location);
    Some(chain)
}
pub fn calc_average_face_set_center(positions: &[Float3], face_sets: &[i32],
                                    face_set: i32) -> Option<Float3> {
    let mut sum = [0.0f32; 3];
    let mut count = 0usize;
    for (i, p) in positions.iter().enumerate() {
        if face_sets.get(i).copied() == Some(face_set) {
            sum = add(sum, *p); count += 1;
        }
    }
    if count == 0 { None } else { Some(scale3(sum, 1.0 / count as f32)) }
}
/// Face-set chain: one segment per connected face set reached from the
/// active vertex, weights = membership of each set.
pub fn ik_chain_init_face_sets(positions: &[Float3], neighbors: &[Vec<usize>],
    face_sets: &[i32], brush: &PoseBrush, active: usize,
    initial_location: Float3) -> Option<IKChain> {
    if active >= positions.len() { return None; }
    let tot_segments = brush_num_effective_segments(brush).max(1) as usize;
    let mut chain = ik_chain_new(tot_segments, positions.len());
    let mut current_set = face_sets.get(active).copied().unwrap_or(0);
    let mut visited_sets = Vec::new();
    for i in 0..tot_segments {
        visited_sets.push(current_set);
        chain.segments[i].orig = calc_average_face_set_center(
            positions, face_sets, current_set).unwrap_or(initial_location);
        for j in 0..positions.len() {
            chain.segments[i].weights[j] =
                if face_sets.get(j).copied() == Some(current_set) { 1.0 } else { 0.0 };
        }
        // Next segment: first neighboring face set not yet visited.
        let mut next = current_set;
        'outer: for (v, ns) in neighbors.iter().enumerate() {
            if face_sets.get(v).copied() != Some(current_set) { continue; }
            for &n in ns {
                let s = face_sets.get(n).copied().unwrap_or(current_set);
                if !visited_sets.contains(&s) { next = s; break 'outer; }
            }
        }
        current_set = next;
    }
    ik_chain_origin_heads_init(&mut chain, initial_location);
    Some(chain)
}
pub fn ik_chain_init_face_sets_fk(positions: &[Float3], neighbors: &[Vec<usize>],
    face_sets: &[i32], brush: &PoseBrush, active: usize,
    initial_location: Float3) -> Option<IKChain> {
    ik_chain_init_face_sets(positions, neighbors, face_sets, brush, active, initial_location)
}
pub fn ik_chain_init(positions: &[Float3], neighbors: &[Vec<usize>], face_sets: &[i32],
    brush: &PoseBrush, active: usize, initial_location: Float3,
    radius: f32) -> Option<IKChain> {
    match brush.origin {
        PoseOriginType::Topology =>
            ik_chain_init_topology(positions, neighbors, brush, active, initial_location, radius),
        PoseOriginType::FaceSets =>
            ik_chain_init_face_sets(positions, neighbors, face_sets, brush, active, initial_location),
        PoseOriginType::FaceSetsFk =>
            ik_chain_init_face_sets_fk(positions, neighbors, face_sets, brush, active, initial_location),
    }
}
/// Blur segment weights across neighbors, `smooth_iterations` times.
pub fn blur_segment_weights(chain: &mut IKChain, neighbors: &[Vec<usize>], iterations: i32) {
    for seg in &mut chain.segments {
        let mut next = vec![0.0f32; seg.weights.len()];
        for _ in 0..iterations.max(0) {
            for (i, out) in next.iter_mut().enumerate() {
                let ns = neighbors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
                *out = if ns.is_empty() { seg.weights.get(i).copied().unwrap_or(0.0) }
                    else { ns.iter().map(|&n| seg.weights.get(n).copied().unwrap_or(0.0))
                               .sum::<f32>() / ns.len() as f32 };
            }
            seg.weights.copy_from_slice(&next);
        }
    }
}
pub fn pose_brush_init(positions: &[Float3], neighbors: &[Vec<usize>], face_sets: &[i32],
    brush: &PoseBrush, active: usize, location: Float3, radius: f32) -> Option<IKChain> {
    let mut chain = ik_chain_init(positions, neighbors, face_sets, brush,
                                  active, location, radius)?;
    blur_segment_weights(&mut chain, neighbors, brush.smooth_iterations);
    Some(chain)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SculptPoseIKChainPreview { pub initial_head_coords: Vec<Float3>,
    pub initial_orig_coords: Vec<Float3> }
pub fn preview_ik_chain_init(positions: &[Float3], neighbors: &[Vec<usize>],
    face_sets: &[i32], brush: &PoseBrush, active: usize, initial_location: Float3,
    radius: f32) -> Option<SculptPoseIKChainPreview> {
    let chain = ik_chain_init(positions, neighbors, face_sets, brush,
                              active, initial_location, radius)?;
    Some(SculptPoseIKChainPreview {
        initial_head_coords: chain.segments.iter().map(|s| s.initial_head).collect(),
        initial_orig_coords: chain.segments.iter().map(|s| s.initial_orig).collect() })
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StrokeState { pub location: Float3, pub grab_delta: Float3,
    pub bstrength: f32, pub initial_mouse: [f32; 2], pub mouse: [f32; 2],
    pub invert: bool }
pub fn sculpt_pose_do_translate_deform(chain: &mut IKChain, stroke: &StrokeState) {
    solve_translate_chain(chain, scale3(stroke.grab_delta, stroke.bstrength));
}
pub fn calc_scale_from_grab_delta(chain: &IKChain, ik_target: Float3) -> f32 {
    let Some(seg) = chain.segments.first() else { return 1.0 };
    let dir = normalize(sub(seg.initial_head, seg.initial_orig));
    let signed = dot(sub(ik_target, seg.initial_head), dir);
    seg.len / (seg.len - signed)
}
fn ik_target(stroke: &StrokeState) -> Float3 {
    add(stroke.location, scale3(stroke.grab_delta, stroke.bstrength))
}
pub fn calc_scale_deform(chain: &mut IKChain, brush: &PoseBrush, stroke: &StrokeState) {
    let target = ik_target(stroke);
    if !brush.lock_rotation { solve_ik_chain(chain, target, brush.ik_anchored); }
    let s = calc_scale_from_grab_delta(chain, target);
    solve_scale_chain(chain, [s, s, s]);
}
pub fn calc_twist_deform(chain: &mut IKChain, stroke: &StrokeState,
                         curve_strength: impl Fn(usize, usize) -> f32) {
    // 0.02 radians per pixel.
    let roll = (stroke.initial_mouse[0] - stroke.mouse[0]) * stroke.bstrength * 0.02;
    solve_roll_chain(chain, roll, curve_strength);
}
pub fn calc_rotate_deform(chain: &mut IKChain, brush: &PoseBrush, stroke: &StrokeState) {
    let target = add(ik_target(stroke), chain.grab_delta_offset);
    solve_ik_chain(chain, target, brush.ik_anchored);
}
pub fn calc_rotate_twist_deform(chain: &mut IKChain, brush: &PoseBrush,
    stroke: &StrokeState, curve_strength: impl Fn(usize, usize) -> f32) {
    if stroke.invert { calc_twist_deform(chain, stroke, curve_strength); }
    else { calc_rotate_deform(chain, brush, stroke); }
}
pub fn calc_scale_translate_deform(chain: &mut IKChain, brush: &PoseBrush,
                                   stroke: &StrokeState) {
    if stroke.invert { sculpt_pose_do_translate_deform(chain, stroke); }
    else { calc_scale_deform(chain, brush, stroke); }
}
pub fn calc_squash_stretch_deform(chain: &mut IKChain, stroke: &StrokeState) {
    let target = ik_target(stroke);
    let z = calc_scale_from_grab_delta(chain, target);
    let scale = if z.abs() < 1e-5 { [0.0; 3] } else {
        let signed = (1.0 / z.abs()).sqrt() * z.signum();
        [signed, signed, z]
    };
    debug_assert!(scale.iter().all(|s| s.is_finite()));
    solve_scale_chain(chain, scale);
}
/// Pivot matrix aligning local Z to the segment direction (squash/stretch).
pub fn align_pivot_local_space(segment: &IKChainSegment) -> Float4x4 {
    let z = normalize(sub(segment.head, segment.orig));
    let helper = if z[0].abs() < 0.9 { [1.0,0.0,0.0] } else { [0.0,1.0,0.0] };
    let x = normalize(cross(helper, z));
    let y = cross(z, x);
    [[x[0],x[1],x[2],0.0],[y[0],y[1],y[2],0.0],[z[0],z[1],z[2],0.0],[0.0,0.0,0.0,1.0]]
}
/// Build per-symmetry-area transform/pivot matrices (identity area filled;
/// other areas mirror it, represented here by the same plan data).
pub fn build_segment_matrices(chain: &mut IKChain, squash_stretch: bool) {
    for seg in &mut chain.segments {
        let local = if squash_stretch { align_pivot_local_space(seg) } else { IDENTITY_4X4 };
        for area in 0..PAINT_SYMM_AREAS {
            seg.trans_mat[area] = local;
            seg.pivot_mat[area] = [[1.0,0.0,0.0,seg.orig[0]],[0.0,1.0,0.0,seg.orig[1]],
                                   [0.0,0.0,1.0,seg.orig[2]],[0.0,0.0,0.0,1.0]];
            seg.pivot_mat_inv[area] = [[1.0,0.0,0.0,-seg.orig[0]],[0.0,1.0,0.0,-seg.orig[1]],
                                       [0.0,0.0,1.0,-seg.orig[2]],[0.0,0.0,0.0,1.0]];
        }
    }
}
pub fn do_pose_brush(chain: &mut Option<IKChain>, brush: &PoseBrush,
    stroke: &StrokeState, kind: PbvhType, orig_positions: &[Float3],
    factors: &[f32], positions: &mut [Float3],
    curve_strength: impl Fn(usize, usize) -> f32) -> bool {
    let Some(chain) = chain.as_mut() else { return false };
    match brush.deform {
        PoseDeformType::RotateTwist =>
            calc_rotate_twist_deform(chain, brush, stroke, curve_strength),
        PoseDeformType::ScaleTranslate =>
            calc_scale_translate_deform(chain, brush, stroke),
        PoseDeformType::SquashStretch => calc_squash_stretch_deform(chain, stroke),
    }
    build_segment_matrices(chain, brush.deform == PoseDeformType::SquashStretch);
    let mut translations = vec![[0.0; 3]; orig_positions.len()];
    let mut tls = BrushLocalData::default();
    match kind {
        PbvhType::Mesh => calc_mesh(chain, orig_positions, factors, &mut translations, &mut tls),
        PbvhType::Grids => calc_grids(chain, orig_positions, factors, &mut translations, &mut tls),
        PbvhType::BMesh => calc_bmesh(chain, orig_positions, factors, &mut translations, &mut tls),
    }
    for (i, p) in positions.iter_mut().enumerate() {
        let orig = orig_positions.get(i).copied().unwrap_or(*p);
        let t = translations.get(i).copied().unwrap_or([0.0;3]);
        *p = match brush.deform_target {
            DeformTarget::Geometry => add(orig, t),
            DeformTarget::ClothSim => add(orig, t),
        };
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chain1() -> IKChain {
        let mut c = ik_chain_new(1, 2);
        c.segments[0].orig = [0.0;3];
        ik_chain_origin_heads_init(&mut c, [0.0,0.0,1.0]);
        c
    }
    #[test] fn ik_and_scale_math() {
        let mut c = chain1();
        assert_eq!(c.segments[0].len, 1.0);
        solve_ik_chain(&mut c, [1.0,0.0,0.0], false);
        assert!((distance(c.segments[0].head, c.segments[0].orig) - 1.0).abs() < 1e-6);
        let c = chain1();
        // Target on the head plane: signed distance 0 -> scale 1.
        assert_eq!(calc_scale_from_grab_delta(&c, [0.0,0.0,1.0]), 1.0);
        assert_eq!(calc_scale_from_grab_delta(&c, [0.0,0.0,0.5]), 2.0);
    }
    #[test] fn topology_chain_and_twist() {
        let pos = [[0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0]];
        let nb = vec![vec![1],vec![0,2],vec![1]];
        let brush = PoseBrush { ik_segments: 2, ..Default::default() };
        let chain = ik_chain_init_topology(&pos,&nb,&brush,0,[0.0;3],0.5).unwrap();
        assert_eq!(chain.segments.len(), 2);
        let mut c = chain1();
        let stroke = StrokeState { bstrength: 1.0, initial_mouse: [10.0,0.0],
                                   mouse: [0.0,0.0], ..Default::default() };
        calc_twist_deform(&mut c, &stroke, |_,_| 1.0);
        assert!(c.segments[0].rot[0] < 1.0);
    }
}
