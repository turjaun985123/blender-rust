//! OpenSubdiv converter interface: the data handed to the topology
//! refiner plus the settings-to-OpenSubdiv enum mapping declarations.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_converter.hh";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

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
/// OpenSubdiv C-API values (opensubdiv_capi_type.hh), in declaration order.
pub const OSD_VTX_BOUNDARY_NONE: i32 = 0;
pub const OSD_VTX_BOUNDARY_EDGE_ONLY: i32 = 1;
pub const OSD_VTX_BOUNDARY_EDGE_AND_CORNER: i32 = 2;
pub const OSD_FVAR_LINEAR_INTERPOLATION_NONE: i32 = 0;
pub const OSD_FVAR_LINEAR_INTERPOLATION_CORNERS_ONLY: i32 = 1;
pub const OSD_FVAR_LINEAR_INTERPOLATION_CORNERS_PLUS1: i32 = 2;
pub const OSD_FVAR_LINEAR_INTERPOLATION_CORNERS_PLUS2: i32 = 3;
pub const OSD_FVAR_LINEAR_INTERPOLATION_BOUNDARIES: i32 = 4;
pub const OSD_FVAR_LINEAR_INTERPOLATION_ALL: i32 = 5;
pub const OSD_SCHEME_BILINEAR: i32 = 0;
pub const OSD_SCHEME_CATMARK: i32 = 1;
pub const OSD_SCHEME_LOOP: i32 = 2;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UvLayer {
    pub uvs_num: i32,
    pub corner_uv_indices: Vec<i32>,
}

/// Converter payload (opensubdiv_converter_capi.hh). Ownership of the
/// storage replaces the C++ `user_data`/`freeUserData` pair: dropping the
/// converter frees its data, but the converter value itself is the
/// caller's, matching the upstream note.
#[derive(Clone, Debug, Default)]
pub struct OpenSubdivConverter {
    pub verts_num: i32,
    pub edges: Vec<(i32, i32)>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub edge_sharpness: Vec<f32>,
    pub vert_sharpness: Vec<f32>,
    pub uv_layers: Vec<UvLayer>,
    pub scheme_type: i32,
    pub vtx_boundary_interpolation: i32,
    pub fvar_linear_interpolation: i32,
    /// Set once `converter_free` ran its user-data cleanup.
    pub user_data_freed: bool,
}

/// Minimal mesh view needed to initialise a converter.
#[derive(Clone, Debug, Default)]
pub struct MeshView {
    pub verts_num: i32,
    pub edges: Vec<(i32, i32)>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
}

pub fn converter_vtx_boundary_interpolation_from_settings(settings: &Settings) -> i32 {
    match settings.vtx_boundary_interpolation {
        VtxBoundaryInterpolation::None => OSD_VTX_BOUNDARY_NONE,
        VtxBoundaryInterpolation::EdgeOnly => OSD_VTX_BOUNDARY_EDGE_ONLY,
        VtxBoundaryInterpolation::EdgeAndCorner => OSD_VTX_BOUNDARY_EDGE_AND_CORNER,
    }
}

pub fn converter_fvar_linear_from_settings(settings: &Settings) -> i32 {
    match settings.fvar_linear_interpolation {
        FVarLinearInterpolation::None => OSD_FVAR_LINEAR_INTERPOLATION_NONE,
        FVarLinearInterpolation::CornersOnly => OSD_FVAR_LINEAR_INTERPOLATION_CORNERS_ONLY,
        FVarLinearInterpolation::CornersAndJunctions => OSD_FVAR_LINEAR_INTERPOLATION_CORNERS_PLUS1,
        FVarLinearInterpolation::CornersJunctionsAndConcave =>
            OSD_FVAR_LINEAR_INTERPOLATION_CORNERS_PLUS2,
        FVarLinearInterpolation::Boundaries => OSD_FVAR_LINEAR_INTERPOLATION_BOUNDARIES,
        FVarLinearInterpolation::All => OSD_FVAR_LINEAR_INTERPOLATION_ALL,
    }
}

/// Fill the converter header fields from settings and a plain mesh view.
/// The full manifold/sharpness/UV construction lives in
/// subdiv_converter_mesh; this is the interface-level initialisation.
pub fn converter_init_for_mesh(converter: &mut OpenSubdivConverter, settings: &Settings, mesh: &MeshView) {
    converter.verts_num = mesh.verts_num;
    converter.edges = mesh.edges.clone();
    converter.face_offsets = mesh.face_offsets.clone();
    converter.corner_verts = mesh.corner_verts.clone();
    converter.scheme_type = OSD_SCHEME_CATMARK;
    converter.vtx_boundary_interpolation =
        converter_vtx_boundary_interpolation_from_settings(settings);
    converter.fvar_linear_interpolation = converter_fvar_linear_from_settings(settings);
    converter.user_data_freed = false;
}

/// Free converter data (not the converter value itself).
pub fn converter_free(converter: &mut OpenSubdivConverter) {
    converter.edges.clear();
    converter.face_offsets.clear();
    converter.corner_verts.clear();
    converter.edge_sharpness.clear();
    converter.vert_sharpness.clear();
    converter.uv_layers.clear();
    converter.user_data_freed = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settings() -> Settings {
        Settings { is_simple: false, is_adaptive: true, level: 2, use_creases: true,
                   vtx_boundary_interpolation: VtxBoundaryInterpolation::EdgeAndCorner,
                   fvar_linear_interpolation: FVarLinearInterpolation::CornersJunctionsAndConcave }
    }
    #[test]
    fn enum_mapping_and_init_free() {
        let s = settings();
        assert_eq!(converter_vtx_boundary_interpolation_from_settings(&s), 2);
        assert_eq!(converter_fvar_linear_from_settings(&s), 3);
        let mesh = MeshView { verts_num: 4, edges: vec![(0,1)], face_offsets: vec![0,4],
                              corner_verts: vec![0,1,2,3] };
        let mut conv = OpenSubdivConverter::default();
        converter_init_for_mesh(&mut conv, &s, &mesh);
        assert_eq!(conv.verts_num, 4);
        converter_free(&mut conv);
        assert!(conv.user_data_freed && conv.edges.is_empty());
    }
}
