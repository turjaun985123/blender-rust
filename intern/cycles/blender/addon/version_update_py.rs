//! File versioning for Cycles data: when an old .blend (or linked library)
//! is loaded, defaults that changed since are restored for properties the
//! file never set, and removed/renamed settings are remapped.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/addon/version_update.py";
pub const ORIGINAL_LINES: u32 = 335;
pub const STATUS: &str = "written-partial: bpy data/preferences are stand-in property bags";

use std::collections::{BTreeMap, HashMap, HashSet};

pub type Version = (u32, u32, u32);
pub const MAX_NEED_VERSIONING: Version = (5, 4, 12);

#[derive(Clone, Debug, PartialEq)]
pub enum PropValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
}

/// Stand-in RNA property group: set values plus custom (ID) properties.
#[derive(Clone, Debug, Default)]
pub struct PropGroup {
    pub values: HashMap<String, PropValue>,
    pub custom: HashMap<String, PropValue>,
}

impl PropGroup {
    pub fn is_property_set(&self, name: &str) -> bool {
        self.values.contains_key(name)
    }
    pub fn get(&self, name: &str) -> Option<&PropValue> {
        self.custom.get(name).or_else(|| self.values.get(name))
    }
    pub fn set(&mut self, name: &str, value: PropValue) {
        self.values.insert(name.to_string(), value);
    }
    pub fn set_if_unset(&mut self, name: &str, value: PropValue) {
        if !self.is_property_set(name) {
            self.set(name, value);
        }
    }
    pub fn get_bool(&self, name: &str, default: bool) -> bool {
        match self.get(name) {
            Some(PropValue::Bool(b)) => *b,
            _ => default,
        }
    }
    pub fn get_int(&self, name: &str, default: i64) -> i64 {
        match self.get(name) {
            Some(PropValue::Int(i)) => *i,
            Some(PropValue::Float(f)) => *f as i64,
            _ => default,
        }
    }
    pub fn get_float(&self, name: &str, default: f64) -> f64 {
        match self.get(name) {
            Some(PropValue::Float(f)) => *f,
            Some(PropValue::Int(i)) => *i as f64,
            _ => default,
        }
    }
}

pub const BAKE_LOOKUP: [&str; 16] = [
    "COMBINED", "AO", "SHADOW", "NORMAL", "UV", "EMIT", "ENVIRONMENT",
    "DIFFUSE_DIRECT", "DIFFUSE_INDIRECT", "DIFFUSE_COLOR",
    "GLOSSY_DIRECT", "GLOSSY_INDIRECT", "GLOSSY_COLOR",
    "TRANSMISSION_DIRECT", "TRANSMISSION_INDIRECT", "TRANSMISSION_COLOR",
];

#[derive(Clone, Debug, Default)]
pub struct BakeSettings {
    pub use_pass_direct: bool,
    pub use_pass_indirect: bool,
    pub use_pass_color: bool,
}

/// Remap pre-2.77 combined bake types (e.g. DIFFUSE_DIRECT) into the split
/// bake type + pass flags.
pub fn custom_bake_remap(cscene: &mut PropGroup, bake: &mut BakeSettings) {
    let diffuse_direct_idx = BAKE_LOOKUP.iter()
        .position(|n| *n == "DIFFUSE_DIRECT").unwrap() as i64;
    let Some(bake_type_idx) = cscene.custom.get("bake_type").map(|v| match v {
        PropValue::Int(i) => *i,
        _ => -1,
    }) else {
        cscene.set("bake_type", PropValue::Text("COMBINED".into()));
        return;
    };
    if bake_type_idx < diffuse_direct_idx {
        return;
    }
    let Some(bake_type) = BAKE_LOOKUP.get(bake_type_idx as usize) else {
        return;
    };
    let Some((base, end)) = bake_type.split_once('_') else {
        return;
    };
    cscene.set("bake_type", PropValue::Text(base.to_string()));
    match end {
        "DIRECT" => {
            bake.use_pass_indirect = false;
            bake.use_pass_color = false;
        }
        "INDIRECT" => {
            bake.use_pass_direct = false;
            bake.use_pass_color = false;
        }
        "COLOR" => {
            bake.use_pass_direct = false;
            bake.use_pass_indirect = false;
        }
        _ => {}
    }
}

