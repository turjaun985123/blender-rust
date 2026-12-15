//! SPZ v2/v3 reader: streamed gzip decompression feeding header check then position/alpha/color/scale/rotation/SH decoders in file order.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/intern/spz_read_gzip.cc";
pub const ORIGINAL_LINES: u32 = 190;
pub const STATUS: &str = "written-partial: zlib inflate replaced by an injected decompressed-byte source; buffering, header checks, decode order and errors preserved";

/// Sequential byte reader over a decompressed attribute stream.
#[derive(Debug, Clone)]
pub struct ByteReader<'a> { data: &'a [u8], pos: usize }
impl<'a> ByteReader<'a> {
    pub fn new(data: &'a [u8]) -> Self { Self { data, pos: 0 } }
    pub fn remaining(&self) -> usize { self.data.len() - self.pos }
    pub fn read_buffer(&mut self, out: &mut [u8]) -> bool {
        if self.remaining() < out.len() { return false; }
        out.copy_from_slice(&self.data[self.pos..self.pos + out.len()]);
        self.pos += out.len();
        true
    }
    pub fn read_u8(&mut self) -> Option<u8> {
        let mut b = [0u8; 1];
        if self.read_buffer(&mut b) { Some(b[0]) } else { None }
    }
}

pub fn inv_sigmoid(x: f32) -> f32 { (x / (1.0 - x)).ln() }
pub fn decode_opacity(x: f32) -> f32 { 1.0 / (1.0 + (-x).exp()) }
pub fn decode_scale(v: [f32; 3]) -> [f32; 3] { [v[0].exp(), v[1].exp(), v[2].exp()] }

fn read_single_position_as_fixed(reader: &mut ByteReader) -> Option<[i32; 3]> {
    let mut packed = [[0u8; 3]; 3];
    for component in packed.iter_mut() {
        if !reader.read_buffer(component) { return None; }
    }
    let mut fixed = [0i32; 3];
    for i in 0..3 {
        let mut v = packed[i][0] as i32
            | (packed[i][1] as i32) << 8
            | (packed[i][2] as i32) << 16;
        if v & 0x80_0000 != 0 { v |= 0xff00_0000u32 as i32; }
        fixed[i] = v;
    }
    Some(fixed)
}

/// Positions: (x,y,z), each a 24-bit fixed-point signed integer with
/// `fractional_bits` fractional bits.
pub fn read_positions(reader: &mut ByteReader, fractional_bits: i32,
                      positions: &mut [[f32; 3]]) -> bool {
    debug_assert!((0..24).contains(&fractional_bits));
    let scale = 1.0f32 / (1i32 << fractional_bits) as f32;
    for position in positions.iter_mut() {
        let Some(fixed) = read_single_position_as_fixed(reader) else { return false; };
        *position = [fixed[0] as f32 * scale, fixed[1] as f32 * scale,
                     fixed[2] as f32 * scale];
    }
    true
}

pub fn read_alphas(reader: &mut ByteReader, radiance_base: &mut [[f32; 4]]) -> bool {
    for base in radiance_base.iter_mut() {
        let Some(alpha) = reader.read_u8() else { return false; };
        // inv_sigmoid and decode_opacity would cancel; store directly.
        base[3] = alpha as f32 / 255.0;
    }
    true
}

pub const COLOR_SCALE: f32 = 0.15;

pub fn read_colors(reader: &mut ByteReader, radiance_base: &mut [[f32; 4]]) -> bool {
    let inv_color_scale = 1.0 / COLOR_SCALE;
    for base in radiance_base.iter_mut() {
        let mut color = [0u8; 3];
        if !reader.read_buffer(&mut color) { return false; }
        for i in 0..3 {
            base[i] = ((color[i] as f32 / 255.0) - 0.5) * inv_color_scale;
        }
    }
    true
}

/// Scales: 8-bit log-encoded integers, decoded through exp.
pub fn read_scales(reader: &mut ByteReader, scales: &mut [[f32; 3]]) -> bool {
    for scale in scales.iter_mut() {
        let mut encoded = [0u8; 3];
        if !reader.read_buffer(&mut encoded) { return false; }
        let raw = [encoded[0] as f32 / 16.0 - 10.0,
                   encoded[1] as f32 / 16.0 - 10.0,
                   encoded[2] as f32 / 16.0 - 10.0];
        *scale = decode_scale(raw);
    }
    true
}

/// Rotations as (w,x,y,z). v2 stores (x,y,z) as 8-bit signed; v3+ stores
/// the smallest three components as 10-bit signed plus a 2-bit largest index.
pub fn read_rotations(reader: &mut ByteReader, version: u32,
                      rotations: &mut [[f32; 4]]) -> bool {
    if version == 2 {
        for rotation in rotations.iter_mut() {
            let mut packed = [0u8; 3];
            if !reader.read_buffer(&mut packed) { return false; }
            let first3 = [packed[0] as f32 / 127.5 - 1.0,
                          packed[1] as f32 / 127.5 - 1.0,
                          packed[2] as f32 / 127.5 - 1.0];
            let dot: f32 = first3.iter().map(|c| c * c).sum();
            *rotation = [(1.0 - dot).max(0.0).sqrt(), first3[0], first3[1], first3[2]];
        }
        return true;
    }
    if version >= 3 {
        const COMPONENT_MASK: u32 = (1 << 9) - 1;
        for rotation in rotations.iter_mut() {
            let mut packed_bytes = [0u8; 4];
            if !reader.read_buffer(&mut packed_bytes) { return false; }
            let mut packed = u32::from_le_bytes(packed_bytes);
            let largest_index = (packed >> 30) as usize;
            let mut spz_rotation = [0.0f32; 4];
            let mut sum_sq = 0.0f32;
            for i in (0..4usize).rev() {
                if i == largest_index { continue; }
                let mag = packed & COMPONENT_MASK;
                let sign = if (packed >> 9) & 0x1 == 1 { -1.0 } else { 1.0 };
                spz_rotation[i] = std::f32::consts::FRAC_1_SQRT_2
                    * mag as f32 / COMPONENT_MASK as f32 * sign;
                sum_sq += spz_rotation[i] * spz_rotation[i];
                packed >>= 10;
            }
            spz_rotation[largest_index] = (1.0 - sum_sq).max(0.0).sqrt();
            // Convert SPZ (x,y,z,w) order to (w,x,y,z).
            *rotation = [spz_rotation[3], spz_rotation[0],
                         spz_rotation[1], spz_rotation[2]];
        }
        return true;
    }
    false
}

/// SH coefficients: channel is the inner axis, coefficient the outer;
/// each an 8-bit signed integer mapped by (v - 128) / 128.
pub fn read_sh(reader: &mut ByteReader, sh: &mut [Vec<[f32; 3]>]) -> bool {
    if sh.is_empty() { return true; }
    let num_points = sh[0].len();
    let num_coefficients = sh.len();
    let mut packed = vec![0u8; 3 * num_coefficients];
    for point in 0..num_points {
        if !reader.read_buffer(&mut packed) { return false; }
        for coefficient in 0..num_coefficients {
            sh[coefficient][point] = [
                (packed[3 * coefficient] as f32 - 128.0) / 128.0,
                (packed[3 * coefficient + 1] as f32 - 128.0) / 128.0,
                (packed[3 * coefficient + 2] as f32 - 128.0) / 128.0,
            ];
        }
    }
    true
}

pub fn sh_coefficient_count(degree: u8) -> usize {
    let d = degree as usize;
    (d + 1) * (d + 1) - 1
}

type Float3 = [f32; 3];
fn add(a: Float3, b: Float3) -> Float3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Float3, b: Float3) -> Float3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn neg(a: Float3) -> Float3 { [-a[0], -a[1], -a[2]] }
fn mul(a: Float3, s: f32) -> Float3 { [a[0] * s, a[1] * s, a[2] * s] }

