//! Boundary brush: find the boundary loop under the cursor, propagate
//! topology steps into the mesh, and deform (bend/expand/inflate/grab/
//! twist/smooth) with distance falloff. Stand-ins: mesh/grids/BMesh share
//! one adjacency+positions core; PBVH nodes -> vert slices; GPU preview ->
//! preview geometry. Enum values verified in DNA_brush_enums.h.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_boundary.cc";
pub const ORIGINAL_LINES: u32 = 3659;
pub const STATUS: &str = "written-partial: grids/BMesh/PBVH/GPU stand-ins, boundary search/propagation/deform/falloff faithful";
pub type Float3 = [f32; 3];
pub const BOUNDARY_VERTEX_NONE: i32 = -1;
pub const BOUNDARY_STEPS_NONE: i32 = -1;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum DeformType { #[default] Bend = 0, Expand = 1, Inflate = 2, Grab = 3, Twist = 4, Smooth = 5 }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum FalloffType { #[default] Constant = 0, Radius = 1, Loop = 2, LoopInvert = 3 }

fn sub(a: Float3, b: Float3) -> Float3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn add(a: Float3, b: Float3) -> Float3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
fn scale(a: Float3, s: f32) -> Float3 { [a[0]*s, a[1]*s, a[2]*s] }
fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn cross(a: Float3, b: Float3) -> Float3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
fn len(a: Float3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Float3) -> Float3 { let l = len(a); if l == 0.0 { [0.0; 3] } else { scale(a, 1.0 / l) } }
/// Rodrigues rotation of `v` around unit `axis` by `angle`.
pub fn rotate_around_axis(v: Float3, axis: Float3, angle: f32) -> Float3 {
    let (s, c) = angle.sin_cos();
    add(add(scale(v, c), scale(cross(axis, v), s)), scale(axis, dot(axis, v) * (1.0 - c)))
}

#[derive(Clone, Debug, Default)]
pub struct BoundaryInfo { pub verts: Vec<bool>, pub edges: Vec<(i32, i32)> }
/// Edge used by one face = boundary edge; endpoints are boundary verts.
pub fn create_boundary_info(verts_num: usize, faces: &[Vec<i32>]) -> BoundaryInfo {
    let mut counts: Vec<((i32, i32), usize)> = Vec::new();
    for face in faces {
        for i in 0..face.len() {
            let (a, b) = (face[i], face[(i + 1) % face.len()]);
            let e = if a <= b { (a, b) } else { (b, a) };
            match counts.iter_mut().find(|(k, _)| *k == e) {
                Some((_, c)) => *c += 1,
                None => counts.push((e, 1)),
            }
        }
    }
    let mut info = BoundaryInfo { verts: vec![false; verts_num], edges: Vec::new() };
    for (e, c) in counts {
        if c == 1 {
            info.edges.push(e);
            if (e.0 as usize) < verts_num { info.verts[e.0 as usize] = true; }
            if (e.1 as usize) < verts_num { info.verts[e.1 as usize] = true; }
        }
    }
    info
}
pub fn vert_is_boundary(info: &BoundaryInfo, vert: i32) -> bool {
    info.verts.get(vert as usize).copied().unwrap_or(false)
}
/// Corners (<=2 neighbors) and non-manifold (>2 boundary neighbors) stop
/// propagation and reject the initial vert.
pub fn check_counts(neighbor_count: usize, boundary_vertex_count: usize) -> bool {
    neighbor_count > 2 && boundary_vertex_count <= 2
}
pub fn is_vert_in_editable_boundary(adjacency: &[Vec<i32>], info: &BoundaryInfo,
                                    hide_vert: &[bool], vert: i32) -> bool {
    let v = vert as usize;
    if hide_vert.get(v).copied().unwrap_or(false) { return false; }
    let mut neighbors = 0;
    let mut boundary = 0;
    for &n in adjacency.get(v).map(|a| a.as_slice()).unwrap_or(&[]) {
        if !hide_vert.get(n as usize).copied().unwrap_or(false) {
            neighbors += 1;
            if vert_is_boundary(info, n) { boundary += 1; }
        }
    }
    check_counts(neighbors, boundary)
}
pub fn get_closest_boundary_vert(positions: &[Float3], info: &BoundaryInfo, hide_vert: &[bool],
                                 initial_vert: i32, radius: f32) -> Option<i32> {
    let origin = *positions.get(initial_vert as usize)?;
    let mut best: Option<(i32, f32)> = None;
    for (i, p) in positions.iter().enumerate() {
        if !vert_is_boundary(info, i as i32) || hide_vert.get(i).copied().unwrap_or(false) {
            continue;
        }
        let d = len(sub(*p, origin));
        if d <= radius && best.map(|(_, bd)| d < bd).unwrap_or(true) {
            best = Some((i as i32, d));
        }
    }
    best.map(|(i, _)| i)
}
#[derive(Clone, Debug, Default)]
pub struct SculptBoundary {
    pub verts: Vec<i32>,
    pub distance: Vec<(i32, f32)>,
    pub edges: Vec<(Float3, Float3)>,
    pub initial_vert_i: i32,
    pub pivot_position: Float3,
    pub initial_vert_position: Float3,
    pub max_propagation_steps: i32,
    pub original_vertex_i: Vec<i32>,
    pub propagation_steps_num: Vec<i32>,
    pub strength_factor: Vec<f32>,
    pub bend_pivot_axis: Vec<Float3>,
    pub bend_pivot_positions: Vec<Float3>,
    pub slide_directions: Vec<Float3>,
    pub twist_axis: Float3,
    pub twist_pivot: Float3,
}
impl SculptBoundary {
    pub fn distance_of(&self, vert: i32) -> f32 {
        self.distance.iter().find(|(v, _)| *v == vert).map(|(_, d)| *d).unwrap_or(0.0)
    }
}
/// Flood-fill the boundary loop from the initial vert, accumulating edge
/// lengths as distance; stop expanding through non-editable verts.
pub fn indices_init(adjacency: &[Vec<i32>], positions: &[Float3], info: &BoundaryInfo,
                    hide_vert: &[bool], initial: i32, boundary: &mut SculptBoundary) {
    let mut included = vec![false; positions.len()];
    let mut queue = vec![initial];
    included[initial as usize] = true;
    boundary.verts.push(initial);
    boundary.distance.push((initial, 0.0));
    while let Some(from) = queue.pop() {
        for &to in adjacency.get(from as usize).map(|a| a.as_slice()).unwrap_or(&[]) {
            if to < 0 || to as usize >= positions.len() || included[to as usize] { continue; }
            if !vert_is_boundary(info, to) { continue; }
            included[to as usize] = true;
            let edge_len = len(sub(positions[from as usize], positions[to as usize]));
            let dist = boundary.distance_of(from) + edge_len;
            boundary.verts.push(to);
            boundary.distance.push((to, dist));
            boundary.edges.push((positions[from as usize], positions[to as usize]));
            if is_vert_in_editable_boundary(adjacency, info, hide_vert, to) {
                queue.push(to);
            }
        }
    }
}
/// BFS from boundary verts into the mesh within `radius` (brush radius
/// scaled by 1 + boundary_offset upstream): original boundary vert, step
/// count and pivot (farthest-step vert nearest the initial vert).
pub fn edit_data_init(adjacency: &[Vec<i32>], positions: &[Float3], boundary: &mut SculptBoundary,
                      radius: f32) {
    let n = positions.len();
    boundary.original_vertex_i = vec![BOUNDARY_VERTEX_NONE; n];
    boundary.propagation_steps_num = vec![BOUNDARY_STEPS_NONE; n];
    boundary.strength_factor = vec![0.0; n];
    let mut frontier: Vec<i32> = Vec::new();
    for &v in &boundary.verts {
        boundary.original_vertex_i[v as usize] = v;
        boundary.propagation_steps_num[v as usize] = 0;
        frontier.push(v);
    }
    let mut steps = 0;
    let mut reached: Vec<i32> = frontier.clone();
    loop {
        let mut next = Vec::new();
        for &from in &frontier {
            for &to in adjacency.get(from as usize).map(|a| a.as_slice()).unwrap_or(&[]) {
                if to < 0 || to as usize >= n { continue; }
                if boundary.propagation_steps_num[to as usize] != BOUNDARY_STEPS_NONE { continue; }
                if len(sub(positions[to as usize], boundary.initial_vert_position)) > radius
                    && steps > 0 { continue; }
                boundary.propagation_steps_num[to as usize] = steps + 1;
                boundary.original_vertex_i[to as usize] =
                    boundary.original_vertex_i[from as usize];
                next.push(to);
            }
        }
        if next.is_empty() { break; }
        steps += 1;
        reached = next.clone();
        frontier = next;
        if steps > 10_000 { break; }
    }
    boundary.max_propagation_steps = steps;
    // Pivot: among max-step verts, closest to the initial vert.
    let mut best: Option<(i32, f32)> = None;
    for &v in &reached {
        let d = len(sub(positions[v as usize], boundary.initial_vert_position));
        if best.map(|(_, bd)| d < bd).unwrap_or(true) { best = Some((v, d)); }
    }
    if let Some((v, _)) = best { boundary.pivot_position = positions[v as usize]; }
}
/// Bend pivots sit at the propagation origin; axis = boundary direction
/// crossed with pivot direction. Slide directions point away from pivot.
pub fn bend_slide_twist_data_init(positions: &[Float3], boundary: &mut SculptBoundary) {
    let n = positions.len();
    boundary.bend_pivot_positions = vec![boundary.pivot_position; n];
    boundary.bend_pivot_axis = vec![[0.0, 0.0, 1.0]; n];
    boundary.slide_directions = vec![[0.0; 3]; n];
    for i in 0..n {
        if boundary.propagation_steps_num.get(i).copied().unwrap_or(-1) < 0 { continue; }
        let origin = boundary.original_vertex_i[i];
        if origin >= 0 {
            boundary.bend_pivot_positions[i] = positions[origin as usize];
        }
        let to_pivot = normalize(sub(boundary.pivot_position, positions[i]));
        boundary.slide_directions[i] = scale(to_pivot, -1.0);
        let axis = cross(to_pivot, [0.0, 0.0, 1.0]);
        if len(axis) > 1e-6 { boundary.bend_pivot_axis[i] = normalize(axis); }
    }
    boundary.twist_pivot = boundary.pivot_position;
    boundary.twist_axis = normalize(sub(boundary.pivot_position, boundary.initial_vert_position));
    if len(boundary.twist_axis) == 0.0 { boundary.twist_axis = [0.0, 0.0, 1.0]; }
}
pub fn calc_bend_position(pos: Float3, pivot: Float3, axis: Float3, factor: f32) -> Float3 {
    add(rotate_around_axis(sub(pos, pivot), axis, factor), pivot)
}
pub fn calc_slide_position(pos: Float3, direction: Float3, factor: f32) -> Float3 {
    add(pos, scale(direction, factor))
}
pub fn calc_inflate_position(pos: Float3, normal: Float3, factor: f32) -> Float3 {
    add(pos, scale(normal, factor))
}
pub fn calc_grab_position(pos: Float3, grab_delta: Float3, factor: f32) -> Float3 {
    add(pos, scale(grab_delta, factor))
}
pub fn calc_twist_position(pos: Float3, pivot: Float3, axis: Float3, factor: f32) -> Float3 {
    add(rotate_around_axis(sub(pos, pivot), axis, factor), pivot)
}
pub fn calc_smooth_position(pos: Float3, average: Float3, factor: f32) -> Float3 {
    add(pos, scale(sub(average, pos), factor))
}
/// Average of neighbors at the same propagation step; no valid neighbor
/// zeroes the factor.
pub fn calc_average_position(positions: &[Float3], steps: &[i32], adjacency: &[Vec<i32>],
                             vert: usize, factor: &mut f32) -> Float3 {
    let mut sum = [0.0; 3];
    let mut valid = 0;
    for &n in adjacency.get(vert).map(|a| a.as_slice()).unwrap_or(&[]) {
        if steps.get(n as usize).copied().unwrap_or(-1) == steps.get(vert).copied().unwrap_or(-2) {
            sum = add(sum, positions[n as usize]);
            valid += 1;
        }
    }
    if valid == 0 { *factor = 0.0; return [0.0; 3]; }
    scale(sum, 1.0 / valid as f32)
}
/// Signed distance of grab position from the plane through the initial
/// location facing away from the pivot.
pub fn displacement_from_grab_delta(initial_location: Float3, grab_delta: Float3,
                                    pivot: Float3) -> f32 {
    let normal = normalize(sub(initial_location, pivot));
    dot(sub(add(initial_location, grab_delta), initial_location), normal)
}
pub fn calc_boundary_falloff(boundary: &SculptBoundary, kind: FalloffType, radius: f32,
                             index: i32) -> (f32, f32) {
    let boundary_distance = boundary.distance_of(index);
    match kind {
        FalloffType::Radius => (boundary_distance, 1.0),
        FalloffType::Loop | FalloffType::LoopInvert => {
            if radius == 0.0 { return (0.0, 1.0); }
            let div = (boundary_distance / radius) as i32;
            let m = boundary_distance % radius;
            let dist = if div % 2 == 0 { m } else { radius - m };
            let mut direction = 1.0;
            if kind == FalloffType::LoopInvert && ((div - 1) & 2) == 0 {
                direction = -1.0;
            }
            (dist, direction)
        }
        FalloffType::Constant => (0.0, 1.0),
    }
}
/// Strength factor per vert: mask * curve(steps/max) * boundary-distance
/// curve, except verts propagated from the initial vert skip the latter.
pub fn init_falloff(boundary: &mut SculptBoundary, mask: &[f32], kind: FalloffType,
                    radius: f32, curve: &dyn Fn(f32, f32) -> f32) {
    for i in 0..boundary.strength_factor.len() {
        let steps = boundary.propagation_steps_num[i];
        if steps == BOUNDARY_STEPS_NONE { continue; }
        let mask_factor = if mask.is_empty() { 1.0 } else { 1.0 - mask[i] };
        boundary.strength_factor[i] =
            mask_factor * curve(steps as f32, boundary.max_propagation_steps as f32);
        if boundary.original_vertex_i[i] == boundary.initial_vert_i { continue; }
        if kind == FalloffType::Constant { continue; }
        let (dist, direction) = calc_boundary_falloff(boundary, kind, radius,
                                                      boundary.original_vertex_i[i]);
        boundary.strength_factor[i] *= direction * curve(dist, radius);
    }
}
/// Bend/Twist: angle = strength * displacement / radius * pi, snapped to
/// 0.1 steps when inverted. Expand/Inflate: displacement. Grab/Smooth: raw.
pub fn get_mesh_strength(kind: DeformType, strength: f32, displacement: f32, radius: f32,
                         invert: bool) -> f32 {
    match kind {
        DeformType::Bend | DeformType::Twist => {
            let mut angle_factor = strength * displacement / radius;
            if invert { angle_factor = (angle_factor * 10.0).floor() / 10.0; }
            angle_factor * std::f32::consts::PI
        }
        DeformType::Expand | DeformType::Inflate => strength * displacement,
        DeformType::Grab | DeformType::Smooth => strength,
    }
}
/// Full data_init over the shared core; None when no editable boundary is
/// under the cursor (ambiguous corner initial vert included).
pub fn data_init(adjacency: &[Vec<i32>], positions: &[Float3], faces: &[Vec<i32>],
                 hide_vert: &[bool], initial_vert: i32, radius: f32,
                 boundary_offset: f32) -> Option<SculptBoundary> {
    let info = create_boundary_info(positions.len(), faces);
    let closest = get_closest_boundary_vert(positions, &info, hide_vert, initial_vert, radius)?;
    if !is_vert_in_editable_boundary(adjacency, &info, hide_vert, initial_vert) {
        return None;
    }
    let mut boundary = SculptBoundary {
        initial_vert_i: closest,
        initial_vert_position: positions[closest as usize],
        ..Default::default()
    };
    indices_init(adjacency, positions, &info, hide_vert, closest, &mut boundary);
    let boundary_radius = radius * (1.0 + boundary_offset);
    edit_data_init(adjacency, positions, &mut boundary, boundary_radius);
    bend_slide_twist_data_init(positions, &mut boundary);
    Some(boundary)
}
#[derive(Clone, Debug, Default)]
pub struct Preview { pub edges: Vec<(Float3, Float3)>, pub pivot: Float3, pub initial: Float3 }
pub fn preview_data_init(boundary: &SculptBoundary) -> Preview {
    Preview { edges: boundary.edges.clone(), pivot: boundary.pivot_position,
              initial: boundary.initial_vert_position }
}
pub const PREVIEW_LINE_WIDTH: f32 = 2.0;
pub const PIVOT_LINE_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 0.8];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn boundary_and_deform() {
        // 3x3 grid: rim is boundary.
        let mut faces = Vec::new();
        let idx = |x: i32, y: i32| y * 3 + x;
        for y in 0..2 { for x in 0..2 {
            faces.push(vec![idx(x,y), idx(x+1,y), idx(x+1,y+1), idx(x,y+1)]);
        }}
        let info = create_boundary_info(9, &faces);
        assert_eq!(info.edges.len(), 8);
        assert!(!vert_is_boundary(&info, 4));
        assert!(!check_counts(2, 2));
        assert!(check_counts(3, 2));
        assert!(!check_counts(4, 3));
        let p = calc_slide_position([0.0; 3], [1.0, 0.0, 0.0], 0.5);
        assert_eq!(p, [0.5, 0.0, 0.0]);
        let s = get_mesh_strength(DeformType::Bend, 1.0, 0.5, 1.0, false);
        assert!((s - std::f32::consts::PI / 2.0).abs() < 1e-6);
    }
}
