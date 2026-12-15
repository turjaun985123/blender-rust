// Rust equivalent of upstream `source/blender/imbuf/intern/cineon/logImageCore.cc` (Blender 7d892b4e), written from
// scratch; no upstream code copied. Self-contained: cross-module types are
// duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/cineon/logImageCore.cc";
pub const ORIGINAL_LINES: u32 = 923;
pub const STATUS: &str = "written";

// Log-image core: packed sample extraction (1/8/10/12/16-bit), 10-bit
// packing, and log<->linear / sRGB conversion LUTs with the film
// reference black/white/gamma model (negative gamma 0.6, display 1.7).

pub const CINEON_FILE_MAGIC: u32 = 0x802A_5FD7;

pub mod transfer { pub const PRINTING_DENSITY: i32 = 1; pub const LINEAR: i32 = 2; }
pub mod descriptor {
    pub const RED: i32 = 1; pub const GREEN: i32 = 2; pub const BLUE: i32 = 3;
    pub const LUMINANCE: i32 = 6; pub const RGB: i32 = 50;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LogImageElement {
    pub depth: i32, pub bits_per_sample: i32, pub data_offset: i32,
    pub packing: i32, pub transfer: i32, pub descriptor: i32,
    pub ref_low_data: u32, pub ref_high_data: u32,
    pub ref_low_quantity: f32, pub ref_high_quantity: f32, pub max_value: f32,
}
#[derive(Clone, Debug)]
pub struct LogImageFile {
    pub width: i32, pub height: i32, pub num_elements: i32, pub depth: i32,
    pub element: [LogImageElement; 8],
    pub reference_black: f32, pub reference_white: f32, pub gamma: f32,
    pub mem_buffer: Vec<u8>, pub mem_cursor: usize, pub is_msb: bool,
}
impl Default for LogImageFile {
    fn default() -> Self {
        Self { width: 0, height: 0, num_elements: 0, depth: 0,
            element: [LogImageElement::default(); 8],
            reference_black: 95.0, reference_white: 685.0, gamma: 1.7,
            mem_buffer: Vec::new(), mem_cursor: 0, is_msb: true }
    }
}

static VERBOSE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
pub fn log_image_set_verbose(verbosity: i32) {
    VERBOSE.store(verbosity, std::sync::atomic::Ordering::Relaxed);
}
pub fn log_image_verbose() -> i32 { VERBOSE.load(std::sync::atomic::Ordering::Relaxed) }

pub fn log_image_is_cineon(buffer: &[u8]) -> bool {
    if buffer.len() < 4 { return false; }
    let be = u32::from_be_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
    let le = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
    be == CINEON_FILE_MAGIC || le == CINEON_FILE_MAGIC
}
pub fn log_image_get_size(image: &LogImageFile) -> (i32, i32, i32) {
    (image.width, image.height, image.depth)
}
pub fn clamp_float(x: f32, low: f32, high: f32) -> f32 { x.clamp(low, high) }
pub fn float_uint(value: f32, max: u32) -> u32 {
    if value < 0.0 { return 0; }
    if value > 1.0 - 0.5 / max as f32 { return max; }
    (max as f32 * value + 0.5) as u32
}

/// Bytes per row for an element (rows padded per packing rules).
pub fn get_row_length(width: usize, element: &LogImageElement) -> usize {
    let depth = element.depth.max(0) as usize;
    match element.bits_per_sample {
        1 => ((width * depth).saturating_sub(1) / 32 + 1) * 4,
        8 => ((width * depth).saturating_sub(1) / 4 + 1) * 4,
        10 => match element.packing {
            0 => ((width * depth * 10).saturating_sub(1) / 32 + 1) * 4,
            1 | 2 => ((width * depth).saturating_sub(1) / 3 + 1) * 4,
            _ => 0,
        },
        12 => match element.packing {
            0 => ((width * depth * 12).saturating_sub(1) / 32 + 1) * 4,
            1 | 2 => width * depth * 2,
            _ => 0,
        },
        16 => width * depth * 2,
        _ => 0,
    }
}

fn read_u32_at(buf: &[u8], pos: usize, msb: bool) -> Option<u32> {
    let b = buf.get(pos..pos + 4)?;
    Some(if msb { u32::from_be_bytes([b[0], b[1], b[2], b[3]]) }
         else { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) })
}
fn read_u16_at(buf: &[u8], pos: usize, msb: bool) -> Option<u16> {
    let b = buf.get(pos..pos + 2)?;
    Some(if msb { u16::from_be_bytes([b[0], b[1]]) }
         else { u16::from_le_bytes([b[0], b[1]]) })
}

