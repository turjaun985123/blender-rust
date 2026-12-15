//! Rust counterpart of upstream `usd_reader_light.hh`: light reader
//! declaration over stand-in light records.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_light.hh";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";

/// Light type/shape/mode values from `DNA_light_types.h`.
pub const LA_LOCAL: i32 = 0;
pub const LA_SUN: i32 = 1;
pub const LA_SPOT: i32 = 2;
pub const LA_AREA: i32 = 4;
pub const LA_AREA_SQUARE: i32 = 0;
pub const LA_AREA_RECT: i32 = 1;
pub const LA_AREA_DISK: i32 = 4;
pub const LA_AREA_ELLIPSE: i32 = 5;
pub const LA_USE_TEMPERATURE: u32 = 1 << 24;
pub const LA_UNNORMALIZED: u32 = 1 << 25;
/// `OB_LAMP` from `DNA_object_types.h`.
pub const OB_LAMP: i32 = 10;

/// USD light schema kinds handled by the reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsdLightKind {
    Disk,
    Rect,
    Sphere,
    Distant,
    Other,
}

/// Stand-in USD light prim: schema attributes as optionals.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsdLightPrim {
    pub path: String,
    pub name: String,
    pub kind: Option<UsdLightKind>,
    pub has_light_api: bool,
    pub radius: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub treat_as_point: Option<bool>,
    pub angle: Option<f32>,
    pub intensity: Option<f32>,
    pub exposure: Option<f32>,
    pub color: Option<[f32; 3]>,
    pub color_colorspace: Option<String>,
    pub enable_color_temperature: Option<bool>,
    pub color_temperature: Option<f32>,
    pub diffuse: Option<f32>,
    pub specular: Option<f32>,
    pub normalize: Option<bool>,
    /// ShapingAPI cone angle; only present when authored.
    pub shaping_cone_angle: Option<f32>,
    /// ShapingAPI cone softness; fallback value allowed.
    pub shaping_cone_softness: Option<f32>,
    pub has_shaping_api: bool,
}

/// Stand-in Blender light data-block.
#[derive(Debug, Clone, PartialEq)]
pub struct BlenderLight {
    pub name: String,
    pub light_type: i32,
    pub area_shape: i32,
    pub area_size: f32,
    pub area_sizey: f32,
    pub area_spread: f32,
    pub radius: f32,
    pub spotsize: f32,
    pub spotblend: f32,
    pub sun_angle: f32,
    pub energy: f32,
    pub exposure: f32,
    pub color: [f32; 3],
    pub mode: u32,
    pub temperature: f32,
    pub diff_fac: f32,
    pub spec_fac: f32,
}

impl Default for BlenderLight {
    fn default() -> Self {
        Self {
            name: String::new(),
            light_type: LA_LOCAL,
            area_shape: LA_AREA_SQUARE,
            area_size: 1.0,
            area_sizey: 1.0,
            area_spread: std::f32::consts::PI,
            radius: 0.25,
            spotsize: std::f32::consts::FRAC_PI_4,
            spotblend: 0.15,
            sun_angle: 0.00918,
            energy: 1000.0,
            exposure: 0.0,
            color: [1.0, 1.0, 1.0],
            mode: 0,
            temperature: 6500.0,
            diff_fac: 1.0,
            spec_fac: 1.0,
        }
    }
}

/// Reader declared by the header; behavior in the `_cc` counterpart.
#[derive(Debug, Clone, PartialEq)]
pub struct UsdLightReader {
    pub prim: UsdLightPrim,
    pub light_intensity_scale: f32,
    pub object_name: Option<String>,
    pub light: Option<BlenderLight>,
}

impl UsdLightReader {
    pub fn new(prim: UsdLightPrim) -> Self {
        Self { prim, light_intensity_scale: 1.0, object_name: None, light: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn light_constants() {
        assert_eq!((LA_LOCAL, LA_SUN, LA_SPOT, LA_AREA), (0, 1, 2, 4));
        assert_eq!(LA_AREA_DISK, 4);
        assert_eq!(BlenderLight::default().temperature, 6500.0);
    }
}
