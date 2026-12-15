//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_config.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_config.cc";
pub const ORIGINAL_LINES: u32 = 753;
pub const STATUS: &str = "written-partial: OCIO config parsing/processor creation replaced by data model; HDR 203-nit spaces synthesized as entries";

use std::collections::HashMap;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorSpaceEntry {
    pub name: String, pub aliases: Vec<String>, pub interop_id: String,
    pub primary_interop_id: bool, pub display_referred: bool, pub inactive: bool,
}
#[derive(Clone, Debug, Default)]
pub struct LibOcioConfig {
    pub active: Vec<ColorSpaceEntry>,
    pub inactive: Vec<ColorSpaceEntry>,
    pub retained: Vec<ColorSpaceEntry>,
    pub looks: Vec<String>,
    pub displays: Vec<String>,
    pub roles: Vec<(String, String)>,
    pub luma: Option<[f32; 3]>,
    pub sorted_index: Vec<usize>,
    pub scene_linear_role: String,
}
pub const XYZ_TO_REC709: [[f32; 3]; 3] = [
    [3.2409699, -1.5373832, -0.4986108],
    [-0.9692436, 1.8759675, 0.0415551],
    [0.0556301, -0.2039770, 1.0569715],
];
pub const ACES_TO_XYZ: [[f32; 3]; 3] = [
    [0.938280, -0.004451, 0.016628],
    [0.337369, 0.729522, -0.066890],
    [0.001174, -0.003711, 1.091595],
];
pub fn invert3(m: &[[f32; 3]; 3]) -> Option<[[f32; 3]; 3]> {
    let det = m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
        - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
        + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0]);
    if det == 0.0 { return None; }
    let inv = 1.0 / det;
    Some([
        [(m[1][1]*m[2][2]-m[1][2]*m[2][1])*inv,
         (m[0][2]*m[2][1]-m[0][1]*m[2][2])*inv,
         (m[0][1]*m[1][2]-m[0][2]*m[1][1])*inv],
        [(m[1][2]*m[2][0]-m[1][0]*m[2][2])*inv,
         (m[0][0]*m[2][2]-m[0][2]*m[2][0])*inv,
         (m[0][2]*m[1][0]-m[0][0]*m[1][2])*inv],
        [(m[1][0]*m[2][1]-m[1][1]*m[2][0])*inv,
         (m[0][1]*m[2][0]-m[0][0]*m[2][1])*inv,
         (m[0][0]*m[1][1]-m[0][1]*m[1][0])*inv]])
}
pub fn mul3(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        out[i][j] = a[i][0]*b[0][j] + a[i][1]*b[1][j] + a[i][2]*b[2][j]; } }
    out
}
impl LibOcioConfig {
    pub fn default_luma_coefs(&self) -> [f32; 3] {
        self.luma.unwrap_or([0.2126, 0.7152, 0.0722]) }
    /// XYZ-to-scene-linear via ACES interchange when available.
    pub fn xyz_to_scene_linear_matrix(
        &self, aces_to_scene: Option<[[f32; 3]; 3]>,
        xyz_role_to_scene: Option<[[f32; 3]; 3]>) -> [[f32; 3]; 3]
    {
        if !self.has_role("scene_linear") { return XYZ_TO_REC709; }
        if self.has_role("aces_interchange") {
            if let (Some(aces), Some(xyz_to_aces)) = (aces_to_scene, invert3(&ACES_TO_XYZ)) {
                return mul3(&aces, &xyz_to_aces);
            }
        } else if self.has_role("XYZ") {
            if let Some(m) = xyz_role_to_scene { return m; }
        }
        XYZ_TO_REC709
    }
    pub fn has_role(&self, name: &str) -> bool {
        self.roles.iter().any(|(r, _)| r == name) }
    pub fn role_color_space(&self, role: &str) -> Option<&str> {
        self.roles.iter().find(|(r, _)| r == role).map(|(_, v)| v.as_str()) }
    fn find_entry(&self, resolved_name: &str) -> Option<&ColorSpaceEntry> {
        self.active.iter().chain(&self.inactive)
            .find(|e| e.name == resolved_name)
    }
    /// Resolve role/alias/name like OCIO getColorSpace, then find entry.
    pub fn get_color_space(&self, name: &str) -> Option<&ColorSpaceEntry> {
        if name.is_empty() { return None; }
        let resolved = self.role_color_space(name).unwrap_or(name);
        if let Some(e) = self.find_entry(resolved) { return Some(e); }
        self.active.iter().chain(&self.inactive)
            .find(|e| e.aliases.iter().any(|a| a == resolved))
    }
    pub fn num_active(&self) -> usize { self.active.len() }
    pub fn num_all(&self) -> usize { self.active.len() + self.inactive.len() }
    pub fn by_index(&self, index: i32) -> Option<&ColorSpaceEntry> {
        if index < 0 { return None; }
        let i = index as usize;
        if i < self.active.len() { Some(&self.active[i]) }
        else { self.inactive.get(i - self.active.len()) }
    }
    pub fn initialize_sorted_index(&mut self) {
        self.sorted_index = (0..self.active.len()).collect();
        let names: Vec<String> = self.active.iter().map(|e| e.name.clone()).collect();
        self.sorted_index.sort_by(|&a, &b| names[a].cmp(&names[b]));
    }
    pub fn sorted_by_index(&self, index: usize) -> Option<&ColorSpaceEntry> {
        self.sorted_index.get(index).and_then(|&i| self.active.get(i)) }
    pub fn by_interop_id(&self, interop_id: &str) -> Option<&ColorSpaceEntry> {
        self.active.iter().chain(&self.inactive)
            .find(|e| e.interop_id == interop_id && e.primary_interop_id)
            .or_else(|| self.get_color_space(interop_id))
    }
    /// 203-nit variant name for HDR image output, when applicable.
    pub fn hdr_image_color_space_name(&self, name: &str) -> Option<String> {
        let cs = self.get_color_space(name)?;
        match cs.interop_id.as_str() {
            "pq_rec2020_display" => Some("blender:pq_rec2020_display_203nits".into()),
            "hlg_rec2020_display" => Some("blender:hlg_rec2020_display_203nits".into()),
            _ => None,
        }
    }
    /// Synthesize inactive 203-nit HDR spaces (scale 203/100).
    pub fn initialize_hdr_color_spaces(&mut self) {
        for interop in ["pq_rec2020_display", "hlg_rec2020_display"] {
            let exists = self.active.iter().chain(&self.inactive)
                .any(|e| e.interop_id == interop && e.display_referred);
            if exists {
                self.inactive.push(ColorSpaceEntry {
                    name: format!("blender:{interop}_203nits"),
                    inactive: true, display_referred: true,
                    ..Default::default() });
            }
        }
    }
    pub fn set_scene_linear_role(&mut self, name: &str) -> bool {
        if self.role_color_space("scene_linear") == Some(name) { return false; }
        self.scene_linear_role = name.into();
        if let Some(slot) = self.roles.iter_mut().find(|(r, _)| r == "scene_linear") {
            slot.1 = name.into();
        } else {
            self.roles.push(("scene_linear".into(), name.into()));
        }
        true
    }
    pub fn default_display(&self) -> Option<&str> {
        self.displays.first().map(|s| s.as_str()) }
    pub fn display_by_name(&self, name: &str) -> Option<&str> {
        self.displays.iter().find(|d| d.as_str() == name).map(|d| d.as_str()) }
    pub fn look_by_name(&self, name: &str) -> Option<&str> {
        self.looks.iter().find(|l| l.as_str() == name).map(|l| l.as_str()) }
    /// Display/view colorspace name, expanding `<USE_DISPLAY_NAME>`.
    pub fn display_view_color_space_name(display: &str, view_cs: Option<&str>) -> String {
        match view_cs {
            Some(name) if name.eq_ignore_ascii_case("<USE_DISPLAY_NAME>") => {
                display.to_string() }
            Some(name) => name.to_string(),
            None => display.to_string(),
        }
    }
    /// Switch to a new config after validation; removed spaces are retained
    /// so existing pointers/names keep resolving for conversion.
    pub fn switch_to(&mut self, mut new_config: LibOcioConfig,
                     validate: impl Fn(&LibOcioConfig) -> bool) -> bool {
        if !validate(&new_config) { return false; }
        let mut retained: HashMap<String, ColorSpaceEntry> = HashMap::new();
        for e in self.active.drain(..).chain(self.inactive.drain(..))
            .chain(self.retained.drain(..)) {
            retained.entry(e.name.clone()).or_insert(e);
        }
        // Reuse retained entries (by name or alias) in the new lists.
        let reuse = |list: &mut Vec<ColorSpaceEntry>,
                     retained: &mut HashMap<String, ColorSpaceEntry>| {
            for entry in list.iter_mut() {
                let key = if retained.contains_key(&entry.name) {
                    Some(entry.name.clone())
                } else {
                    entry.aliases.iter().find(|a| retained.contains_key(*a)).cloned()
                };
                if let Some(k) = key {
                    if let Some(old) = retained.remove(&k) {
                        let inactive = entry.inactive;
                        *entry = old;
                        entry.inactive = inactive;
                    }
                }
            }
        };
        reuse(&mut new_config.active, &mut retained);
        reuse(&mut new_config.inactive, &mut retained);
        new_config.retained = retained.into_values().collect();
        *self = new_config;
        self.initialize_sorted_index();
        true
    }
}
/// Filepath rule result: None when only the default rule matches.
pub fn color_space_from_filepath(matches_default_only: bool,
                                 rule_result: Option<&str>) -> Option<&str> {
    if matches_default_only { None } else { rule_result }
}
#[cfg(test)]
mod tests { use super::*;
    fn entry(name: &str, interop: &str) -> ColorSpaceEntry {
        ColorSpaceEntry { name: name.into(), interop_id: interop.into(),
                          primary_interop_id: true, ..Default::default() } }
    #[test] fn lookup_and_switch_retains() {
        let mut c = LibOcioConfig::default();
        c.active = vec![entry("sRGB", "srgb_rec709_display"),
                        entry("Extra", "extra_scene")];
        c.roles = vec![("scene_linear".into(), "sRGB".into())];
        assert_eq!(c.get_color_space("scene_linear").unwrap().name, "sRGB");
        assert_eq!(c.by_interop_id("extra_scene").unwrap().name, "Extra");
        let mut next = LibOcioConfig::default();
        next.active = vec![entry("sRGB", "srgb_rec709_display")];
        assert!(c.switch_to(next, |_| true));
        assert_eq!(c.retained.len(), 1);
        assert_eq!(c.retained[0].name, "Extra");
        assert!(c.get_color_space("Extra").is_none());
    }
    #[test] fn hdr_variant() {
        let mut c = LibOcioConfig::default();
        let mut e = entry("PQ", "pq_rec2020_display");
        e.display_referred = true;
        c.active = vec![e];
        assert_eq!(c.hdr_image_color_space_name("PQ").as_deref(),
                   Some("blender:pq_rec2020_display_203nits"));
        c.initialize_hdr_color_spaces();
        assert_eq!(c.inactive.len(), 1);
    }
}
