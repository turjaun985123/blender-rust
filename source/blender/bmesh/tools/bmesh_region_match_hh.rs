//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_region_match.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Declaration for finding topologically matching face regions.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_region_match.hh";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

/// Take a single contiguous face region and return every other face
/// region with matching topology (each inner vec is one region of
/// face indices). Upstream returns the count and a list of
/// null-terminated arrays; here the regions themselves are returned.
pub trait MeshRegionMatch {
    fn mesh_region_match(&self, faces_region: &[usize]) -> Vec<Vec<usize>>;
}

#[cfg(test)]
mod tests {
    #[test]
    fn status_is_written() {
        assert_eq!(super::STATUS, "written");
    }
}
