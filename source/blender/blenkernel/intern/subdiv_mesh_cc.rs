//! Building a subdivided mesh from a subdiv descriptor: evaluating
//! boundary/inner/loose-edge vertices on the limit surface (plus
//! displacement), interpolating vertex/corner attributes bilinearly
//! inside coarse faces, and propagating origindex / deform weights /
//! UVs / orco.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_mesh.cc";
pub const ORIGINAL_LINES: u32 = 1294;
pub const STATUS: &str = "written-partial: OpenSubdiv evaluator and mesh-layout traversal injected as trait/data; generic attribute system reduced to typed f32/Float2/Float3/bool interpolation; CustomData layers reduced to plain vectors";

pub const ORIGINDEX_NONE: i32 = -1;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Float3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn normalized(self) -> Self {
        let l = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if l == 0.0 {
            Self::ZERO
        } else {
            self * (1.0 / l)
        }
    }
    pub fn lerp(self, o: Self, t: f32) -> Self {
        self * (1.0 - t) + o * t
    }
}
impl std::ops::Add for Float3 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl std::ops::Mul<f32> for Float3 {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct PtexCoord {
    pub ptex_face_index: i32,
    pub u: f32,
    pub v: f32,
}

pub fn quad_weights_from_uv(u: f32, v: f32) -> [f32; 4] {
    [(1.0 - u) * (1.0 - v), u * (1.0 - v), u * v, (1.0 - u) * v]
}
pub fn quad_weights_from_coords(coords: &[PtexCoord]) -> Vec<[f32; 4]> {
    coords.iter().map(|c| quad_weights_from_uv(c.u, c.v)).collect()
}

// --- Attribute mixing ---

pub trait Mix: Clone {
    fn center(src: &[Self], indices: &[usize]) -> Self;
    fn mid(a: &Self, b: &Self) -> Self;
    fn quad(w: [f32; 4], a: &Self, b: &Self, c: &Self, d: &Self) -> Self;
}
macro_rules! impl_mix_numeric {
    ($t:ty, $zero:expr, $scale:expr) => {
        impl Mix for $t {
            fn center(src: &[Self], indices: &[usize]) -> Self {
                let mut acc = $zero;
                for &i in indices {
                    acc = acc + src[i].clone();
                }
                ($scale)(acc, 1.0 / indices.len() as f32)
            }
            fn mid(a: &Self, b: &Self) -> Self {
                ($scale)(a.clone() + b.clone(), 0.5)
            }
            fn quad(w: [f32; 4], a: &Self, b: &Self, c: &Self, d: &Self) -> Self {
                ($scale)(a.clone(), w[0])
                    + ($scale)(b.clone(), w[1])
                    + ($scale)(c.clone(), w[2])
                    + ($scale)(d.clone(), w[3])
            }
        }
    };
}
impl_mix_numeric!(f32, 0.0f32, |v: f32, s: f32| v * s);
impl_mix_numeric!(Float3, Float3::ZERO, |v: Float3, s: f32| v * s);
impl std::ops::Add for Float2 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            x: self.x + o.x,
            y: self.y + o.y,
        }
    }
}
impl_mix_numeric!(Float2, Float2::default(), |v: Float2, s: f32| Float2 {
    x: v.x * s,
    y: v.y * s,
});
impl Mix for bool {
    fn center(src: &[Self], indices: &[usize]) -> Self {
        indices.iter().any(|&i| src[i])
    }
    fn mid(a: &Self, b: &Self) -> Self {
        *a || *b
    }
    fn quad(w: [f32; 4], a: &Self, b: &Self, c: &Self, d: &Self) -> Self {
        (*a && w[0] > 0.0) || (*b && w[1] > 0.0) || (*c && w[2] > 0.0) || (*d && w[3] > 0.0)
    }
}

/// Custom-normal mixing: same weights, renormalized.
pub struct NormalMixer;
impl NormalMixer {
    pub fn center(src: &[Float3], indices: &[usize]) -> Float3 {
        let mut acc = Float3::ZERO;
        for &i in indices {
            acc = acc + src[i];
        }
        acc.normalized()
    }
    pub fn mid(a: Float3, b: Float3) -> Float3 {
        a.lerp(b, 0.5).normalized()
    }
    pub fn quad(w: [f32; 4], a: Float3, b: Float3, c: Float3, d: Float3) -> Float3 {
        (a * w[0] + b * w[1] + c * w[2] + d * w[3]).normalized()
    }
}

// --- Element grouping ---

#[derive(Clone, Copy, Debug)]
pub struct ElementRange {
    pub coords: (usize, usize),   // start, count in coords array
    pub elements: (usize, usize), // start, count in destination
}