/// Analytic SH rotation matrices for R_x(+pi/2), one per band l = 1..4,
/// operating on the 2l+1 coefficients of the band.
fn rotate_band(band: usize, p: &mut [Float3]) {
    match band {
        0 => {
            debug_assert_eq!(p.len(), 3);
            let (t0, t1, t2) = (p[0], p[1], p[2]);
            p[0] = t1; p[1] = neg(t0); p[2] = t2;
        }
        1 => {
            debug_assert_eq!(p.len(), 5);
            let s: [Float3; 5] = p.try_into().unwrap();
            let s3 = 3.0f32.sqrt();
            p[0] = s[3];
            p[1] = neg(s[1]);
            p[2] = sub(mul(s[2], -0.5), mul(s[4], s3 / 2.0));
            p[3] = neg(s[0]);
            p[4] = add(mul(s[2], -(s3 / 2.0)), mul(s[4], 0.5));
        }
        2 => {
            debug_assert_eq!(p.len(), 7);
            let s: [Float3; 7] = p.try_into().unwrap();
            let s15 = 15.0f32.sqrt();
            let a = (5.0f32 / 8.0).sqrt();
            let b = (3.0f32 / 8.0).sqrt();
            p[0] = add(mul(s[3], -a), mul(s[5], b));
            p[1] = neg(s[1]);
            p[2] = sub(mul(s[3], -b), mul(s[5], a));
            p[3] = add(mul(s[0], a), mul(s[2], b));
            p[4] = sub(mul(s[4], -0.25), mul(s[6], s15 / 4.0));
            p[5] = add(mul(s[0], -b), mul(s[2], a));
            p[6] = add(mul(s[4], -(s15 / 4.0)), mul(s[6], 0.25));
        }
        _ => {
            debug_assert_eq!(p.len(), 9);
            let s: [Float3; 9] = p.try_into().unwrap();
            let s2 = 2.0f32.sqrt();
            let s5 = 5.0f32.sqrt();
            let s7 = 7.0f32.sqrt();
            let s14 = 14.0f32.sqrt();
            let s35 = 35.0f32.sqrt();
            p[0] = add(mul(s[5], -(s14 / 4.0)), mul(s[7], s2 / 4.0));
            p[1] = add(mul(s[1], -0.75), mul(s[3], s7 / 4.0));
            p[2] = sub(mul(s[5], -(s2 / 4.0)), mul(s[7], s14 / 4.0));
            p[3] = add(mul(s[1], s7 / 4.0), mul(s[3], 0.75));
            p[4] = add(add(mul(s[4], 3.0 / 8.0), mul(s[6], s5 / 4.0)),
                       mul(s[8], s35 / 8.0));
            p[5] = add(mul(s[0], s14 / 4.0), mul(s[2], s2 / 4.0));
            p[6] = sub(add(mul(s[4], s5 / 4.0), mul(s[6], 0.5)),
                       mul(s[8], s7 / 4.0));
            p[7] = add(mul(s[0], -(s2 / 4.0)), mul(s[2], s14 / 4.0));
            p[8] = add(sub(mul(s[4], s35 / 8.0), mul(s[6], s7 / 4.0)),
                       mul(s[8], 0.125));
        }
    }
}

