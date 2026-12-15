//! Declaration of the Cycles XML scene reader entry point.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/cycles_xml.h";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

/// Scene stand-in: the reader fills this in `cycles_xml_cpp`.
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    /// Set to static BVH by `xml_read_file` after loading.
    pub bvh_type_static: bool,
}

pub fn rad2degf(rad: f32) -> f32 { rad * (180.0 / std::f32::consts::PI) }
pub fn deg2radf(deg: f32) -> f32 { deg * (std::f32::consts::PI / 180.0) }

/// Implemented in `cycles_xml_cpp`; declared here as the public entry.
pub trait XmlSceneReader {
    fn xml_read_file(&mut self, scene: &mut Scene, filepath: &str)
        -> Result<(), String>;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn angle_conversion_roundtrip() {
        assert!((rad2degf(std::f32::consts::PI) - 180.0).abs() < 1e-4);
        assert!((deg2radf(rad2degf(1.25)) - 1.25).abs() < 1e-6);
    }
}