/// Extract one element's samples as normalized floats (0..1 of max value).
pub fn log_image_element_get_data(image: &LogImageFile,
                                  element: &LogImageElement) -> Option<Vec<f32>> {
    let w = image.width.max(0) as usize;
    let h = image.height.max(0) as usize;
    let depth = element.depth.max(0) as usize;
    let samples_per_row = w * depth;
    let buf = &image.mem_buffer;
    let base = element.data_offset.max(0) as usize;
    let mut data = vec![0.0f32; samples_per_row * h];
    match element.bits_per_sample {
        1 => {
            for y in 0..h {
                let mut x = 0;
                while x < samples_per_row {
                    let pixel = read_u32_at(buf, base + (y * samples_per_row + x) / 32 * 4,
                                            image.is_msb)?;
                    for offset in 0..32 {
                        if x + offset < samples_per_row {
                            data[y * samples_per_row + x + offset] =
                                ((pixel >> offset) & 1) as f32;
                        }
                    }
                    x += 32;
                }
            }
        }
        8 => {
            let row_len = get_row_length(w, element);
            for y in 0..h {
                for x in 0..samples_per_row {
                    let v = *buf.get(base + y * row_len + x)?;
                    data[y * samples_per_row + x] = v as f32 / 255.0;
                }
            }
        }
        10 if element.packing == 1 || element.packing == 2 => {
            // Three 10-bit samples per 32-bit word, MSB-first shifts.
            let start_offset = if element.packing == 1 { 22 } else { 20 };
            let mut pos = base;
            for y in 0..h {
                let mut offset = -1i32;
                let mut pixel = 0u32;
                for x in 0..samples_per_row {
                    if offset < 0 {
                        offset = start_offset;
                        pixel = read_u32_at(buf, pos, image.is_msb)?;
                        pos += 4;
                    }
                    data[y * samples_per_row + x] =
                        ((pixel >> offset) & 0x3FF) as f32 / 1023.0;
                    offset -= 10;
                }
            }
        }
        10 | 12 if element.packing == 0 => {
            // Tightly packed bitstream, LSB-first within 32-bit words.
            let bits = element.bits_per_sample as u32;
            let mask = (1u32 << bits) - 1;
            let row_len = get_row_length(w, element);
            for y in 0..h {
                let row_base = base + y * row_len;
                for x in 0..samples_per_row {
                    let bit_pos = x * bits as usize;
                    let word = read_u32_at(buf, row_base + bit_pos / 32 * 4, image.is_msb)?;
                    let shift = (bit_pos % 32) as u32;
                    let mut value = (word >> shift) & mask;
                    if shift + bits > 32 {
                        let next = read_u32_at(buf, row_base + bit_pos / 32 * 4 + 4,
                                               image.is_msb).unwrap_or(0);
                        value |= (next << (32 - shift)) & mask;
                    }
                    data[y * samples_per_row + x] = value as f32 / mask as f32;
                }
            }
        }
        12 if element.packing == 1 || element.packing == 2 => {
            let total = samples_per_row * h;
            for i in 0..total {
                let pixel = read_u16_at(buf, base + i * 2, image.is_msb)?;
                // packing 1: value in high 12 bits; packing 2: low 12 bits.
                let v = if element.packing == 1 { pixel >> 4 } else { pixel };
                data[i] = v as f32 / 4095.0;
            }
        }
        16 => {
            let total = samples_per_row * h;
            for i in 0..total {
                let pixel = read_u16_at(buf, base + i * 2, image.is_msb)?;
                data[i] = pixel as f32 / 65535.0;
            }
        }
        _ => return None,
    }
    Some(data)
}

// ---- Conversion LUTs -------------------------------------------------------

const NEGATIVE_FILM_GAMMA: f32 = 0.6;

