//! Rust port of `intern/cycles/hydra/render_buffer.cpp`: AOV buffer
//! allocation/mapping plus float-tile writes converted per destination
//! format (unorm8, snorm8, half, float, int/ID).
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/render_buffer.cpp";
pub const ORIGINAL_LINES: u32 = 285;
pub const STATUS: &str = "written-partial: HdFormat/VtValue and session AOV removal are stand-ins; half conversion is a CPU mirror";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HdFormat {
    Invalid,
    UNorm8, UNorm8Vec2, UNorm8Vec3, UNorm8Vec4,
    SNorm8, SNorm8Vec2, SNorm8Vec3, SNorm8Vec4,
    Float16, Float16Vec2, Float16Vec3, Float16Vec4,
    Float32, Float32Vec2, Float32Vec3, Float32Vec4,
    Int32, Int32Vec2, Int32Vec3, Int32Vec4,
}
impl HdFormat {
    pub fn components(&self) -> usize {
        use HdFormat::*;
        match self {
            Invalid => 0,
            UNorm8 | SNorm8 | Float16 | Float32 | Int32 => 1,
            UNorm8Vec2 | SNorm8Vec2 | Float16Vec2 | Float32Vec2 | Int32Vec2 => 2,
            UNorm8Vec3 | SNorm8Vec3 | Float16Vec3 | Float32Vec3 | Int32Vec3 => 3,
            UNorm8Vec4 | SNorm8Vec4 | Float16Vec4 | Float32Vec4 | Int32Vec4 => 4,
        }
    }
    pub fn component_bytes(&self) -> usize {
        use HdFormat::*;
        match self {
            Invalid => 0,
            UNorm8 | UNorm8Vec2 | UNorm8Vec3 | UNorm8Vec4
            | SNorm8 | SNorm8Vec2 | SNorm8Vec3 | SNorm8Vec4 => 1,
            Float16 | Float16Vec2 | Float16Vec3 | Float16Vec4 => 2,
            _ => 4,
        }
    }
    pub fn data_size(&self) -> usize { self.components() * self.component_bytes() }
}