#[derive(Clone, Debug, Default)]
pub struct FaceElements {
    pub faces: Vec<usize>,
    pub offsets: Vec<usize>,
    pub ranges: Vec<ElementRange>,
}
impl FaceElements {
    pub fn new() -> Self {
        Self {
            faces: Vec::new(),
            offsets: vec![0],
            ranges: Vec::new(),
        }
    }
    pub fn add_range(&mut self, range: ElementRange) {
        self.ranges.push(range);
    }
    pub fn add_face(&mut self, face: usize) {
        if self.ranges.len() > *self.offsets.last().unwrap() {
            self.faces.push(face);
            self.offsets.push(self.ranges.len());
        }
    }
    fn ranges_for_group(&self, group: usize) -> &[ElementRange] {
        &self.ranges[self.offsets[group]..self.offsets[group + 1]]
    }
}

/// Bilinear interpolation inside coarse faces. Quads use their four
/// corners directly; n-gons use per-corner ptex quads of
/// (corner, next edge mid, centre, prev edge mid).
#[allow(clippy::too_many_arguments)]
pub fn interpolate_in_faces<T: Mix>(
    faces: &[(usize, usize)],
    face_ptex_offset: &[i32],
    src_index: impl Fn(usize) -> usize,
    groups: &FaceElements,
    coords: &[PtexCoord],
    weights: &[[f32; 4]],
    src: &[T],
    dst: &mut [T],
) {
    for (group, &face_index) in groups.faces.iter().enumerate() {
        let (start, n) = faces[face_index];
        let ranges = groups.ranges_for_group(group);
        if n == 4 {
            let v: Vec<&T> = (0..4).map(|i| &src[src_index(start + i)]).collect();
            for range in ranges {
                for i in 0..range.coords.1 {
                    dst[range.elements.0 + i] = T::quad(
                        weights[range.coords.0 + i],
                        v[0],
                        v[1],
                        v[2],
                        v[3],
                    );
                }
            }
            continue;
        }
        let indices: Vec<usize> = (0..n).map(|i| src_index(start + i)).collect();
        let center = T::center(src, &indices);
        let edge_mids: Vec<T> = (0..n)
            .map(|i| T::mid(&src[indices[i]], &src[indices[(i + 1) % n]]))
            .collect();
        for range in ranges {
            for i in 0..range.coords.1 {
                let coord = range.coords.0 + i;
                let corner =
                    (coords[coord].ptex_face_index - face_ptex_offset[face_index]) as usize;
                let prev = (corner + n - 1) % n;
                dst[range.elements.0 + i] = T::quad(
                    weights[coord],
                    &src[indices[corner]],
                    &edge_mids[corner],
                    &center,
                    &edge_mids[prev],
                );
            }
        }
    }
}

/// Deform weights for one vertex: (group index, weight) pairs.
pub type MDeformVert = Vec<(i32, f32)>;

pub fn mix_deform_verts(src: &[MDeformVert], indices: &[usize], weights: &[f32]) -> MDeformVert {
    let mut acc: Vec<(i32, f32)> = Vec::new();
    for (k, &idx) in indices.iter().enumerate() {
        for &(group, w) in &src[idx] {
            let weighted = w * weights[k];
            match acc.iter_mut().find(|(g, _)| *g == group) {
                Some(entry) => entry.1 += weighted,
                None => acc.push((group, weighted)),
            }
        }
    }
    acc.retain(|&(_, w)| w != 0.0);
    acc
}

#[allow(clippy::too_many_arguments)]
pub fn interpolate_dverts_in_faces(
    faces: &[(usize, usize)],
    corner_verts: &[i32],
    face_ptex_offset: &[i32],
    groups: &FaceElements,
    coords: &[PtexCoord],
    weights: &[[f32; 4]],
    src: &[MDeformVert],
    dst: &mut [MDeformVert],
) {
    for (group, &face_index) in groups.faces.iter().enumerate() {
        let (start, n) = faces[face_index];
        let face_verts: Vec<usize> = (0..n)
            .map(|i| corner_verts[start + i] as usize)
            .collect();
        let ranges = groups.ranges_for_group(group);
        if n == 4 {
            for range in ranges {
                for i in 0..range.coords.1 {
                    dst[range.elements.0 + i] = mix_deform_verts(
                        src,
                        &face_verts,
                        &weights[range.coords.0 + i],
                    );
                }
            }
            continue;
        }
        let center_weights = vec![1.0 / n as f32; n];
        let center = mix_deform_verts(src, &face_verts, &center_weights);
        let edge_mids: Vec<MDeformVert> = (0..n)
            .map(|i| {
                mix_deform_verts(
                    src,
                    &[face_verts[i], face_verts[(i + 1) % n]],
                    &[0.5, 0.5],
                )
            })
            .collect();
        for range in ranges {
            for i in 0..range.coords.1 {
                let coord = range.coords.0 + i;
                let corner =
                    (coords[coord].ptex_face_index - face_ptex_offset[face_index]) as usize;
                let prev = (corner + n - 1) % n;
                let sources = vec![
                    src[face_verts[corner]].clone(),
                    edge_mids[corner].clone(),
                    center.clone(),
                    edge_mids[prev].clone(),
                ];
                dst[range.elements.0 + i] =
                    mix_deform_verts(&sources, &[0, 1, 2, 3], &weights[coord]);
            }
        }
    }
}

