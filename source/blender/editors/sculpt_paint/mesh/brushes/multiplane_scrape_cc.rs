//! Multiplane scrape: two angled planes trimming an edge, dynamic or fixed angle.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/multiplane_scrape.cc";
pub const ORIGINAL_LINES: u32 = 824;
pub const STATUS: &str = "written-partial: PBVH mesh/grids/BMesh node traversal, brush factor/automasking/texture calculation, threading, clip/lock, bounds/undo tagging";

pub type Vec3 = [f32; 3];
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn length_squared(a: Vec3) -> f32 { dot(a, a) }
pub fn length(a: Vec3) -> f32 { length_squared(a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 {
    let l = length(a); if l > 0.0 { scale(a, 1.0/l) } else { [0.0; 3] }
}
pub fn is_zero(a: Vec3) -> bool { a == [0.0; 3] }
/// Rotate `v` around unit `axis` by `angle` radians (Rodrigues).
pub fn rotate_axis(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    add(add(scale(v, c), scale(cross(axis, v), s)),
        scale(axis, dot(axis, v) * (1.0 - c)))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PbvhKind { Mesh, Grids, BMesh }
#[derive(Clone, Debug, Default)]
pub struct LocalData {
    pub positions: Vec<Vec3>, pub local_positions: Vec<Vec3>,
    pub factors: Vec<f32>, pub distances: Vec<f32>, pub translations: Vec<Vec3>,
}
/// Apply translations scaled per-vertex by factors (clip/lock upstream).
pub fn apply_translations(positions: &mut [Vec3], translations: &[Vec3], factors: &[f32]) {
    for i in 0..positions.len().min(translations.len()) {
        let f = factors.get(i).copied().unwrap_or(1.0);
        positions[i] = add(positions[i], scale(translations[i], f));
    }
}
pub fn scale_factors(factors: &mut [f32], s: f32) { for f in factors { *f *= s; } }

#[derive(Clone, Copy, Debug, Default)]
pub struct ScrapeSampleData {
    pub area_cos: [Vec3; 2], pub area_nos: [Vec3; 2], pub area_count: [i32; 2],
}
impl ScrapeSampleData {
    pub fn has_samples(&self) -> bool {
        self.area_count[0] != 0 && self.area_count[1] != 0
    }
    pub fn sampled_centers(&self) -> [Vec3; 2] {
        [scale(self.area_cos[0], 1.0 / self.area_count[0].max(1) as f32),
         scale(self.area_cos[1], 1.0 / self.area_count[1].max(1) as f32)]
    }
    pub fn sampled_normals(&self) -> [Vec3; 2] {
        [normalize(scale(self.area_nos[0], 1.0 / self.area_count[0].max(1) as f32)),
         normalize(scale(self.area_nos[1], 1.0 / self.area_count[1].max(1) as f32))]
    }
}
pub fn join_samples(a: &ScrapeSampleData, b: &ScrapeSampleData) -> ScrapeSampleData {
    ScrapeSampleData {
        area_cos: [add(a.area_cos[0], b.area_cos[0]), add(a.area_cos[1], b.area_cos[1])],
        area_nos: [add(a.area_nos[0], b.area_nos[0]), add(a.area_nos[1], b.area_nos[1])],
        area_count: [a.area_count[0] + b.area_count[0],
                     a.area_count[1] + b.area_count[1]],
    }
}
pub type Plane = [f32; 4];
pub fn plane_from_point_normal(point: Vec3, normal: Vec3) -> Plane {
    [normal[0], normal[1], normal[2], -dot(normal, point)]
}
pub fn plane_side(plane: Plane, p: Vec3) -> f32 {
    plane[0]*p[0] + plane[1]*p[1] + plane[2]*p[2] + plane[3]
}
/// Plane index from local x sign: x <= 0 selects plane 1 (bool as index).
pub fn plane_index(local_pos: Vec3) -> usize { if local_pos[0] <= 0.0 { 1 } else { 0 } }
/// Zero factors for vertices already on the kept side of their scrape plane.
pub fn filter_plane_side_factors(positions: &[Vec3], local_positions: &[Vec3],
                                 scrape_planes: &[Plane; 2], factors: &mut [f32]) {
    for i in 0..factors.len() {
        let idx = plane_index(local_positions[i]);
        if plane_side(scrape_planes[idx], positions[i]) <= 0.0 { factors[i] = 0.0; }
    }
}
/// Distances with local Y doubled (non-round tip, avoids curved-stroke artifacts).
pub fn calc_distances(local_positions: &[Vec3]) -> Vec<f32> {
    local_positions.iter().map(|p| length([p[0], p[1] * 2.0, p[2]])).collect()
}
/// Translation to the closest point on the vertex's scrape plane.
pub fn calc_translations(positions: &[Vec3], local_positions: &[Vec3],
                         scrape_planes: &[Plane; 2]) -> Vec<Vec3> {
    positions.iter().enumerate().map(|(i, &p)| {
        let plane = scrape_planes[plane_index(local_positions[i])];
        let n = [plane[0], plane[1], plane[2]];
        scale(n, -plane_side(plane, p))
    }).collect()
}
/// Accumulate per-side samples; normals weighted by factor, centers raw.
pub fn accumulate_samples(positions: &[Vec3], local_positions: &[Vec3],
    normals: &[Vec3], factors: &[f32], sample: &mut ScrapeSampleData) {
    for i in 0..positions.len() {
        if factors.get(i).copied().unwrap_or(0.0) <= 0.0 { continue; }
        let idx = plane_index(local_positions[i]);
        sample.area_nos[idx] = add(sample.area_nos[idx], scale(normals[i], factors[i]));
        sample.area_cos[idx] = add(sample.area_cos[idx], positions[i]);
        sample.area_count[idx] += 1;
    }
}
pub fn angle_between(a: Vec3, b: Vec3) -> f32 {
    dot(normalize(a), normalize(b)).clamp(-1.0, 1.0).acos()
}
/// Dynamic angle (degrees): sampled normal angle + brush angle * pressure,
/// negated on concave edges (dot(area_normal, location-mid) < 0), zeroed when
/// flipped; interpolated toward the previous angle with factor 0.2
/// (interpolate(new, old, 0.2) upstream = old*0.2 + new*0.8).
pub fn dynamic_angle(sample: &ScrapeSampleData, area_normal: Vec3, location: Vec3,
    brush_angle_deg: f32, pressure: f32, flip: bool, previous_deg: f32) -> f32 {
    let centers = sample.sampled_centers();
    let mid = scale(add(centers[0], centers[1]), 0.5);
    let normals = sample.sampled_normals();
    let mut sampled = angle_between(normals[0], normals[1])
        + brush_angle_deg.to_radians() * pressure;
    if dot(area_normal, sub(location, mid)) < 0.0 { sampled = -sampled; }
    if flip { sampled = 0.0; }
    sampled.to_degrees() * 0.8 + previous_deg * 0.2
}
/// Standard mode: fixed brush angle, negated when flipped.
pub fn standard_angle(brush_angle_deg: f32, flip: bool) -> f32 {
    if flip { -brush_angle_deg } else { brush_angle_deg }
}
/// Left/right scrape planes: area normal rotated about the stroke Y axis by
/// -/+ half the scrape angle (in brush-local space upstream; axes given here
/// in object space), through the area position. Index 0 = +half, 1 = -half.
pub fn scrape_planes(area_position: Vec3, area_normal: Vec3, y_axis: Vec3,
                     angle_deg: f32) -> [Plane; 2] {
    let half = (angle_deg * 0.5).to_radians();
    let n0 = normalize(rotate_axis(area_normal, normalize(y_axis), half));
    let n1 = normalize(rotate_axis(area_normal, normalize(y_axis), -half));
    [plane_from_point_normal(area_position, n0),
     plane_from_point_normal(area_position, n1)]
}
pub fn calc_node(positions: &mut [Vec3], local_positions: &[Vec3],
                 planes: &[Plane; 2], strength: f32, factors: &[f32]) {
    let mut fs = factors.to_vec();
    filter_plane_side_factors(positions, local_positions, planes, &mut fs);
    let translations = calc_translations(positions, local_positions, planes);
    let scaled: Vec<f32> = fs.iter().map(|f| f * strength).collect();
    apply_translations(positions, &translations, &scaled);
}
pub fn calc_faces(p:&mut[Vec3],l:&[Vec3],pl:&[Plane;2],s:f32,f:&[f32]){calc_node(p,l,pl,s,f);}
pub fn calc_grids(p:&mut[Vec3],l:&[Vec3],pl:&[Plane;2],s:f32,f:&[f32]){calc_node(p,l,pl,s,f);}
pub fn calc_bmesh(p:&mut[Vec3],l:&[Vec3],pl:&[Plane;2],s:f32,f:&[f32]){calc_node(p,l,pl,s,f);}
/// Preview geometry (local space): offset = radius*0.25 along Y; endpoints
/// p = (0,0,radius) rotated about Y by +/-(angle+180)/2 degrees; invert
/// negates the angle. Returns (p_right, p_left, offset); line/triangle
/// emission and the 0.1-alpha fill are GPU-side upstream.
pub fn preview_points(radius: f32, angle_deg: f32, invert: bool) -> (Vec3, Vec3, f32) {
    let angle = if invert { -angle_deg } else { angle_deg };
    let p = [0.0, 0.0, radius];
    let y = [0.0, 1.0, 0.0];
    let p_r = rotate_axis(p, y, ((angle + 180.0) * 0.5).to_radians());
    let p_l = rotate_axis(p, y, (-(angle + 180.0) * 0.5).to_radians());
    (p_r, p_l, radius * 0.25)
}
/// strength = |bstrength|; first dab and zero grab delta cancel upstream.
pub fn do_multiplane_scrape_brush(nodes: &mut [Vec<Vec3>],
    node_local: &[Vec<Vec3>], node_factors: &[Vec<f32>],
    area_position: Vec3, area_normal: Vec3, y_axis: Vec3,
    angle_deg: f32, bstrength: f32) {
    let planes = scrape_planes(area_position, area_normal, y_axis, angle_deg);
    let strength = bstrength.abs();
    for (i, node) in nodes.iter_mut().enumerate() {
        let l: &[Vec3] = node_local.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        calc_node(node, l, &planes, strength, f);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn distances_double_y() {
        assert_eq!(calc_distances(&[[0.0,0.5,0.0]]), vec![1.0]); }
    #[test] fn side_filter() {
        let planes = [plane_from_point_normal([0.0;3],[0.0,0.0,1.0]); 2];
        let mut f = vec![1.0, 1.0];
        filter_plane_side_factors(&[[0.0,0.0,1.0],[0.0,0.0,-1.0]],
            &[[1.0,0.0,0.0],[1.0,0.0,0.0]], &planes, &mut f);
        assert_eq!(f, vec![1.0, 0.0]); }
    #[test] fn standard_flip() { assert_eq!(standard_angle(30.0, true), -30.0); }
    #[test] fn preview_offset() {
        let (_, _, off) = preview_points(2.0, 0.0, false);
        assert_eq!(off, 0.5); }
}
