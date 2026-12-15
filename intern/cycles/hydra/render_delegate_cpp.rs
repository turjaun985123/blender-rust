//! Rust port of `intern/cycles/hydra/render_delegate.cpp`: delegate
//! construction/device choice, prim factories, render settings, stats and
//! default AOV descriptors.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/render_delegate.cpp";
pub const ORIGINAL_LINES: u32 = 480;
pub const STATUS: &str = "written-partial: Hydra delegate/session/device enumeration and integrator node are stand-ins";

use std::collections::HashMap;

pub fn supported_rprim_types(openvdb: bool) -> Vec<&'static str> {
    let mut v = vec!["basisCurves", "mesh", "points"];
    if openvdb { v.push("volume"); }
    v
}
pub fn supported_sprim_types() -> Vec<&'static str> {
    vec!["camera", "material", "diskLight", "distantLight", "domeLight",
         "rectLight", "sphereLight"]
}
pub fn supported_bprim_types(openvdb: bool) -> Vec<&'static str> {
    let mut v = vec!["renderBuffer"];
    if openvdb { v.push("openvdbAsset"); }
    v
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: String, pub device_type: String, pub meets_driver_requirement: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionParams {
    pub threads: i32, pub background: bool, pub use_resolution_divider: bool,
    pub device_ids: Vec<String>, pub denoise_device_ids: Vec<String>,
}

