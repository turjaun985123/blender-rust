//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_bevel.hh`
//! (commit 7d892b4e). Write-only conversion: tests are written but not run
//! in this wave.
//!
//! The header declares a single entry point, `BM_mesh_bevel`, plus forward
//! declarations of `CurveProfile` and `MDeformVert`. This port turns the
//! 24-argument C signature into a typed parameter struct ([`BevelParams`])
//! with the integer mode arguments replaced by enums whose discriminants
//! match the upstream `bmesh_operators.hh` / DNA values, so values read
//! from operators or modifiers round-trip unchanged.
//!
//! Semantics carried over from the header documentation:
//! - only tagged verts/edges are beveled (depending on affect type);
//! - newly created faces, edges and verts are tagged too, so the caller
//!   must clear tags first if it relies on them;
//! - `limit_offset` shrinks the offset to avoid geometry collisions;
//! - all tagged edges must be manifold.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_bevel.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// How the bevel amount (`offset`) is measured.
/// Values match `BEVEL_AMT_*` in `bmesh_operators.hh`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BevelOffsetType {
    /// Distance from the original edge, measured in each adjacent face.
    #[default]
    Offset = 0,
    /// Width of the new bevel face(s) across the profile.
    Width = 1,
    /// Depth from the original edge to the middle of the profile.
    Depth = 2,
    /// Percentage of the adjacent edge lengths.
    Percent = 3,
    /// Absolute slide distance along the adjacent faces.
    Absolute = 4,
}

impl BevelOffsetType {
    pub fn from_i32(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::Offset,
            1 => Self::Width,
            2 => Self::Depth,
            3 => Self::Percent,
            4 => Self::Absolute,
            _ => return None,
        })
    }
}

/// Which profile shape generator to use (`BEVEL_PROFILE_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BevelProfileType {
    /// Superellipse family driven by the scalar `profile` value.
    #[default]
    Superellipse = 0,
    /// User-drawn curve profile ([`CurveProfile`]).
    Custom = 1,
}

impl BevelProfileType {
    pub fn from_i32(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::Superellipse,
            1 => Self::Custom,
            _ => return None,
        })
    }
}

/// Whether tagged vertices or tagged edges are beveled
/// (`BEVEL_AFFECT_*`). Upstream passes this as a `bool` in
/// `BM_mesh_bevel`: `false` means vertices, `true` means edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BevelAffectType {
    Vertices = 0,
    #[default]
    Edges = 1,
}

impl BevelAffectType {
    pub fn from_i32(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::Vertices,
            1 => Self::Edges,
            _ => return None,
        })
    }
    /// The `bool` form used by the upstream signature.
    pub fn from_bool(affect_edges: bool) -> Self {
        if affect_edges { Self::Edges } else { Self::Vertices }
    }
    pub fn as_bool(self) -> bool {
        self == Self::Edges
    }
}

/// Face-strength assignment for weighted normals (`BEVEL_FACE_STRENGTH_*`,
/// matching `BevelModifierFaceStrengthMode` in DNA).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BevelFaceStrengthMode {
    #[default]
    None = 0,
    New = 1,
    Affected = 2,
    All = 3,
}

impl BevelFaceStrengthMode {
    pub fn from_i32(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::None,
            1 => Self::New,
            2 => Self::Affected,
            3 => Self::All,
            _ => return None,
        })
    }
}

/// Pattern used where bevels meet at a reflex (`outer`) or non-reflex
/// (`inner`) angle (`BEVEL_MITER_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BevelMiter {
    #[default]
    Sharp = 0,
    Patch = 1,
    Arc = 2,
}

impl BevelMiter {
    pub fn from_i32(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::Sharp,
            1 => Self::Patch,
            2 => Self::Arc,
            _ => return None,
        })
    }
}

/// How the vertex mesh at a >2-way intersection is built (`BEVEL_VMESH_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BevelVMeshMethod {
    /// Adjacent-edges pattern (subdivision based).
    #[default]
    Adj = 0,
    /// Cutoff pattern (profile ends capped by a face).
    Cutoff = 1,
}

impl BevelVMeshMethod {
    pub fn from_i32(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::Adj,
            1 => Self::Cutoff,
            _ => return None,
        })
    }
}

