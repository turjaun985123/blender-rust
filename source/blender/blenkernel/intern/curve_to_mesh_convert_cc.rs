//! Curve-to-mesh sweep / wire conversion (self-contained Rust port).
//! Omissions (written-partial): AttributeAccessor/AttributeFilter plumbing,
//! implicit-sharing fast paths, parallel threading, evaluated-curve caches
//! (inputs are already-evaluated point lists), material/UV special cases.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curve_to_mesh_convert.cc";
pub const ORIGINAL_LINES: u32 = 1098;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0], self.0[1]+o.0[1], self.0[2]+o.0[2]]) }
    pub fn sub(self, o: Self) -> Self { Self([self.0[0]-o.0[0], self.0[1]-o.0[1], self.0[2]-o.0[2]]) }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2] }
    pub fn cross(self, o: Self) -> Self { Self([
        self.0[1]*o.0[2]-self.0[2]*o.0[1],
        self.0[2]*o.0[0]-self.0[0]*o.0[2],
        self.0[0]*o.0[1]-self.0[1]*o.0[0]]) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self { let l=self.len(); if l>1e-12 {self.scale(1.0/l)} else {Self::default()} }
    pub fn normalize_len(self) -> (Self, f32) { let l=self.len(); if l>1e-12 {(self.scale(1.0/l),l)} else {(Self::default(),l)} }
}

#[derive(Clone, Debug, Default)]
pub struct EvaluatedCurve {
    pub positions: Vec<Vec3>,
    pub tangents: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub radii: Vec<f32>,
    pub cyclic: bool,
    pub handle_types: Vec<(i8, i8)>,
    pub control_offsets: Vec<usize>,
}
impl EvaluatedCurve {
    pub fn new(positions: Vec<Vec3>, cyclic: bool) -> Self { Self { positions, cyclic, ..Default::default() } }
    fn tangent_at(&self, i: usize) -> Vec3 {
        if let Some(t) = self.tangents.get(i) { if t.len() > 1e-12 { return t.normalized(); } }
        let n = self.positions.len();
        if n < 2 { return Vec3::new(1.0,0.0,0.0); }
        let prev = if i==0 { if self.cyclic {self.positions[n-1]} else {self.positions[0]} } else {self.positions[i-1]};
        let next = if i+1>=n { if self.cyclic {self.positions[0]} else {self.positions[n-1]} } else {self.positions[i+1]};
        let d = next.sub(prev);
        if d.len() > 1e-12 { d.normalized() } else { Vec3::new(1.0,0.0,0.0) }
    }
    fn normal_at(&self, i: usize, tangent: Vec3) -> Vec3 {
        if let Some(n) = self.normals.get(i) { if n.len() > 1e-12 { return n.normalized(); } }
        let axes=[Vec3::new(0.0,0.0,1.0),Vec3::new(0.0,1.0,0.0),Vec3::new(1.0,0.0,0.0)];
        let a = axes.iter().copied().min_by(|a,b| a.dot(tangent).abs().partial_cmp(&b.dot(tangent).abs()).unwrap()).unwrap();
        a.sub(tangent.scale(a.dot(tangent))).normalized()
    }
    fn radius_at(&self, i: usize) -> f32 { self.radii.get(i).copied().unwrap_or(1.0) }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[usize; 2]>,
    pub corner_verts: Vec<usize>,
    pub corner_edges: Vec<usize>,
    pub face_offsets: Vec<usize>,
    pub sharp_edges: Vec<bool>,
}
impl Mesh {
    pub fn faces_num(&self) -> usize { self.face_offsets.len().saturating_sub(1) }
    pub fn face(&self, i: usize) -> &[usize] { &self.corner_verts[self.face_offsets[i]..self.face_offsets[i+1]] }
}

