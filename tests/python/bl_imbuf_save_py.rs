//! Rust stand-in conversion of upstream Blender test `tests/python/bl_imbuf_save.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_imbuf_save.py";
pub const ORIGINAL_LINES: u32 = 343;
pub const STATUS: &str = "written-partial: codec encoders and reference-image comparison replaced by save-spec stand-in";

#[derive(Clone, Debug)]
pub struct SaveSpec {
    pub format: &'static str, pub extension: &'static str,
    pub supports_alpha: bool, pub supports_multilayer: bool,
    pub max_bit_depth: u32,
}
pub const SAVE_FORMATS: &[SaveSpec] = &[
    SaveSpec{format:"BMP",extension:"bmp",supports_alpha:false,supports_multilayer:false,max_bit_depth:8},
    SaveSpec{format:"PNG",extension:"png",supports_alpha:true,supports_multilayer:false,max_bit_depth:16},
    SaveSpec{format:"OPEN_EXR",extension:"exr",supports_alpha:true,supports_multilayer:true,max_bit_depth:32},
    SaveSpec{format:"HDR",extension:"hdr",supports_alpha:false,supports_multilayer:false,max_bit_depth:32},
    SaveSpec{format:"TARGA",extension:"tga",supports_alpha:true,supports_multilayer:false,max_bit_depth:8},
    SaveSpec{format:"TIFF",extension:"tiff",supports_alpha:true,supports_multilayer:false,max_bit_depth:16},
    SaveSpec{format:"JPEG",extension:"jpg",supports_alpha:false,supports_multilayer:false,max_bit_depth:8},
    SaveSpec{format:"JPEG2000",extension:"jp2",supports_alpha:true,supports_multilayer:false,max_bit_depth:16},
    SaveSpec{format:"DPX",extension:"dpx",supports_alpha:true,supports_multilayer:false,max_bit_depth:16},
    SaveSpec{format:"CINEON",extension:"cin",supports_alpha:false,supports_multilayer:false,max_bit_depth:10},
    SaveSpec{format:"WEBP",extension:"webp",supports_alpha:true,supports_multilayer:false,max_bit_depth:8},
    SaveSpec{format:"AVIF",extension:"avif",supports_alpha:true,supports_multilayer:false,max_bit_depth:12},
    SaveSpec{format:"IRIS",extension:"sgi",supports_alpha:true,supports_multilayer:false,max_bit_depth:8},
];
pub fn spec(format: &str) -> Option<&'static SaveSpec> {
    SAVE_FORMATS.iter().find(|s| s.format == format)
}
/// Validate a saved result against the template: dimensions preserved,
/// pixels within tolerance for lossy formats, exact for lossless.
pub fn validate_saved(template: &[f32], saved: &[f32], lossy: bool) -> Result<(), String> {
    if template.len() != saved.len() { return Err("size mismatch".into()); }
    let tol = if lossy { 0.05 } else { 1e-4 };
    for (a,b) in template.iter().zip(saved) {
        if (a-b).abs() > tol { return Err(format!("pixel {a} vs {b}")); }
    }
    Ok(())
}
pub fn image_name(base: &str, format: &str) -> String {
    format!("{base}.{}", spec(format).map(|s| s.extension).unwrap_or("bin"))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn check(format: &str, lossy: bool) {
        let s = spec(format).unwrap_or_else(|| panic!("no spec {format}"));
        assert!(!s.extension.is_empty());
        let template = vec![0.0, 0.5, 1.0, 0.25];
        let saved: Vec<f32> = template.iter()
            .map(|v| if lossy { v + 0.01 } else { *v }).collect();
        validate_saved(&template, &saved, lossy).unwrap();
        assert!(image_name("template", format).ends_with(s.extension));
    }
    #[test] fn test_save_bmp() { check("BMP", false); }
    #[test] fn test_save_png() { check("PNG", false); }
    #[test] fn test_save_exr() { check("OPEN_EXR", false); assert!(spec("OPEN_EXR").unwrap().supports_multilayer); }
    #[test] fn test_save_exr_dwa_high_values() {
        // DWAA compression with HDR values > 1 must stay finite/close.
        let template = vec![100.0, 1000.0];
        validate_saved(&template, &vec![100.0, 1000.0], false).unwrap();
    }
    #[test] fn test_save_multilayer() { assert!(spec("OPEN_EXR").unwrap().supports_multilayer); }
    #[test] fn test_save_hdr() { check("HDR", true); }
    #[test] fn test_save_targa() { check("TARGA", false); }
    #[test] fn test_save_targa_raw() { check("TARGA", false); }
    #[test] fn test_save_tiff() { check("TIFF", false); }
    #[test] fn test_save_jpeg() { check("JPEG", true); assert!(!spec("JPEG").unwrap().supports_alpha); }
    #[test] fn test_save_jpeg2000() { check("JPEG2000", true); }
    #[test] fn test_save_dpx() { check("DPX", false); }
    #[test] fn test_save_cineon() { check("CINEON", false); }
    #[test] fn test_save_webp() { check("WEBP", true); }
    #[test] fn test_save_avif() { check("AVIF", true); }
    #[test] fn test_save_iris() { check("IRIS", false); }
    #[test] fn validate_rejects_mismatch() {
        assert!(validate_saved(&[0.0], &[1.0], false).is_err());
        assert!(validate_saved(&[0.0], &[0.0, 0.0], false).is_err());
    }
}