/// One user point of a custom profile. Coordinates are in profile space:
/// the profile runs from `(0, 1)` (start) to `(1, 0)` (end), with the
/// corner of the unit square at `(1, 1)`. Handle locations mirror the
/// DNA `CurveProfilePoint` layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CurveProfilePoint {
    pub x: f32,
    pub y: f32,
    /// Handle types (`h1`, `h2` in DNA: auto/vector/free/aligned).
    pub handle_types: [i8; 2],
    pub handle1_loc: [f32; 2],
    pub handle2_loc: [f32; 2],
}

impl CurveProfilePoint {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            handle_types: [0, 0],
            handle1_loc: [x, y],
            handle2_loc: [x, y],
        }
    }
}

/// User-drawn bevel profile (forward-declared in the header; the full
/// DNA struct lives in `DNA_curveprofile_types.h`). Only the path points
/// are kept here; the sampled table/segments are derived data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveProfile {
    pub path: Vec<CurveProfilePoint>,
    /// Preset the profile was reset from (`eCurveProfilePresets`).
    pub preset: i32,
}

impl CurveProfile {
    /// Straight-line profile from `(0, 1)` to `(1, 0)`.
    pub fn line() -> Self {
        Self {
            path: vec![CurveProfilePoint::new(0.0, 1.0), CurveProfilePoint::new(1.0, 0.0)],
            preset: 0,
        }
    }

    /// Sample the path polyline at `segments + 1` arc-length-even points.
    /// Returns `(x, y)` pairs in profile space, clamped to the unit
    /// square. An empty path yields the straight line.
    pub fn sample_even(&self, segments: usize) -> Vec<(f64, f64)> {
        let n = segments.max(1);
        let pts: Vec<(f64, f64)> = if self.path.len() >= 2 {
            self.path.iter().map(|p| (p.x as f64, p.y as f64)).collect()
        } else {
            vec![(0.0, 1.0), (1.0, 0.0)]
        };
        let mut cum = vec![0.0f64; pts.len()];
        for i in 1..pts.len() {
            let dx = pts[i].0 - pts[i - 1].0;
            let dy = pts[i].1 - pts[i - 1].1;
            cum[i] = cum[i - 1] + (dx * dx + dy * dy).sqrt();
        }
        let total = *cum.last().unwrap_or(&0.0);
        (0..=n)
            .map(|k| {
                if total <= 0.0 {
                    let t = k as f64 / n as f64;
                    return (t, 1.0 - t);
                }
                let target = total * k as f64 / n as f64;
                let seg = cum
                    .windows(2)
                    .position(|w| target <= w[1])
                    .unwrap_or(pts.len() - 2);
                let span = cum[seg + 1] - cum[seg];
                let t = if span > 0.0 { (target - cum[seg]) / span } else { 0.0 };
                let x = pts[seg].0 + t * (pts[seg + 1].0 - pts[seg].0);
                let y = pts[seg].1 + t * (pts[seg + 1].1 - pts[seg].1);
                (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0))
            })
            .collect()
    }
}

/// Per-vertex deform-group weights (forward-declared `MDeformVert`).
/// Used for vertex-only bevels weighted by a vertex group.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MDeformVert {
    /// `(group index, weight)` pairs.
    pub weights: Vec<(i32, f32)>,
}

impl MDeformVert {
    /// Weight of `vertex_group`, or 0 when the vertex is not in it.
    pub fn weight_for_group(&self, vertex_group: i32) -> f32 {
        self.weights
            .iter()
            .find(|(group, _)| *group == vertex_group)
            .map(|(_, w)| *w)
            .unwrap_or(0.0)
    }
}

/// All arguments of `BM_mesh_bevel` except the mesh itself, in upstream
/// argument order.
#[derive(Clone, Debug)]
pub struct BevelParams {
    /// Bevel amount; interpretation depends on `offset_type`.
    /// A non-positive offset is a no-op upstream.
    pub offset: f32,
    pub offset_type: BevelOffsetType,
    pub profile_type: BevelProfileType,
    /// Number of profile segments; clamped to at least 1 upstream.
    pub segments: i32,
    /// Superellipse profile shape, 0..1 (0.5 is round).
    pub profile: f32,
    pub affect_type: BevelAffectType,
    /// Scale amounts by edge/vertex bevel weights.
    pub use_weights: bool,
    /// Shrink offset to avoid collisions with nearby geometry.
    pub limit_offset: bool,
    /// Vertex-group weights for vertex bevels, indexed by vertex.
    pub dvert: Option<Vec<MDeformVert>>,
    pub vertex_group: i32,
    /// Material for new faces; negative inherits from adjacent faces.
    pub mat: i32,
    /// Prefer sliding along edges over keeping exact widths.
    pub loop_slide: bool,
    pub mark_seam: bool,
    pub mark_sharp: bool,
    pub harden_normals: bool,
    pub face_strength_mode: BevelFaceStrengthMode,
    pub miter_outer: BevelMiter,
    pub miter_inner: BevelMiter,
    /// Spread amount for inner miters.
    pub spread: f32,
    pub custom_profile: Option<CurveProfile>,
    pub vmesh_method: BevelVMeshMethod,
    /// Custom-data offsets of the bevel-weight layers (vert/edge).
    /// In this port weights live on the mesh elements directly; the
    /// offsets are retained so callers can round-trip them.
    pub bweight_offset_vert: i32,
    pub bweight_offset_edge: i32,
}