pub fn segments_num(points: usize, cyclic: bool) -> usize {
    if points == 0 { 0 } else if cyclic { points } else { points - 1 }
}
pub fn segments_num_no_duplicate_edge(points: usize, cyclic: bool) -> usize {
    if points == 0 { 0 } else if points <= 2 { segments_num(points, false) } else { segments_num(points, cyclic) }
}
pub fn has_caps(main_cyclic: bool, profile_cyclic: bool, profile_segments: usize) -> bool {
    !main_cyclic && profile_cyclic && profile_segments > 2
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResultOffsets { pub vert: usize, pub edge: usize, pub face: usize, pub corner: usize }
pub fn combination_counts(main_points: usize, main_cyclic: bool, profile_points: usize,
                          profile_cyclic: bool, fill_caps: bool) -> ResultOffsets {
    let main_seg = segments_num_no_duplicate_edge(main_points, main_cyclic);
    let prof_seg = segments_num(profile_points, profile_cyclic);
    let vert = main_points * profile_points;
    if profile_points <= 1 { return ResultOffsets { vert, edge: main_seg, face: 0, corner: 0 }; }
    let edge = profile_points * main_seg + main_points * prof_seg;
    let caps = fill_caps && has_caps(main_cyclic, profile_cyclic, prof_seg);
    ResultOffsets { vert, edge,
        face: main_seg*prof_seg + if caps {2} else {0},
        corner: main_seg*prof_seg*4 + if caps {2*prof_seg} else {0} }
}
pub fn offsets_contain_single_point(offsets: &[usize]) -> bool {
    offsets.windows(2).any(|w| w[1] - w[0] == 1)
}

#[derive(Clone, Copy, Debug)]
pub struct Frame { pub x: Vec3, pub y: Vec3, pub z: Vec3, pub origin: Vec3 }
impl Frame {
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        self.origin.add(self.x.scale(p.0[0])).add(self.y.scale(p.0[1])).add(self.z.scale(p.0[2]))
    }
}
pub fn build_point_matrix(location: Vec3, tangent: Vec3, normal: Vec3) -> Frame {
    Frame { x: tangent, y: normal.cross(tangent).normalized(), z: normal, origin: location }
}
pub fn build_point_matrix_miter_scale(prev: Vec3, location: Vec3, next: Vec3,
                                      tangent: Vec3, normal: Vec3, miter_scale_limit: f32) -> Frame {
    let (dir_in, len_in) = location.sub(prev).normalize_len();
    let (dir_out, len_out) = next.sub(location).normalize_len();
    if len_in < 1e-10 || len_out < 1e-10 { return build_point_matrix(location, tangent, normal); }
    let cos_turn = dir_in.dot(dir_out).clamp(-1.0, 1.0);
    if cos_turn >= 1.0 || cos_turn == -1.0 { return build_point_matrix(location, tangent, normal); }
    let half_cos = ((1.0 + cos_turn) * 0.5).sqrt().max(1e-6);
    let mut scale = 1.0 / half_cos;
    if miter_scale_limit > 0.0 { scale = scale.min(miter_scale_limit); }
    let mut f = build_point_matrix(location, tangent, normal);
    f.y = f.y.scale(scale); f.z = f.z.scale(scale); f
}
fn frame_for(curve: &EvaluatedCurve, i: usize, use_miter: bool, limit: f32) -> Frame {
    let t = curve.tangent_at(i); let n = curve.normal_at(i, t);
    let pos = curve.positions[i]; let r = curve.radius_at(i);
    let mut f = if use_miter && curve.positions.len() > 2 {
        let len = curve.positions.len();
        let prev = if i==0 { if curve.cyclic {curve.positions[len-1]} else {pos} } else {curve.positions[i-1]};
        let next = if i+1>=len { if curve.cyclic {curve.positions[0]} else {pos} } else {curve.positions[i+1]};
        build_point_matrix_miter_scale(prev, pos, next, t, n, limit)
    } else { build_point_matrix(pos, t, n) };
    f.y = f.y.scale(r); f.z = f.z.scale(r); f
}

