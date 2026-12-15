//! Rust counterpart of upstream `usd_reader_domelight.hh`: dome-light
//! reader declaration. Until Blender has dome-light objects, the reader
//! writes straight into the scene world material.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_domelight.hh";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

/// Which dome-light schema a prim uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomeLightSchema {
    /// Legacy `UsdLuxDomeLight`.
    DomeLight,
    /// `UsdLuxDomeLight_1` (adds pole axis).
    DomeLight1,
}

/// An authored-or-not attribute value.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Authored<T> {
    pub value: Option<T>,
    pub has_authored_value: bool,
}

impl<T> Authored<T> {
    pub fn authored(value: T) -> Self {
        Self { value: Some(value), has_authored_value: true }
    }
    pub fn fallback(value: T) -> Self {
        Self { value: Some(value), has_authored_value: false }
    }
}

/// Stand-in dome-light prim with both modern (`inputs:`) attributes and
/// legacy unprefixed fallback attributes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DomeLightPrim {
    pub path: String,
    pub schema: Option<DomeLightSchema>,
    pub intensity: Authored<f32>,
    pub color: Authored<[f32; 3]>,
    /// Colorspace authored on the color attribute.
    pub color_colorspace: Option<String>,
    pub texture_file: Authored<String>,
    pub texture_resolved_path: String,
    pub pole_axis: Authored<String>,
    // Legacy attribute names without the `inputs:` prefix.
    pub legacy_intensity: Authored<f32>,
    pub legacy_color: Authored<[f32; 3]>,
    pub legacy_texture_file: Authored<String>,
}

/// Reader declared by the header; behavior in the `_cc` counterpart.
#[derive(Debug, Clone, PartialEq)]
pub struct UsdDomeLightReader {
    pub prim: DomeLightPrim,
    pub light_intensity_scale: f32,
}

impl UsdDomeLightReader {
    pub fn new(prim: DomeLightPrim) -> Self {
        Self { prim, light_intensity_scale: 1.0 }
    }
    pub fn valid(&self) -> bool {
        self.prim.schema.is_some()
    }
    /// The plain create-object overload is a no-op upstream; the scene
    /// overload does the work.
    pub fn create_object_no_scene(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validity_needs_schema() {
        let reader = UsdDomeLightReader::new(DomeLightPrim::default());
        assert!(!reader.valid());
        let mut prim = DomeLightPrim::default();
        prim.schema = Some(DomeLightSchema::DomeLight1);
        assert!(UsdDomeLightReader::new(prim).valid());
    }
}