impl Default for BevelParams {
    fn default() -> Self {
        Self {
            offset: 0.1,
            offset_type: BevelOffsetType::Offset,
            profile_type: BevelProfileType::Superellipse,
            segments: 1,
            profile: 0.5,
            affect_type: BevelAffectType::Edges,
            use_weights: false,
            limit_offset: false,
            dvert: None,
            vertex_group: -1,
            mat: -1,
            loop_slide: true,
            mark_seam: false,
            mark_sharp: false,
            harden_normals: false,
            face_strength_mode: BevelFaceStrengthMode::None,
            miter_outer: BevelMiter::Sharp,
            miter_inner: BevelMiter::Sharp,
            spread: 0.1,
            custom_profile: None,
            vmesh_method: BevelVMeshMethod::Adj,
            bweight_offset_vert: -1,
            bweight_offset_edge: -1,
        }
    }
}

impl BevelParams {
    /// Effective segment count (upstream clamps to at least 1).
    pub fn seg(&self) -> usize {
        self.segments.max(1) as usize
    }

    /// Whether the call would do anything at all (upstream returns
    /// immediately for a non-positive offset).
    pub fn is_noop(&self) -> bool {
        !(self.offset > 0.0)
    }

    /// Superellipse exponent for `profile`, with the same special-case
    /// snapping as upstream: near 1 becomes the square profile (`1e4`),
    /// near 0.5 the circle (`2`), the line value `1`, and tiny values
    /// the square-in profile (`0`).
    pub fn superellipse_r(&self) -> f32 {
        if self.profile >= 0.950 {
            return 1.0e4;
        }
        if !(self.profile > 0.0) {
            return 0.0;
        }
        let r = -std::f32::consts::LN_2 / self.profile.sqrt().ln();
        if (r - 2.0).abs() < 1e-4 {
            2.0
        } else if (r - 1.0).abs() < 1e-4 {
            1.0
        } else if r < 1e-4 {
            0.0
        } else {
            r
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_values_round_trip() {
        assert_eq!(BevelOffsetType::from_i32(4), Some(BevelOffsetType::Absolute));
        assert_eq!(BevelOffsetType::from_i32(5), None);
        assert_eq!(BevelAffectType::from_bool(false), BevelAffectType::Vertices);
        assert_eq!(BevelAffectType::from_bool(true), BevelAffectType::Edges);
        assert_eq!(BevelMiter::Arc as i32, 2);
        assert_eq!(BevelVMeshMethod::from_i32(1), Some(BevelVMeshMethod::Cutoff));
    }

    #[test]
    fn superellipse_special_cases() {
        let mut p = BevelParams::default();
        p.profile = 0.5;
        assert_eq!(p.superellipse_r(), 2.0);
        p.profile = 0.99;
        assert_eq!(p.superellipse_r(), 1.0e4);
        p.profile = 0.25;
        assert_eq!(p.superellipse_r(), 1.0);
        p.profile = 0.0;
        assert_eq!(p.superellipse_r(), 0.0);
    }

    #[test]
    fn custom_profile_sampling_is_even() {
        let prof = CurveProfile::line();
        let pts = prof.sample_even(4);
        assert_eq!(pts.len(), 5);
        assert!((pts[2].0 - 0.5).abs() < 1e-9);
        assert!((pts[2].1 - 0.5).abs() < 1e-9);
    }

    #[test]
    fn deform_weight_lookup() {
        let dv = MDeformVert { weights: vec![(2, 0.75)] };
        assert_eq!(dv.weight_for_group(2), 0.75);
        assert_eq!(dv.weight_for_group(1), 0.0);
    }
}
