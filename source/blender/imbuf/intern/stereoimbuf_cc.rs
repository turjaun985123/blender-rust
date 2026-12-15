//! Stereo 3D packing/unpacking: anaglyph, interlace, side-by-side and
//! top-bottom, for float and byte buffers. The pixel shuffling is done
//! once over f32 samples; byte buffers convert losslessly through it.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/stereoimbuf.cc";
pub const ORIGINAL_LINES: u32 = 1249;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum StereoDisplayMode {
    Anaglyph = 0, Interlace = 1, PageFlip = 2, SideBySide = 3, TopBottom = 4,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum AnaglyphType { RedCyan = 0, GreenMagenta = 1, YellowBlue = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum InterlaceType { Row = 0, Column = 1, Checkerboard = 2 }

pub const S3D_INTERLACE_SWAP: i16 = 1 << 0;
pub const S3D_SIDEBYSIDE_CROSSEYED: i16 = 1 << 1;
pub const S3D_SQUEEZED_FRAME: i16 = 1 << 2;

#[derive(Clone, Copy, Debug)]
pub struct Stereo3dFormat {
    pub flag: i16,
    pub display_mode: StereoDisplayMode,
    pub anaglyph_type: AnaglyphType,
    pub interlace_type: InterlaceType,
}
impl Default for Stereo3dFormat {
    fn default() -> Self {
        Self { flag: 0, display_mode: StereoDisplayMode::Anaglyph,
               anaglyph_type: AnaglyphType::RedCyan,
               interlace_type: InterlaceType::Row }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub byte_data: Option<Vec<u8>>,
    pub float_data: Option<Vec<f32>>,
    pub metadata: Vec<(String, String)>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ImageFormatData {
    pub depth: i32,
    pub stereo3d_format: Stereo3dFormat,
}

pub fn imb_stereo3d_write_dimensions(mode: StereoDisplayMode, is_squeezed: bool,
                                     width: usize, height: usize) -> (usize, usize) {
    match mode {
        StereoDisplayMode::SideBySide => (if is_squeezed { width } else { width * 2 }, height),
        StereoDisplayMode::TopBottom => (width, if is_squeezed { height } else { height * 2 }),
        _ => (width, height),
    }
}
pub fn imb_stereo3d_read_dimensions(mode: StereoDisplayMode, is_squeezed: bool,
                                    width: usize, height: usize) -> (usize, usize) {
    match mode {
        StereoDisplayMode::SideBySide => (if is_squeezed { width / 2 } else { width }, height),
        StereoDisplayMode::TopBottom => (width, if is_squeezed { height / 2 } else { height }),
        _ => (width, height),
    }
}

// ---- core shuffling over f32 samples -----------------------------------

struct StereoData<'a> {
    left: &'a [f32],
    right: &'a [f32],
    x: usize,
    y: usize,
    channels: usize,
}

fn write_anaglyph(d: &StereoData, mode: AnaglyphType) -> Vec<f32> {
    // Which eye (0=left, 1=right) supplies R, G, B per scheme.
    let pick: [usize; 3] = match mode {
        AnaglyphType::RedCyan => [0, 1, 1],
        AnaglyphType::GreenMagenta => [1, 0, 1],
        AnaglyphType::YellowBlue => [0, 0, 1],
    };
    let eyes = [d.left, d.right];
    let mut out = vec![0.0; d.x * d.y * d.channels];
    for i in 0..d.x * d.y {
        for c in 0..d.channels.min(3) {
            out[i * d.channels + c] = eyes[pick[c]][i * d.channels + c];
        }
        if d.channels == 4 {
            out[i * 4 + 3] = d.left[i * 4 + 3].max(d.right[i * 4 + 3]);
        }
    }
    out
}

fn eye_for(mode: InterlaceType, swap: bool, x: usize, y: usize) -> usize {
    let base = match mode {
        InterlaceType::Row => y % 2,
        InterlaceType::Column => x % 2,
        InterlaceType::Checkerboard => (x + y) % 2,
    };
    if swap { 1 - base } else { base }
}

fn write_interlace(d: &StereoData, mode: InterlaceType, swap: bool) -> Vec<f32> {
    let eyes = [d.left, d.right];
    let mut out = vec![0.0; d.x * d.y * d.channels];
    for y in 0..d.y {
        for x in 0..d.x {
            let src = eyes[eye_for(mode, swap, x, y)];
            let i = (y * d.x + x) * d.channels;
            out[i..i + d.channels].copy_from_slice(&src[i..i + d.channels]);
        }
    }
    out
}

fn write_sidebyside(d: &StereoData, crosseyed: bool) -> Vec<f32> {
    let (l, r) = if crosseyed { (1, 0) } else { (0, 1) };
    let eyes = [d.left, d.right];
    let row = d.x * d.channels;
    let mut out = vec![0.0; row * 2 * d.y];
    for y in 0..d.y {
        out[y * row * 2..y * row * 2 + row]
            .copy_from_slice(&eyes[l][y * row..(y + 1) * row]);
        out[y * row * 2 + row..(y + 1) * row * 2]
            .copy_from_slice(&eyes[r][y * row..(y + 1) * row]);
    }
    out
}

fn write_topbottom(d: &StereoData) -> Vec<f32> {
    // Right eye on top, left eye below (upstream ordering).
    let mut out = Vec::with_capacity(d.left.len() * 2);
    out.extend_from_slice(d.right);
    out.extend_from_slice(d.left);
    out
}

fn write_doit(d: &StereoData, s3d: &Stereo3dFormat) -> Vec<f32> {
    match s3d.display_mode {
        StereoDisplayMode::Anaglyph => write_anaglyph(d, s3d.anaglyph_type),
        StereoDisplayMode::Interlace =>
            write_interlace(d, s3d.interlace_type, s3d.flag & S3D_INTERLACE_SWAP != 0),
        StereoDisplayMode::SideBySide =>
            write_sidebyside(d, s3d.flag & S3D_SIDEBYSIDE_CROSSEYED != 0),
        StereoDisplayMode::TopBottom => write_topbottom(d),
        StereoDisplayMode::PageFlip => d.left.to_vec(),
    }
}

fn read_anaglyph(stereo: &[f32], x: usize, y: usize, ch: usize,
                 mode: AnaglyphType) -> (Vec<f32>, Vec<f32>) {
    // Inverse of write: each eye keeps the channels it contributed,
    // other channels are zeroed (alpha copied to both).
    let pick: [usize; 3] = match mode {
        AnaglyphType::RedCyan => [0, 1, 1],
        AnaglyphType::GreenMagenta => [1, 0, 1],
        AnaglyphType::YellowBlue => [0, 0, 1],
    };
    let mut left = vec![0.0; x * y * ch];
    let mut right = vec![0.0; x * y * ch];
    for i in 0..x * y {
        for c in 0..ch.min(3) {
            if pick[c] == 0 { left[i * ch + c] = stereo[i * ch + c]; }
            else { right[i * ch + c] = stereo[i * ch + c]; }
        }
        if ch == 4 {
            left[i * 4 + 3] = stereo[i * 4 + 3];
            right[i * 4 + 3] = stereo[i * 4 + 3];
        }
    }
    (left, right)
}

fn read_interlace(stereo: &[f32], x: usize, y: usize, ch: usize,
                  mode: InterlaceType, swap: bool) -> (Vec<f32>, Vec<f32>) {
    let mut eyes = [vec![0.0; x * y * ch], vec![0.0; x * y * ch]];
    for yy in 0..y {
        for xx in 0..x {
            let e = eye_for(mode, swap, xx, yy);
            let i = (yy * x + xx) * ch;
            eyes[e][i..i + ch].copy_from_slice(&stereo[i..i + ch]);
            // The other eye repeats this pixel so neither has holes in
            // the sense upstream leaves them; upstream copies only the
            // owning eye and leaves the rest as allocated. We mirror
            // that: only owning eye is written above.
        }
    }
    let [l, r] = eyes;
    (l, r)
}

fn read_sidebyside(stereo: &[f32], x: usize, y: usize, ch: usize,
                   crosseyed: bool) -> (Vec<f32>, Vec<f32>) {
    let (l, r) = if crosseyed { (1, 0) } else { (0, 1) };
    let row = x * ch;
    let mut eyes = [vec![0.0; row * y], vec![0.0; row * y]];
    for yy in 0..y {
        eyes[l][yy * row..(yy + 1) * row]
            .copy_from_slice(&stereo[yy * row * 2..yy * row * 2 + row]);
        eyes[r][yy * row..(yy + 1) * row]
            .copy_from_slice(&stereo[yy * row * 2 + row..(yy + 1) * row * 2]);
    }
    let [a, b] = eyes;
    (a, b)
}

fn read_topbottom(stereo: &[f32], x: usize, y: usize, ch: usize) -> (Vec<f32>, Vec<f32>) {
    let half = x * y * ch;
    (stereo[half..half * 2].to_vec(), stereo[..half].to_vec())
}

fn read_doit(stereo: &[f32], x: usize, y: usize, ch: usize,
             s3d: &Stereo3dFormat) -> (Vec<f32>, Vec<f32>) {
    match s3d.display_mode {
        StereoDisplayMode::Anaglyph => read_anaglyph(stereo, x, y, ch, s3d.anaglyph_type),
        StereoDisplayMode::Interlace => read_interlace(
            stereo, x, y, ch, s3d.interlace_type, s3d.flag & S3D_INTERLACE_SWAP != 0),
        StereoDisplayMode::SideBySide => read_sidebyside(
            stereo, x, y, ch, s3d.flag & S3D_SIDEBYSIDE_CROSSEYED != 0),
        StereoDisplayMode::TopBottom => read_topbottom(stereo, x, y, ch),
        StereoDisplayMode::PageFlip => (stereo.to_vec(), stereo.to_vec()),
    }
}

// ---- squeeze (bilinear resample) ----------------------------------------

fn resample_bilinear(src: &[f32], sw: usize, sh: usize, ch: usize,
                     dw: usize, dh: usize) -> Vec<f32> {
    let mut out = vec![0.0; dw * dh * ch];
    for y in 0..dh {
        let v = (y as f32 + 0.5) * sh as f32 / dh as f32 - 0.5;
        let y0 = v.floor();
        let fy = v - y0;
        let ya = (y0 as i32).clamp(0, sh as i32 - 1) as usize;
        let yb = (y0 as i32 + 1).clamp(0, sh as i32 - 1) as usize;
        for x in 0..dw {
            let u = (x as f32 + 0.5) * sw as f32 / dw as f32 - 0.5;
            let x0 = u.floor();
            let fx = u - x0;
            let xa = (x0 as i32).clamp(0, sw as i32 - 1) as usize;
            let xb = (x0 as i32 + 1).clamp(0, sw as i32 - 1) as usize;
            for c in 0..ch {
                let p00 = src[(ya * sw + xa) * ch + c];
                let p10 = src[(ya * sw + xb) * ch + c];
                let p01 = src[(yb * sw + xa) * ch + c];
                let p11 = src[(yb * sw + xb) * ch + c];
                out[(y * dw + x) * ch + c] =
                    (p00 * (1.0 - fx) + p10 * fx) * (1.0 - fy)
                    + (p01 * (1.0 - fx) + p11 * fx) * fy;
            }
        }
    }
    out
}

fn squeeze_to(ibuf: &mut ImBuf, s3d: &Stereo3dFormat, x: usize, y: usize) {
    if !matches!(s3d.display_mode,
                 StereoDisplayMode::SideBySide | StereoDisplayMode::TopBottom) {
        return;
    }
    if s3d.flag & S3D_SQUEEZED_FRAME == 0 { return; }
    let (sw, sh) = (ibuf.x as usize, ibuf.y as usize);
    if let Some(data) = &ibuf.float_data {
        let ch = ibuf.channels.max(1) as usize;
        ibuf.float_data = Some(resample_bilinear(data, sw, sh, ch, x, y));
    }
    if let Some(data) = &ibuf.byte_data {
        let floats: Vec<f32> = data.iter().map(|&v| v as f32).collect();
        let out = resample_bilinear(&floats, sw, sh, 4, x, y);
        ibuf.byte_data = Some(out.iter()
            .map(|v| v.round().clamp(0.0, 255.0) as u8).collect());
    }
    ibuf.x = x as i32;
    ibuf.y = y as i32;
}

// ---- public entry points -------------------------------------------------

pub fn imb_stereo3d_imbuf(im_format: &ImageFormatData, left: &ImBuf,
                          right: &ImBuf) -> Option<ImBuf> {
    let is_byte = left.byte_data.is_some() && right.byte_data.is_some();
    let is_float = left.float_data.is_some() && right.float_data.is_some()
        && !(is_byte && im_format.depth <= 8);
    if !is_float && !is_byte { return None; }
    let s3d = &im_format.stereo3d_format;
    let (width, height) = imb_stereo3d_write_dimensions(
        s3d.display_mode, false, left.x as usize, left.y as usize);
    let mut stereo = ImBuf { x: width as i32, y: height as i32,
                             channels: left.channels, byte_data: None,
                             float_data: None, metadata: left.metadata.clone() };
    if is_float {
        let d = StereoData { left: left.float_data.as_ref().unwrap(),
                             right: right.float_data.as_ref().unwrap(),
                             x: left.x as usize, y: left.y as usize,
                             channels: left.channels.max(1) as usize };
        stereo.float_data = Some(write_doit(&d, s3d));
    } else {
        let lf: Vec<f32> = left.byte_data.as_ref().unwrap().iter().map(|&v| v as f32).collect();
        let rf: Vec<f32> = right.byte_data.as_ref().unwrap().iter().map(|&v| v as f32).collect();
        let d = StereoData { left: &lf, right: &rf, x: left.x as usize,
                             y: left.y as usize, channels: 4 };
        let out = write_doit(&d, s3d);
        stereo.byte_data = Some(out.iter().map(|v| *v as u8).collect());
        stereo.channels = 4;
    }
    squeeze_to(&mut stereo, s3d, left.x as usize, left.y as usize);
    Some(stereo)
}

/// Split a stereo-encoded image back into left/right. Consumes the
/// stereo buffer (upstream frees it) via a mutable reference that is
/// left unsqueezed.
pub fn imb_imbuf_from_stereo3d(s3d: &Stereo3dFormat, stereo: &mut ImBuf)
                               -> (ImBuf, ImBuf) {
    let is_float = stereo.float_data.is_some();
    let squeezed = s3d.flag & S3D_SQUEEZED_FRAME != 0;
    let (width, height) = imb_stereo3d_read_dimensions(
        s3d.display_mode, !squeezed, stereo.x as usize, stereo.y as usize);
    // Work with the unsqueezed frame.
    let (uw, uh) = imb_stereo3d_write_dimensions(
        s3d.display_mode, !squeezed, stereo.x as usize, stereo.y as usize);
    squeeze_to(stereo, s3d, uw, uh);
    let ch = if is_float { stereo.channels.max(1) as usize } else { 4 };
    let (left_data, right_data) = if is_float {
        read_doit(stereo.float_data.as_ref().unwrap(), width, height, ch, s3d)
    } else {
        let floats: Vec<f32> = stereo.byte_data.as_ref().unwrap()
            .iter().map(|&v| v as f32).collect();
        read_doit(&floats, width, height, ch, s3d)
    };
    let make = |data: Vec<f32>| -> ImBuf {
        let mut img = ImBuf { x: width as i32, y: height as i32,
                              channels: stereo.channels, byte_data: None,
                              float_data: None, metadata: stereo.metadata.clone() };
        if is_float { img.float_data = Some(data); }
        else { img.byte_data = Some(data.iter().map(|v| *v as u8).collect()); }
        img
    };
    (make(left_data), make(right_data))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn eye(v: f32) -> ImBuf {
        ImBuf { x: 2, y: 1, channels: 4, byte_data: None,
                float_data: Some(vec![v, v, v, 1.0, v, v, v, 1.0]), metadata: vec![] }
    }
    #[test]
    fn sidebyside_roundtrip() {
        let fmt = ImageFormatData { depth: 16, stereo3d_format: Stereo3dFormat {
            display_mode: StereoDisplayMode::SideBySide, ..Default::default() } };
        let mut stereo = imb_stereo3d_imbuf(&fmt, &eye(0.25), &eye(0.75)).unwrap();
        assert_eq!((stereo.x, stereo.y), (4, 1));
        let (l, r) = imb_imbuf_from_stereo3d(&fmt.stereo3d_format, &mut stereo);
        assert_eq!(l.float_data.unwrap()[0], 0.25);
        assert_eq!(r.float_data.unwrap()[0], 0.75);
    }
    #[test]
    fn anaglyph_picks_channels() {
        let fmt = ImageFormatData { depth: 16, stereo3d_format: Stereo3dFormat::default() };
        let stereo = imb_stereo3d_imbuf(&fmt, &eye(1.0), &eye(0.0)).unwrap();
        let d = stereo.float_data.unwrap();
        assert_eq!(&d[0..4], &[1.0, 0.0, 0.0, 1.0]);
    }
    #[test]
    fn dimensions() {
        assert_eq!(imb_stereo3d_write_dimensions(
            StereoDisplayMode::TopBottom, false, 10, 10), (10, 20));
        assert_eq!(imb_stereo3d_read_dimensions(
            StereoDisplayMode::SideBySide, true, 10, 10), (5, 10));
    }
}