fn lut_params(image: &LogImageFile, element: &LogImageElement) -> (f32, f32, f32) {
    let step = element.ref_high_quantity / element.max_value;
    let gain = element.max_value / (1.0 - 10f32.powf(
        (image.reference_black - image.reference_white) * step
            / NEGATIVE_FILM_GAMMA * image.gamma / 1.7));
    let offset = gain - element.max_value;
    (step, gain, offset)
}
pub fn get_lin_to_log_lut(image: &LogImageFile, element: &LogImageElement) -> Vec<f32> {
    let (step, gain, offset) = lut_params(image, element);
    let size = element.max_value as usize + 1;
    (0..size).map(|i| {
        (image.reference_white
            + ((i as f32 + offset) / gain).powf(1.7 / image.gamma).log10()
                / (step / NEGATIVE_FILM_GAMMA)) / element.max_value
    }).collect()
}
pub fn get_log_to_lin_lut(image: &LogImageFile, element: &LogImageElement) -> Vec<f32> {
    let (step, gain, offset) = lut_params(image, element);
    let size = element.max_value as usize + 1;
    // softClip = 0 upstream, so the knee branch never engages.
    (0..size).map(|i| {
        if (i as f32) < image.reference_black { 0.0 }
        else {
            (10f32.powf((i as f32 - image.reference_white) * step
                        / NEGATIVE_FILM_GAMMA * image.gamma / 1.7) * gain - offset)
                / element.max_value
        }
    }).collect()
}
pub fn get_lin_to_srgb_lut(element: &LogImageElement) -> Vec<f32> {
    let size = element.max_value as usize + 1;
    (0..size).map(|i| {
        let col = i as f32 / element.max_value;
        if col < 0.0031308 { col.max(0.0) * 12.92 }
        else { 1.055 * col.powf(1.0 / 2.4) - 0.055 }
    }).collect()
}
pub fn get_srgb_to_lin_lut(element: &LogImageElement) -> Vec<f32> {
    let size = element.max_value as usize + 1;
    (0..size).map(|i| {
        let col = i as f32 / element.max_value;
        if col < 0.04045 { col.max(0.0) / 12.92 }
        else { ((col + 0.055) / 1.055).powf(2.4) }
    }).collect()
}
fn apply_lut(lut: &[f32], value: f32, max_value: f32) -> f32 {
    lut[float_uint(value, max_value as u32) as usize]
}

/// Log RGB element -> RGBA (alpha 1), optionally sRGB->linear afterwards.
pub fn convert_log_element_to_rgba(src: &[f32], image: &LogImageFile,
        element: &LogImageElement, dst_is_linear_rgb: bool) -> Option<Vec<f32>> {
    let pixels = (image.width.max(0) * image.height.max(0)) as usize;
    let mut dst = vec![0.0f32; pixels * 4];
    match element.descriptor {
        descriptor::RGB => {
            let lut = get_log_to_lin_lut(image, element);
            for i in 0..pixels {
                for c in 0..3 {
                    dst[i * 4 + c] = apply_lut(&lut, src[i * 3 + c], element.max_value);
                }
                dst[i * 4 + 3] = 1.0;
            }
        }
        descriptor::LUMINANCE => {
            let ref_high = element.ref_high_data as f32 / element.max_value;
            let ref_low = element.ref_low_data as f32 / element.max_value;
            let scale = 1.0 / (ref_high - ref_low);
            for i in 0..pixels {
                let v = clamp_float((src[i] - ref_low) * scale, 0.0, 1.0);
                dst[i * 4] = v; dst[i * 4 + 1] = v; dst[i * 4 + 2] = v;
                dst[i * 4 + 3] = 1.0;
            }
        }
        _ => return None,
    }
    if dst_is_linear_rgb {
        let lut = get_srgb_to_lin_lut(element);
        for i in 0..pixels {
            for c in 0..3 {
                dst[i * 4 + c] = apply_lut(&lut, dst[i * 4 + c], element.max_value);
            }
        }
    }
    Some(dst)
}
/// RGBA -> log RGB element; linear input is first encoded to sRGB.
pub fn convert_rgba_to_log_element(src: &[f32], image: &LogImageFile,
        element: &LogImageElement, src_is_linear_rgb: bool) -> Vec<f32> {
    let pixels = (image.width.max(0) * image.height.max(0)) as usize;
    let srgb: Vec<f32>;
    let input: &[f32] = if src_is_linear_rgb {
        let lut = get_lin_to_srgb_lut(element);
        let mut tmp = src.to_vec();
        for i in 0..pixels {
            for c in 0..3 {
                tmp[i * 4 + c] = apply_lut(&lut, src[i * 4 + c], element.max_value);
            }
        }
        srgb = tmp;
        &srgb
    } else { src };
    let lut = get_lin_to_log_lut(image, element);
    let mut dst = vec![0.0f32; pixels * 3];
    for i in 0..pixels {
        for c in 0..3 {
            dst[i * 3 + c] = apply_lut(&lut, input[i * 4 + c], element.max_value);
        }
    }
    dst
}