// --- Evaluator / layout inputs ---

pub trait SubdivEvaluator {
    fn eval_final_points(&self, coords: &[PtexCoord], out: &mut [Float3]);
    fn eval_limit_points(&self, coords: &[PtexCoord], out: &mut [Float3]);
    fn eval_displacement_averaged(
        &self,
        coords: &[PtexCoord],
        groups: &[(usize, usize)],
        out: &mut [Float3],
    );
    fn eval_face_varying(&self, channel: usize, coords: &[PtexCoord], out: &mut [Float2]);
    fn eval_vert_data(&self, coords: &[PtexCoord], stride: usize, out: &mut [f32]);
    fn have_displacement(&self) -> bool;
}

/// Layout data produced by subdiv_mesh_layout (injected here).
#[derive(Clone, Debug)]
pub struct LayoutData {
    pub resolution: i32,
    pub verts_num: usize,
    pub edges_num: usize,
    pub faces_num: usize,
    pub corners_num: usize,
    pub edge_verts_start: usize,
    pub inner_verts_start: usize,
    pub inner_edges_start: usize,
    pub inner_vert_offsets: Vec<usize>,
    pub inner_edge_offsets: Vec<usize>,
    pub face_offsets: Vec<usize>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub corner_ptex_coords: Vec<PtexCoord>,
    pub face_base_corners: Vec<i32>,
    pub base_edges: Vec<(i32, i32)>,       // subdiv edges from coarse edges
    pub inner_edges: Vec<(i32, i32)>,      // subdiv inner edges
    pub inner_vert_ptex_coords: Vec<PtexCoord>,
    /// Per coarse face edge: ptex coords of its subdiv verts, grouped
    /// by (face, corner) in order; supplied by layout traversal.
    pub face_edge_ptex_coords: Vec<Vec<PtexCoord>>,
}
impl LayoutData {
    pub fn base_edge_verts(&self, edge: usize) -> (usize, usize) {
        let per = (self.resolution - 2) as usize;
        (self.edge_verts_start + edge * per, per)
    }
}

#[derive(Clone, Debug, Default)]
pub struct ToMeshSettings {
    pub resolution: i32,
    pub use_optimal_display: bool,
}

pub struct CoarseMesh<'a> {
    pub positions: &'a [Float3],
    pub edges: &'a [(i32, i32)],
    pub faces: &'a [(usize, usize)],
    pub corner_verts: &'a [i32],
    pub corner_edges: &'a [i32],
    pub verts_no_face: &'a [bool],
    pub loose_edges: &'a [usize],
    pub face_ptex_offset: &'a [i32],
    pub is_simple: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SubdivMesh {
    pub positions: Vec<Float3>,
    pub edges: Vec<(i32, i32)>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub face_offsets: Vec<i32>,
    pub uv_maps: Vec<Vec<Float2>>,
    pub orco: Option<Vec<Float3>>,
    pub cloth_orco: Option<Vec<Float3>>,
    pub vert_origindex: Option<Vec<i32>>,
    pub edge_origindex: Option<Vec<i32>>,
    pub face_origindex: Option<Vec<i32>>,
    pub dverts: Option<Vec<MDeformVert>>,
    pub face_dot_tags: Vec<bool>,
    pub optimal_display_edges: Vec<bool>,
}

fn is_center_vert(face_size: usize, u: f32, v: f32) -> bool {
    face_size != 4 && u == 1.0 && v == 1.0
}

/// Orco/cloth-orco for a set of subdiv verts from their ptex coords.
pub fn subdiv_verts_orco_evaluate<E: SubdivEvaluator>(
    evaluator: &E,
    coords: &[PtexCoord],
    subdiv_verts: &[usize],
    orco: Option<&mut [Float3]>,
    cloth_orco: Option<&mut [Float3]>,
) {
    if orco.is_none() && cloth_orco.is_none() {
        return;
    }
    let stride = (if orco.is_some() { 3 } else { 0 })
        + (if cloth_orco.is_some() { 3 } else { 0 });
    let mut data = vec![0.0f32; coords.len() * stride];
    evaluator.eval_vert_data(coords, stride, &mut data);
    let mut orco = orco;
    let mut cloth = cloth_orco;
    for i in 0..coords.len() {
        let d = &data[i * stride..(i + 1) * stride];
        if let Some(o) = orco.as_deref_mut() {
            o[subdiv_verts[i]] = Float3::new(d[0], d[1], d[2]);
            if let Some(c) = cloth.as_deref_mut() {
                c[subdiv_verts[i]] = Float3::new(d[3], d[4], d[5]);
            }
        } else if let Some(c) = cloth.as_deref_mut() {
            c[subdiv_verts[i]] = Float3::new(d[0], d[1], d[2]);
        }
    }
}

