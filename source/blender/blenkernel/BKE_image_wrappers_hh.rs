//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_image_wrappers.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! UDIM image tile wrapper: tile number and x/y offsets.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_image_wrappers.hh";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written";

pub type TileNumber = i32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageTile {
    pub tile_number: TileNumber,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageTileWrapper {
    pub tile_number: TileNumber,
}
impl ImageTileWrapper {
    pub fn new(image_tile: &ImageTile) -> Self {
        Self { tile_number: image_tile.tile_number }
    }
    pub fn get_tile_number(&self) -> TileNumber { self.tile_number }
    pub fn get_tile_offset(&self) -> [i32; 2] {
        [self.get_tile_x_offset(), self.get_tile_y_offset()]
    }
    pub fn get_tile_x_offset(&self) -> i32 { (self.tile_number - 1001) % 10 }
    pub fn get_tile_y_offset(&self) -> i32 { (self.tile_number - 1001) / 10 }
    pub fn from_offset(x: i32, y: i32) -> Self {
        Self { tile_number: 1001 + x + y * 10 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn udim_offsets() {
        let wrapper = ImageTileWrapper::new(&ImageTile { tile_number: 1012 });
        assert_eq!(wrapper.get_tile_offset(), [1, 1]);
        assert_eq!(ImageTileWrapper::from_offset(1, 1).tile_number, 1012);
        assert_eq!(ImageTileWrapper::from_offset(0, 0).get_tile_offset(), [0, 0]);
    }
}
