//! Subdivision surface descriptor lifecycle: settings translation,
//! creation/reuse decisions, stats, and the face-to-ptex offset cache.
//! The OpenSubdiv topology refiner/evaluator themselves are represented
//! by a local topology snapshot so reuse comparison stays real.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv.cc";
pub const ORIGINAL_LINES: u32 = 243;
pub const STATUS: &str = "written-partial: OpenSubdiv topology refiner/evaluator creation and GPU evaluator free callback replaced by a local topology snapshot and evaluator kind tag";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VtxBoundaryInterpolation { None = 0, EdgeOnly = 1, EdgeAndCorner = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FVarLinearInterpolation {
    None = 0, CornersOnly = 1, CornersAndJunctions = 2,
    CornersJunctionsAndConcave = 3, Boundaries = 4, All = 5,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub is_simple: bool,
    pub is_adaptive: bool,
    pub level: i32,
    pub use_creases: bool,
    pub vtx_boundary_interpolation: VtxBoundaryInterpolation,
    pub fvar_linear_interpolation: FVarLinearInterpolation,
}

/// DNA_modifier_types.h subsurf values.
pub const SUBSURF_UV_SMOOTH_NONE: i32 = 0;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS: i32 = 1;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS: i32 = 2;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE: i32 = 3;
pub const SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES: i32 = 4;
pub const SUBSURF_UV_SMOOTH_ALL: i32 = 5;
pub const SUBSURF_BOUNDARY_SMOOTH_ALL: i32 = 0;
pub const SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS: i32 = 1;

pub fn fvar_interpolation_from_uv_smooth(uv_smooth: i32) -> FVarLinearInterpolation {
    match uv_smooth {
        SUBSURF_UV_SMOOTH_NONE => FVarLinearInterpolation::All,
        SUBSURF_UV_SMOOTH_PRESERVE_CORNERS => FVarLinearInterpolation::CornersOnly,
        SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS =>
            FVarLinearInterpolation::CornersAndJunctions,
        SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE =>
            FVarLinearInterpolation::CornersJunctionsAndConcave,
        SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES => FVarLinearInterpolation::Boundaries,
        SUBSURF_UV_SMOOTH_ALL => FVarLinearInterpolation::None,
        _ => FVarLinearInterpolation::All,
    }
}

pub fn vtx_boundary_interpolation_from_subsurf(boundary_smooth: i32) -> VtxBoundaryInterpolation {
    match boundary_smooth {
        SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS => VtxBoundaryInterpolation::EdgeAndCorner,
        _ => VtxBoundaryInterpolation::EdgeOnly,
    }
}

/// Settings equality deliberately ignores `use_creases`, as upstream.
pub fn settings_equal(a: &Settings, b: &Settings) -> bool {
    a.is_simple == b.is_simple && a.is_adaptive == b.is_adaptive && a.level == b.level
        && a.vtx_boundary_interpolation == b.vtx_boundary_interpolation
        && a.fvar_linear_interpolation == b.fvar_linear_interpolation
}

/// Stats slots in BKE_subdiv.hh order.
pub const NUM_SUBDIV_STATS_VALUES: usize = 8;
#[derive(Clone, Copy, Debug, Default)]
pub struct SubdivStats {
    pub values: [f64; NUM_SUBDIV_STATS_VALUES],
    pub begin_timestamp: [f64; NUM_SUBDIV_STATS_VALUES],
}
impl SubdivStats {
    pub fn begin(&mut self, slot: usize, now: f64) { self.begin_timestamp[slot] = now; }
    pub fn end(&mut self, slot: usize, now: f64) {
        self.values[slot] = now - self.begin_timestamp[slot];
    }
}
pub const SUBDIV_STATS_TOPOLOGY_REFINER_CREATION_TIME: usize = 0;
pub const SUBDIV_STATS_TOPOLOGY_COMPARE: usize = 7;

/// Topology snapshot standing in for the OpenSubdiv refiner base level.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TopologySnapshot {
    pub verts_num: i32,
    pub face_sizes: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub edges: Vec<(i32, i32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvaluatorKind { Cpu = 0, Gpu = 1 }

pub struct Subdiv {
    pub settings: Settings,
    pub topology: Option<TopologySnapshot>,
    pub evaluator: Option<EvaluatorKind>,
    pub has_displacement: bool,
    pub stats: SubdivStats,
    face_ptex_offset: Vec<i32>,
}

/// Converter data needed to build a descriptor.
#[derive(Clone, Debug, Default)]
pub struct ConverterData {
    pub verts_num: i32,
    pub face_sizes: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub edges: Vec<(i32, i32)>,
}

static mut INITIALIZED: bool = false;
/// Module init/exit (OpenSubdiv global init/cleanup upstream).
pub fn init() { unsafe { INITIALIZED = true; } }
pub fn exit() { unsafe { INITIALIZED = false; } }
pub fn is_initialized() -> bool { unsafe { INITIALIZED } }

pub fn new_from_converter(settings: &Settings, converter: &ConverterData, now: f64) -> Subdiv {
    let mut stats = SubdivStats::default();
    stats.begin(SUBDIV_STATS_TOPOLOGY_REFINER_CREATION_TIME, now);
    // OpenSubdiv only deals with faces; a converter without vertices gets
    // no refiner (loose verts/edges are handled elsewhere).
    let topology = if converter.verts_num != 0 {
        Some(TopologySnapshot { verts_num: converter.verts_num,
                                face_sizes: converter.face_sizes.clone(),
                                corner_verts: converter.corner_verts.clone(),
                                edges: converter.edges.clone() })
    } else { None };
    stats.end(SUBDIV_STATS_TOPOLOGY_REFINER_CREATION_TIME, now);
    Subdiv { settings: *settings, topology, evaluator: None, has_displacement: false,
             stats, face_ptex_offset: Vec::new() }
}

#[derive(Clone, Debug, Default)]
pub struct MeshView {
    pub verts_num: i32,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub edges: Vec<(i32, i32)>,
}
impl MeshView {
    fn converter_data(&self) -> ConverterData {
        let face_sizes = self.face_offsets.windows(2).map(|w| w[1] - w[0]).collect();
        ConverterData { verts_num: self.verts_num, face_sizes,
                        corner_verts: self.corner_verts.clone(), edges: self.edges.clone() }
    }
}

pub fn new_from_mesh(settings: &Settings, mesh: &MeshView, now: f64) -> Option<Subdiv> {
    if mesh.verts_num == 0 { return None; }
    Some(new_from_converter(settings, &mesh.converter_data(), now))
}

/// Cached-aware update: reuse when settings match and topology compares
/// equal; otherwise build a fresh descriptor (dropping the old one).
pub fn update_from_converter(subdiv: Option<Subdiv>, settings: &Settings,
                             converter: &ConverterData, now: f64) -> Subdiv {
    if let Some(mut existing) = subdiv {
        if existing.topology.is_some() && settings_equal(&existing.settings, settings) {
            existing.stats.begin(SUBDIV_STATS_TOPOLOGY_COMPARE, now);
            let equal = existing.topology.as_ref().map(|t| {
                t.verts_num == converter.verts_num && t.face_sizes == converter.face_sizes
                    && t.corner_verts == converter.corner_verts && t.edges == converter.edges
            }).unwrap_or(false);
            existing.stats.end(SUBDIV_STATS_TOPOLOGY_COMPARE, now);
            if equal { return existing; }
        }
        free(existing);
    }
    new_from_converter(settings, converter, now)
}

pub fn update_from_mesh(subdiv: Option<Subdiv>, settings: &Settings,
                        mesh: &MeshView, now: f64) -> Subdiv {
    update_from_converter(subdiv, settings, &mesh.converter_data(), now)
}

/// Free a descriptor. A GPU evaluator must be freed by draw code with a
/// valid GL context upstream; here that case is reported to the caller.
pub fn free(subdiv: Subdiv) -> bool {
    // Returns true when a GPU evaluator still needs external freeing.
    subdiv.evaluator == Some(EvaluatorKind::Gpu)
}

/// Face-to-ptex offsets, computed once and cached: quads produce one
/// ptex face, other faces one per corner.
pub fn face_ptex_offset_get(subdiv: &mut Subdiv) -> &[i32] {
    if !subdiv.face_ptex_offset.is_empty() {
        return &subdiv.face_ptex_offset;
    }
    let Some(topology) = &subdiv.topology else { return &[]; };
    let mut offsets = Vec::with_capacity(topology.face_sizes.len() + 1);
    let mut offset = 0;
    for &size in &topology.face_sizes {
        offsets.push(offset);
        offset += if size == 4 { 1 } else { size };
    }
    offsets.push(offset);
    subdiv.face_ptex_offset = offsets;
    &subdiv.face_ptex_offset
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settings() -> Settings {
        Settings { is_simple: false, is_adaptive: true, level: 2, use_creases: true,
                   vtx_boundary_interpolation: VtxBoundaryInterpolation::EdgeOnly,
                   fvar_linear_interpolation: FVarLinearInterpolation::Boundaries }
    }
    #[test]
    fn translations_and_settings_equal_ignores_creases() {
        assert_eq!(fvar_interpolation_from_uv_smooth(SUBSURF_UV_SMOOTH_NONE),
                   FVarLinearInterpolation::All);
        assert_eq!(fvar_interpolation_from_uv_smooth(SUBSURF_UV_SMOOTH_ALL),
                   FVarLinearInterpolation::None);
        assert_eq!(vtx_boundary_interpolation_from_subsurf(1),
                   VtxBoundaryInterpolation::EdgeAndCorner);
        let mut other = settings(); other.use_creases = false;
        assert!(settings_equal(&settings(), &other));
        other.level = 3;
        assert!(!settings_equal(&settings(), &other));
    }
    #[test]
    fn create_reuse_and_ptex_offsets() {
        let mesh = MeshView { verts_num: 7, face_offsets: vec![0, 4, 7],
                              corner_verts: vec![0,1,2,3,0,4,5], edges: vec![(0,1)] };
        let mut subdiv = new_from_mesh(&settings(), &mesh, 0.0).unwrap();
        assert_eq!(face_ptex_offset_get(&mut subdiv), [0, 1, 4]);
        // Same settings+topology reuses; changed level rebuilds.
        let reused = update_from_mesh(Some(subdiv), &settings(), &mesh, 0.0);
        let mut changed = settings(); changed.level = 3;
        let rebuilt = update_from_mesh(Some(reused), &changed, &mesh, 0.0);
        assert_eq!(rebuilt.settings.level, 3);
        assert!(!free(rebuilt));
        assert!(new_from_mesh(&settings(), &MeshView::default(), 0.0).is_none());
    }
}
