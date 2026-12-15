//! Public dual-contouring remesh API: input mesh description, output
//! callbacks, flags/mode and the `dualcon` entry-point contract.
//!
//! Dual-contouring conversion (write-only batch DUA2): upstream is a C
//! header with raw strided pointers and function-pointer callbacks.
//! Here the input is typed slices (strides kept as descriptive fields),
//! the three output callbacks become the [`DualConOutput`] trait, and
//! the entry point itself is implemented in `dualcon_c_api_cpp.rs`.
//! Flag/mode values match upstream exactly.

pub const ORIGINAL_PATH: &str = "intern/dualcon/dualcon.h";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: raw strided pointers and C function-pointer callbacks replaced by typed slices and an output trait; entry-point body lives in dualcon_c_api_cpp";

/// Vertex coordinates (`DualConCo` upstream: array of `float[3]`).
pub type DualConCo = [[f32; 3]];
/// Corner triangles (`DualConTri`: array of `unsigned int[3]`, holding
/// indices into the corner-vertex array).
pub type DualConTri = [[u32; 3]];
/// Corner-vertex indices (`DualConCornerVerts`: `unsigned int` array
/// mapping each corner to a vertex index).
pub type DualConCornerVerts = [u32];

/// Input mesh (`DualConInput`). Upstream strides are byte strides
/// between elements; they are retained here for fidelity but the typed
/// slices already step element-wise.
#[derive(Clone, Copy, Debug)]
pub struct DualConInput<'a> {
    pub corner_verts: &'a DualConCornerVerts,
    pub co: &'a DualConCo,
    pub co_stride: i32,
    pub totco: i32,
    pub corner_tris: &'a DualConTri,
    pub tri_stride: i32,
    pub tottri: i32,
    pub corner_verts_stride: i32,
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl<'a> DualConInput<'a> {
    /// Vertex coordinate reached through corner `corner`:
    /// `co[corner_verts[corner]]`, `None` if either index is out of range.
    pub fn corner_co(&self, corner: u32) -> Option<[f32; 3]> {
        let vert = *self.corner_verts.get(corner as usize)?;
        self.co.get(vert as usize).copied()
    }
}

/// Output sink: the three upstream callbacks
/// (`DualConAllocOutput` / `DualConAddVert` / `DualConAddQuad`) as one
/// trait. `alloc_output` is told the total vertex/quad counts first;
/// then `add_vert` / `add_quad` are called per element.
pub trait DualConOutput {
    fn alloc_output(&mut self, totvert: i32, totquad: i32);
    fn add_vert(&mut self, co: [f32; 3]);
    fn add_quad(&mut self, vert_indices: [i32; 4]);
}

/// Flags (`DualConFlags`): flood-fill sign generation.
pub const DUALCON_FLOOD_FILL: u32 = 1;

/// Vertex placement mode (`DualConMode`), values as upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DualConMode {
    /// Blocky: cell centroid.
    Centroid = 0,
    /// Smooth: mass point of edge intersections.
    MassPoint = 1,
    /// Keeps sharp edges (QEF minimizer).
    SharpFeatures = 2,
}

/// The settings tail of the upstream `dualcon(...)` signature.
#[derive(Clone, Copy, Debug)]
pub struct DualConSettings {
    pub flags: u32,
    pub mode: DualConMode,
    pub threshold: f32,
    pub hermite_num: f32,
    pub scale: f32,
    pub depth: i32,
}

impl DualConSettings {
    pub fn flood_fill(&self) -> bool {
        self.flags & DUALCON_FLOOD_FILL != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_and_flag_values() {
        assert_eq!(DUALCON_FLOOD_FILL, 1);
        assert_eq!(DualConMode::Centroid as i32, 0);
        assert_eq!(DualConMode::MassPoint as i32, 1);
        assert_eq!(DualConMode::SharpFeatures as i32, 2);
    }

    #[test]
    fn corner_lookup() {
        let co = [[0.0, 0.0, 0.0], [1.0, 2.0, 3.0]];
        let corner_verts = [1u32, 0];
        let tris = [[0u32, 1, 1]];
        let input = DualConInput {
            corner_verts: &corner_verts,
            co: &co,
            co_stride: 12,
            totco: 2,
            corner_tris: &tris,
            tri_stride: 12,
            tottri: 1,
            corner_verts_stride: 4,
            min: [0.0; 3],
            max: [1.0, 2.0, 3.0],
        };
        assert_eq!(input.corner_co(0), Some([1.0, 2.0, 3.0]));
        assert_eq!(input.corner_co(9), None);
        let settings = DualConSettings {
            flags: DUALCON_FLOOD_FILL,
            mode: DualConMode::SharpFeatures,
            threshold: 0.0,
            hermite_num: 1.0,
            scale: 1.0,
            depth: 8,
        };
        assert!(settings.flood_fill());
    }
}
