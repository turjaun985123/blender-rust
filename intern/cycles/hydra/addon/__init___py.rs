//! Rust port of `intern/cycles/hydra/addon/__init__.py`: the developer
//! add-on registering the Hydra Cycles render engine in Blender —
//! plugin discovery, render settings, passes, and sharing the regular
//! Cycles panels. Blender API objects are descriptors.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/addon/__init__.py";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";

/// Add-on metadata (bl_info), as descriptors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlInfo {
    pub name: &'static str,
    pub author: &'static str,
    pub version: (u32, u32, u32),
    pub blender: (u32, u32, u32),
    pub description: &'static str,
    pub support: &'static str,
    pub category: &'static str,
}

pub const BL_INFO: BlInfo = BlInfo {
    name: "Hydra Cycles render engine",
    author: "Blender Foundation",
    version: (0, 1, 0),
    blender: (5, 0, 0),
    description: "Cycles path tracing renderer using the Hydra render delegate",
    support: "OFFICIAL",
    category: "Render",
};

/// Engine class attributes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineInfo {
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_use_preview: bool,
    pub bl_use_gpu_context: bool,
    pub bl_use_materialx: bool,
    pub bl_delegate_id: &'static str,
}

pub const ENGINE: EngineInfo = EngineInfo {
    bl_idname: "HYDRA_CYCLES",
    bl_label: "Hydra Cycles",
    bl_use_preview: false,
    bl_use_gpu_context: false,
    bl_use_materialx: false,
    bl_delegate_id: "HdCyclesPlugin",
};

/// Plugin directory relative to the add-on file: ../cycles/hydra,
/// normalised. Returns the joined path with `.`/`..` resolved textually.
pub fn plugin_dir(addon_dir: &str) -> String {
    let joined = format!("{}/../cycles/hydra", addon_dir.trim_end_matches('/'));
    normalise_path(&joined)
}

fn normalise_path(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("/{}", joined)
    } else {
        joined
    }
}

/// Registration outcome: plugin found and registered, or the warning
/// path when plugInfo.json is missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegisterOutcome {
    Registered { plugin_dir: String },
    PluginInfoMissing { plugin_dir: String },
}

pub fn engine_register(addon_dir: &str, plug_info_exists: bool) -> RegisterOutcome {
    let dir = plugin_dir(addon_dir);
    if plug_info_exists {
        RegisterOutcome::Registered { plugin_dir: dir }
    } else {
        RegisterOutcome::PluginInfoMissing { plugin_dir: dir }
    }
}

/// Scene Cycles settings the engine reads (None = add-on disabled).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CyclesSceneSettings {
    pub samples: u32,
    pub preview_samples: u32,
}

pub const DEFAULT_SAMPLES: u32 = 1024;

/// Render settings handed to the delegate: sample count always, AOV
/// tokens for final renders only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderSettings {
    pub samples: u32,
    pub aov_combined: Option<&'static str>,
    pub aov_depth: Option<&'static str>,
}

pub fn get_render_settings(
    scene: Option<CyclesSceneSettings>,
    engine_type: &str,
) -> RenderSettings {
    let samples = match scene {
        None => DEFAULT_SAMPLES,
        Some(s) if engine_type == "VIEWPORT" => s.preview_samples,
        Some(s) => s.samples,
    };
    let (combined, depth) = if engine_type != "VIEWPORT" {
        (Some("color"), Some("depth"))
    } else {
        (None, None)
    };
    RenderSettings { samples, aov_combined: combined, aov_depth: depth }
}

/// One registered render pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderPass {
    pub name: &'static str,
    pub channels: u32,
    pub channel_id: &'static str,
    pub pass_type: &'static str,
}

pub fn update_render_passes(use_pass_combined: bool, use_pass_z: bool) -> Vec<RenderPass> {
    let mut passes = Vec::new();
    if use_pass_combined {
        passes.push(RenderPass {
            name: "Combined",
            channels: 4,
            channel_id: "RGBA",
            pass_type: "COLOR",
        });
    }
    if use_pass_z {
        passes.push(RenderPass {
            name: "Depth",
            channels: 1,
            channel_id: "Z",
            pass_type: "VALUE",
        });
    }
    passes
}