fn copy_to_constant_size_groups<T: Clone>(src: &[T], group_size: usize, dst: &mut [T]) {
    for (i, v) in src.iter().enumerate() {
        for j in 0..group_size {
            dst[i * group_size + j] = v.clone();
        }
    }
}

// --- Loose edges ---

pub fn build_vert_to_edge_map(
    edges: &[(i32, i32)],
    verts_num: usize,
) -> Vec<Vec<usize>> {
    let mut map = vec![Vec::new(); verts_num];
    for (i, &(a, b)) in edges.iter().enumerate() {
        map[a as usize].push(i);
        map[b as usize].push(i);
    }
    map
}

fn find_edge_neighbors(
    edges: &[(i32, i32)],
    vert_to_edge: &[Vec<usize>],
    edge_index: usize,
) -> [Option<(i32, i32)>; 2] {
    let neighbor = |vert: i32| -> Option<(i32, i32)> {
        let n = &vert_to_edge[vert as usize];
        if n.len() != 2 {
            return None;
        }
        Some(edges[if n[0] == edge_index { n[1] } else { n[0] }])
    };
    let edge = edges[edge_index];
    [neighbor(edge.0), neighbor(edge.1)]
}

fn edge_other_vert(edge: (i32, i32), vert: i32) -> i32 {
    if edge.0 == vert {
        edge.1
    } else {
        edge.0
    }
}

/// Cubic B-spline basis weights for a curve segment.
pub fn bspline_weights(u: f32) -> [f32; 4] {
    let u2 = u * u;
    let u3 = u2 * u;
    [
        (1.0 - u).powi(3) / 6.0,
        (3.0 * u3 - 6.0 * u2 + 4.0) / 6.0,
        (-3.0 * u3 + 3.0 * u2 + 3.0 * u + 1.0) / 6.0,
        u3 / 6.0,
    ]
}

pub fn mesh_interpolate_position_on_edge(
    positions: &[Float3],
    edges: &[(i32, i32)],
    vert_to_edge: &[Vec<usize>],
    edge_index: usize,
    is_simple: bool,
    u: f32,
) -> Float3 {
    let edge = edges[edge_index];
    if is_simple {
        return positions[edge.0 as usize].lerp(positions[edge.1 as usize], u);
    }
    let neighbors = find_edge_neighbors(edges, vert_to_edge, edge_index);
    let p1 = positions[edge.0 as usize];
    let p2 = positions[edge.1 as usize];
    let p0 = match neighbors[0] {
        Some(other) => positions[edge_other_vert(other, edge.0) as usize],
        None => p1 * 2.0 + p2 * -1.0,
    };
    let p3 = match neighbors[1] {
        Some(other) => positions[edge_other_vert(other, edge.1) as usize],
        None => p2 * 2.0 + p1 * -1.0,
    };
    let w = bspline_weights(u);
    p0 * w[0] + p1 * w[1] + p2 * w[2] + p3 * w[3]
}

// --- Main entry ---

pub struct AttributeInputs<'a> {
    pub vert_f32: &'a [&'a [f32]],
    pub corner_float2: &'a [&'a [Float2]],
    pub coarse_dverts: Option<&'a [MDeformVert]>,
    pub vert_origindex: Option<&'a [i32]>,
    pub edge_origindex: Option<&'a [i32]>,
    pub face_origindex: Option<&'a [i32]>,
    pub num_uv_maps: usize,
    pub has_orco: bool,
    pub has_cloth_orco: bool,
}

pub struct MeshWithAttributes {
    pub mesh: SubdivMesh,
    pub vert_f32: Vec<Vec<f32>>,
    pub corner_float2: Vec<Vec<Float2>>,
}