#[derive(Clone, Debug, Default)]
pub struct ViewLayer {
    pub cycles: PropGroup,
    pub use_pass_cryptomatte_object: bool,
    pub use_pass_cryptomatte_material: bool,
    pub use_pass_cryptomatte_asset: bool,
    pub pass_cryptomatte_depth: i64,
    pub samples: i64,
    pub aovs: Vec<(String, String)>, // name, type COLOR/VALUE
    /// Legacy AOV entries: (name, type int where 1 = COLOR).
    pub legacy_aovs: Vec<(String, i64)>,
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub library: Option<String>,
    pub engine: String,
    pub cycles: PropGroup,
    pub bake: BakeSettings,
    pub use_simplify: bool,
    pub view_layers: Vec<ViewLayer>,
}

#[derive(Clone, Debug, Default)]
pub struct DataBlock {
    pub library: Option<String>,
    pub cycles: PropGroup,
}

#[derive(Clone, Debug, Default)]
pub struct BlendData {
    pub is_saved: bool,
    pub version: Version,
    /// library name -> its file version (None key = main file)
    pub libraries: Vec<(String, Version)>,
    pub scenes: Vec<Scene>,
    pub lights: Vec<DataBlock>,
    pub worlds: Vec<DataBlock>,
    pub materials: Vec<DataBlock>,
}

#[derive(Clone, Debug, Default)]
pub struct Preferences {
    pub version: Version,
    pub cycles: PropGroup,
    pub legacy_compute_device_type: i64,
    pub devices_initialized_for: Option<String>,
}

fn version_scene(scene: &mut Scene, version: Version) {
    if version <= (5, 0, 77) {
        // Auto tiling is always enabled now.
        if !scene.cycles.get_bool("use_auto_tile", false) {
            scene.cycles.set("use_auto_tile", PropValue::Bool(true));
            scene.cycles.set("tile_size", PropValue::Int(8192));
        }
    }
    if version <= (2, 70, 0) {
        let sample_clamp = scene.cycles.get_float("sample_clamp", 0.0);
        if sample_clamp != 0.0
            && !scene.cycles.is_property_set("sample_clamp_direct")
            && !scene.cycles.is_property_set("sample_clamp_indirect")
        {
            scene.cycles.set("sample_clamp_direct", PropValue::Float(sample_clamp));
            scene.cycles.set("sample_clamp_indirect", PropValue::Float(sample_clamp));
        }
    }
    if version <= (2, 71, 0) {
        scene.cycles.set_if_unset("volume_bounces", PropValue::Int(1));
    } else if version <= (5, 4, 12) {
        scene.cycles.set_if_unset("volume_bounces", PropValue::Int(0));
    }
    if version <= (2, 72, 0)
        && scene.cycles.get_bool("no_caustics", false)
        && !scene.cycles.is_property_set("caustics_reflective")
        && !scene.cycles.is_property_set("caustics_refractive")
    {
        scene.cycles.set("caustics_reflective", PropValue::Bool(false));
        scene.cycles.set("caustics_refractive", PropValue::Bool(false));
    }
    if version <= (2, 76, 6) {
        custom_bake_remap(&mut scene.cycles, &mut scene.bake);
    }
    if version <= (2, 76, 8) {
        scene.cycles.set_if_unset("samples", PropValue::Int(10));
        scene.cycles.set_if_unset("preview_samples", PropValue::Int(10));
        if scene.cycles.get_int("filter_type", -1) == -1 {
            scene.cycles.set("pixel_filter_type", PropValue::Text("GAUSSIAN".into()));
        }
    }
    if version <= (2, 76, 10) && !scene.cycles.is_property_set("pixel_filter_type") {
        match scene.cycles.get_int("filter_type", -1) {
            0 => scene.cycles.set("pixel_filter_type", PropValue::Text("BOX".into())),
            1 => scene.cycles.set("pixel_filter_type",
                PropValue::Text("GAUSSIAN".into())),
            _ => {}
        }
    }
    if version <= (2, 78, 2) {
        scene.cycles.set_if_unset("light_sampling_threshold", PropValue::Float(0.0));
    }
    if version <= (2, 79, 0) {
        scene.cycles.set_if_unset("blur_glossy", PropValue::Float(0.0));
        scene.cycles.set_if_unset("sample_clamp_indirect", PropValue::Float(0.0));
    }
    if version <= (2, 92, 4) && scene.engine == "CYCLES" {
        for layer in &mut scene.view_layers {
            layer.use_pass_cryptomatte_object =
                layer.cycles.get_bool("use_pass_crypto_object", false);
            layer.use_pass_cryptomatte_material =
                layer.cycles.get_bool("use_pass_crypto_material", false);
            layer.use_pass_cryptomatte_asset =
                layer.cycles.get_bool("use_pass_crypto_asset", false);
            layer.pass_cryptomatte_depth =
                layer.cycles.get_int("pass_crypto_depth", 6);
        }
    }
    if version <= (2, 93, 7) && scene.engine == "CYCLES" {
        for layer in &mut scene.view_layers {
            for (name, type_int) in layer.legacy_aovs.clone() {
                if layer.aovs.iter().any(|(n, _)| *n == name) {
                    continue;
                }
                let aov_type = if type_int == 1 { "COLOR" } else { "VALUE" };
                layer.aovs.push((name, aov_type.to_string()));
            }
        }
    }
    if version <= (2, 93, 16) {
        let ao_bounces = scene.cycles.get_int("ao_bounces", 0);
        let ao_bounces_render = scene.cycles.get_int("ao_bounces_render", 0);
        if scene.use_simplify && (ao_bounces != 0 || ao_bounces_render != 0) {
            scene.cycles.set("use_fast_gi", PropValue::Bool(true));
            scene.cycles.set("ao_bounces", PropValue::Int(ao_bounces));
            scene.cycles.set("ao_bounces_render", PropValue::Int(ao_bounces_render));
        } else {
            scene.cycles.set("ao_bounces", PropValue::Int(1));
            scene.cycles.set("ao_bounces_render", PropValue::Int(1));
        }
    }
    if version <= (3, 0, 25) {
        scene.cycles.set_if_unset("samples", PropValue::Int(128));
        scene.cycles.set_if_unset("preview_samples", PropValue::Int(32));
        if !scene.cycles.is_property_set("use_adaptive_sampling") {
            scene.cycles.set("use_adaptive_sampling", PropValue::Bool(false));
            scene.cycles.set("use_preview_adaptive_sampling", PropValue::Bool(false));
        }
        scene.cycles.set_if_unset("use_denoising", PropValue::Bool(false));
        scene.cycles.set_if_unset("use_preview_denoising", PropValue::Bool(false));
        if !scene.cycles.is_property_set("sampling_pattern")
            || scene.cycles.get_int("sampling_pattern", 0) >= 2
        {
            scene.cycles.set("sampling_pattern",
                PropValue::Text("TABULATED_SOBOL".into()));
        }
        // Removal of square samples: square the counts.
        if scene.cycles.get_bool("use_square_samples", false) {
            let samples = scene.cycles.get_int("samples", 0);
            scene.cycles.set("samples", PropValue::Int(samples * samples));
            let preview = scene.cycles.get_int("preview_samples", 0);
            scene.cycles.set("preview_samples", PropValue::Int(preview * preview));
            for layer in &mut scene.view_layers {
                layer.samples *= layer.samples;
            }
            scene.cycles.custom.insert("use_square_samples".into(),
                PropValue::Bool(false));
        }
    }
    if version <= (3, 5, 3) {
        scene.cycles.set_if_unset("use_light_tree", PropValue::Bool(false));
        scene.cycles.set("sampling_pattern",
            PropValue::Text("TABULATED_SOBOL".into()));
    }
    if version <= (4, 2, 52) {
        // Keep tabulated Sobol for old files instead of blue noise.
        scene.cycles.set("sampling_pattern",
            PropValue::Text("TABULATED_SOBOL".into()));
    }
}

