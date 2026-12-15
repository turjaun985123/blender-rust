//! GPU LUT generation handle plus PFM / C++-header writers for inspecting and baking tables (not for final runtime use).
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_precompute.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 173;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// LUT kind selector (mirror of the shared header).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum PrecomputeType {
    GgxBrdfSplitSum = 0, GgxBtdfIorGtOne = 1, GgxBsdfSplitSum = 2,
    BurleySssProfile = 3, RandomWalkSssProfile = 4,
    OrenNayarSplitSum = 5, OrenNayarLtc = 6,
}

/// A generated table: extent plus RGBA float pixels, row-major with x
/// fastest, then y, then z.
#[derive(Clone, Debug, Default)]
pub struct Precompute {
    pub table_extent: [i32; 3],
    pub raw_data: Vec<[f32; 4]>,
}
impl Precompute {
    pub fn new(table_extent: [i32; 3], raw_data: Vec<[f32; 4]>) -> Self {
        Self { table_extent, raw_data }
    }
    pub fn table_len(&self) -> usize {
        (self.table_extent[0].max(0) * self.table_extent[1].max(0)
            * self.table_extent[2].max(0)) as usize
    }
    /// Cast each pixel to its first `channels` components.
    pub fn data(&self, channels: usize) -> Vec<Vec<f32>> {
        let channels = channels.min(4);
        self.raw_data.iter().take(self.table_len())
            .map(|px| px[..channels].to_vec()).collect()
    }
}

/// Source pixel index for a PFM destination coordinate: x tiles over z,
/// y tiles over w, respecting OpenGL Y-up within each tile.
pub fn pfm_source_index(x: i64, y: i64, n_x: i64, n_y: i64, n_z: i64)
    -> i64 {
    let src_w = y / n_y;
    let src_z = x / n_x;
    let src_y = y % n_y;
    let src_x = x % n_x;
    (n_x * n_y * n_z * src_w) + (n_x * n_y * src_z) + (n_x * src_y) + src_x
}

/// Render the PFM file bytes: `PF` header, dimensions, `-1.0` scale
/// (little-endian), then binary float3 pixels. At most 3 channels.
pub fn write_to_pfm(pixels: &[[f32; 4]], channels: usize,
                    n_x: i64, n_y: i64, n_z: i64, n_w: i64) -> Vec<u8> {
    assert!(channels < 4, "4 component PFM are not possible");
    let mut out = format!("PF\n{} {}\n-1.0\n", n_x * n_z, n_y * n_w)
        .into_bytes();
    for y in 0..n_y * n_w {
        for x in 0..n_x * n_z {
            let src = pfm_source_index(x, y, n_x, n_y, n_z) as usize;
            let mut data = [0.0f32; 3];
            if let Some(px) = pixels.get(src) {
                data[..channels].copy_from_slice(&px[..channels]);
            }
            for v in data { out.extend_from_slice(&v.to_le_bytes()); }
        }
    }
    out
}

/// Render a C++ array header for pasting into the LUT data file.
/// Dimensions print outermost-first (w, z, y, x), each only when > 1,
/// then the channel count.
pub fn write_to_header(name: &str, pixels: &[[f32; 4]], channels: usize,
                       n_x: i64, n_y: i64, n_z: i64, n_w: i64) -> String {
    let mut out = format!("const float {name}");
    for n in [n_w, n_z, n_y, n_x] {
        if n > 1 { out += &format!("[{n}]"); }
    }
    out += &format!("[{channels}] = {{\n");
    let nested = |n: i64, outer: bool| n > 1 || outer;
    for w in 0..n_w {
        if n_w > 1 { out += "{\n"; }
        for z in 0..n_z {
            if nested(n_z, n_w > 1) { out += "{\n"; }
            for y in 0..n_y {
                if nested(n_y, n_z > 1 || n_w > 1) { out += "{\n"; }
                for x in 0..n_x {
                    let brace = nested(n_x, n_y > 1 || n_z > 1 || n_w > 1);
                    if brace { out += "{"; }
                    let idx = (n_x * n_y * n_z * w + n_x * n_y * z
                               + n_x * y + x) as usize;
                    let px = pixels.get(idx).copied().unwrap_or([0.0; 4]);
                    for c in 0..channels {
                        out += &format!("{}f", px[c]);
                        if c + 1 < channels { out += ", "; }
                    }
                    if brace { out += if x + 1 < n_x { "}, " } else { "}" }; }
                }
                if nested(n_y, n_z > 1 || n_w > 1) {
                    out += if y + 1 < n_y { "},\n" } else { "}\n" };
                }
            }
            if nested(n_z, n_w > 1) {
                out += if z + 1 < n_z { "},\n" } else { "}\n" };
            }
        }
        if n_w > 1 { out += if w + 1 < n_w { "},\n" } else { "}\n" }; }
    }
    out += "};\n";
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn writers() {
        let px = vec![[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]];
        let pfm = write_to_pfm(&px, 3, 2, 1, 1, 1);
        assert!(pfm.starts_with(b"PF\n2 1\n-1.0\n"));
        assert_eq!(pfm.len(), b"PF\n2 1\n-1.0\n".len() + 2 * 12);
        let header = write_to_header("t", &px, 2, 2, 1, 1, 1);
        assert!(header.starts_with("const float t[2][2] = {\n"));
        assert!(header.contains("{1f, 2f}, {5f, 6f}"));
        assert_eq!(pfm_source_index(3, 0, 2, 1, 2), 3);
        let table = Precompute::new([2, 1, 1], px);
        assert_eq!(table.data(2), vec![vec![1.0, 2.0], vec![5.0, 6.0]]);
    }
}
