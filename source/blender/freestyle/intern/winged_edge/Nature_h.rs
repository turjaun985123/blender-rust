//! Bit flags classifying Freestyle vertices and feature edges.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/Nature.h";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";
pub type VertexNature = u16;
pub const POINT: VertexNature = 0;
pub const S_VERTEX: VertexNature = 1 << 0;
pub const VIEW_VERTEX: VertexNature = 1 << 1;
pub const NON_T_VERTEX: VertexNature = 1 << 2;
pub const T_VERTEX: VertexNature = 1 << 3;
pub const CUSP: VertexNature = 1 << 4;
pub type EdgeNature = u16;
pub const NO_FEATURE: EdgeNature = 0;
pub const SILHOUETTE: EdgeNature = 1 << 0;
pub const BORDER: EdgeNature = 1 << 1;
pub const CREASE: EdgeNature = 1 << 2;
pub const RIDGE: EdgeNature = 1 << 3;
pub const VALLEY: EdgeNature = 1 << 4;
pub const SUGGESTIVE_CONTOUR: EdgeNature = 1 << 5;
pub const MATERIAL_BOUNDARY: EdgeNature = 1 << 6;
pub const EDGE_MARK: EdgeNature = 1 << 7;
pub fn has(nature: u16, mask: u16) -> bool { nature & mask == mask }
pub fn has_any(nature: u16, mask: u16) -> bool { nature & mask != 0 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_values_match_header() {
        assert_eq!((S_VERTEX, VIEW_VERTEX, NON_T_VERTEX, T_VERTEX, CUSP), (1, 2, 4, 8, 16));
        assert_eq!((SILHOUETTE, BORDER, CREASE, RIDGE, VALLEY), (1, 2, 4, 8, 16));
        assert_eq!((SUGGESTIVE_CONTOUR, MATERIAL_BOUNDARY, EDGE_MARK), (32, 64, 128));
        assert!(has(VIEW_VERTEX | T_VERTEX, T_VERTEX));
        assert!(!has_any(NO_FEATURE, SILHOUETTE));
    }
}
