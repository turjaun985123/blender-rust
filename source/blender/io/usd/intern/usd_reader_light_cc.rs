//! Rust counterpart of upstream `usd_reader_light.cc`: converts UsdLux
//! disk/rect/sphere/distant lights to Blender lights.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_light.cc";
pub const ORIGINAL_LINES: u32 = 254;
pub const STATUS: &str = "written";

pub const LA_LOCAL: i32 = 0;
pub const LA_SUN: i32 = 1;
pub const LA_SPOT: i32 = 2;
pub const LA_AREA: i32 = 4;
pub const LA_AREA_SQUARE: i32 = 0;
pub const LA_AREA_RECT: i32 = 1;
pub const LA_AREA_DISK: i32 = 4;
pub const LA_USE_TEMPERATURE: u32 = 1 << 24;
pub const LA_UNNORMALIZED: u32 = 1 << 25;
pub const OB_LAMP: i32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsdLightKind {
    Disk,
    Rect,
    Sphere,
    Distant,
    Other,
}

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
    /// True when the color needs colorspace conversion to scene linear.
    pub color_needs_conversion: bool,
    pub enable_color_temperature: Option<bool>,
    pub color_temperature: Option<f32>,
    pub diffuse: Option<f32>,
    pub specular: Option<f32>,
    pub normalize: Option<bool>,
    pub has_shaping_api: bool,
    /// Only set when authored upstream.
    pub shaping_cone_angle: Option<f32>,
    /// Fallback value allowed upstream.
    pub shaping_cone_softness: Option<f32>,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ShapingData {
    pub cone_angle: Option<f32>,
    pub cone_softness: Option<f32>,
}

fn get_shaping_data(prim: &UsdLightPrim) -> ShapingData {
    if !prim.has_shaping_api {
        return ShapingData::default();
    }
    ShapingData {
        cone_angle: prim.shaping_cone_angle,
        cone_softness: prim.shaping_cone_softness,
    }
}

