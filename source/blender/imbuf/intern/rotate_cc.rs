//! Orthogonal rotation (90/180/270) and axis flips over pixel buffers.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/rotate.cc";
pub const ORIGINAL_LINES: u32 = 186;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub byte_data: Option<Vec<u8>>,
    pub float_data: Option<Vec<f32>>,
}

/// Destination mapping: 90deg sends (x,y) to index y+(size_x-1-x)*size_y,
/// 180 to (size_y-1-y)*size_x+(size_x-1-x), 270 to (size_y-1-y)+x*size_y.
fn rotate_pixels<T: Copy + Default>(degrees: i32, size_x: usize, size_y: usize,
                                    src: &[T], channels: usize) -> Vec<T> {
    let mut dst = vec![T::default(); src.len()];
    for y in 0..size_y {
        for x in 0..size_x {
            let s = (y * size_x + x) * channels;
            let d = match degrees {
                90 => (y + (size_x - x - 1) * size_y) * channels,
                180 => ((size_y - y - 1) * size_x + (size_x - x - 1)) * channels,
                270 => ((size_y - y - 1) + x * size_y) * channels,
                _ => s,
            };
            dst[d..d + channels].copy_from_slice(&src[s..s + channels]);
        }
    }
    dst
}

pub fn imb_rotate_orthogonal(ibuf: &mut ImBuf, degrees: i32) -> bool {
    if !matches!(degrees, 90 | 180 | 270) { return false; }
    let (size_x, size_y) = (ibuf.x.max(0) as usize, ibuf.y.max(0) as usize);
    if matches!(degrees, 90 | 270) { std::mem::swap(&mut ibuf.x, &mut ibuf.y); }
    if let Some(src) = ibuf.float_data.take() {
        let ch = ibuf.channels.max(1) as usize;
        ibuf.float_data = Some(rotate_pixels(degrees, size_x, size_y, &src, ch));
        if ibuf.byte_data.is_some() {
            // Upstream regenerates the byte buffer from the float one.
            let floats = ibuf.float_data.as_ref().unwrap();
            let mut bytes = Vec::with_capacity(size_x * size_y * 4);
            for px in floats.chunks_exact(ch) {
                for c in 0..4 {
                    let v = if c < ch { px[c] } else if c == 3 { 1.0 } else { 0.0 };
                    bytes.push((v.clamp(0.0, 1.0) * 255.0).round() as u8);
                }
            }
            ibuf.byte_data = Some(bytes);
        }
    } else if let Some(src) = ibuf.byte_data.take() {
        ibuf.byte_data = Some(rotate_pixels(degrees, size_x, size_y, &src, 4));
    }
    true
}

pub fn imb_flipy(ibuf: &mut ImBuf) {
    let (x, y) = (ibuf.x.max(0) as usize, ibuf.y.max(0) as usize);
    if let Some(data) = &mut ibuf.byte_data {
        let stride = x * 4;
        for row in 0..y / 2 {
            let (top, bottom) = (row * stride, (y - 1 - row) * stride);
            for i in 0..stride { data.swap(top + i, bottom + i); }
        }
    }
    if let Some(data) = &mut ibuf.float_data {
        let stride = x * 4; // upstream float flip assumes 4 channels
        if stride > 0 && data.len() >= stride * y {
            for row in 0..y / 2 {
                let (top, bottom) = (row * stride, (y - 1 - row) * stride);
                for i in 0..stride { data.swap(top + i, bottom + i); }
            }
        }
    }
}

pub fn imb_flipx(ibuf: &mut ImBuf) {
    let (x, y) = (ibuf.x.max(0) as usize, ibuf.y.max(0) as usize);
    if let Some(data) = &mut ibuf.byte_data {
        for row in 0..y {
            for col in 0..x / 2 {
                let a = (row * x + col) * 4;
                let b = (row * x + (x - 1 - col)) * 4;
                for c in 0..4 { data.swap(a + c, b + c); }
            }
        }
    }
    if let Some(data) = &mut ibuf.float_data {
        for row in 0..y {
            for col in 0..x / 2 {
                let a = (row * x + col) * 4;
                let b = (row * x + (x - 1 - col)) * 4;
                if b + 4 <= data.len() {
                    for c in 0..4 { data.swap(a + c, b + c); }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn img() -> ImBuf {
        ImBuf { x: 2, y: 1, channels: 4,
                byte_data: Some(vec![255,0,0,255, 0,255,0,255]), float_data: None }
    }
    #[test]
    fn rotate_90_swaps_dims() {
        let mut i = img();
        assert!(imb_rotate_orthogonal(&mut i, 90));
        assert_eq!((i.x, i.y), (1, 2));
        assert!(!imb_rotate_orthogonal(&mut i, 45));
    }
    #[test]
    fn flips() {
        let mut i = img();
        imb_flipx(&mut i);
        assert_eq!(&i.byte_data.as_ref().unwrap()[0..4], &[0, 255, 0, 255]);
        imb_flipy(&mut i);
        assert_eq!(&i.byte_data.as_ref().unwrap()[0..4], &[0, 255, 0, 255]);
    }
}