/// Device selection: settings device, else CYCLES_DEVICE env, else CPU;
/// driver-ineligible devices are dropped, empty result falls back to CPU,
/// several devices combine into a multi-device.
pub fn get_session_params(settings: &HashMap<String, String>, env_device: Option<&str>,
                          available: &[DeviceInfo], cpu_devices: &[DeviceInfo])
                          -> SessionParams {
    let threads = settings.get("cycles:threads")
        .and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
    let mut device_type = settings.get("cycles:device").cloned()
        .or_else(|| env_device.filter(|s| !s.is_empty()).map(str::to_string))
        .unwrap_or_else(|| "CPU".to_string());
    device_type = device_type.to_ascii_uppercase();
    let devices: Vec<&DeviceInfo> = available.iter()
        .filter(|d| d.device_type.eq_ignore_ascii_case(&device_type)
            && d.meets_driver_requirement).collect();
    let device_ids: Vec<String> = if devices.is_empty() {
        cpu_devices.first().map(|d| vec![d.id.clone()]).unwrap_or_default()
    } else {
        devices.iter().map(|d| d.id.clone()).collect()
    };
    SessionParams { threads, background: false, use_resolution_divider: false,
                    denoise_device_ids: device_ids.clone(), device_ids }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue { Int(i64), Double(f64), String(String), Bool(bool), Empty }
impl SettingValue {
    pub fn as_int(&self, default: i64) -> i64 {
        match self { SettingValue::Int(v) => *v,
                     SettingValue::Double(v) => *v as i64, _ => default }
    }
    pub fn as_double(&self, default: f64) -> f64 {
        match self { SettingValue::Double(v) => *v,
                     SettingValue::Int(v) => *v as f64, _ => default }
    }
}

pub const MAX_SAMPLES: i64 = 1 << 24; // Integrator::MAX_SAMPLES stand-in bound

#[derive(Clone, Debug)]
pub struct HdCyclesDelegate {
    pub openvdb: bool,
    pub windows_display: bool,
    pub hgi_api: Option<String>,
    pub paused: bool,
    pub stage_meters_per_unit: f64,
    pub time_limit: f64,
    pub samples: i64,
    pub sample_subset_offset: i64,
    pub sample_subset_length: i64,
    pub use_sample_subset: bool,
    pub device_type: String,
    pub threads: i32,
    pub integrator_settings: HashMap<String, SettingValue>,
    pub integrator_sockets: Vec<(String, String, SettingValue)>, // name, ui, default
    pub settings_version: u32,
    pub scene_updates: u32,
    pub created: Vec<(String, String)>, // (kind, id)
    pub errors: Vec<String>,
}
impl Default for HdCyclesDelegate {
    fn default() -> Self {
        Self { openvdb: false, windows_display: false, hgi_api: None, paused: false,
               stage_meters_per_unit: 0.01, time_limit: 0.0, samples: 1024,
               sample_subset_offset: 0, sample_subset_length: 0,
               use_sample_subset: false, device_type: "CPU".into(), threads: 0,
               integrator_settings: HashMap::new(), integrator_sockets: Vec::new(),
               settings_version: 0, scene_updates: 0, created: Vec::new(),
               errors: Vec::new() }
    }
}
impl HdCyclesDelegate {
    /// Construction applies every setting except device/threads (those were
    /// consumed while building session params).
    pub fn new(settings: &[(String, SettingValue)]) -> Self {
        let mut d = Self::default();
        for (key, value) in settings {
            if key == "cycles:device" || key == "cycles:threads" { continue; }
            d.set_render_setting(key, value.clone());
        }
        d
    }
    pub fn set_drivers(&mut self, drivers: &[(String, Option<String>)]) {
        for (name, api) in drivers {
            if name == "renderDriver" {
                if let Some(api) = api { self.hgi_api = Some(api.clone()); break; }
            }
        }
    }
    pub fn is_display_supported(&self) -> bool {
        self.windows_display && self.hgi_api.as_deref() == Some("OpenGL")
    }
    pub fn get_resource_registry(&self) -> Option<()> { None }
    pub fn is_pause_supported(&self) -> bool { true }
    pub fn pause(&mut self) -> bool { self.paused = true; true }
    pub fn resume(&mut self) -> bool { self.paused = false; true }
    pub fn create_render_pass(&mut self, collection: &str) -> String {
        self.created.push(("renderPass".into(), collection.into()));
        "HdCyclesRenderPass".to_string()
    }
    pub fn create_instancer(&mut self, id: &str) -> String {
        self.created.push(("instancer".into(), id.into()));
        "HdCyclesInstancer".to_string()
    }
    pub fn create_rprim(&mut self, type_id: &str, id: &str) -> Option<&'static str> {
        let kind = match type_id {
            "mesh" => Some("HdCyclesMesh"),
            "basisCurves" => Some("HdCyclesCurves"),
            "points" => Some("HdCyclesPoints"),
            "volume" if self.openvdb => Some("HdCyclesVolume"),
            _ => None,
        };
        match kind {
            Some(k) => { self.created.push((type_id.into(), id.into())); Some(k) }
            None => { self.errors.push(format!("Unknown Rprim type {type_id}")); None }
        }
    }
    pub fn create_sprim(&mut self, type_id: &str, id: &str) -> Option<&'static str> {
        let kind = match type_id {
            "camera" => Some("HdCyclesCamera"),
            "material" => Some("HdCyclesMaterial"),
            "diskLight" | "distantLight" | "domeLight" | "rectLight"
            | "sphereLight" => Some("HdCyclesLight"),
            _ => None,
        };
        match kind {
            Some(k) => { self.created.push((type_id.into(), id.into())); Some(k) }
            None => { self.errors.push(format!("Unknown Sprim type {type_id}")); None }
        }
    }
    pub fn create_fallback_sprim(&mut self, type_id: &str) -> Option<&'static str> {
        self.create_sprim(type_id, "")
    }
    pub fn create_bprim(&mut self, type_id: &str, id: &str) -> Option<&'static str> {
        let kind = match type_id {
            "renderBuffer" => Some("HdCyclesRenderBuffer"),
            "openvdbAsset" if self.openvdb => Some("HdCyclesField"),
            _ => None,
        };
        match kind {
            Some(k) => { self.created.push((type_id.into(), id.into())); Some(k) }
            None => { self.errors.push(format!("Unknown Bprim type {type_id}")); None }
        }
    }
    pub fn create_fallback_bprim(&mut self, type_id: &str) -> Option<&'static str> {
        self.create_bprim(type_id, "")
    }
    pub fn destroy(&mut self, id: &str) {
        self.created.retain(|(_, i)| i != id);
    }
    pub fn commit_resources(&mut self) { self.scene_updates += 1; } // UpdateScene
    pub fn material_binding_purpose(&self) -> &'static str { "full" }
    pub fn material_render_contexts(&self) -> Vec<&'static str> { vec!["cycles"] }

    pub fn render_stats(&self, total_time: f64, render_time: f64,
                        fraction_done: f64, mem_peak: i64, mem_used: i64,
                        status: &str, substatus: &str)
                        -> Vec<(String, SettingValue)> {
        let annotation = if substatus.is_empty() { status.to_string() }
            else { format!("{status} | {substatus}") };
        vec![
            ("rendererName".into(), SettingValue::String("Cycles".into())),
            ("percentDone".into(), SettingValue::Int((fraction_done * 100.0).floor() as i64)),
            ("fractionDone".into(), SettingValue::Double(fraction_done)),
            ("loadClockTime".into(), SettingValue::Double(total_time - render_time)),
            ("peakMemory".into(), SettingValue::Int(mem_peak)),
            ("totalClockTime".into(), SettingValue::Double(total_time)),
            ("totalMemory".into(), SettingValue::Int(mem_used)),
            ("renderProgressAnnotation".into(), SettingValue::String(annotation)),
        ]
    }

    /// (format, multi-sampled, clear value description)
    pub fn default_aov_descriptor(&self, name: &str)
                                  -> Option<(&'static str, bool, SettingValue)> {
        match name {
            "color" => Some((if self.is_display_supported() {
                                 "Float16Vec4" } else { "Float32Vec4" },
                             false, SettingValue::Double(0.0))),
            "depth" => Some(("Float32", false, SettingValue::Double(1.0))),
            "normal" => Some(("Float32Vec3", false, SettingValue::Double(0.0))),
            "primId" | "instanceId" | "elementId" =>
                Some(("Int32", false, SettingValue::Int(-1))),
            _ => None,
        }
    }

    pub fn render_setting_descriptors(&self)
        -> Vec<(String, String, SettingValue)> {
        let mut out = vec![
            ("Time Limit".to_string(), "cycles:time_limit".to_string(),
             SettingValue::Double(0.0)),
            ("Sample Count".to_string(), "cycles:samples".to_string(),
             SettingValue::Int(1024)),
            ("Sample Offset".to_string(), "cycles:sample_offset".to_string(),
             SettingValue::Int(0)),
        ];
        for (name, ui, default) in &self.integrator_sockets {
            out.push((ui.clone(), format!("cycles:integrator:{name}"), default.clone()));
        }
        out
    }

    pub fn set_render_setting(&mut self, key: &str, value: SettingValue) {
        match key {
            "stageMetersPerUnit" => {
                self.stage_meters_per_unit =
                    value.as_double(self.stage_meters_per_unit);
            }
            "cycles:time_limit" => {
                self.time_limit = value.as_double(self.time_limit);
            }
            "cycles:samples" => {
                self.samples = value.as_int(self.samples).clamp(1, MAX_SAMPLES);
            }
            "cycles:sample_offset" => {
                self.sample_subset_offset =
                    value.as_int(self.sample_subset_offset);
                self.sample_subset_length = MAX_SAMPLES;
                self.use_sample_subset = self.sample_subset_offset > 0;
                self.settings_version += 1;
            }
            _ => {
                if let Some(socket) = key.strip_prefix("cycles:integrator:") {
                    if self.integrator_sockets.iter().any(|(n, _, _)| n == socket) {
                        self.integrator_settings.insert(socket.to_string(), value);
                        self.settings_version += 1;
                    }
                }
            }
        }
    }
    pub fn get_render_setting(&self, key: &str) -> SettingValue {
        match key {
            "stageMetersPerUnit" => SettingValue::Double(self.stage_meters_per_unit),
            "cycles:device" => SettingValue::String(self.device_type.clone()),
            "cycles:threads" => SettingValue::Int(self.threads as i64),
            "cycles:time_limit" => SettingValue::Double(self.time_limit),
            "cycles:samples" => SettingValue::Int(self.samples),
            "cycles:sample_offset" => SettingValue::Int(
                if self.use_sample_subset { self.sample_subset_offset } else { 0 }),
            _ => match key.strip_prefix("cycles:integrator:") {
                Some(socket) => self.integrator_settings.get(socket).cloned()
                    .or_else(|| self.integrator_sockets.iter()
                        .find(|(n, _, _)| n == socket).map(|(_, _, d)| d.clone()))
                    .unwrap_or(SettingValue::Empty),
                None => SettingValue::Empty,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn device_choice_and_fallback() {
        let avail = vec![
            DeviceInfo { id: "cuda0".into(), device_type: "CUDA".into(),
                         meets_driver_requirement: false },
            DeviceInfo { id: "cuda1".into(), device_type: "CUDA".into(),
                         meets_driver_requirement: true },
        ];
        let cpu = vec![DeviceInfo { id: "cpu".into(), device_type: "CPU".into(),
                                    meets_driver_requirement: true }];
        let mut settings = HashMap::new();
        settings.insert("cycles:device".to_string(), "cuda".to_string());
        settings.insert("cycles:threads".to_string(), "4".to_string());
        let p = get_session_params(&settings, None, &avail, &cpu);
        assert_eq!(p.device_ids, ["cuda1"]); // ineligible dropped
        assert_eq!(p.denoise_device_ids, p.device_ids);
        assert_eq!(p.threads, 4);
        let p = get_session_params(&HashMap::new(), Some("OPTIX"), &avail, &cpu);
        assert_eq!(p.device_ids, ["cpu"]); // no OPTIX device: CPU fallback
    }
    #[test]
    fn factories_settings_and_aovs() {
        let mut d = HdCyclesDelegate::new(&[
            ("cycles:samples".into(), SettingValue::Int(0)),
            ("cycles:device".into(), SettingValue::String("CUDA".into())),
        ]);
        assert_eq!(d.samples, 1); // clamped
        assert_eq!(d.create_rprim("mesh", "/m"), Some("HdCyclesMesh"));
        assert_eq!(d.create_rprim("volume", "/v"), None); // no OpenVDB
        assert_eq!(d.create_sprim("domeLight", "/l"), Some("HdCyclesLight"));
        assert_eq!(d.create_bprim("renderBuffer", "/b"),
                   Some("HdCyclesRenderBuffer"));
        assert_eq!(d.default_aov_descriptor("depth").unwrap().0, "Float32");
        assert_eq!(d.default_aov_descriptor("primId").unwrap().2,
                   SettingValue::Int(-1));
        d.integrator_sockets.push(("max_bounce".into(), "Max Bounce".into(),
                                   SettingValue::Int(12)));
        d.set_render_setting("cycles:integrator:max_bounce", SettingValue::Int(4));
        assert_eq!(d.get_render_setting("cycles:integrator:max_bounce"),
                   SettingValue::Int(4));
        assert_eq!(d.settings_version, 1);
        d.set_render_setting("cycles:sample_offset", SettingValue::Int(8));
        assert!(d.use_sample_subset);
        assert_eq!(d.get_render_setting("cycles:sample_offset"), SettingValue::Int(8));
    }
}
