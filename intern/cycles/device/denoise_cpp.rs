//! Rust port of `intern/cycles/device/denoise.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/denoise.cpp";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DenoiserType {
    None = 0,
    Optix = 2,
    OpenImageDenoise = 4,
    Dlss = 8,
}

pub const DENOISER_NUM: i32 = 9;
pub const DENOISER_ALL: i32 = !0;

pub fn denoiser_type_to_human_readable(denoiser_type: DenoiserType) -> &'static str {
    match denoiser_type {
        DenoiserType::Optix => "OptiX",
        DenoiserType::OpenImageDenoise => "OpenImageDenoise",
        DenoiserType::Dlss => "DLSS",
        DenoiserType::None => "UNKNOWN",
    }
}

pub fn denoiser_type_from_value(value: i32) -> &'static str {
    match value {
        2 => "OptiX",
        4 => "OpenImageDenoise",
        8 => "DLSS",
        _ => "UNKNOWN",
    }
}

/// Node enum tables (name -> value) in insertion order.
pub fn get_type_enum() -> Vec<(&'static str, i32)> {
    vec![
        ("optix", DenoiserType::Optix as i32),
        ("openimagedenoise", DenoiserType::OpenImageDenoise as i32),
        ("dlss", DenoiserType::Dlss as i32),
    ]
}

pub fn get_prefilter_enum() -> Vec<(&'static str, i32)> {
    vec![("none", 1), ("fast", 2), ("accurate", 3)]
}

pub fn get_quality_enum() -> Vec<(&'static str, i32)> {
    vec![("high", 1), ("balanced", 2), ("fast", 3)]
}

/// One node socket descriptor from the denoise-params node definition.
#[derive(Clone, Debug, PartialEq)]
pub struct SocketDesc {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub default: String,
}

pub fn denoise_params_node_sockets() -> Vec<SocketDesc> {
    let socket = |name, label, kind, default: &str| SocketDesc {
        name,
        label,
        kind,
        default: default.to_string(),
    };
    vec![
        socket("use", "Use", "boolean", "false"),
        socket("type", "Type", "enum", "openimagedenoise"),
        socket("start_sample", "Start Sample", "int", "0"),
        socket("passes", "Passes", "int", "5"),
        socket("temporally_stable", "Temporally Stable", "boolean", "false"),
        socket("prefilter", "Prefilter", "enum", "fast"),
        socket("quality", "Quality", "enum", "high"),
        socket("upscale_factor", "Upscale Factor", "float", "1.0"),
    ]
}

pub const NODE_TYPE_NAME: &str = "denoise_params";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_enums() {
        assert_eq!(denoiser_type_to_human_readable(DenoiserType::Optix), "OptiX");
        assert_eq!(denoiser_type_from_value(DENOISER_ALL), "UNKNOWN");
        assert_eq!(get_type_enum()[1], ("openimagedenoise", 4));
        assert_eq!(get_prefilter_enum().len(), 3);
        assert_eq!(get_quality_enum()[0], ("high", 1));
        let sockets = denoise_params_node_sockets();
        assert_eq!(sockets.len(), 8);
        assert_eq!(sockets[3].default, "5");
    }
}