pub fn degree_for_dimension(num_coefficients: usize) -> usize {
    match num_coefficients { 0 => 0, 3 => 1, 8 => 2, 15 => 3, 24 => 4, _ => 0 }
}

/// SPZ stores RUB (right, up, back); Blender is RFU (right, forward, up).
/// Rotates positions, orientations and SH bands by +pi/2 about X.
pub fn convert_axis_to_blender(
    positions: &mut [[f32; 3]],
    rotations: &mut [[f32; 4]],
    sh_attrs: &mut [Vec<[f32; 3]>],
) {
    let sh_degrees = degree_for_dimension(sh_attrs.len());
    let inv_sqrt2 = std::f32::consts::FRAC_1_SQRT_2;
    for i in 0..positions.len() {
        let p = positions[i];
        positions[i] = [p[0], -p[2], p[1]];
        let [w, x, y, z] = rotations[i];
        rotations[i] = [
            inv_sqrt2 * (w - x),
            inv_sqrt2 * (x + w),
            inv_sqrt2 * (y - z),
            inv_sqrt2 * (z + y),
        ];
        if sh_degrees == 0 { continue; }
        let mut sh_data: Vec<Float3> = sh_attrs.iter().map(|attr| attr[i]).collect();
        for band in 0..sh_degrees {
            let start = band * (band + 2);
            let len = 2 * (band + 1) + 1;
            rotate_band(band, &mut sh_data[start..start + len]);
        }
        for (attr, value) in sh_attrs.iter_mut().zip(sh_data) {
            attr[i] = value;
        }
    }
}

pub const SPZ_HEADER_MAGIC: u32 = 0x5053_474e;
pub const SPZ_HEADER_ANTIALIASED: u8 = 0x01;
pub const SPZ_HEADER_HAS_EXTENSIONS: u8 = 0x02;

fn check_common(magic: u32, version: u32, num_points: u32, sh_degree: u8,
                fractional_bits: u8, min_version: u32, max_version: u32)
    -> Option<String>
{
    if magic != SPZ_HEADER_MAGIC {
        return Some(format!("Unexpected SPZ header magic 0x{magic:X}"));
    }
    if version < min_version || version > max_version {
        return Some(format!("Unsupported SPZ version {version}"));
    }
    if num_points > i32::MAX as u32 { return Some("Too many points".into()); }
    if sh_degree > 4 { return Some(format!("Unsupported SH degree {sh_degree}")); }
    if fractional_bits >= 24 {
        return Some(format!(
            "Unsupported number of position fractional bits {fractional_bits}"));
    }
    None
}

