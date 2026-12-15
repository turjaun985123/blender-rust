//! Rust counterpart of upstream `usd_reader_domelight.cc`: reads dome
//! light attributes (modern and legacy names) into the data record the
//! world-material conversion consumes. Time-varying dome lights are not
//! supported upstream; values are read at time 0.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_domelight.cc";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomeLightSchema {
    DomeLight,
    DomeLight1,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Authored<T> {
    pub value: Option<T>,
    pub has_authored_value: bool,
}

impl<T> Authored<T> {
    pub fn authored(value: T) -> Self {
        Self { value: Some(value), has_authored_value: true }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DomeLightPrim {
    pub path: String,
    pub schema: Option<DomeLightSchema>,
    pub intensity: Authored<f32>,
    pub color: Authored<[f32; 3]>,
    pub color_needs_conversion: bool,
    pub texture_file: Authored<String>,
    pub texture_resolved_path: String,
    pub pole_axis: Authored<String>,
    pub legacy_intensity: Authored<f32>,
    pub legacy_color: Authored<[f32; 3]>,
    pub legacy_texture_file: Authored<String>,
}

/// Data handed to the world-material conversion.
#[derive(Debug, Clone, PartialEq)]
pub struct UsdImportDomeLightData {
    pub intensity: f32,
    pub color: [f32; 3],
    pub tex_asset_path: String,
    pub tex_resolved_path: String,
    pub pole_axis: String,
    pub has_color: bool,
    pub has_tex: bool,
}

impl Default for UsdImportDomeLightData {
    fn default() -> Self {
        Self {
            intensity: 1.0,
            color: [1.0, 1.0, 1.0],
            tex_asset_path: String::new(),
            tex_resolved_path: String::new(),
            pole_axis: "scene".into(),
            has_color: false,
            has_tex: false,
        }
    }
}

/// Authored value of the modern attribute, else of the legacy fallback
/// attribute (older USD wrote shader inputs without the `inputs:` prefix).
fn get_authored_value<T: Clone>(modern: &Authored<T>, legacy: &Authored<T>) -> Option<T> {
    if modern.has_authored_value {
        return modern.value.clone();
    }
    if legacy.has_authored_value {
        return legacy.value.clone();
    }
    None
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsdDomeLightReader {
    pub prim: DomeLightPrim,
}

impl UsdDomeLightReader {
    pub fn new(prim: DomeLightPrim) -> Self {
        Self { prim }
    }

    pub fn valid(&self) -> bool {
        self.prim.schema.is_some()
    }

    /// Plain create-object overload: no-op upstream.
    pub fn create_object_no_scene(&mut self) {}

    /// Scene overload: gather the dome-light data. The caller passes the
    /// result to the world-material conversion.
    pub fn create_object_data(
        &self,
        color_transform: &dyn Fn(&mut [f32; 3]),
    ) -> UsdImportDomeLightData {
        let mut data = UsdImportDomeLightData::default();
        let prim = &self.prim;
        match prim.schema {
            Some(DomeLightSchema::DomeLight) => {
                data.pole_axis = "Y".into();
            }
            Some(DomeLightSchema::DomeLight1) => {
                if let Some(axis) = get_authored_value(&prim.pole_axis, &Authored::default()) {
                    data.pole_axis = axis;
                }
            }
            None => return data,
        }
        if let Some(intensity) = get_authored_value(&prim.intensity, &prim.legacy_intensity) {
            data.intensity = intensity;
        }
        if let Some(tex) = get_authored_value(&prim.texture_file, &prim.legacy_texture_file) {
            data.has_tex = true;
            data.tex_asset_path = tex;
            data.tex_resolved_path = prim.texture_resolved_path.clone();
        }
        if let Some(mut color) = get_authored_value(&prim.color, &prim.legacy_color) {
            if prim.color_needs_conversion {
                color_transform(&mut color);
            }
            data.has_color = true;
            data.color = color;
        }
        data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_attributes_are_fallbacks() {
        let prim = DomeLightPrim {
            schema: Some(DomeLightSchema::DomeLight),
            legacy_intensity: Authored::authored(2.5),
            legacy_color: Authored::authored([1.0, 0.5, 0.25]),
            legacy_texture_file: Authored::authored("env.exr".into()),
            texture_resolved_path: "/assets/env.exr".into(),
            ..Default::default()
        };
        let reader = UsdDomeLightReader::new(prim);
        assert!(reader.valid());
        let data = reader.create_object_data(&|_| {});
        assert_eq!(data.intensity, 2.5);
        assert!(data.has_color && data.has_tex);
        assert_eq!(data.tex_asset_path, "env.exr");
        assert_eq!(data.pole_axis, "Y");
    }

    #[test]
    fn dome_light_1_pole_axis() {
        let prim = DomeLightPrim {
            schema: Some(DomeLightSchema::DomeLight1),
            pole_axis: Authored::authored("Z".into()),
            intensity: Authored::authored(0.75),
            legacy_intensity: Authored::authored(9.0),
            ..Default::default()
        };
        let data = UsdDomeLightReader::new(prim).create_object_data(&|_| {});
        assert_eq!(data.pole_axis, "Z");
        assert_eq!(data.intensity, 0.75);
        assert!(!data.has_tex);
    }
}