/// Panel descriptor: name plus compatible engines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Panel {
    pub name: String,
    pub compat_engines: Vec<String>,
    pub children: Vec<Panel>,
}

/// All panel subclasses recursively (depth-first, parents first).
pub fn all_panel_subclasses<'a>(panels: &'a [Panel], out: &mut Vec<&'a Panel>) {
    for panel in panels {
        out.push(panel);
        all_panel_subclasses(&panel.children, out);
    }
}

/// Panels shared with regular Cycles: those listing CYCLES as a
/// compatible engine.
pub fn shared_panels(panels: &[Panel]) -> Vec<String> {
    let mut all = Vec::new();
    all_panel_subclasses(panels, &mut all);
    all.iter()
        .filter(|p| p.compat_engines.iter().any(|e| e == "CYCLES"))
        .map(|p| p.name.clone())
        .collect()
}

/// Add/remove the Hydra engine id from shared panels' compat sets.
pub fn set_panel_compat(panels: &mut [Panel], add: bool) {
    fn visit(panel: &mut Panel, add: bool) {
        if panel.compat_engines.iter().any(|e| e == "CYCLES") {
            if add {
                if !panel.compat_engines.iter().any(|e| e == ENGINE.bl_idname) {
                    panel.compat_engines.push(ENGINE.bl_idname.to_string());
                }
            } else {
                panel.compat_engines.retain(|e| e != ENGINE.bl_idname);
            }
        }
        for child in &mut panel.children {
            visit(child, add);
        }
    }
    for panel in panels {
        visit(panel, add);
    }
}

/// Module register/unregister bookkeeping.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AddonState {
    pub engine_registered: bool,
}

impl AddonState {
    pub fn register(&mut self, panels: &mut [Panel]) {
        self.engine_registered = true;
        set_panel_compat(panels, true);
    }
    pub fn unregister(&mut self, panels: &mut [Panel]) {
        set_panel_compat(panels, false);
        self.engine_registered = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn panels() -> Vec<Panel> {
        vec![
            Panel {
                name: "CyclesRender".into(),
                compat_engines: vec!["CYCLES".into()],
                children: vec![Panel {
                    name: "CyclesSampling".into(),
                    compat_engines: vec!["CYCLES".into()],
                    children: vec![],
                }],
            },
            Panel {
                name: "EeveeRender".into(),
                compat_engines: vec!["BLENDER_EEVEE".into()],
                children: vec![],
            },
        ]
    }
    #[test]
    fn plugin_discovery() {
        assert_eq!(plugin_dir("/blender/addons/hydra_cycles"), "/blender/addons/cycles/hydra");
        match engine_register("/a/b", false) {
            RegisterOutcome::PluginInfoMissing { .. } => {}
            other => panic!("expected missing, got {:?}", other),
        }
    }
    #[test]
    fn settings_and_passes() {
        let scene = Some(CyclesSceneSettings { samples: 128, preview_samples: 32 });
        assert_eq!(get_render_settings(scene, "VIEWPORT").samples, 32);
        let final_settings = get_render_settings(scene, "FINAL");
        assert_eq!(final_settings.samples, 128);
        assert_eq!(final_settings.aov_combined, Some("color"));
        assert_eq!(get_render_settings(None, "FINAL").samples, DEFAULT_SAMPLES);
        assert_eq!(update_render_passes(true, true).len(), 2);
        assert_eq!(update_render_passes(false, true)[0].name, "Depth");
    }
    #[test]
    fn panel_sharing() {
        let mut p = panels();
        assert_eq!(shared_panels(&p), vec!["CyclesRender", "CyclesSampling"]);
        let mut state = AddonState::default();
        state.register(&mut p);
        assert!(p[0].compat_engines.iter().any(|e| e == "HYDRA_CYCLES"));
        assert!(!p[1].compat_engines.iter().any(|e| e == "HYDRA_CYCLES"));
        state.unregister(&mut p);
        assert!(!p[0].compat_engines.iter().any(|e| e == "HYDRA_CYCLES"));
        assert!(!state.engine_registered);
    }
}