#[derive(Debug, Clone, Default)]
pub struct GsplatPointCloud {
    pub positions: Vec<[f32; 3]>,
    pub radiance_base: Vec<[f32; 4]>,
    pub scales: Vec<[f32; 3]>,
    pub rotations: Vec<[f32; 4]>,
    pub sh: Vec<Vec<[f32; 3]>>,
    pub warnings: Vec<String>,
}
impl GsplatPointCloud {
    fn new(num_points: usize, sh_degree: u8) -> Self {
        Self {
            positions: vec![[0.0; 3]; num_points],
            radiance_base: vec![[0.0; 4]; num_points],
            scales: vec![[0.0; 3]; num_points],
            rotations: vec![[0.0; 4]; num_points],
            sh: vec![vec![[0.0; 3]; num_points]; sh_coefficient_count(sh_degree)],
            warnings: Vec::new(),
        }
    }
    fn flag_warnings(&mut self, flags: u8) {
        if flags & SPZ_HEADER_ANTIALIASED != 0 {
            self.warnings.push(
                "SPZ data was trained with anti-aliasing which is not fully supported"
                    .into());
        }
        if flags & SPZ_HEADER_HAS_EXTENSIONS != 0 {
            self.warnings.push(
                "SPZ file contains extensions that are not yet supported".into());
        }
    }
}

pub const BUFFER_SIZE: usize = 65536;
/// inflate window bits: 16 enables automatic gzip header detection.
pub const INFLATE_WINDOW_BITS: i32 = 16 | 15;

/// Chunked file reader feeding the inflater.
pub struct BufferedFileReader<'a> { data: &'a [u8], pos: usize }
impl<'a> BufferedFileReader<'a> {
    pub fn new(data: &'a [u8]) -> Self { Self { data, pos: 0 } }
    pub fn read(&mut self) -> Option<&'a [u8]> {
        let end = (self.pos + BUFFER_SIZE).min(self.data.len());
        let chunk = &self.data[self.pos..end];
        self.pos = end;
        Some(chunk)
    }
}

/// Streamed gzip reader over the decompressed payload.
pub struct StreamedGzipReader<'a> {
    buffered: BufferedFileReader<'a>,
    decompressed: &'a [u8],
    pos: usize,
    initialized: bool,
}
impl<'a> StreamedGzipReader<'a> {
    pub fn new(file_bytes: &'a [u8], decompressed: &'a [u8]) -> Self {
        Self { buffered: BufferedFileReader::new(file_bytes),
               decompressed, pos: 0, initialized: false }
    }
    pub fn initialize(&mut self) -> bool {
        let _ = self.buffered.read();
        self.initialized = true;
        true
    }
    pub fn read_buffer(&mut self, out: &mut [u8]) -> bool {
        if !self.initialized || self.decompressed.len() - self.pos < out.len() {
            return false;
        }
        out.copy_from_slice(&self.decompressed[self.pos..self.pos + out.len()]);
        self.pos += out.len();
        true
    }
    pub fn byte_reader(&mut self) -> ByteReader<'a> {
        ByteReader::new(&self.decompressed[self.pos..])
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PackedGaussiansHeader {
    pub magic: u32, pub version: u32, pub num_points: u32,
    pub sh_degree: u8, pub fractional_bits: u8, pub flags: u8, pub reserved: u8,
}

pub fn read_spz_gzip_compressed_file(
    file_bytes: &[u8],
    decompressed: &[u8],
    reports: &mut Vec<String>,
) -> Option<GsplatPointCloud> {
    let mut reader = StreamedGzipReader::new(file_bytes, decompressed);
    if !reader.initialize() {
        reports.push("SPZ Read: Error initializing Zlib decompression".into());
        return None;
    }
    let mut header_bytes = [0u8; 16];
    if !reader.read_buffer(&mut header_bytes) {
        reports.push("SPZ Read: Error reading header from GZip stream".into());
        return None;
    }
    let header = PackedGaussiansHeader {
        magic: u32::from_le_bytes(header_bytes[0..4].try_into().unwrap()),
        version: u32::from_le_bytes(header_bytes[4..8].try_into().unwrap()),
        num_points: u32::from_le_bytes(header_bytes[8..12].try_into().unwrap()),
        sh_degree: header_bytes[12],
        fractional_bits: header_bytes[13],
        flags: header_bytes[14],
        reserved: header_bytes[15],
    };
    if let Some(error) = check_common(header.magic, header.version, header.num_points,
                                      header.sh_degree, header.fractional_bits, 2, 3) {
        reports.push(format!("SPZ Read: {error}"));
        return None;
    }
    let mut cloud = GsplatPointCloud::new(header.num_points as usize, header.sh_degree);
    cloud.flag_warnings(header.flags);
    let mut bytes = reader.byte_reader();
    if !read_positions(&mut bytes, header.fractional_bits as i32, &mut cloud.positions)
        || !read_alphas(&mut bytes, &mut cloud.radiance_base)
        || !read_colors(&mut bytes, &mut cloud.radiance_base)
        || !read_scales(&mut bytes, &mut cloud.scales)
        || !read_rotations(&mut bytes, header.version, &mut cloud.rotations)
        || !read_sh(&mut bytes, &mut cloud.sh)
    {
        return None;
    }
    convert_axis_to_blender(&mut cloud.positions, &mut cloud.rotations, &mut cloud.sh);
    Some(cloud)
}
