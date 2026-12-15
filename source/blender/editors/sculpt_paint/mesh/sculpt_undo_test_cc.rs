//! Sculpt undo compression round-trip test (upstream gtest fixture).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_undo_test.cc";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written-partial: cuboid mesh fixture replaced by generated grid data, ZSTD frame replaced by filter+RLE stand-in";

pub const CUBE_SIZE: [f32; 3] = [1.0, 1.0, 1.0];
pub const CUBE_SEGMENTS: [i32; 3] = [50, 50, 50];
/// Stand-in for the 50x50x50 cuboid: vertex positions and corner indices
/// with the same shapes the upstream test compresses.
pub struct SculptUndoTest { pub vert_positions: Vec<[f32;3]>,
    pub corner_verts: Vec<i32> }
impl SculptUndoTest {
    pub fn set_up() -> Self {
        let n = CUBE_SEGMENTS[0] as usize;
        let mut vert_positions = Vec::new();
        for z in 0..=n { for y in 0..=n { for x in 0..=n {
            vert_positions.push([x as f32 / n as f32 * CUBE_SIZE[0],
                                 y as f32 / n as f32 * CUBE_SIZE[1],
                                 z as f32 / n as f32 * CUBE_SIZE[2]]);
        } } }
        let corner_verts: Vec<i32> = (0..vert_positions.len() as i32)
            .flat_map(|i| [i, i + 1, i + 2]).collect();
        Self { vert_positions, corner_verts }
    }
    pub fn tear_down(self) {}
}
pub fn filter_transpose_delta(src: &[u8], item_size: usize) -> Vec<u8> {
    if item_size == 0 { return src.to_vec(); }
    let items = src.len() / item_size;
    let mut out = vec![0u8; items * item_size];
    for lane in 0..item_size {
        let mut prev = 0u8;
        for i in 0..items {
            let byte = src[i * item_size + lane];
            out[lane * items + i] = byte.wrapping_sub(prev);
            prev = byte;
        }
    }
    out
}
pub fn unfilter_transpose_delta(src: &[u8], item_size: usize) -> Vec<u8> {
    if item_size == 0 { return src.to_vec(); }
    let items = src.len() / item_size;
    let mut out = vec![0u8; items * item_size];
    for lane in 0..item_size {
        let mut prev = 0u8;
        for i in 0..items {
            let byte = src[lane * items + i].wrapping_add(prev);
            out[i * item_size + lane] = byte;
            prev = byte;
        }
    }
    out
}

pub trait ByteRepr: Copy + Default {
    const SIZE: usize;
    fn write_bytes(&self, out: &mut Vec<u8>);
    fn read_bytes(bytes: &[u8]) -> Self;
}
impl ByteRepr for [f32; 3] {
    const SIZE: usize = 12;
    fn write_bytes(&self, out: &mut Vec<u8>) {
        for v in self { out.extend_from_slice(&v.to_le_bytes()); }
    }
    fn read_bytes(bytes: &[u8]) -> Self {
        [f32::from_le_bytes(bytes[0..4].try_into().unwrap()),
         f32::from_le_bytes(bytes[4..8].try_into().unwrap()),
         f32::from_le_bytes(bytes[8..12].try_into().unwrap())]
    }
}
impl ByteRepr for i32 {
    const SIZE: usize = 4;
    fn write_bytes(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
    fn read_bytes(bytes: &[u8]) -> Self {
        i32::from_le_bytes(bytes[0..4].try_into().unwrap())
    }
}
pub fn filter_compress<T: ByteRepr>(src: &[T], buffer: &mut Vec<u8>,
                                compressed: &mut Vec<u8>) {
    let mut bytes = Vec::with_capacity(src.len() * T::SIZE);
    for v in src { v.write_bytes(&mut bytes); }
    *buffer = filter_transpose_delta(&bytes, T::SIZE);
    compressed.clear();
    compressed.extend_from_slice(&(src.len() as u64).to_le_bytes());
    let mut i = 0;
    while i < buffer.len() {
        let byte = buffer[i];
        let mut run = 1usize;
        while i + run < buffer.len() && buffer[i + run] == byte && run < 255 {
            run += 1;
        }
        compressed.push(run as u8);
        compressed.push(byte);
        i += run;
    }
}
pub fn filter_decompress<T: ByteRepr>(src: &[u8], buffer: &mut Vec<u8>,
                                            dst: &mut Vec<T>) {
    dst.clear();
    if src.len() < 8 { return; }
    let count = u64::from_le_bytes(src[..8].try_into().unwrap()) as usize;
    buffer.clear();
    let mut i = 8;
    while i + 1 < src.len() {
        buffer.extend(std::iter::repeat_n(src[i + 1], src[i] as usize));
        i += 2;
    }
    let bytes = unfilter_transpose_delta(buffer, T::SIZE);
    if bytes.len() >= count * T::SIZE {
        *dst = (0..count).map(|idx| T::read_bytes(
            &bytes[idx * T::SIZE..(idx + 1) * T::SIZE])).collect();
    }
}
/// The upstream `CompressRoundTrip` test body as a checkable function.
pub fn compress_round_trip() -> bool {
    let mesh = SculptUndoTest::set_up();
    let (mut buffer, mut compressed) = (Vec::new(), Vec::new());
    filter_compress(&mesh.vert_positions, &mut buffer, &mut compressed);
    let mut decompressed: Vec<[f32;3]> = Vec::new();
    filter_decompress(&compressed, &mut buffer, &mut decompressed);
    if decompressed.len() != mesh.vert_positions.len()
        || decompressed != mesh.vert_positions { return false; }
    filter_compress(&mesh.corner_verts, &mut buffer, &mut compressed);
    let mut decompressed_ints: Vec<i32> = Vec::new();
    filter_decompress(&compressed, &mut buffer, &mut decompressed_ints);
    let ok = decompressed_ints.len() == mesh.corner_verts.len()
        && decompressed_ints == mesh.corner_verts;
    mesh.tear_down();
    ok
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn compress_round_trip_test() {
        assert_eq!(CUBE_SEGMENTS, [50, 50, 50]);
        assert!(compress_round_trip());
    }
}
