//! Subdivision evaluation front-end: owns the evaluator lifecycle,
//! feeds coarse positions / face-varying UVs / orco vertex data into
//! it, and answers limit-point, derivative, displacement and
//! face-varying queries (single and batched).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_eval.cc";
pub const ORIGINAL_LINES: u32 = 544;
pub const STATUS: &str = "written-partial: OpenSubdiv evaluator/topology-refiner (CPU+GPU) modelled as backend trait; parallel task dispatch replaced by sequential loops; CustomData orco/UV lookup reduced to plain slices";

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
    pub fn is_zero(self) -> bool {
        self == Self::ZERO
    }
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn normalized(self) -> Self {
        let l = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if l == 0.0 {
            Self::ZERO
        } else {
            self * (1.0 / l)
        }
    }
}
impl std::ops::Add for Float3 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl std::ops::AddAssign for Float3 {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubdivEvaluatorType {
    Cpu,
    Gpu,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenSubdivEvaluator {
    Cpu,
    Gpu,
}
pub fn opensubdiv_evaluator_from_subdiv_evaluator_type(
    t: SubdivEvaluatorType,
) -> OpenSubdivEvaluator {
    match t {
        SubdivEvaluatorType::Cpu => OpenSubdivEvaluator::Cpu,
        SubdivEvaluatorType::Gpu => OpenSubdivEvaluator::Gpu,
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EvaluatorSettings {
    pub num_vertex_data: i32,
}

/// Ptex sample coordinate. Layout-compatible with the backend patch
/// coordinate in the original (asserted there); here just a struct.
#[derive(Clone, Copy, Debug)]
pub struct PtexCoord {
    pub ptex_face_index: i32,
    pub uv: Float2,
}

/// The OpenSubdiv evaluator surface this file drives.
pub trait EvaluatorBackend {
    fn set_settings(&mut self, settings: &EvaluatorSettings);
    fn set_coarse_positions(&mut self, positions: &[Float3]);
    fn set_face_varying_data(&mut self, channel: usize, data: &[Float2]);
    fn set_vertex_data(&mut self, data: &[f32], start: usize, count: usize);
    fn refine(&mut self);
    fn evaluate_limit(
        &self,
        ptex: i32,
        u: f32,
        v: f32,
        derivatives: bool,
    ) -> (Float3, Float3, Float3);
    fn evaluate_vertex_data(&self, ptex: i32, u: f32, v: f32, out: &mut [f32]);
    fn evaluate_face_varying(&self, channel: usize, ptex: i32, u: f32, v: f32) -> Float2;
    /// FVar value indices for a base face (topology refiner query).
    fn face_fvar_values(&self, face: usize, channel: usize) -> Vec<usize>;
    fn num_faces(&self) -> usize;
    fn num_fvar_values(&self, channel: usize) -> usize;
    fn num_vertices(&self) -> usize;
}

pub trait DisplacementEvaluator {
    fn initialize(&mut self);
    fn eval_displacement(&self, ptex: i32, u: f32, v: f32, d_p_du: Float3, d_p_dv: Float3)
        -> Float3;
}

pub struct Subdiv<B, D = ()> {
    pub has_topology_refiner: bool,
    pub evaluator: Option<B>,
    pub displacement_evaluator: Option<D>,
    /// Factory standing in for openSubdiv_createEvaluatorFromTopologyRefiner.
    pub evaluator_factory: Option<Box<dyn FnMut(OpenSubdivEvaluator) -> Option<B>>>,
    pub stats_evaluator_create: f64,
    pub stats_evaluator_refine: f64,
}
impl<B, D> Subdiv<B, D> {
    pub fn new(has_topology_refiner: bool) -> Self {
        Self {
            has_topology_refiner,
            evaluator: None,
            displacement_evaluator: None,
            evaluator_factory: None,
            stats_evaluator_create: 0.0,
            stats_evaluator_refine: 0.0,
        }
    }
}

pub fn eval_init_displacement<B, D: DisplacementEvaluator>(subdiv: &mut Subdiv<B, D>) {
    if let Some(d) = &mut subdiv.displacement_evaluator {
        d.initialize();
    }
}

pub fn eval_begin<B: EvaluatorBackend, D: DisplacementEvaluator>(
    subdiv: &mut Subdiv<B, D>,
    evaluator_type: SubdivEvaluatorType,
    settings: &EvaluatorSettings,
) -> bool {
    subdiv.stats_evaluator_create = 0.0;
    if !subdiv.has_topology_refiner {
        // Loose-only geometry, or OpenSubdiv disabled.
        return false;
    }
    if subdiv.evaluator.is_none() {
        let kind = opensubdiv_evaluator_from_subdiv_evaluator_type(evaluator_type);
        let created = subdiv
            .evaluator_factory
            .as_mut()
            .and_then(|f| f(kind));
        match created {
            Some(ev) => subdiv.evaluator = Some(ev),
            None => return false,
        }
    }
    subdiv.evaluator.as_mut().unwrap().set_settings(settings);
    eval_init_displacement(subdiv);
    true
}

fn set_coarse_positions<B: EvaluatorBackend, D>(
    subdiv: &mut Subdiv<B, D>,
    positions: &[Float3],
    verts_no_face: &[bool],
) {
    let ev = subdiv.evaluator.as_mut().unwrap();
    if verts_no_face.iter().all(|&b| !b) {
        ev.set_coarse_positions(positions);
        return;
    }
    let used: Vec<Float3> = positions
        .iter()
        .zip(verts_no_face.iter())
        .filter(|(_, &no_face)| !no_face)
        .map(|(&p, _)| p)
        .collect();
    ev.set_coarse_positions(&used);
}

/// Scatter per-corner UVs into the backend's FVar value ordering.
fn set_face_varying_data_from_uv<B: EvaluatorBackend, D>(
    subdiv: &mut Subdiv<B, D>,
    faces: &[(usize, usize)],
    uv_map: &[Float2],
    layer_index: usize,
) {
    let ev = subdiv.evaluator.as_mut().unwrap();
    let mut buffer = vec![Float2::default(); ev.num_fvar_values(layer_index)];
    for face_index in 0..ev.num_faces() {
        let (start, n) = faces[face_index];
        let indices = ev.face_fvar_values(face_index, layer_index);
        for i in 0..indices.len().min(n) {
            buffer[indices[i]] = uv_map[start + i];
        }
    }
    ev.set_face_varying_data(layer_index, &buffer);
}

fn set_vert_data_from_orco<B: EvaluatorBackend, D>(
    subdiv: &mut Subdiv<B, D>,
    orco: Option<&[Float3]>,
    cloth_orco: Option<&[Float3]>,
) {
    if orco.is_none() && cloth_orco.is_none() {
        return;
    }
    let ev = subdiv.evaluator.as_mut().unwrap();
    let num_verts = ev.num_vertices();
    match (orco, cloth_orco) {
        (Some(o), Some(c)) => {
            for i in 0..num_verts {
                let data = [o[i].x, o[i].y, o[i].z, c[i].x, c[i].y, c[i].z];
                ev.set_vertex_data(&data, i, 1);
            }
        }
        (Some(o), None) => {
            let flat: Vec<f32> = o[..num_verts]
                .iter()
                .flat_map(|p| [p.x, p.y, p.z])
                .collect();
            ev.set_vertex_data(&flat, 0, num_verts);
        }
        (None, Some(c)) => {
            let flat: Vec<f32> = c[..num_verts]
                .iter()
                .flat_map(|p| [p.x, p.y, p.z])
                .collect();
            ev.set_vertex_data(&flat, 0, num_verts);
        }
        (None, None) => unreachable!(),
    }
}

pub fn get_mesh_evaluator_settings(has_orco: bool, has_cloth_orco: bool) -> EvaluatorSettings {
    EvaluatorSettings {
        num_vertex_data: (if has_orco { 3 } else { 0 }) + (if has_cloth_orco { 3 } else { 0 }),
    }
}

/// Coarse mesh data needed to refine.
pub struct CoarseMesh<'a> {
    pub positions: &'a [Float3],
    pub verts_no_face: &'a [bool],
    pub faces: &'a [(usize, usize)],
    pub uv_maps: &'a [&'a [Float2]],
    pub orco: Option<&'a [Float3]>,
    pub cloth_orco: Option<&'a [Float3]>,
}

pub fn eval_refine_from_mesh<B: EvaluatorBackend, D>(
    subdiv: &mut Subdiv<B, D>,
    mesh: &CoarseMesh,
    coarse_positions_override: &[Float3],
) -> bool {
    if subdiv.evaluator.is_none() {
        debug_assert!(false, "eval_begin must be called first");
        return false;
    }
    let positions = if coarse_positions_override.is_empty() {
        mesh.positions
    } else {
        coarse_positions_override
    };
    set_coarse_positions(subdiv, positions, mesh.verts_no_face);
    for (i, uv) in mesh.uv_maps.iter().enumerate() {
        set_face_varying_data_from_uv(subdiv, mesh.faces, uv, i);
    }
    set_vert_data_from_orco(subdiv, mesh.orco, mesh.cloth_orco);
    subdiv.evaluator.as_mut().unwrap().refine();
    true
}

pub fn eval_begin_from_mesh<B: EvaluatorBackend, D: DisplacementEvaluator>(
    subdiv: &mut Subdiv<B, D>,
    mesh: &CoarseMesh,
    evaluator_type: SubdivEvaluatorType,
    coarse_positions_override: &[Float3],
) -> bool {
    let settings = get_mesh_evaluator_settings(mesh.orco.is_some(), mesh.cloth_orco.is_some());
    if !eval_begin(subdiv, evaluator_type, &settings) {
        return false;
    }
    eval_refine_from_mesh(subdiv, mesh, coarse_positions_override)
}

// --- Single-point queries ---

pub fn eval_limit_point<B: EvaluatorBackend, D>(
    subdiv: &Subdiv<B, D>,
    ptex: i32,
    u: f32,
    v: f32,
) -> Float3 {
    match &subdiv.evaluator {
        Some(ev) => ev.evaluate_limit(ptex, u, v, false).0,
        None => Float3::ZERO,
    }
}

/// Rare degenerate derivatives (zero or equal) make tangent-space
/// displacement unusable; step slightly inside the face and retry.
fn fix_degenerate_derivatives<B: EvaluatorBackend, D>(
    subdiv: &Subdiv<B, D>,
    ptex: i32,
    u: f32,
    v: f32,
    p: &mut Float3,
    d_p_du: &mut Float3,
    d_p_dv: &mut Float3,
) {
    if d_p_du.is_zero() || d_p_dv.is_zero() || d_p_du == d_p_dv {
        if let Some(ev) = &subdiv.evaluator {
            let (p2, du, dv) =
                ev.evaluate_limit(ptex, u * 0.999 + 0.0005, v * 0.999 + 0.0005, true);
            *p = p2;
            *d_p_du = du;
            *d_p_dv = dv;
        }
    }
}

pub fn eval_limit_point_and_derivatives<B: EvaluatorBackend, D>(
    subdiv: &Subdiv<B, D>,
    ptex: i32,
    u: f32,
    v: f32,
) -> (Float3, Float3, Float3) {
    let Some(ev) = &subdiv.evaluator else {
        return (Float3::ZERO, Float3::ZERO, Float3::ZERO);
    };
    let (mut p, mut du, mut dv) = ev.evaluate_limit(ptex, u, v, true);
    fix_degenerate_derivatives(subdiv, ptex, u, v, &mut p, &mut du, &mut dv);
    (p, du, dv)
}

pub fn eval_limit_point_and_normal<B: EvaluatorBackend, D>(
    subdiv: &Subdiv<B, D>,
    ptex: i32,
    u: f32,
    v: f32,
) -> (Float3, Float3) {
    let (p, du, dv) = eval_limit_point_and_derivatives(subdiv, ptex, u, v);
    (p, du.cross(dv).normalized())
}

pub fn eval_vert_data<B: EvaluatorBackend, D>(
    subdiv: &Subdiv<B, D>,
    ptex: i32,
    u: f32,
    v: f32,
    out: &mut [f32],
) {
    if let Some(ev) = &subdiv.evaluator {
        ev.evaluate_vertex_data(ptex, u, v, out);
    }
}

pub fn eval_face_varying<B: EvaluatorBackend, D>(
    subdiv: &Subdiv<B, D>,
    channel: usize,
    ptex: i32,
    u: f32,
    v: f32,
) -> Float2 {
    match &subdiv.evaluator {
        Some(ev) => ev.evaluate_face_varying(channel, ptex, u, v),
        None => Float2::default(),
    }
}

pub fn eval_displacement<B, D: DisplacementEvaluator>(
    subdiv: &Subdiv<B, D>,
    ptex: i32,
    u: f32,
    v: f32,
    d_p_du: Float3,
    d_p_dv: Float3,
) -> Float3 {
    match &subdiv.displacement_evaluator {
        Some(d) => d.eval_displacement(ptex, u, v, d_p_du, d_p_dv),
        None => Float3::ZERO,
    }
}

pub fn eval_final_point<B: EvaluatorBackend, D: DisplacementEvaluator>(
    subdiv: &Subdiv<B, D>,
    ptex: i32,
    u: f32,
    v: f32,
) -> Float3 {
    if subdiv.displacement_evaluator.is_some() {
        let (p, du, dv) = eval_limit_point_and_derivatives(subdiv, ptex, u, v);
        p + eval_displacement(subdiv, ptex, u, v, du, dv)
    } else {
        eval_limit_point(subdiv, ptex, u, v)
    }
}

// --- Batched queries ---

pub fn eval_limit_points<B: EvaluatorBackend, D>(
    subdiv: &Subdiv<B, D>,
    coords: &[PtexCoord],
    out: &mut [Float3],
) {
    debug_assert_eq!(coords.len(), out.len());
    for (c, o) in coords.iter().zip(out.iter_mut()) {
        *o = eval_limit_point(subdiv, c.ptex_face_index, c.uv.x, c.uv.y);
    }
}

pub fn eval_limit_points_and_derivatives<B: EvaluatorBackend, D>(
    subdiv: &Subdiv<B, D>,
    coords: &[PtexCoord],
    out_p: &mut [Float3],
    out_du: &mut [Float3],
    out_dv: &mut [Float3],
) {
    debug_assert_eq!(coords.len(), out_p.len());
    for i in 0..coords.len() {
        let c = coords[i];
        let (p, du, dv) =
            eval_limit_point_and_derivatives(subdiv, c.ptex_face_index, c.uv.x, c.uv.y);
        out_p[i] = p;
        out_du[i] = du;
        out_dv[i] = dv;
    }
}

pub fn eval_final_points<B: EvaluatorBackend, D: DisplacementEvaluator>(
    subdiv: &Subdiv<B, D>,
    coords: &[PtexCoord],
    out: &mut [Float3],
) {
    if subdiv.displacement_evaluator.is_none() {
        eval_limit_points(subdiv, coords, out);
        return;
    }
    let mut du = vec![Float3::ZERO; coords.len()];
    let mut dv = vec![Float3::ZERO; coords.len()];
    eval_limit_points_and_derivatives(subdiv, coords, out, &mut du, &mut dv);
    for i in 0..coords.len() {
        let c = coords[i];
        out[i] += eval_displacement(subdiv, c.ptex_face_index, c.uv.x, c.uv.y, du[i], dv[i]);
    }
}

/// Average displacement over groups of coords (e.g. all ptex samples
/// landing on one output vertex). `groups` are (start, count) ranges.
pub fn eval_displacement_averaged<B: EvaluatorBackend, D: DisplacementEvaluator>(
    subdiv: &Subdiv<B, D>,
    coords: &[PtexCoord],
    groups: &[(usize, usize)],
    out: &mut [Float3],
) {
    debug_assert_eq!(groups.len(), out.len());
    let mut p = vec![Float3::ZERO; coords.len()];
    let mut du = vec![Float3::ZERO; coords.len()];
    let mut dv = vec![Float3::ZERO; coords.len()];
    eval_limit_points_and_derivatives(subdiv, coords, &mut p, &mut du, &mut dv);
    for (gi, &(start, count)) in groups.iter().enumerate() {
        let mut sum = Float3::ZERO;
        for j in start..start + count {
            let c = coords[j];
            sum += eval_displacement(subdiv, c.ptex_face_index, c.uv.x, c.uv.y, du[j], dv[j]);
        }
        out[gi] = sum * (1.0 / count as f32);
    }
}

pub fn eval_vert_data_batched<B: EvaluatorBackend, D>(
    subdiv: &Subdiv<B, D>,
    coords: &[PtexCoord],
    stride: usize,
    out: &mut [f32],
) {
    for (i, c) in coords.iter().enumerate() {
        eval_vert_data(
            subdiv,
            c.ptex_face_index,
            c.uv.x,
            c.uv.y,
            &mut out[i * stride..(i + 1) * stride],
        );
    }
}

pub fn eval_face_varying_batched<B: EvaluatorBackend, D>(
    subdiv: &Subdiv<B, D>,
    channel: usize,
    coords: &[PtexCoord],
    out: &mut [Float2],
) {
    debug_assert_eq!(coords.len(), out.len());
    for (c, o) in coords.iter().zip(out.iter_mut()) {
        *o = eval_face_varying(subdiv, channel, c.ptex_face_index, c.uv.x, c.uv.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bilinear patch over unit square in z=0, degenerate at u=1 edge
    /// to exercise the derivative fix.
    #[derive(Default)]
    struct FakeBackend {
        coarse: Vec<Float3>,
        fvar: Vec<Float2>,
        vertex_data: Vec<f32>,
        refined: bool,
    }
    impl EvaluatorBackend for FakeBackend {
        fn set_settings(&mut self, _s: &EvaluatorSettings) {}
        fn set_coarse_positions(&mut self, p: &[Float3]) {
            self.coarse = p.to_vec();
        }
        fn set_face_varying_data(&mut self, _c: usize, d: &[Float2]) {
            self.fvar = d.to_vec();
        }
        fn set_vertex_data(&mut self, d: &[f32], _s: usize, _c: usize) {
            self.vertex_data.extend_from_slice(d);
        }
        fn refine(&mut self) {
            self.refined = true;
        }
        fn evaluate_limit(&self, _p: i32, u: f32, v: f32, _d: bool) -> (Float3, Float3, Float3) {
            let du = if u >= 1.0 {
                Float3::ZERO
            } else {
                Float3::new(1.0, 0.0, 0.0)
            };
            (
                Float3::new(u, v, 0.0),
                du,
                Float3::new(0.0, 1.0, 0.0),
            )
        }
        fn evaluate_vertex_data(&self, _p: i32, u: f32, v: f32, out: &mut [f32]) {
            out[0] = u;
            out[1] = v;
        }
        fn evaluate_face_varying(&self, _c: usize, _p: i32, u: f32, v: f32) -> Float2 {
            Float2 { x: u, y: v }
        }
        fn face_fvar_values(&self, _f: usize, _c: usize) -> Vec<usize> {
            vec![0, 1, 2, 3]
        }
        fn num_faces(&self) -> usize {
            1
        }
        fn num_fvar_values(&self, _c: usize) -> usize {
            4
        }
        fn num_vertices(&self) -> usize {
            4
        }
    }
    struct Lift;
    impl DisplacementEvaluator for Lift {
        fn initialize(&mut self) {}
        fn eval_displacement(&self, _p: i32, _u: f32, _v: f32, _a: Float3, _b: Float3) -> Float3 {
            Float3::new(0.0, 0.0, 2.0)
        }
    }

    fn make() -> Subdiv<FakeBackend, Lift> {
        let mut s = Subdiv::new(true);
        s.evaluator_factory = Some(Box::new(|_| Some(FakeBackend::default())));
        s.displacement_evaluator = Some(Lift);
        s
    }

    #[test]
    fn begin_refine_and_queries() {
        let mut s = make();
        let positions = [Float3::ZERO; 5];
        let no_face = [false, false, false, false, true];
        let faces = [(0, 4)];
        let uv = [Float2 { x: 0.0, y: 0.0 }; 4];
        let uv_maps: [&[Float2]; 1] = [&uv];
        let mesh = CoarseMesh {
            positions: &positions,
            verts_no_face: &no_face,
            faces: &faces,
            uv_maps: &uv_maps,
            orco: Some(&positions[..4]),
            cloth_orco: None,
        };
        assert!(eval_begin_from_mesh(
            &mut s,
            &mesh,
            SubdivEvaluatorType::Cpu,
            &[]
        ));
        // Loose vert filtered out of coarse positions.
        assert_eq!(s.evaluator.as_ref().unwrap().coarse.len(), 4);
        assert!(s.evaluator.as_ref().unwrap().refined);
        assert_eq!(
            eval_final_point(&s, 0, 0.5, 0.25),
            Float3::new(0.5, 0.25, 2.0)
        );
        // Degenerate derivative at u=1 gets fixed by stepping inside.
        let (_, du, _) = eval_limit_point_and_derivatives(&s, 0, 1.0, 0.5);
        assert!(!du.is_zero());
        let (_, n) = eval_limit_point_and_normal(&s, 0, 0.5, 0.5);
        assert_eq!(n, Float3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn no_refiner_fails_begin() {
        let mut s: Subdiv<FakeBackend, Lift> = Subdiv::new(false);
        assert!(!eval_begin(
            &mut s,
            SubdivEvaluatorType::Gpu,
            &EvaluatorSettings::default()
        ));
        assert_eq!(eval_limit_point(&s, 0, 0.0, 0.0), Float3::ZERO);
    }

    #[test]
    fn averaged_displacement() {
        let mut s = make();
        assert!(eval_begin(
            &mut s,
            SubdivEvaluatorType::Cpu,
            &EvaluatorSettings::default()
        ));
        let coords = [
            PtexCoord {
                ptex_face_index: 0,
                uv: Float2 { x: 0.0, y: 0.0 },
            },
            PtexCoord {
                ptex_face_index: 0,
                uv: Float2 { x: 1.0, y: 1.0 },
            },
        ];
        let mut out = [Float3::ZERO; 1];
        eval_displacement_averaged(&s, &coords, &[(0, 2)], &mut out);
        assert_eq!(out[0], Float3::new(0.0, 0.0, 2.0));
    }
}