/// Per-format scalar conversions from the original anonymous namespace.
pub fn convert_simple(v: f32) -> f32 { v }
/// ID AOVs store 1-based ids; the buffer wants 0-based with -1 background.
pub fn convert_id(v: f32) -> i32 { v as i32 - 1 }
pub fn convert_unorm8(v: f32) -> u8 { (v * 255.0) as u8 }
pub fn convert_snorm8(v: f32) -> i8 { (v * 127.0) as i8 }
/// float -> IEEE half bits (round-to-nearest-even), CPU mirror of the
/// image half conversion for ordinary values.
pub fn float_to_half(v: f32) -> u16 {
    let bits = v.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32 - 112; // rebias 127 -> 15
    let frac = bits & 0x7f_ffff;
    if exp >= 31 { return sign | 0x7c00; } // inf / overflow
    if exp <= 0 {
        if exp < -10 { return sign; } // underflow to zero
        let m = frac | 0x80_0000;
        let shift = (14 - exp) as u32;
        let mut half_frac = (m >> shift) as u16;
        // round to nearest even
        let rem = m & ((1u32 << shift) - 1);
        let halfway = 1u32 << (shift - 1);
        if rem > halfway || (rem == halfway && half_frac & 1 == 1) { half_frac += 1; }
        return sign | half_frac;
    }
    let mut out = sign | ((exp as u16) << 10) | (frac >> 13) as u16;
    let rem = frac & 0x1fff;
    if rem > 0x1000 || (rem == 0x1000 && out & 1 == 1) { out += 1; }
    out
}
pub fn half_to_float(h: u16) -> f32 {
    let sign = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exp = ((h >> 10) & 0x1f) as i32;
    let frac = (h & 0x3ff) as f32;
    match exp {
        0 => sign * (frac / 1024.0) * (2f32).powi(-14),
        31 => if frac == 0.0 { sign * f32::INFINITY } else { f32::NAN },
        _ => sign * (1.0 + frac / 1024.0) * (2f32).powi(exp - 15),
    }
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesRenderBuffer {
    pub id: String,
    pub width: u32,
    pub height: u32,
    pub format: HdFormat,
    pub data: Vec<u8>,
    pub data_size: usize,
    pub resource: Option<String>,
    pub resource_used: bool,
    pub mapped_count: i32,
    pub converged: bool,
    pub errors: Vec<String>,
}
impl Default for HdFormat { fn default() -> Self { HdFormat::Invalid } }

impl HdCyclesRenderBuffer {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), ..Default::default() }
    }
    /// Finalize removes the buffer from session AOV bindings first.
    pub fn finalize(&mut self, remove_from_bindings: impl FnOnce(&str)) {
        remove_from_bindings(&self.id.clone());
    }
    pub fn allocate(&mut self, dims: (i32, i32, i32), format: HdFormat) -> bool {
        if dims.2 != 1 {
            self.errors.push("Allocate called with dimensions that are not 2D".into());
            return false;
        }
        let new_size = (dims.0.max(0) as usize) * (dims.1.max(0) as usize)
            * format.data_size();
        if self.data_size == new_size && new_size != 0 {
            // Same byte size: keep existing allocation (and dimensions).
            return true;
        }
        if self.is_mapped() {
            self.errors.push("Allocate called while buffer is mapped".into());
            return false;
        }
        self.width = dims.0.max(0) as u32;
        self.height = dims.1.max(0) as u32;
        self.format = format;
        self.data_size = new_size;
        self.resource_used = false;
        true
    }
    pub fn deallocate(&mut self) {
        self.width = 0; self.height = 0; self.format = HdFormat::Invalid;
        self.data.clear(); self.data.shrink_to_fit();
        self.data_size = 0; self.resource = None;
    }
    /// Mapping is unavailable while a GPU resource is set.
    pub fn map(&mut self) -> Option<&mut [u8]> {
        if self.resource.is_some() { return None; }
        if self.data.len() != self.data_size { self.data.resize(self.data_size, 0); }
        self.mapped_count += 1;
        Some(&mut self.data)
    }
    pub fn unmap(&mut self) { self.mapped_count -= 1; }
    pub fn is_mapped(&self) -> bool { self.mapped_count != 0 }
    pub fn resolve(&mut self) {}
    pub fn is_converged(&self) -> bool { self.converged }
    pub fn set_converged(&mut self, c: bool) { self.converged = c; }
    pub fn is_resource_used(&self) -> bool { self.resource_used }
    pub fn get_resource(&mut self) -> Option<String> {
        self.resource_used = true;
        self.resource.clone()
    }
    pub fn set_resource(&mut self, r: Option<String>) { self.resource = r; }

    /// Write a float tile into the buffer at an offset, converting per
    /// destination format; writes clip to buffer bounds and channel count.
    pub fn write_pixels(&mut self, src: &[f32], offset: (i32, i32),
                        src_dims: (i32, i32), src_channels: usize, is_id: bool) {
        if self.data.len() != self.data_size {
            self.data.resize(self.data_size, 0);
        }
        let dst_channels = self.format.components();
        if dst_channels == 0 {
            self.errors.push("WritePixels called with unsupported format".into());
            return;
        }
        let write_w = (src_dims.0.max(0) as usize)
            .min((self.width as i32 - offset.0).max(0) as usize);
        let write_h = (src_dims.1.max(0) as usize)
            .min((self.height as i32 - offset.1).max(0) as usize);
        let channels = src_channels.min(dst_channels);
        let comp_bytes = self.format.component_bytes();
        for y in 0..write_h {
            for x in 0..write_w {
                for c in 0..channels {
                    let s_idx = (y * src_dims.0.max(0) as usize + x) * src_channels + c;
                    let Some(&v) = src.get(s_idx) else { continue };
                    let dx = offset.0 as usize + x;
                    let dy = offset.1 as usize + y;
                    let d_idx = ((dy * self.width as usize + dx) * dst_channels + c)
                        * comp_bytes;
                    if d_idx + comp_bytes > self.data.len() { continue; }
                    match self.format {
                        HdFormat::UNorm8 | HdFormat::UNorm8Vec2
                        | HdFormat::UNorm8Vec3 | HdFormat::UNorm8Vec4 => {
                            self.data[d_idx] = convert_unorm8(v);
                        }
                        HdFormat::SNorm8 | HdFormat::SNorm8Vec2
                        | HdFormat::SNorm8Vec3 | HdFormat::SNorm8Vec4 => {
                            self.data[d_idx] = convert_snorm8(v) as u8;
                        }
                        HdFormat::Float16 | HdFormat::Float16Vec2
                        | HdFormat::Float16Vec3 | HdFormat::Float16Vec4 => {
                            self.data[d_idx..d_idx + 2]
                                .copy_from_slice(&float_to_half(v).to_le_bytes());
                        }
                        HdFormat::Float32 | HdFormat::Float32Vec2
                        | HdFormat::Float32Vec3 | HdFormat::Float32Vec4 => {
                            self.data[d_idx..d_idx + 4]
                                .copy_from_slice(&convert_simple(v).to_le_bytes());
                        }
                        HdFormat::Int32 if is_id => {
                            self.data[d_idx..d_idx + 4]
                                .copy_from_slice(&convert_id(v).to_le_bytes());
                        }
                        HdFormat::Int32 | HdFormat::Int32Vec2
                        | HdFormat::Int32Vec3 | HdFormat::Int32Vec4 => {
                            // Non-ID int path reinterprets through float->int
                            // identity conversion upstream (value as int).
                            self.data[d_idx..d_idx + 4]
                                .copy_from_slice(&(v as i32).to_le_bytes());
                        }
                        HdFormat::Invalid => {}
                    }
                }
            }
        }
    }
    /// Read back one float component (test/debug helper).
    pub fn read_float(&self, x: usize, y: usize, c: usize) -> Option<f32> {
        let idx = ((y * self.width as usize + x) * self.format.components() + c) * 4;
        let bytes: [u8; 4] = self.data.get(idx..idx + 4)?.try_into().ok()?;
        Some(f32::from_le_bytes(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocate_map_and_write_float() {
        let mut b = HdCyclesRenderBuffer::new("/color");
        assert!(!b.allocate((2, 2, 2), HdFormat::Float32Vec4)); // not 2D
        assert!(b.allocate((2, 1, 1), HdFormat::Float32Vec4));
        assert!(b.map().is_some());
        assert!(b.is_mapped());
        assert!(!b.allocate((4, 1, 1), HdFormat::Float32Vec4)); // mapped
        b.unmap();
        b.write_pixels(&[0.25, 0.5, 0.75, 1.0, 1.0, 0.0, 0.0, 1.0],
                       (0, 0), (2, 1), 4, false);
        assert_eq!(b.read_float(0, 0, 1), Some(0.5));
        assert_eq!(b.read_float(1, 0, 0), Some(1.0));
    }
    #[test]
    fn conversions() {
        assert_eq!(convert_id(3.0), 2);
        assert_eq!(convert_id(0.0), -1);
        assert_eq!(convert_unorm8(1.0), 255);
        assert_eq!(convert_snorm8(-1.0), -127);
        assert_eq!(half_to_float(float_to_half(1.5)), 1.5);
        assert_eq!(half_to_float(float_to_half(0.1)), 0.099975586);
        let mut b = HdCyclesRenderBuffer::new("/id");
        assert!(b.allocate((1, 1, 1), HdFormat::Int32));
        b.write_pixels(&[5.0], (0, 0), (1, 1), 1, true);
        assert_eq!(i32::from_le_bytes(b.data[0..4].try_into().unwrap()), 4);
    }
    #[test]
    fn resource_blocks_mapping() {
        let mut b = HdCyclesRenderBuffer::new("/color");
        assert!(b.allocate((1, 1, 1), HdFormat::Float16Vec4));
        b.set_resource(Some("texture".into()));
        assert!(b.map().is_none());
        assert_eq!(b.get_resource().as_deref(), Some("texture"));
        assert!(b.is_resource_used());
    }
}
