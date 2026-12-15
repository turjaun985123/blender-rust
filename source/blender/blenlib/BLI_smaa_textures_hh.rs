//! SMAA lookup-texture dimensions (upstream `BLI_smaa_textures.hh`).
//! The byte tables themselves live in `intern/smaa_textures.cc`, not here.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_smaa_textures.hh";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written-partial: dimensions only; area/search texture bytes are defined in intern/smaa_textures.cc (not in this batch)";
pub const AREATEX_WIDTH: usize = 160;
pub const AREATEX_HEIGHT: usize = 560;
pub const AREATEX_PITCH: usize = AREATEX_WIDTH * 2;
pub const AREATEX_SIZE: usize = AREATEX_HEIGHT * AREATEX_PITCH;
pub const SEARCHTEX_WIDTH: usize = 64;
pub const SEARCHTEX_HEIGHT: usize = 16;
pub const SEARCHTEX_PITCH: usize = SEARCHTEX_WIDTH;
pub const SEARCHTEX_SIZE: usize = SEARCHTEX_HEIGHT * SEARCHTEX_PITCH;
#[derive(Clone, Copy, Debug)]
pub struct SmaaTexture<'a> { pub bytes: &'a [u8], pub width: usize, pub height: usize, pub pitch: usize }
impl<'a> SmaaTexture<'a> {
    pub fn area(bytes: &'a [u8]) -> Option<Self> {
        (bytes.len() == AREATEX_SIZE).then_some(Self { bytes, width: AREATEX_WIDTH, height: AREATEX_HEIGHT, pitch: AREATEX_PITCH })
    }
    pub fn search(bytes: &'a [u8]) -> Option<Self> {
        (bytes.len() == SEARCHTEX_SIZE).then_some(Self { bytes, width: SEARCHTEX_WIDTH, height: SEARCHTEX_HEIGHT, pitch: SEARCHTEX_PITCH })
    }
    pub fn texel(&self, x: usize, y: usize) -> Option<&'a [u8]> {
        if x >= self.width || y >= self.height { return None; }
        let bpp = self.pitch / self.width;
        let i = y * self.pitch + x * bpp;
        self.bytes.get(i..i + bpp)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sizes() {
        assert_eq!(AREATEX_SIZE, 179_200); assert_eq!(SEARCHTEX_SIZE, 1024);
        let buf = vec![7u8; SEARCHTEX_SIZE];
        assert_eq!(SmaaTexture::search(&buf).unwrap().texel(63, 15), Some(&[7][..]));
        assert!(SmaaTexture::area(&buf).is_none());
    }
}
