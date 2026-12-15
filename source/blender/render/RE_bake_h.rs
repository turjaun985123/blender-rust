//! Conversion of `source/blender/render/RE_bake.h`: bake target/pixel
//! types and the declared bake API. Mesh rasterization and the external
//! engine are stand-ins (callbacks); target layout, mask filling, margin
//! dispatch and normal swizzle/compression are real logic.

pub const ORIGINAL_PATH: &str = "source/blender/render/RE_bake.h";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str =
    "written-partial: mesh rasterization, BVH ray casting and external engine are stand-ins";

pub const RE_MAXNAME: usize = 74; // (MAX_ID_NAME - 2) + 10, MAX_ID_NAME = 66

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScenePassType {
    Combined, Depth, Ao, Mist, Uv, Shadow, Position, Normal, Vector,
    IndexOb, Emit, Environment, IndexMa, DiffuseDirect, DiffuseIndirect,
    DiffuseColor, GlossyDirect, GlossyIndirect, GlossyColor, TransmDirect,
    TransmIndirect, TransmColor, SubsurfaceDirect, SubsurfaceIndirect,
    SubsurfaceColor,
}

/// Channel depth of a pass. Upstream currently always returns 4 (the
/// byte-from-float conversion assumes RGBA); the per-pass table below is
/// the intended depth kept for when that limitation lifts.
pub fn pass_depth(_pass: ScenePassType) -> usize { 4 }
pub fn pass_depth_intended(pass: ScenePassType) -> usize {
    use ScenePassType::*;
    match pass {
        Depth | Ao | Mist => 1,
        Uv => 2,
        _ => 3,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeNormalSwizzle { PosX, PosY, PosZ, NegX, NegY, NegZ }
impl BakeNormalSwizzle {
    pub fn index_sign(self) -> (usize, f32) {
        use BakeNormalSwizzle::*;
        match self {
            PosX => (0, 1.0), PosY => (1, 1.0), PosZ => (2, 1.0),
            NegX => (0, -1.0), NegY => (1, -1.0), NegZ => (2, -1.0),
        }
    }
}
pub const DEFAULT_SWIZZLE: [BakeNormalSwizzle; 3] =
    [BakeNormalSwizzle::PosX, BakeNormalSwizzle::PosY, BakeNormalSwizzle::PosZ];

/// Map a unit normal component through the swizzle into [0,1] texture
/// space, with the small bias that makes neutral read as 128 not 127.
pub fn normal_compress(n: [f32; 3], swizzle: [BakeNormalSwizzle; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 {
        let (idx, sign) = swizzle[i].index_sign();
        out[i] = sign * n[idx] / 2.0 + 0.5 + 1e-5;
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeMarginType { AdjacentFaces, Extend }
impl BakeMarginType {
    pub fn from_raw(v: i32) -> Self {
        if v == 0 { BakeMarginType::AdjacentFaces } else { BakeMarginType::Extend }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BakeImage {
    pub image_id: i64,
    pub tile_number: i32,
    pub uv_offset: [f32; 2],
    pub width: i32,
    pub height: i32,
    /// Pixel offset of this image inside the flat bake result buffer.
    pub offset: usize,
    pub render_layer_name: String,
}
impl BakeImage {
    pub fn pixels(&self) -> usize {
        (self.width.max(0) as usize) * (self.height.max(0) as usize)
    }
    pub fn contains(&self, flat_index: usize) -> bool {
        flat_index >= self.offset && flat_index < self.offset + self.pixels()
    }
}

#[derive(Clone, Debug, Default)]
pub struct BakeTargets {
    pub images: Vec<BakeImage>,
    /// Material index -> index into `images` (None = no bake image).
    pub material_to_image: Vec<Option<usize>>,
    pub result: Vec<f32>,
    pub channels_num: usize,
    pub is_noncolor: bool,
}
impl BakeTargets {
    /// Assign flat offsets in image order and size the result buffer.
    pub fn layout(&mut self, channels: usize) {
        self.channels_num = channels;
        let mut offset = 0usize;
        for img in &mut self.images {
            img.offset = offset;
            offset += img.pixels();
        }
        self.result = vec![0.0; offset * channels];
    }
    pub fn pixels_num(&self) -> usize { self.images.iter().map(|i| i.pixels()).sum() }
    pub fn image_for_material(&self, material: usize) -> Option<&BakeImage> {
        self.material_to_image.get(material).copied().flatten()
            .and_then(|i| self.images.get(i))
    }
    pub fn pixel_mut(&mut self, flat_index: usize) -> Option<&mut [f32]> {
        let ch = self.channels_num;
        if ch == 0 { return None; }
        self.result.get_mut(flat_index * ch..(flat_index + 1) * ch)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BakePixel {
    pub primitive_id: i32,
    pub object_id: i32,
    pub seed: i32,
    pub uv: [f32; 2],
    pub du_dx: f32, pub du_dy: f32,
    pub dv_dx: f32, pub dv_dy: f32,
    /// Denoise-margin pixel: baked but not copied into the final image.
    pub is_margin: bool,
}
impl Default for BakePixel {
    fn default() -> Self {
        BakePixel { primitive_id: -1, object_id: 0, seed: 0, uv: [0.0; 2],
                    du_dx: 0.0, du_dy: 0.0, dv_dx: 0.0, dv_dy: 0.0, is_margin: false }
    }
}
impl BakePixel {
    pub fn is_blank(&self) -> bool { self.primitive_id == -1 }
}

pub const FILTER_MASK_NULL: u8 = 0;
pub const FILTER_MASK_USED: u8 = 1;
pub const FILTER_MASK_MARGIN: u8 = 2;

/// Mark pixels covered by real (non-margin) geometry as used; margin
/// generation only extends into the remaining null pixels.
pub fn bake_mask_fill(pixels: &[BakePixel], mask: &mut [u8]) {
    for (px, m) in pixels.iter().zip(mask.iter_mut()) {
        if px.primitive_id != -1 && !px.is_margin {
            *m = FILTER_MASK_USED;
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BakeHighPolyData {
    pub object_id: i64,
    pub evaluated_object_id: i64,
    pub mesh_id: i64,
    pub is_flip_object: bool,
    pub obmat: [[f32; 4]; 4],
    pub imat: [[f32; 4]; 4],
}

/// Clear colour for a bake image: flat tangent normal, or transparent /
/// opaque black for vector data depending on alpha support.
pub fn bake_clear_color(is_tangent: bool, can_contain_alpha: bool) -> [f32; 4] {
    match (is_tangent, can_contain_alpha) {
        (true, true) => [0.5, 0.5, 1.0, 0.0],
        (true, false) => [0.5, 0.5, 1.0, 1.0],
        (false, true) => [0.0, 0.0, 0.0, 0.0],
        (false, false) => [0.0, 0.0, 0.0, 1.0],
    }
}

/// External-engine bake hook (RE_bake_has_engine / RE_bake_engine).
pub trait BakeEngine {
    fn has_bake(&self) -> bool;
    fn bake(&mut self, object_id: i32, pixels: &[BakePixel],
            targets: &mut BakeTargets, pass: ScenePassType,
            pass_filter: i32, result: &mut [f32]) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn img(w: i32, h: i32) -> BakeImage {
        BakeImage { image_id: 1, tile_number: 1001, uv_offset: [0.0; 2],
                    width: w, height: h, offset: 0, render_layer_name: String::new() }
    }
    #[test]
    fn layout_assigns_offsets() {
        let mut t = BakeTargets { images: vec![img(4, 4), img(2, 8)], ..Default::default() };
        t.layout(4);
        assert_eq!(t.images[1].offset, 16);
        assert_eq!(t.result.len(), 32 * 4);
        assert!(t.images[0].contains(15) && !t.images[0].contains(16));
    }
    #[test]
    fn mask_skips_margin_and_blank() {
        let px = [BakePixel { primitive_id: 3, ..Default::default() },
                  BakePixel { primitive_id: 3, is_margin: true, ..Default::default() },
                  BakePixel::default()];
        let mut mask = [0u8; 3];
        bake_mask_fill(&px, &mut mask);
        assert_eq!(mask, [FILTER_MASK_USED, 0, 0]);
    }
    #[test]
    fn swizzle_negates_and_biases() {
        let out = normal_compress([0.0, 0.0, 1.0],
            [BakeNormalSwizzle::PosX, BakeNormalSwizzle::NegY, BakeNormalSwizzle::PosZ]);
        assert!((out[0] - 0.50001).abs() < 1e-6);
        assert!((out[2] - 1.00001).abs() < 1e-6);
        assert_eq!(pass_depth(ScenePassType::Depth), 4);
        assert_eq!(pass_depth_intended(ScenePassType::Uv), 2);
    }
}
