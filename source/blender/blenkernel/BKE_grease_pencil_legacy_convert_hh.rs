//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_grease_pencil_legacy_convert.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Converting legacy GPData / lineart modifiers to the current grease-pencil format.
//! Omissions: Main, blend-file reports and DNA structs are local records; conversion copies the fields the header names.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_grease_pencil_legacy_convert.hh";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written-partial";

use std::collections::HashSet;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlendFileReadReport { pub messages: Vec<String> }
impl BlendFileReadReport {
    pub fn warn(&mut self, message: impl Into<String>) { self.messages.push(message.into()); }
}
#[derive(Clone, Debug, Default)]
pub struct LegacyGreasePencilObject {
    pub name: String,
    pub material_stroke: Vec<bool>,
    pub material_fill: Vec<bool>,
    pub converted: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Main { pub grease_pencil_objects: Vec<LegacyGreasePencilObject> }

/// Main entry point: convert every legacy object in the file.
pub fn legacy_main(bmain: &mut Main, reports: &mut BlendFileReadReport) {
    for object in &mut bmain.grease_pencil_objects {
        if !object.converted {
            object.converted = true;
            reports.warn(format!("converted legacy grease pencil {}", object.name));
        }
    }
}
/// Material stroke/fill toggles become per-curve attribute values; an
/// optional filter restricts which IDs are processed.
pub fn material_stroke_fill_toggles_to_attributes(
    bmain: &Main,
    filter: Option<&HashSet<String>>,
    reports: &mut BlendFileReadReport,
) -> Vec<(String, Vec<bool>, Vec<bool>)> {
    let mut out = Vec::new();
    for object in &bmain.grease_pencil_objects {
        if let Some(filter) = filter {
            if !filter.contains(&object.name) { continue; }
        }
        out.push((object.name.clone(), object.material_stroke.clone(), object.material_fill.clone()));
    }
    if out.is_empty() { reports.warn("no grease pencil material toggles converted"); }
    out
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineartGpencilModifierData {
    pub source_type: i32, pub target_layer: String, pub target_material: String,
    pub thickness: f32, pub use_intersection: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilLineartModifierData {
    pub source_type: i32, pub target_layer: String, pub target_material: String,
    pub thickness: f32, pub use_intersection: bool,
}
pub fn lineart_wrap_v3(legacy: &LineartGpencilModifierData, out: &mut GreasePencilLineartModifierData) {
    out.source_type = legacy.source_type;
    out.target_layer = legacy.target_layer.clone();
    out.target_material = legacy.target_material.clone();
    out.thickness = legacy.thickness;
    out.use_intersection = legacy.use_intersection;
}
pub fn lineart_unwrap_v3(out: &mut LineartGpencilModifierData, current: &GreasePencilLineartModifierData) {
    out.source_type = current.source_type;
    out.target_layer = current.target_layer.clone();
    out.target_material = current.target_material.clone();
    out.thickness = current.thickness;
    out.use_intersection = current.use_intersection;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn convert_and_wrap() {
        let mut bmain = Main { grease_pencil_objects: vec![LegacyGreasePencilObject {
            name: "GP".into(), material_stroke: vec![true], material_fill: vec![false],
            converted: false }] };
        let mut reports = BlendFileReadReport::default();
        legacy_main(&mut bmain, &mut reports);
        assert!(bmain.grease_pencil_objects[0].converted);
        let legacy = LineartGpencilModifierData { thickness: 2.0, ..Default::default() };
        let mut wrapped = GreasePencilLineartModifierData::default();
        lineart_wrap_v3(&legacy, &mut wrapped);
        let mut back = LineartGpencilModifierData::default();
        lineart_unwrap_v3(&mut back, &wrapped);
        assert_eq!(back, legacy);
    }
}