/// Persistent load handler: version preferences, then each library's data
/// at that library's own file version.
pub fn do_versions(prefs: &mut Preferences, data: &mut BlendData) {
    if prefs.version <= (2, 78, 1)
        && !prefs.cycles.is_property_set("compute_device_type")
    {
        let device = match prefs.legacy_compute_device_type {
            2 => "CUDA",
            _ => "NONE", // 1 was OpenCL, removed
        };
        prefs.cycles.set("compute_device_type", PropValue::Text(device.into()));
        prefs.devices_initialized_for = Some(device.to_string());
    }
    if prefs.version <= (3, 0, 40)
        && prefs.cycles.is_property_set("compute_device_type")
        && prefs.cycles.get_int("compute_device_type", -1) == 4
    {
        // Disable OpenCL device.
        prefs.cycles.set("compute_device_type", PropValue::Text("NONE".into()));
    }

    // Startup file assumes defaults only; don't modify it.
    if !data.is_saved {
        return;
    }

    let mut library_versions: BTreeMap<Version, HashSet<Option<String>>> =
        BTreeMap::new();
    library_versions.entry(data.version).or_default().insert(None);
    for (name, version) in &data.libraries {
        library_versions.entry(*version).or_default()
            .insert(Some(name.clone()));
    }

    for (version, libraries) in library_versions {
        if version > MAX_NEED_VERSIONING {
            continue;
        }
        for scene in &mut data.scenes {
            if libraries.contains(&scene.library) {
                version_scene(scene, version);
            }
        }
        for light in &mut data.lights {
            if libraries.contains(&light.library) && version <= (2, 76, 5) {
                light.cycles.set_if_unset(
                    "use_multiple_importance_sampling", PropValue::Bool(false));
            }
        }
        for world in &mut data.worlds {
            if !libraries.contains(&world.library) {
                continue;
            }
            if version <= (2, 76, 9) {
                world.cycles.set_if_unset("sample_map_resolution",
                    PropValue::Int(256));
            }
            if version <= (2, 79, 4)
                || ((2, 80, 0) <= version && version <= (2, 80, 18))
            {
                if !world.cycles.is_property_set("sampling_method") {
                    let method = if world.cycles.get_bool("sample_as_light", true) {
                        "MANUAL"
                    } else {
                        "NONE"
                    };
                    world.cycles.set("sampling_method",
                        PropValue::Text(method.into()));
                }
            }
        }
        for material in &mut data.materials {
            if !libraries.contains(&material.library) {
                continue;
            }
            if version <= (2, 76, 5) {
                material.cycles.set_if_unset("volume_sampling",
                    PropValue::Text("DISTANCE".into()));
            }
            if version <= (2, 79, 2)
                && material.cycles.get_int("displacement_method", -1) == -1
            {
                material.cycles.custom.insert("displacement_method".into(),
                    PropValue::Int(0));
            }
            if (version <= (2, 79, 6)
                || ((2, 80, 0) <= version && version <= (2, 80, 41)))
                && material.cycles.get_int("displacement_method", -1) == -1
            {
                material.cycles.custom.insert("displacement_method".into(),
                    PropValue::Int(1));
            }
            if version <= (3, 5, 3)
                && !material.cycles.get_bool("sample_as_light", true)
            {
                material.cycles.set("emission_sampling",
                    PropValue::Text("NONE".into()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bake_remap() {
        let mut cscene = PropGroup::default();
        cscene.custom.insert("bake_type".into(), PropValue::Int(7)); // DIFFUSE_DIRECT
        let mut bake = BakeSettings { use_pass_direct: true,
            use_pass_indirect: true, use_pass_color: true };
        custom_bake_remap(&mut cscene, &mut bake);
        assert_eq!(cscene.get("bake_type"),
            Some(&PropValue::Text("DIFFUSE".into())));
        assert!(bake.use_pass_direct && !bake.use_pass_indirect && !bake.use_pass_color);
    }
    #[test]
    fn old_scene_defaults() {
        let mut prefs = Preferences { version: (2, 70, 0),
            legacy_compute_device_type: 2, ..Default::default() };
        let mut data = BlendData { is_saved: true, version: (2, 70, 0),
            scenes: vec![Scene { engine: "CYCLES".into(), ..Default::default() }],
            ..Default::default() };
        do_versions(&mut prefs, &mut data);
        assert_eq!(prefs.cycles.get("compute_device_type"),
            Some(&PropValue::Text("CUDA".into())));
        let scene = &data.scenes[0];
        assert_eq!(scene.cycles.get_int("samples", 0), 10);
        assert_eq!(scene.cycles.get_int("volume_bounces", -1), 1);
        assert_eq!(scene.cycles.get_int("tile_size", 0), 8192);
        // Unsaved (startup) data is untouched.
        let mut fresh = BlendData { is_saved: false, version: (2, 70, 0),
            scenes: vec![Scene::default()], ..Default::default() };
        do_versions(&mut prefs, &mut fresh);
        assert!(!fresh.scenes[0].cycles.is_property_set("samples"));
    }
    #[test]
    fn square_samples_squared() {
        let mut scene = Scene { engine: "CYCLES".into(), ..Default::default() };
        scene.cycles.set("samples", PropValue::Int(16));
        scene.cycles.set("preview_samples", PropValue::Int(4));
        scene.cycles.custom.insert("use_square_samples".into(), PropValue::Bool(true));
        scene.view_layers.push(ViewLayer { samples: 8, ..Default::default() });
        let mut data = BlendData { is_saved: true, version: (3, 0, 0),
            scenes: vec![scene], ..Default::default() };
        do_versions(&mut Preferences::default(), &mut data);
        assert_eq!(data.scenes[0].cycles.get_int("samples", 0), 256);
        assert_eq!(data.scenes[0].view_layers[0].samples, 64);
    }
}
