//! Rust port of `intern/cycles/hydra/session.cpp`: default background /
//! surface shader setup, background-light scene update and AOV binding
//! synchronisation to Cycles passes.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/session.cpp";
pub const ORIGINAL_LINES: u32 = 182;
pub const STATUS: &str = "written-partial: Cycles Session/Scene/shader-graph objects are stand-ins recorded as descriptors";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassType { Combined, Depth, Normal, ObjectId, AovValue }
/// Hydra AOV name -> Cycles pass type; unknown names warn and are skipped.
pub fn aov_to_pass(name: &str) -> Option<PassType> {
    match name {
        "color" => Some(PassType::Combined),
        "depth" => Some(PassType::Depth),
        "normal" => Some(PassType::Normal),
        "primId" => Some(PassType::ObjectId),
        "instanceId" => Some(PassType::AovValue),
        _ => None,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassMode { Noisy, Denoised }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphDesc {
    pub nodes: Vec<String>,
    pub edges: Vec<(String, String)>,
}
/// Default background: white background node into Surface.
pub fn default_background_graph() -> GraphDesc {
    GraphDesc { nodes: vec!["background(color=1,1,1)".into()],
                edges: vec![("background.Background".into(), "output.Surface".into())] }
}
/// Default surface: object colour through diffuse, plus instanceId AOV.
pub fn default_surface_graph() -> GraphDesc {
    GraphDesc {
        nodes: vec!["object_info".into(), "diffuse_bsdf".into(),
                    "output_aov(instanceId)".into(), "attribute(instanceId)".into()],
        edges: vec![
            ("object_info.Color".into(), "diffuse_bsdf.Color".into()),
            ("diffuse_bsdf.BSDF".into(), "output.Surface".into()),
            ("attribute.Fac".into(), "output_aov.Value".into()),
        ],
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AovBinding { pub name: String, pub buffer: Option<String> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenePass { pub pass_type: PassType, pub mode: PassMode, pub name: String }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BackgroundState {
    pub shader: String,        // "default_background" or light shader name
    pub transparent: bool,
    pub default_color: [f32; 3],
    pub tag_updates: u32,
}

#[derive(Clone, Debug)]
pub struct HdCyclesSession {
    pub own_session: bool,
    pub keep_nodes: bool,
    pub stage_meters_per_unit: f64,
    pub aov_bindings: Vec<AovBinding>,
    pub display_aov_binding: Option<AovBinding>,
    pub passes: Vec<ScenePass>,
    pub background: BackgroundState,
    pub background_graph: GraphDesc,
    pub surface_graph: GraphDesc,
    pub warnings: Vec<String>,
    pub session_deleted: bool,
    pub scene_lock_depth: u32,
}
impl HdCyclesSession {
    pub fn from_existing(keep_nodes: bool) -> Self {
        Self::base(false, keep_nodes)
    }
    /// Owned session also builds the default background/surface graphs.
    pub fn owned() -> Self {
        let mut s = Self::base(true, false);
        s.background_graph = default_background_graph();
        s.surface_graph = default_surface_graph();
        s
    }
    fn base(own: bool, keep_nodes: bool) -> Self {
        Self { own_session: own, keep_nodes, stage_meters_per_unit: 0.01,
               aov_bindings: Vec::new(), display_aov_binding: None,
               passes: Vec::new(), background: BackgroundState::default(),
               background_graph: GraphDesc::default(),
               surface_graph: GraphDesc::default(), warnings: Vec::new(),
               session_deleted: false, scene_lock_depth: 0 }
    }
    pub fn destroy(&mut self) {
        if self.own_session { self.session_deleted = true; }
    }
    pub fn scene_lock(&mut self) { self.scene_lock_depth += 1; }
    pub fn scene_unlock(&mut self) {
        self.scene_lock_depth = self.scene_lock_depth.saturating_sub(1);
    }

    /// Background follows the presence of a background (dome) light: with
    /// one, its shader is used opaquely; without, the default background
    /// is transparent and grey only when the scene has no lights at all.
    pub fn update_scene(&mut self, light_manager_need_update: bool,
                        lights: &[(bool, Option<String>)]) {
        // lights: (is_background_light, shader name) for light objects only
        if !light_manager_need_update { return; }
        let background_light = lights.iter().find(|(bg, _)| *bg);
        let have_lights = !lights.is_empty();
        match background_light {
            None => {
                self.background.shader = "default_background".to_string();
                self.background.transparent = true;
                self.background.default_color =
                    if have_lights { [0.0; 3] } else { [0.5; 3] };
            }
            Some((_, shader)) => {
                self.background.shader =
                    shader.clone().unwrap_or_else(|| "background_light".to_string());
                self.background.transparent = false;
            }
        }
        self.background.tag_updates += 1;
    }

    /// Replace all scene passes with denoised passes for the bindings.
    pub fn sync_aov_bindings(&mut self, bindings: Vec<AovBinding>) {
        self.passes.clear();
        self.aov_bindings = bindings;
        for binding in &self.aov_bindings {
            match aov_to_pass(&binding.name) {
                Some(pass_type) => self.passes.push(ScenePass {
                    pass_type, mode: PassMode::Denoised, name: binding.name.clone(),
                }),
                None => self.warnings.push(format!("Unknown pass {}", binding.name)),
            }
        }
    }
    pub fn remove_aov_binding(&mut self, buffer: &str) {
        for binding in &mut self.aov_bindings {
            if binding.buffer.as_deref() == Some(buffer) {
                binding.buffer = None;
                break;
            }
        }
        if let Some(display) = &mut self.display_aov_binding {
            if display.buffer.as_deref() == Some(buffer) {
                display.buffer = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn background_rules() {
        let mut s = HdCyclesSession::owned();
        s.update_scene(true, &[]);
        assert!(s.background.transparent);
        assert_eq!(s.background.default_color, [0.5; 3]); // no lights: grey
        s.update_scene(true, &[(false, None)]);
        assert_eq!(s.background.default_color, [0.0; 3]); // lights exist: black
        s.update_scene(true, &[(true, Some("dome_shader".into()))]);
        assert_eq!(s.background.shader, "dome_shader");
        assert!(!s.background.transparent);
        let before = s.background.tag_updates;
        s.update_scene(false, &[]); // no light update: untouched
        assert_eq!(s.background.tag_updates, before);
    }
    #[test]
    fn aov_sync_and_removal() {
        let mut s = HdCyclesSession::from_existing(true);
        s.display_aov_binding = Some(AovBinding {
            name: "color".into(), buffer: Some("/color".into()) });
        s.sync_aov_bindings(vec![
            AovBinding { name: "color".into(), buffer: Some("/color".into()) },
            AovBinding { name: "instanceId".into(), buffer: Some("/id".into()) },
            AovBinding { name: "mystery".into(), buffer: None },
        ]);
        assert_eq!(s.passes.len(), 2);
        assert!(s.passes.iter().all(|p| p.mode == PassMode::Denoised));
        assert_eq!(s.warnings.len(), 1);
        s.remove_aov_binding("/color");
        assert!(s.aov_bindings[0].buffer.is_none());
        assert!(s.display_aov_binding.as_ref().unwrap().buffer.is_none());
        s.destroy();
        assert!(!s.session_deleted); // externally owned
    }
}
