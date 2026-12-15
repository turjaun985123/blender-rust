//! Declaration of the seam-bleed pixel-copy update. Upstream declares
//! one function; the value types are the minimal local shapes its
//! signature needs (tree/image/mesh-data proper live elsewhere).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pbvh_pixels_copy.hh";
pub const ORIGINAL_LINES: usize = 22;
pub const STATUS: &str = "written";

pub type TileNumber = i32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageTileInfo {
    pub tile_number: TileNumber,
    pub udim_offset: [i32; 2],
    pub resolution: [i32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct ImageInfo { pub tiles: Vec<ImageTileInfo> }
impl ImageInfo {
    pub fn tile(&self, n: TileNumber) -> Option<&ImageTileInfo> {
        self.tiles.iter().find(|t| t.tile_number == n)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ImageUser { pub tile: TileNumber, pub frame: i32 }

#[derive(Clone, Copy, Debug, Default)]
pub struct MeshDataSummary { pub corner_tris: usize, pub non_manifold_edges: usize }
impl MeshDataSummary {
    pub fn needs_copy(&self) -> bool {
        self.corner_tris > 0 && self.non_manifold_edges > 0
    }
}

/// Rebuild per-tile copy commands bleeding pixels across seams.
pub trait CopyUpdate {
    fn copy_update(&mut self, image: &ImageInfo, user: &ImageUser, mesh: &MeshDataSummary);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lookup_and_need() {
        let image = ImageInfo { tiles: vec![ImageTileInfo {
            tile_number: 1002, udim_offset: [1,0], resolution: [512,512] }] };
        assert_eq!(image.tile(1002).unwrap().udim_offset, [1,0]);
        assert!(image.tile(1001).is_none());
        assert!(!MeshDataSummary::default().needs_copy());
        assert!(MeshDataSummary{corner_tris:4, non_manifold_edges:1}.needs_copy());
    }
}