/// Build subdivided mesh. Returns None when evaluation cannot begin
/// and the coarse mesh has faces (mirrors subdiv_to_mesh failure).
#[allow(clippy::too_many_arguments)]
pub fn subdiv_to_mesh<E: SubdivEvaluator>(
    evaluator: Option<&E>,
    settings: &ToMeshSettings,
    coarse: &CoarseMesh,
    layout: &LayoutData,
    attrs: &AttributeInputs,
) -> Option<MeshWithAttributes> {
    let evaluator = match evaluator {
        Some(e) => e,
        None => {
            if !coarse.faces.is_empty() {
                return None;
            }
            // No faces: still need an evaluator for loose geometry;
            // without one there is nothing meaningful to build.
            return None;
        }
    };
    let mut mesh = SubdivMesh {
        positions: vec![Float3::ZERO; layout.verts_num],
        edges: vec![(0, 0); layout.edges_num],
        corner_verts: layout.corner_verts.clone(),
        corner_edges: layout.corner_edges.clone(),
        face_offsets: (0..=layout.faces_num)
            .map(|i| (i * 4) as i32)
            .collect(),
        uv_maps: vec![vec![Float2::default(); layout.corners_num]; attrs.num_uv_maps],
        orco: attrs.has_orco.then(|| vec![Float3::ZERO; layout.verts_num]),
        cloth_orco: attrs
            .has_cloth_orco
            .then(|| vec![Float3::ZERO; layout.verts_num]),
        vert_origindex: attrs
            .vert_origindex
            .map(|_| vec![ORIGINDEX_NONE; layout.verts_num]),
        edge_origindex: attrs
            .edge_origindex
            .map(|_| vec![ORIGINDEX_NONE; layout.edges_num]),
        face_origindex: attrs
            .face_origindex
            .map(|_| vec![ORIGINDEX_NONE; layout.faces_num]),
        dverts: attrs
            .coarse_dverts
            .map(|_| vec![Vec::new(); layout.verts_num]),
        face_dot_tags: vec![false; layout.verts_num],
        optimal_display_edges: if settings.use_optimal_display {
            vec![false; layout.edges_num]
        } else {
            Vec::new()
        },
    };
    let mut vert_f32: Vec<Vec<f32>> = attrs
        .vert_f32
        .iter()
        .map(|_| vec![0.0; layout.verts_num])
        .collect();
    let mut corner_float2: Vec<Vec<Float2>> = attrs
        .corner_float2
        .iter()
        .map(|_| vec![Float2::default(); layout.corners_num])
        .collect();

    // Copy base verts (positions only for verts not used by faces).
    for v in 0..coarse.positions.len() {
        if coarse.verts_no_face.get(v).copied().unwrap_or(false) {
            mesh.positions[v] = coarse.positions[v];
        }
        for (ai, src) in attrs.vert_f32.iter().enumerate() {
            vert_f32[ai][v] = src[v];
        }
        if let (Some(dst), Some(src)) = (&mut mesh.vert_origindex, attrs.vert_origindex) {
            dst[v] = src[v];
        }
        if let (Some(dst), Some(src)) = (&mut mesh.dverts, attrs.coarse_dverts) {
            dst[v] = src[v].clone();
        }
    }

    // Boundary verts: coarse verts used by faces + edge verts, grouped
    // per coarse vert/edge so displacement can be averaged over all
    // ptex samples landing on the same output vertex.
    {
        let mut coords: Vec<PtexCoord> = Vec::new();
        let mut groups: Vec<(usize, usize)> = Vec::new();
        let mut targets: Vec<usize> = Vec::new();
        // Coarse vert samples from each incident face corner.
        let mut vert_samples: Vec<Vec<PtexCoord>> = vec![Vec::new(); coarse.positions.len()];
        for (face_i, &(start, n)) in coarse.faces.iter().enumerate() {
            for corner in 0..n {
                let vert = coarse.corner_verts[start + corner] as usize;
                let coord = if n == 4 {
                    let uvs = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
                    PtexCoord {
                        ptex_face_index: coarse.face_ptex_offset[face_i],
                        u: uvs[corner].0,
                        v: uvs[corner].1,
                    }
                } else {
                    PtexCoord {
                        ptex_face_index: coarse.face_ptex_offset[face_i] + corner as i32,
                        u: 0.0,
                        v: 0.0,
                    }
                };
                vert_samples[vert].push(coord);
            }
        }
        for (v, samples) in vert_samples.iter().enumerate() {
            if samples.is_empty() {
                continue;
            }
            groups.push((coords.len(), samples.len()));
            coords.extend(samples.iter().copied());
            targets.push(v);
        }
        // Edge verts: one group per subdiv vert along each coarse edge,
        // collecting samples from incident faces.
        let per_edge = (layout.resolution - 2).max(0) as usize;
        if per_edge > 0 {
            let mut edge_samples: Vec<Vec<Vec<PtexCoord>>> =
                vec![vec![Vec::new(); per_edge]; coarse.edges.len()];
            let mut fec = layout.face_edge_ptex_coords.iter();
            for &(start, n) in coarse.faces {
                for corner in 0..n {
                    let edge = coarse.corner_edges[start + corner] as usize;
                    if let Some(samples) = fec.next() {
                        for (i, s) in samples.iter().enumerate() {
                            if i < per_edge {
                                edge_samples[edge][i].push(*s);
                            }
                        }
                    }
                }
            }
            for (edge, per_vert) in edge_samples.iter().enumerate() {
                let (verts_start, _) = layout.base_edge_verts(edge);
                for (i, samples) in per_vert.iter().enumerate() {
                    if samples.is_empty() {
                        continue;
                    }
                    groups.push((coords.len(), samples.len()));
                    coords.extend(samples.iter().copied());
                    targets.push(verts_start + i);
                }
            }
        }
        if !coords.is_empty() {
            let mut limit = vec![Float3::ZERO; coords.len()];
            evaluator.eval_limit_points(&coords, &mut limit);
            // Average limit positions per group; add averaged displacement.
            let mut disp = vec![Float3::ZERO; groups.len()];
            if evaluator.have_displacement() {
                evaluator.eval_displacement_averaged(&coords, &groups, &mut disp);
            }
            for (gi, &(start, count)) in groups.iter().enumerate() {
                let mut sum = Float3::ZERO;
                for j in start..start + count {
                    sum = sum + limit[j];
                }
                mesh.positions[targets[gi]] =
                    sum * (1.0 / count as f32) + disp[gi];
            }
            subdiv_verts_orco_evaluate(
                evaluator,
                &coords,
                &targets
                    .iter()
                    .enumerate()
                    .flat_map(|(gi, &t)| std::iter::repeat_n(t, groups[gi].1))
                    .collect::<Vec<_>>(),
                mesh.orco.as_deref_mut(),
                mesh.cloth_orco.as_deref_mut(),
            );
        }
    }

    // Inner verts.
    {
        let inner_count = layout.verts_num - layout.inner_verts_start;
        if inner_count > 0 {
            let coords = &layout.inner_vert_ptex_coords[..inner_count];
            evaluator.eval_final_points(
                coords,
                &mut mesh.positions[layout.inner_verts_start..],
            );
            let verts: Vec<usize> = (layout.inner_verts_start..layout.verts_num).collect();
            subdiv_verts_orco_evaluate(
                evaluator,
                coords,
                &verts,
                mesh.orco.as_deref_mut(),
                mesh.cloth_orco.as_deref_mut(),
            );
            // Face-dot tags at coarse-face centres.
            for (face_i, &(_, n)) in coarse.faces.iter().enumerate() {
                let start = layout.inner_vert_offsets[face_i];
                let count = layout.inner_vert_offsets[face_i + 1] - start;
                for i in 0..count {
                    let c = coords[start + i];
                    if is_center_vert(n, c.u, c.v) {
                        mesh.face_dot_tags[layout.inner_verts_start + start + i] = true;
                    }
                }
            }
        }
    }

    // Edges + edge origindex + optimal display.
    mesh.edges[..layout.base_edges.len()].copy_from_slice(&layout.base_edges);
    mesh.edges[layout.inner_edges_start..layout.inner_edges_start + layout.inner_edges.len()]
        .copy_from_slice(&layout.inner_edges);
    if let (Some(dst), Some(src)) = (&mut mesh.edge_origindex, attrs.edge_origindex) {
        let per = (layout.resolution - 1).max(1) as usize;
        copy_to_constant_size_groups(src, per, &mut dst[..src.len() * per]);
    }
    if settings.use_optimal_display {
        // Base-edge subdiv edges are the ones optimal display shows.
        for e in mesh.optimal_display_edges.iter_mut().take(layout.base_edges.len()) {
            *e = true;
        }
    }

    // Corner data: UVs via face-varying evaluation; other corner
    // attributes bilinearly from corner ptex coords grouped by face.
    for channel in 0..attrs.num_uv_maps {
        evaluator.eval_face_varying(
            channel,
            &layout.corner_ptex_coords,
            &mut mesh.uv_maps[channel],
        );
    }
    {
        let mut groups = FaceElements::new();
        for face in 0..coarse.faces.len() {
            let start = layout.face_offsets[face] * 4;
            let count = (layout.face_offsets[face + 1] - layout.face_offsets[face]) * 4;
            if count > 0 {
                groups.add_range(ElementRange {
                    coords: (start, count),
                    elements: (start, count),
                });
            }
            groups.add_face(face);
        }
        let weights = quad_weights_from_coords(&layout.corner_ptex_coords);
        for (ai, src) in attrs.corner_float2.iter().enumerate() {
            interpolate_in_faces(
                coarse.faces,
                coarse.face_ptex_offset,
                |corner| corner,
                &groups,
                &layout.corner_ptex_coords,
                &weights,
                src,
                &mut corner_float2[ai],
            );
        }
    }

    // Vert attribute + dvert interpolation for inner/edge verts,
    // grouped by coarse face via inner vert coords.
    {
        let mut groups = FaceElements::new();
        for face in 0..coarse.faces.len() {
            let start = layout.inner_vert_offsets[face];
            let count = layout.inner_vert_offsets[face + 1] - start;
            if count > 0 {
                groups.add_range(ElementRange {
                    coords: (start, count),
                    elements: (layout.inner_verts_start + start, count),
                });
            }
            groups.add_face(face);
        }
        let weights = quad_weights_from_coords(&layout.inner_vert_ptex_coords);
        for (ai, src) in attrs.vert_f32.iter().enumerate() {
            interpolate_in_faces(
                coarse.faces,
                coarse.face_ptex_offset,
                |corner| coarse.corner_verts[corner] as usize,
                &groups,
                &layout.inner_vert_ptex_coords,
                &weights,
                src,
                &mut vert_f32[ai],
            );
        }
        if let (Some(dst), Some(src)) = (&mut mesh.dverts, attrs.coarse_dverts) {
            interpolate_dverts_in_faces(
                coarse.faces,
                coarse.corner_verts,
                coarse.face_ptex_offset,
                &groups,
                &layout.inner_vert_ptex_coords,
                &weights,
                src,
                dst,
            );
        }
    }

    // Face origindex propagation.
    if let (Some(dst), Some(src)) = (&mut mesh.face_origindex, attrs.face_origindex) {
        for face in 0..coarse.faces.len() {
            for f in layout.face_offsets[face]..layout.face_offsets[face + 1] {
                dst[f] = src[face];
            }
        }
    }

    // Loose edges: B-spline (or linear) positions + attribute lerp.
    if !coarse.loose_edges.is_empty() {
        let vert_to_edge = build_vert_to_edge_map(coarse.edges, coarse.positions.len());
        let inv = 1.0 / (layout.resolution - 1) as f32;
        for &edge_i in coarse.loose_edges {
            let edge = coarse.edges[edge_i];
            let (verts_start, per) = layout.base_edge_verts(edge_i);
            for i in 0..layout.resolution {
                let u = i as f32 * inv;
                let target = if i == 0 {
                    edge.0 as usize
                } else if i == layout.resolution - 1 {
                    edge.1 as usize
                } else {
                    verts_start + (i - 1) as usize
                };
                mesh.positions[target] = mesh_interpolate_position_on_edge(
                    coarse.positions,
                    coarse.edges,
                    &vert_to_edge,
                    edge_i,
                    coarse.is_simple,
                    u,
                );
            }
            for i in 0..per {
                let u = (i + 1) as f32 * inv;
                for (ai, src) in attrs.vert_f32.iter().enumerate() {
                    let a = src[edge.0 as usize];
                    let b = src[edge.1 as usize];
                    vert_f32[ai][verts_start + i] = a * (1.0 - u) + b * u;
                }
                if let (Some(dst), Some(src)) = (&mut mesh.dverts, attrs.coarse_dverts) {
                    dst[verts_start + i] = mix_deform_verts(
                        src,
                        &[edge.0 as usize, edge.1 as usize],
                        &[1.0 - u, u],
                    );
                }
                if let Some(dst) = &mut mesh.vert_origindex {
                    dst[verts_start + i] = ORIGINDEX_NONE;
                }
            }
        }
    }

    Some(MeshWithAttributes {
        mesh,
        vert_f32,
        corner_float2,
    })
}

