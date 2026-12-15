//! Rust port of upstream Blender file `intern/opensubdiv/opensubdiv_converter_capi.hh` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/opensubdiv_converter_capi.hh";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

//! Converter descriptor: base-mesh topology handed to the topology
//! refiner factory. Spans become borrowed slices; `freeUserData`/`user_data`
//! become an optional boxed payload dropped with the converter.

/// Sharpness making an edge/vertex infinitely sharp; mirrors
/// OpenSubdiv Sdc::Crease::SHARPNESS_INFINITE (verified: 10.0).
pub const OPENSUBDIV_SHARPNESS_INFINITE: f32 = 10.0;
/// Sharpness below this is treated as smooth by the factory/compare code.
pub const SHARPNESS_EPSILON: f32 = 1e-6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SchemeType { Bilinear = 0, Catmark = 1, Loop = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VtxBoundaryInterpolation { None = 0, EdgeOnly = 1, EdgeAndCorner = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FVarLinearInterpolation {
    None = 0, CornersOnly = 1, CornersPlus1 = 2, CornersPlus2 = 3, Boundaries = 4, All = 5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UvLayer<'a> {
    /// Number of distinct UV (face-varying) values in the layer.
    pub uvs_num: i32,
    /// Per-corner UV index in [0, uvs_num), aligned with corner_verts.
    pub corner_uv_indices: &'a [i32],
}

#[derive(Clone, Debug)]
pub struct OpenSubdivConverter<'a> {
    pub verts_num: i32,
    /// Mesh edges as vertex pairs.
    pub edges: &'a [(i32, i32)],
    /// Face offsets (OffsetIndices layout: faces_num+1 entries).
    pub face_offsets: &'a [i32],
    /// Corner vertex indices, sliced by face_offsets.
    pub corner_verts: &'a [i32],
    /// Per-edge sharpness in [0, OPENSUBDIV_SHARPNESS_INFINITE], aligned
    /// with edges, or empty.
    pub edge_sharpness: &'a [f32],
    /// Per-vertex sharpness aligned with vertices, or empty. Includes the
    /// infinite sharpness for vertices adjacent to a loose edge.
    pub vert_sharpness: &'a [f32],
    pub uv_layers: &'a [UvLayer<'a>],
    pub scheme_type: SchemeType,
    pub vtx_boundary_interpolation: VtxBoundaryInterpolation,
    pub fvar_linear_interpolation: FVarLinearInterpolation,
    /// Opaque user payload (user_data + freeUserData upstream).
    pub user_data: Option<Box<dyn std::any::Any>>,
}

impl<'a> OpenSubdivConverter<'a> {
    pub fn faces_num(&self) -> usize {
        if self.face_offsets.is_empty() { 0 } else { self.face_offsets.len() - 1 }
    }
    pub fn face_verts(&self, face: usize) -> &'a [i32] {
        let start = self.face_offsets[face] as usize;
        let end = self.face_offsets[face + 1] as usize;
        &self.corner_verts[start..end]
    }
    /// Structural invariants asserted by the factory.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.verts_num < 0 { return Err("negative verts_num"); }
        if !self.edge_sharpness.is_empty() && self.edge_sharpness.len() != self.edges.len() {
            return Err("edge_sharpness not aligned with edges");
        }
        if !self.vert_sharpness.is_empty()
            && self.vert_sharpness.len() != self.verts_num as usize {
            return Err("vert_sharpness not aligned with verts");
        }
        for layer in self.uv_layers {
            if layer.corner_uv_indices.len() != self.corner_verts.len() {
                return Err("uv layer not aligned with corner_verts");
            }
        }
        Ok(())
    }
    pub fn is_sharp(sharpness: f32) -> bool { sharpness >= SHARPNESS_EPSILON }
    pub fn is_infinite_sharpness(sharpness: f32) -> bool {
        sharpness >= OPENSUBDIV_SHARPNESS_INFINITE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quad_converter() {
        let edges = [(0, 1), (1, 2), (2, 3), (3, 0)];
        let offsets = [0, 4];
        let corners = [0, 1, 2, 3];
        let c = OpenSubdivConverter {
            verts_num: 4, edges: &edges, face_offsets: &offsets, corner_verts: &corners,
            edge_sharpness: &[], vert_sharpness: &[], uv_layers: &[],
            scheme_type: SchemeType::Catmark,
            vtx_boundary_interpolation: VtxBoundaryInterpolation::EdgeOnly,
            fvar_linear_interpolation: FVarLinearInterpolation::None,
            user_data: None,
        };
        assert_eq!(c.faces_num(), 1);
        assert_eq!(c.face_verts(0), &[0, 1, 2, 3]);
        assert!(c.validate().is_ok());
        assert!(OpenSubdivConverter::is_infinite_sharpness(10.0));
    }
}