/// Read the whole image as RGBA floats.
pub fn log_image_get_data_rgba(image: &LogImageFile, data_is_linear_rgb: bool)
        -> Option<Vec<f32>> {
    if image.num_elements == 1 {
        let element = image.element[0];
        let data = log_image_element_get_data(image, &element)?;
        return convert_log_element_to_rgba(&data, image, &element, data_is_linear_rgb);
    }
    if image.num_elements == 3 {
        let pixels = (image.width.max(0) * image.height.max(0)) as usize;
        let mut merged = vec![0.0f32; pixels * 3];
        for c in 0..3 {
            let data = log_image_element_get_data(image, &image.element[c])?;
            for i in 0..pixels { merged[i * 3 + c] = data[i]; }
        }
        let mut element = image.element[0];
        element.descriptor = descriptor::RGB;
        element.depth = 3;
        return convert_log_element_to_rgba(&merged, image, &element, data_is_linear_rgb);
    }
    None
}

/// Pack normalized samples as 10-bit, three per 32-bit word (MSB shifts
/// 22/12/2), appending to the image sink. Returns false on bad input.
pub fn log_image_set_data_10(image: &mut LogImageFile, element: &LogImageElement,
                             data: &[f32]) -> bool {
    let w = image.width.max(0) as usize;
    let h = image.height.max(0) as usize;
    let depth = element.depth.max(0) as usize;
    if data.len() < w * h * depth { return false; }
    let row_len = get_row_length(w, element);
    for y in 0..h {
        let mut row = vec![0u8; row_len];
        let mut offset = 22i32;
        let mut index = 0usize;
        let mut pixel = 0u32;
        for x in 0..w * depth {
            pixel |= float_uint(data[y * w * depth + x], 1023) << offset;
            offset -= 10;
            if offset < 0 {
                write_u32(&mut row, index * 4, pixel, image.is_msb);
                index += 1;
                pixel = 0;
                offset = 22;
            }
        }
        if pixel != 0 && index * 4 + 4 <= row_len {
            write_u32(&mut row, index * 4, pixel, image.is_msb);
        }
        image.mem_buffer.extend_from_slice(&row);
    }
    true
}
fn write_u32(buf: &mut [u8], pos: usize, value: u32, msb: bool) {
    if pos + 4 > buf.len() { return; }
    let b = if msb { value.to_be_bytes() } else { value.to_le_bytes() };
    buf[pos..pos + 4].copy_from_slice(&b);
}
/// Convert RGBA to a log element and pack it as 10-bit data.
pub fn log_image_set_data_rgba(image: &mut LogImageFile, data: &[f32],
                               data_is_linear_rgb: bool) -> bool {
    let element = image.element[0];
    let element_data = convert_rgba_to_log_element(data, image, &element, data_is_linear_rgb);
    log_image_set_data_10(image, &element, &element_data)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn test_image() -> LogImageFile {
        let mut image = LogImageFile::default();
        image.width = 2; image.height = 1; image.depth = 3; image.num_elements = 1;
        image.element[0] = LogImageElement {
            depth: 3, bits_per_sample: 10, data_offset: 0, packing: 1,
            transfer: transfer::PRINTING_DENSITY, descriptor: descriptor::RGB,
            ref_low_data: 0, ref_high_data: 1023, ref_low_quantity: 0.0,
            ref_high_quantity: 2.048, max_value: 1023.0 };
        image
    }
    #[test] fn row_lengths() {
        let mut e = test_image().element[0];
        assert_eq!(get_row_length(1920, &e), ((1920 * 3 - 1) / 3 + 1) * 4);
        e.bits_per_sample = 8;
        assert_eq!(get_row_length(5, &e), 16);
        e.bits_per_sample = 16;
        assert_eq!(get_row_length(5, &e), 30);
    }
    #[test] fn pack_unpack_10bit() {
        let mut image = test_image();
        let samples = [0.0f32, 0.5, 1.0, 0.25, 0.75, 0.1];
        let element = image.element[0];
        assert!(log_image_set_data_10(&mut image, &element, &samples));
        let back = log_image_element_get_data(&image, &image.element[0]).unwrap();
        for (a, b) in samples.iter().zip(back.iter()) {
            assert!((a - b).abs() < 0.002, "{a} vs {b}");
        }
    }
    #[test] fn log_lut_endpoints() {
        let image = test_image();
        let lut = get_log_to_lin_lut(&image, &image.element[0]);
        assert_eq!(lut[0], 0.0);
        assert_eq!(lut[50], 0.0); // below reference black 95
        assert!(lut[685] > 0.9 && lut[685] <= 1.0);
        let inv = get_lin_to_log_lut(&image, &image.element[0]);
        assert!((inv[1023] - 685.0 / 1023.0).abs() < 0.01);
        assert!(log_image_is_cineon(&[0x80, 0x2A, 0x5F, 0xD7]));
    }
}
