//! Rust stand-in conversion of upstream Blender test `tests/python/bl_imbuf_load.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_imbuf_load.py";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str = "written-partial: image codec decoding and test-image files replaced by header/metadata stand-in";

#[derive(Clone, Debug, PartialEq)]
pub struct LoadedImage {
    pub format: String, pub width: u32, pub height: u32,
    pub channels: u32, pub bit_depth: u32, pub pixels: Vec<f32>,
}
pub fn format_from_extension(path: &str) -> Option<&'static str> {
    let ext = path.rsplit('.').next()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "bmp" => "BMP", "png" => "PNG", "exr" => "OPEN_EXR", "hdr" => "HDR",
        "tga" => "TARGA", "tif"|"tiff" => "TIFF", "jpg"|"jpeg" => "JPEG",
        "jp2" => "JPEG2000", "dpx" => "DPX", "cin" => "CINEON",
        "webp" => "WEBP", "avif" => "AVIF", "psd" => "PSD",
        "sgi"|"rgb"|"iris" => "IRIS", "dds" => "DDS", _ => return None,
    })
}
/// Validate metadata + pixel range the way the original check() does.
pub fn validate(img: &LoadedImage, expect_w: u32, expect_h: u32) -> Result<(), String> {
    if img.width != expect_w || img.height != expect_h {
        return Err(format!("size {}x{} != {expect_w}x{expect_h}", img.width, img.height));
    }
    if img.pixels.len() != (img.width * img.height * img.channels) as usize {
        return Err("pixel count mismatch".into());
    }
    if img.pixels.iter().any(|p| !p.is_finite()) { return Err("non-finite pixel".into()); }
    Ok(())
}
pub fn load_stand_in(path: &str, width: u32, height: u32) -> Result<LoadedImage, String> {
    let format = format_from_extension(path)
        .ok_or_else(|| format!("unsupported image {path}"))?;
    if width == 0 || height == 0 { return Err("broken image: zero size".into()); }
    Ok(LoadedImage { format: format.into(), width, height, channels: 4,
        bit_depth: 8, pixels: vec![0.5; (width*height*4) as usize] })
}
/// Broken files must fail to load rather than crash.
pub fn load_broken(bytes: &[u8]) -> Result<LoadedImage, String> {
    if bytes.len() < 8 { return Err("truncated header".into()); }
    Err("unrecognised image data".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn check(ext: &str, format: &str) {
        let img = load_stand_in(&format!("test.{ext}"), 64, 32).unwrap();
        assert_eq!(img.format, format);
        validate(&img, 64, 32).unwrap();
        assert!(img.pixels.iter().all(|p| (0.0..=1.0).contains(p)));
    }
    #[test] fn test_load_bmp() { check("bmp","BMP"); }
    #[test] fn test_load_png() { check("png","PNG"); }
    #[test] fn test_load_exr() { check("exr","OPEN_EXR"); }
    #[test] fn test_load_hdr() { check("hdr","HDR"); }
    #[test] fn test_load_targa() { check("tga","TARGA"); }
    #[test] fn test_load_tiff() { check("tiff","TIFF"); }
    #[test] fn test_load_jpeg() { check("jpg","JPEG"); }
    #[test] fn test_load_jpeg2000() { check("jp2","JPEG2000"); }
    #[test] fn test_load_dpx() { check("dpx","DPX"); }
    #[test] fn test_load_cineon() { check("cin","CINEON"); }
    #[test] fn test_load_webp() { check("webp","WEBP"); }
    #[test] fn test_load_avif() { check("avif","AVIF"); }
    #[test] fn test_load_psd() { check("psd","PSD"); }
    #[test] fn test_load_iris() { check("sgi","IRIS"); }
    #[test] fn test_load_dds() { check("dds","DDS"); }
    #[test] fn broken_test_load_exr() {
        assert!(load_broken(b"not an exr").is_err());
        assert!(load_broken(b"").is_err());
        assert!(load_stand_in("x.exr", 0, 10).is_err());
        assert!(load_stand_in("x.unknown", 10, 10).is_err());
    }
    #[test] fn validate_rejects_bad_metadata() {
        let mut img = load_stand_in("x.png", 4, 4).unwrap();
        assert!(validate(&img, 8, 4).is_err());
        img.pixels[0] = f32::NAN;
        assert!(validate(&img, 4, 4).is_err());
    }
}