/// USD cone angle is a half-angle in degrees; Blender wants the full
/// angle in radians, clamped to the RNA range given in degrees.
fn convert_cone_angle(cone_angle_degrees: f32, min_degrees: f32, max_degrees: f32) -> f32 {
    (cone_angle_degrees.to_radians() * 2.0)
        .clamp(min_degrees.to_radians(), max_degrees.to_radians())
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsdLightReader {
    pub prim: UsdLightPrim,
    pub light_intensity_scale: f32,
    pub object_type: Option<i32>,
    pub light: Option<BlenderLight>,
}

impl UsdLightReader {
    pub fn new(prim: UsdLightPrim) -> Self {
        Self { prim, light_intensity_scale: 1.0, object_type: None, light: None }
    }

    pub fn create_object(&mut self) {
        let mut light = BlenderLight::default();
        light.name = self.prim.name.clone();
        self.light = Some(light);
        self.object_type = Some(OB_LAMP);
    }

    /// `color_transform` stands in for the colorspace conversion.
    pub fn read_object_data(&mut self, _time: f64, color_transform: &dyn Fn(&mut [f32; 3])) {
        let prim = self.prim.clone();
        let intensity_scale = self.light_intensity_scale;
        let Some(light) = self.light.as_mut() else { return };
        if !prim.has_light_api {
            return;
        }
        let shaping = get_shaping_data(&prim);

        match prim.kind {
            Some(UsdLightKind::Disk) => {
                light.light_type = LA_AREA;
                light.area_shape = LA_AREA_DISK;
                if let Some(radius) = prim.radius {
                    light.area_size = radius * 2.0;
                }
                if let Some(angle) = shaping.cone_angle {
                    light.area_spread = convert_cone_angle(angle, 0.0, 180.0);
                }
            }
            Some(UsdLightKind::Rect) => {
                light.light_type = LA_AREA;
                light.area_shape = LA_AREA_RECT;
                if let Some(width) = prim.width {
                    light.area_size = width;
                }
                if let Some(height) = prim.height {
                    light.area_sizey = height;
                }
                if let Some(angle) = shaping.cone_angle {
                    light.area_spread = convert_cone_angle(angle, 0.0, 180.0);
                }
            }
            Some(UsdLightKind::Sphere) => {
                light.light_type = LA_LOCAL;
                if prim.treat_as_point == Some(true) {
                    light.radius = 0.0;
                } else if let Some(radius) = prim.radius {
                    light.radius = radius;
                }
                if let Some(angle) = shaping.cone_angle {
                    light.light_type = LA_SPOT;
                    light.spotsize = convert_cone_angle(angle, 1.0, 180.0);
                    if let Some(softness) = shaping.cone_softness {
                        light.spotblend = softness;
                    }
                }
            }
            Some(UsdLightKind::Distant) => {
                light.light_type = LA_SUN;
                if let Some(angle) = prim.angle {
                    light.sun_angle = (angle * 2.0).to_radians();
                }
            }
            _ => {}
        }

        if let Some(intensity) = prim.intensity {
            light.energy = if light.light_type == LA_SUN {
                // Factor chosen upstream to roughly match Karma.
                intensity * 4.0
            } else {
                // Intensity to radiant flux.
                intensity * std::f32::consts::PI
            };
            light.energy *= intensity_scale;
        }
        if let Some(exposure) = prim.exposure {
            light.exposure = exposure;
        }
        if let Some(mut color) = prim.color {
            if prim.color_needs_conversion {
                color_transform(&mut color);
            }
            light.color = color;
        }
        if prim.enable_color_temperature == Some(true) {
            light.mode |= LA_USE_TEMPERATURE;
        }
        if let Some(temperature) = prim.color_temperature {
            light.temperature = temperature;
        }
        if let Some(diffuse) = prim.diffuse {
            light.diff_fac = diffuse;
        }
        if let Some(specular) = prim.specular {
            light.spec_fac = specular;
        }
        if prim.normalize == Some(false) {
            light.mode |= LA_UNNORMALIZED;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reader(kind: UsdLightKind) -> UsdLightReader {
        let prim = UsdLightPrim {
            name: "Light".into(),
            kind: Some(kind),
            has_light_api: true,
            ..Default::default()
        };
        let mut reader = UsdLightReader::new(prim);
        reader.create_object();
        reader
    }

    #[test]
    fn disk_and_rect_area_lights() {
        let mut disk = reader(UsdLightKind::Disk);
        disk.prim.radius = Some(0.5);
        disk.prim.intensity = Some(2.0);
        disk.read_object_data(0.0, &|_| {});
        let light = disk.light.as_ref().unwrap();
        assert_eq!((light.light_type, light.area_shape), (LA_AREA, LA_AREA_DISK));
        assert_eq!(light.area_size, 1.0);
        assert!((light.energy - 2.0 * std::f32::consts::PI).abs() < 1e-6);

        let mut rect = reader(UsdLightKind::Rect);
        rect.prim.width = Some(3.0);
        rect.prim.height = Some(1.5);
        rect.read_object_data(0.0, &|_| {});
        let light = rect.light.as_ref().unwrap();
        assert_eq!((light.area_size, light.area_sizey), (3.0, 1.5));
    }

    #[test]
    fn sphere_with_shaping_becomes_spot() {
        let mut sphere = reader(UsdLightKind::Sphere);
        sphere.prim.radius = Some(0.25);
        sphere.prim.has_shaping_api = true;
        sphere.prim.shaping_cone_angle = Some(30.0);
        sphere.prim.shaping_cone_softness = Some(0.5);
        sphere.read_object_data(0.0, &|_| {});
        let light = sphere.light.as_ref().unwrap();
        assert_eq!(light.light_type, LA_SPOT);
        assert!((light.spotsize - 60.0f32.to_radians()).abs() < 1e-6);
        assert_eq!(light.spotblend, 0.5);

        let mut point = reader(UsdLightKind::Sphere);
        point.prim.treat_as_point = Some(true);
        point.prim.radius = Some(2.0);
        point.read_object_data(0.0, &|_| {});
        assert_eq!(point.light.as_ref().unwrap().radius, 0.0);
        assert_eq!(point.light.as_ref().unwrap().light_type, LA_LOCAL);
    }

    #[test]
    fn distant_sun_and_flags() {
        let mut sun = reader(UsdLightKind::Distant);
        sun.prim.angle = Some(0.53);
        sun.prim.intensity = Some(3.0);
        sun.prim.enable_color_temperature = Some(true);
        sun.prim.normalize = Some(false);
        sun.light_intensity_scale = 2.0;
        sun.read_object_data(0.0, &|_| {});
        let light = sun.light.as_ref().unwrap();
        assert_eq!(light.light_type, LA_SUN);
        assert!((light.sun_angle - 1.06f32.to_radians()).abs() < 1e-6);
        assert_eq!(light.energy, 24.0);
        assert_eq!(light.mode & LA_USE_TEMPERATURE, LA_USE_TEMPERATURE);
        assert_eq!(light.mode & LA_UNNORMALIZED, LA_UNNORMALIZED);
    }
}