#[allow(clippy::too_many_arguments)]
pub fn fill_mesh_topology(vert_offset: usize, edge_offset: usize, main_points: usize,
                          profile_points: usize, main_cyclic: bool, profile_cyclic: bool,
                          fill_caps: bool, edges: &mut [[usize;2]],
                          corner_verts: &mut Vec<usize>, corner_edges: &mut Vec<usize>,
                          face_offsets: &mut Vec<usize>) {
    let main_seg = segments_num_no_duplicate_edge(main_points, main_cyclic);
    let prof_seg = segments_num(profile_points, profile_cyclic);
    if profile_points == 1 {
        for i in 0..main_points.saturating_sub(1) { edges[edge_offset+i] = [vert_offset+i, vert_offset+i+1]; }
        if main_cyclic && main_seg > 2 { edges[edge_offset+main_seg-1] = [vert_offset+main_points-1, vert_offset]; }
        return;
    }
    let main_edges_start = edge_offset;
    for ip in 0..profile_points { for ir in 0..main_seg {
        let next_ring = if ir+1 >= main_points { 0 } else { ir+1 };
        edges[main_edges_start + ip*main_seg + ir] =
            [vert_offset + profile_points*ir + ip, vert_offset + profile_points*next_ring + ip];
    }}
    let prof_edges_start = main_edges_start + profile_points*main_seg;
    for ir in 0..main_points { for ip in 0..prof_seg {
        let next_p = if ip+1 >= profile_points { 0 } else { ip+1 };
        edges[prof_edges_start + ir*prof_seg + ip] =
            [vert_offset + profile_points*ir + ip, vert_offset + profile_points*ir + next_p];
    }}
    for ir in 0..main_seg {
        let next_ring = if ir+1 >= main_points { 0 } else { ir+1 };
        for ip in 0..prof_seg {
            let next_p = if ip+1 >= profile_points { 0 } else { ip+1 };
            face_offsets.push(corner_verts.len());
            let ring = vert_offset + profile_points*ir;
            let nring = vert_offset + profile_points*next_ring;
            corner_verts.extend_from_slice(&[ring+ip, ring+next_p, nring+next_p, nring+ip]);
            corner_edges.extend_from_slice(&[
                prof_edges_start + ir*prof_seg + ip,
                main_edges_start + main_seg*next_p + ir,
                prof_edges_start + next_ring*prof_seg + ip,
                main_edges_start + main_seg*ip + ir]);
        }
    }
    if fill_caps && has_caps(main_cyclic, profile_cyclic, prof_seg) {
        face_offsets.push(corner_verts.len());
        for i in 0..prof_seg {
            let inv = prof_seg - i - 1;
            corner_verts.push(vert_offset + inv);
            corner_edges.push(prof_edges_start + if i+1==prof_seg { prof_seg-1 } else { inv-1 });
        }
        face_offsets.push(corner_verts.len());
        let last = main_points - 1;
        for i in 0..prof_seg {
            corner_verts.push(vert_offset + profile_points*last + i);
            corner_edges.push(prof_edges_start + prof_seg*last + i);
        }
    }
}