/// Limit positions for a mesh's own verts: copy positions, then let
/// the deform step (injected) move face verts onto the limit surface.
/// Settings used upstream: adaptive, level 1, creases on, boundary
/// edge-only, fvar corners+junctions.
pub fn calculate_limit_positions<F: FnOnce(&mut [Float3])>(
    positions: &[Float3],
    deform_coarse_vertices: Option<F>,
) -> Vec<Float3> {
    let mut limit = positions.to_vec();
    if let Some(deform) = deform_coarse_vertices {
        deform(&mut limit);
    }
    limit
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Bilinear;
    impl SubdivEvaluator for Bilinear {
        fn eval_final_points(&self, coords: &[PtexCoord], out: &mut [Float3]) {
            self.eval_limit_points(coords, out);
        }
        fn eval_limit_points(&self, coords: &[PtexCoord], out: &mut [Float3]) {
            for (c, o) in coords.iter().zip(out.iter_mut()) {
                *o = Float3::new(c.u, c.v, 0.0);
            }
        }
        fn eval_displacement_averaged(
            &self,
            _c: &[PtexCoord],
            _g: &[(usize, usize)],
            out: &mut [Float3],
        ) {
            out.fill(Float3::ZERO);
        }
        fn eval_face_varying(&self, _ch: usize, coords: &[PtexCoord], out: &mut [Float2]) {
            for (c, o) in coords.iter().zip(out.iter_mut()) {
                *o = Float2 { x: c.u, y: c.v };
            }
        }
        fn eval_vert_data(&self, coords: &[PtexCoord], stride: usize, out: &mut [f32]) {
            for (i, c) in coords.iter().enumerate() {
                out[i * stride] = c.u;
                out[i * stride + 1] = c.v;
                out[i * stride + 2] = 0.0;
            }
        }
        fn have_displacement(&self) -> bool {
            false
        }
    }

    #[test]
    fn interpolate_quad_and_ngon() {
        let faces = [(0, 4), (4, 3)];
        let coords = [
            PtexCoord { ptex_face_index: 0, u: 0.5, v: 0.5 },
            PtexCoord { ptex_face_index: 2, u: 0.0, v: 0.0 },
        ];
        let weights = quad_weights_from_coords(&coords);
        let src: Vec<f32> = vec![0.0, 1.0, 2.0, 3.0, 10.0, 20.0, 30.0];
        let corner_verts = [0, 1, 2, 3, 4, 5, 6];
        let mut groups = FaceElements::new();
        groups.add_range(ElementRange { coords: (0, 1), elements: (0, 1) });
        groups.add_face(0);
        groups.add_range(ElementRange { coords: (1, 1), elements: (1, 1) });
        groups.add_face(1);
        let mut dst = vec![0.0; 2];
        interpolate_in_faces(
            &faces,
            &[0, 1],
            |c| corner_verts[c] as usize,
            &groups,
            &coords,
            &weights,
            &src,
            &mut dst,
        );
        assert_eq!(dst[0], 1.5); // centre average
        assert_eq!(dst[1], 20.0); // corner 1 of triangle (ptex 2 - offset 1)
    }

    #[test]
    fn loose_edge_bspline() {
        let positions = vec![
            Float3::new(0.0, 0.0, 0.0),
            Float3::new(1.0, 0.0, 0.0),
            Float3::new(2.0, 0.0, 0.0),
        ];
        let edges = vec![(0, 1), (1, 2)];
        let map = build_vert_to_edge_map(&edges, 3);
        let mid = mesh_interpolate_position_on_edge(&positions, &edges, &map, 0, false, 0.5);
        assert!((mid.x - 0.5).abs() < 1e-6);
        let simple = mesh_interpolate_position_on_edge(&positions, &edges, &map, 0, true, 0.25);
        assert_eq!(simple.x, 0.25);
        assert!((bspline_weights(0.3).iter().sum::<f32>() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn deform_mix() {
        let src = vec![vec![(0, 1.0)], vec![(1, 1.0)]];
        let mixed = mix_deform_verts(&src, &[0, 1], &[0.25, 0.75]);
        assert_eq!(mixed, vec![(0, 0.25), (1, 0.75)]);
    }

    #[test]
    fn subdiv_quad_mesh() {
        // One quad at resolution 3 using hand-built layout data.
        let positions = vec![
            Float3::new(0.0, 0.0, 0.0),
            Float3::new(1.0, 0.0, 0.0),
            Float3::new(1.0, 1.0, 0.0),
            Float3::new(0.0, 1.0, 0.0),
        ];
        let edges = vec![(0, 1), (1, 2), (2, 3), (3, 0)];
        let faces = vec![(0, 4)];
        let corner_verts = vec![0, 1, 2, 3];
        let corner_edges = vec![0, 1, 2, 3];
        let no_face = vec![false; 4];
        let coarse = CoarseMesh {
            positions: &positions,
            edges: &edges,
            faces: &faces,
            corner_verts: &corner_verts,
            corner_edges: &corner_edges,
            verts_no_face: &no_face,
            loose_edges: &[],
            face_ptex_offset: &[0],
            is_simple: false,
        };
        let layout = LayoutData {
            resolution: 3,
            verts_num: 9,
            edges_num: 12,
            faces_num: 4,
            corners_num: 16,
            edge_verts_start: 4,
            inner_verts_start: 8,
            inner_edges_start: 8,
            inner_vert_offsets: vec![0, 1],
            inner_edge_offsets: vec![0, 4],
            face_offsets: vec![0, 4],
            corner_verts: vec![0; 16],
            corner_edges: vec![0; 16],
            corner_ptex_coords: vec![
                PtexCoord { ptex_face_index: 0, u: 0.0, v: 0.0 };
                16
            ],
            face_base_corners: vec![0; 4],
            base_edges: vec![(0, 4), (4, 1), (1, 5), (5, 2), (2, 6), (6, 3), (3, 7), (7, 0)],
            inner_edges: vec![(4, 8), (5, 8), (6, 8), (7, 8)],
            inner_vert_ptex_coords: vec![PtexCoord {
                ptex_face_index: 0,
                u: 0.5,
                v: 0.5,
            }],
            face_edge_ptex_coords: vec![
                vec![PtexCoord { ptex_face_index: 0, u: 0.5, v: 0.0 }],
                vec![PtexCoord { ptex_face_index: 0, u: 1.0, v: 0.5 }],
                vec![PtexCoord { ptex_face_index: 0, u: 0.5, v: 1.0 }],
                vec![PtexCoord { ptex_face_index: 0, u: 0.0, v: 0.5 }],
            ],
        };
        let attrs = AttributeInputs {
            vert_f32: &[],
            corner_float2: &[],
            coarse_dverts: None,
            vert_origindex: None,
            edge_origindex: None,
            face_origindex: Some(&[42]),
            num_uv_maps: 1,
            has_orco: true,
            has_cloth_orco: false,
        };
        let result = subdiv_to_mesh(
            Some(&Bilinear),
            &ToMeshSettings { resolution: 3, use_optimal_display: false },
            &coarse,
            &layout,
            &attrs,
        )
        .unwrap();
        assert_eq!(result.mesh.positions[8], Float3::new(0.5, 0.5, 0.0));
        assert_eq!(result.mesh.positions[2], Float3::new(1.0, 1.0, 0.0));
        assert_eq!(result.mesh.face_origindex.unwrap(), vec![42; 4]);
        assert!(subdiv_to_mesh::<Bilinear>(
            None,
            &ToMeshSettings::default(),
            &coarse,
            &layout,
            &attrs
        )
        .is_none());
    }
}