pub const HD_VECT: i8 = 1;
pub fn point_is_sharp(left: i8, right: i8) -> bool { left == HD_VECT || right == HD_VECT }
pub fn mark_bezier_vector_edges_sharp(profile_points: usize, main_segments: usize,
                                      control_offsets: &[usize], handle_types: &[(i8,i8)],
                                      sharp: &mut [bool]) {
    if handle_types.is_empty() || main_segments == 0 { return; }
    if let Some(&(l,r)) = handle_types.first() {
        if point_is_sharp(l,r) { for s in sharp.iter_mut().take(main_segments) { *s = true; } }
    }
    for i in 1..profile_points.min(handle_types.len()) {
        let (l,r) = handle_types[i];
        if point_is_sharp(l,r) {
            let start = main_segments * control_offsets.get(i).copied().unwrap_or(i);
            for s in sharp.iter_mut().skip(start).take(main_segments) { *s = true; }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SweepOptions { pub fill_caps: bool, pub scale: f32, pub miter_scale_limit: f32, pub use_miter: bool }
impl Default for SweepOptions {
    fn default() -> Self { Self { fill_caps: true, scale: 1.0, miter_scale_limit: 0.0, use_miter: false } }
}

pub fn curve_to_mesh_sweep(main: &[EvaluatedCurve], profile: &[EvaluatedCurve], opts: SweepOptions) -> Mesh {
    let mut mesh = Mesh::default();
    let mut total = ResultOffsets::default();
    for m in main { for p in profile {
        let c = combination_counts(m.positions.len(), m.cyclic, p.positions.len(), p.cyclic, opts.fill_caps);
        total.vert += c.vert; total.edge += c.edge; total.face += c.face; total.corner += c.corner;
    }}
    mesh.positions.reserve(total.vert);
    mesh.edges = vec![[0,0]; total.edge];
    mesh.sharp_edges = vec![false; total.edge];
    let (mut vert_off, mut edge_off) = (0usize, 0usize);
    for m in main { for p in profile {
        let counts = combination_counts(m.positions.len(), m.cyclic, p.positions.len(), p.cyclic, opts.fill_caps);
        for i in 0..m.positions.len() {
            let mut f = frame_for(m, i, opts.use_miter, opts.miter_scale_limit);
            f.y = f.y.scale(opts.scale); f.z = f.z.scale(opts.scale);
            for pp in &p.positions { mesh.positions.push(f.transform_point(*pp)); }
        }
        fill_mesh_topology(vert_off, edge_off, m.positions.len(), p.positions.len(),
                           m.cyclic, p.cyclic, opts.fill_caps, &mut mesh.edges,
                           &mut mesh.corner_verts, &mut mesh.corner_edges, &mut mesh.face_offsets);
        let main_seg = segments_num_no_duplicate_edge(m.positions.len(), m.cyclic);
        if !p.handle_types.is_empty() && p.positions.len() > 1 {
            let sharp_slice = &mut mesh.sharp_edges[edge_off..edge_off+counts.edge];
            mark_bezier_vector_edges_sharp(p.positions.len(), main_seg, &p.control_offsets,
                                           &p.handle_types, sharp_slice);
        }
        vert_off += counts.vert; edge_off += counts.edge;
    }}
    mesh.face_offsets.push(mesh.corner_verts.len());
    mesh
}

pub fn curve_to_wire_mesh(curves: &[EvaluatedCurve]) -> Mesh {
    let mut mesh = Mesh::default();
    for c in curves {
        let off = mesh.positions.len();
        mesh.positions.extend_from_slice(&c.positions);
        let seg = segments_num_no_duplicate_edge(c.positions.len(), c.cyclic);
        for i in 0..seg {
            let next = if i+1 >= c.positions.len() { 0 } else { i+1 };
            mesh.edges.push([off+i, off+next]);
        }
    }
    mesh.sharp_edges = vec![false; mesh.edges.len()];
    mesh.face_offsets.push(0);
    mesh
}

pub fn copy_main_point_data_to_mesh_verts<T: Clone>(src: &[T], profile_points: usize, dst: &mut [T]) {
    for (i, v) in src.iter().enumerate() { for j in 0..profile_points {
        if let Some(d) = dst.get_mut(i*profile_points+j) { *d = v.clone(); }
    }}
}
pub fn copy_main_point_data_to_mesh_edges<T: Clone>(src: &[T], main_cyclic: bool,
                                                    profile_points: usize, profile_segments: usize, dst: &mut [T]) {
    let main_seg = segments_num_no_duplicate_edge(src.len(), main_cyclic);
    let mut idx = 0;
    for _ in 0..profile_points { for i in 0..main_seg {
        if let Some(d)=dst.get_mut(idx) { *d = src[i].clone(); } idx+=1;
    }}
    for v in src { for _ in 0..profile_segments {
        if let Some(d)=dst.get_mut(idx) { *d = v.clone(); } idx+=1;
    }}
}
pub fn copy_main_point_data_to_mesh_faces<T: Clone>(src: &[T], main_cyclic: bool,
                                                    profile_segments: usize, fill_caps: bool,
                                                    profile_cyclic: bool, dst: &mut [T]) {
    let main_seg = segments_num_no_duplicate_edge(src.len(), main_cyclic);
    let mut idx = 0;
    for i in 0..main_seg { for _ in 0..profile_segments {
        if let Some(d)=dst.get_mut(idx) { *d=src[i].clone(); } idx+=1;
    }}
    if fill_caps && has_caps(main_cyclic, profile_cyclic, profile_segments) && !src.is_empty() {
        if let Some(d)=dst.get_mut(idx) { *d=src[0].clone(); } idx+=1;
        if let Some(d)=dst.get_mut(idx) { *d=src[src.len()-1].clone(); }
    }
}
pub fn copy_profile_point_data_to_mesh_verts<T: Clone>(src: &[T], main_points: usize, dst: &mut [T]) {
    for i in 0..main_points { for (j,v) in src.iter().enumerate() {
        if let Some(d)=dst.get_mut(i*src.len()+j) { *d=v.clone(); }
    }}
}
pub fn copy_profile_point_data_to_mesh_edges<T: Clone>(src: &[T], profile_cyclic: bool,
                                                       main_points: usize, main_segments: usize, dst: &mut [T]) {
    let prof_seg = segments_num(src.len(), profile_cyclic);
    let mut idx = 0;
    for v in src { for _ in 0..main_segments {
        if let Some(d)=dst.get_mut(idx) { *d=v.clone(); } idx+=1;
    }}
    for _ in 0..main_points { for i in 0..prof_seg {
        if let Some(d)=dst.get_mut(idx) { *d=src[i].clone(); } idx+=1;
    }}
}
pub fn copy_indices_to_offset_ranges<T: Clone>(src: &[T], offsets: &[usize], dst: &mut [T]) {
    for (i,v) in src.iter().enumerate() {
        if i+1 >= offsets.len() { break; }
        for d in dst.iter_mut().take(offsets[i+1]).skip(offsets[i]) { *d = v.clone(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn square_profile() -> EvaluatedCurve {
        EvaluatedCurve::new(vec![Vec3::new(0.,-1.,-1.),Vec3::new(0.,1.,-1.),
                                 Vec3::new(0.,1.,1.),Vec3::new(0.,-1.,1.)], true)
    }
    #[test]
    fn segments_and_caps_rules() {
        assert_eq!(segments_num_no_duplicate_edge(0,true),0);
        assert_eq!(segments_num_no_duplicate_edge(2,true),1);
        assert_eq!(segments_num_no_duplicate_edge(4,true),4);
        assert!(has_caps(false,true,4)); assert!(!has_caps(true,true,4)); assert!(!has_caps(false,true,2));
    }
    #[test]
    fn sweep_square_tube_with_caps() {
        let main = vec![EvaluatedCurve::new(vec![Vec3::new(0.,0.,0.),Vec3::new(1.,0.,0.),Vec3::new(2.,0.,0.)], false)];
        let mesh = curve_to_mesh_sweep(&main, &[square_profile()], SweepOptions::default());
        assert_eq!(mesh.positions.len(), 12);
        assert_eq!(mesh.faces_num(), 10);
        assert_eq!(mesh.face(8).len(), 4); assert_eq!(mesh.face(9).len(), 4);
        assert_eq!(mesh.edges.len(), 20);
        for e in &mesh.edges { assert!(e[0] < 12 && e[1] < 12 && e[0] != e[1]); }
    }
    #[test]
    fn sweep_single_point_profile_is_wire() {
        let main = vec![EvaluatedCurve::new(vec![Vec3::new(0.,0.,0.),Vec3::new(1.,0.,0.)], false)];
        let prof = vec![EvaluatedCurve::new(vec![Vec3::default()], false)];
        let mesh = curve_to_mesh_sweep(&main, &prof, SweepOptions::default());
        assert_eq!(mesh.edges, vec![[0,1]]); assert_eq!(mesh.faces_num(), 0);
    }
    #[test]
    fn wire_mesh_cyclic() {
        let c = EvaluatedCurve::new(vec![Vec3::default(),Vec3::new(1.,0.,0.),Vec3::new(1.,1.,0.)], true);
        let mesh = curve_to_wire_mesh(&[c]);
        assert_eq!(mesh.edges.len(), 3); assert_eq!(mesh.edges[2], [2,0]);
    }
    #[test]
    fn miter_scales_at_bend() {
        let f = build_point_matrix_miter_scale(Vec3::new(-1.,0.,0.), Vec3::default(),
            Vec3::new(0.,1.,0.), Vec3::new(0.,1.,0.), Vec3::new(0.,0.,1.), 0.0);
        assert!((f.z.len() - std::f32::consts::SQRT_2).abs() < 1e-5);
        let straight = build_point_matrix_miter_scale(Vec3::new(-1.,0.,0.), Vec3::default(),
            Vec3::new(1.,0.,0.), Vec3::new(1.,0.,0.), Vec3::new(0.,0.,1.), 0.0);
        assert!((straight.z.len()-1.0).abs() < 1e-6);
    }
    #[test]
    fn attribute_copy_helpers() {
        let mut dst = vec![0; 6];
        copy_main_point_data_to_mesh_verts(&[10,20], 3, &mut dst);
        assert_eq!(dst, vec![10,10,10,20,20,20]);
        let mut dst2 = vec![0; 6];
        copy_profile_point_data_to_mesh_verts(&[1,2,3], 2, &mut dst2);
        assert_eq!(dst2, vec![1,2,3,1,2,3]);
        let mut dst3 = vec![0; 5];
        copy_indices_to_offset_ranges(&[7,8], &[0,2,5], &mut dst3);
        assert_eq!(dst3, vec![7,7,8,8,8]);
    }
}
