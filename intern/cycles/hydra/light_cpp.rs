//! Rust port of `intern/cycles/hydra/light.cpp`: translating Hydra light
//! prims (dome/distant/disk/rect/sphere) into Cycles lights, including the
//! strength conversion and the generated shader graph description.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/light.cpp";
pub const ORIGINAL_LINES: u32 = 410;
pub const STATUS: &str = "written-partial: HdSceneDelegate/light schema reads, scene nodes and shader graph objects are stand-ins (graph recorded as node/edge descriptors)";

use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKind { Dome, Distant, Disk, Rect, Sphere, Unknown }
impl LightKind {
    pub fn from_token(token: &str) -> Self {
        match token {
            "domeLight" => Self::Dome, "distantLight" => Self::Distant,
            "diskLight" => Self::Disk, "rectLight" => Self::Rect,
            "sphereLight" => Self::Sphere, _ => Self::Unknown,
        }
    }
    /// Cycles light class created for this prim type.
    pub fn cycles_class(&self) -> &'static str {
        match self {
            Self::Dome => "BackgroundLight", Self::Distant => "SunLight",
            Self::Disk | Self::Rect => "AreaLight",
            // Sphere starts as SpotLight; type flips point/spot later.
            Self::Sphere => "SpotLight", Self::Unknown => "",
        }
    }
    pub fn ellipse(&self) -> Option<bool> {
        match self { Self::Disk => Some(true), Self::Rect => Some(false), _ => None }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirtyBits(pub u32);
impl DirtyBits {
    pub const CLEAN: Self = Self(0);
    pub const TRANSFORM: Self = Self(1);
    pub const PARAMS: Self = Self(2);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
pub fn initial_dirty_bits_mask() -> DirtyBits {
    DirtyBits(DirtyBits::TRANSFORM.0 | DirtyBits::PARAMS.0)
}

/// Light parameters as read from the schema, with upstream defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct LightParams {
    pub color: [f32; 3],
    pub exposure: f32,
    pub intensity: f32,
    pub normalize: bool,
    pub visible_in_primary_ray: Option<bool>,
    pub shadow_enable: Option<bool>,
    pub angle_degrees: Option<f32>,       // distant
    pub radius: Option<f32>,              // disk / sphere
    pub width: Option<f32>,               // rect
    pub height: Option<f32>,              // rect
    pub treat_as_point: bool,             // sphere
    pub shaping_cone_angle: Option<f32>,  // sphere -> spot
    pub shaping_cone_softness: Option<f32>,
    pub visible: bool,
    pub falloff: Option<String>,
    pub enable_color_temperature: bool,
    pub color_temperature: Option<f32>,
    pub ies_file: Option<String>,
    pub texture_file: Option<String>,
}
impl Default for LightParams {
    fn default() -> Self {
        Self { color: [1.0; 3], exposure: 0.0, intensity: 1.0, normalize: false,
               visible_in_primary_ray: None, shadow_enable: None, angle_degrees: None,
               radius: None, width: None, height: None, treat_as_point: false,
               shaping_cone_angle: None, shaping_cone_softness: None, visible: true,
               falloff: None, enable_color_temperature: false, color_temperature: None,
               ies_file: None, texture_file: None }
    }
}

/// Strength conversion: colour * 2^exposure * intensity, then a type factor
/// (x4 distant to roughly match Karma, x pi elsewhere: intensity to flux).
pub fn compute_strength(kind: LightKind, p: &LightParams) -> [f32; 3] {
    if !p.visible { return [0.0; 3]; }
    let factor = p.exposure.exp2() * p.intensity
        * if kind == LightKind::Distant { 4.0 } else { PI };
    [p.color[0] * factor, p.color[1] * factor, p.color[2] * factor]
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderGraphDesc {
    pub nodes: Vec<String>,
    pub edges: Vec<(String, String)>, // "node.output" -> "node.input"
    pub spatial_varying: bool,
}
impl ShaderGraphDesc {
    fn node(&mut self, name: &str) { self.nodes.push(name.to_string()); }
    fn connect(&mut self, from: &str, to: &str) {
        self.edges.push((from.to_string(), to.to_string()));
    }
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesLight {
    pub id: String,
    pub kind: LightKind,
    pub initialized: bool,
    pub strength: [f32; 3],
    pub normalize: bool,
    pub cast_shadow: bool,
    pub enabled: bool,
    pub camera_visible: bool,
    pub use_mis: bool,
    pub sun_angle_rad: f32,
    pub size_u: f32,
    pub size_v: f32,
    pub radius: f32,
    pub spot_angle_rad: f32,
    pub spot_smooth: f32,
    pub is_spot: bool,
    pub transform_modified: bool,
    pub graph: ShaderGraphDesc,
    pub deleted: bool,
}
impl Default for LightKind { fn default() -> Self { LightKind::Unknown } }

impl HdCyclesLight {
    pub fn new(id: impl Into<String>, light_type: &str) -> Self {
        Self { id: id.into(), kind: LightKind::from_token(light_type),
               cast_shadow: true, enabled: true, ..Default::default() }
    }
    fn initialize(&mut self) {
        if self.initialized { return; }
        self.initialized = true;
        self.use_mis = true;
        // Lights are hidden from camera rays unless asked otherwise.
        self.camera_visible = false;
        self.populate_shader_graph(&LightParams::default());
    }

    pub fn sync(&mut self, bits: DirtyBits, params: &LightParams) {
        if bits == DirtyBits::CLEAN { return; }
        self.initialize();
        if bits.contains(DirtyBits::TRANSFORM) { self.transform_modified = true; }
        if bits.contains(DirtyBits::PARAMS) {
            self.normalize = params.normalize;
            if let Some(v) = params.visible_in_primary_ray { self.camera_visible = v; }
            if let Some(v) = params.shadow_enable { self.cast_shadow = v; }
            match self.kind {
                LightKind::Distant => {
                    if let Some(a) = params.angle_degrees {
                        self.sun_angle_rad = a.to_radians();
                    }
                }
                LightKind::Disk => {
                    if let Some(r) = params.radius {
                        self.size_u = r * 2.0; self.size_v = r * 2.0;
                    }
                }
                LightKind::Rect => {
                    if let Some(w) = params.width { self.size_u = w; }
                    if let Some(h) = params.height { self.size_v = h; }
                }
                LightKind::Sphere => {
                    if params.treat_as_point { self.radius = 0.0; }
                    else if let Some(r) = params.radius { self.radius = r; }
                    let mut shaping = false;
                    if let Some(a) = params.shaping_cone_angle {
                        self.spot_angle_rad = a.to_radians() * 2.0; shaping = true;
                    }
                    if let Some(s) = params.shaping_cone_softness {
                        self.spot_smooth = s; shaping = true;
                    }
                    self.is_spot = shaping;
                }
                _ => {}
            }
            self.strength = compute_strength(self.kind, params);
            self.enabled = params.visible;
            self.populate_shader_graph(params);
        } else if self.transform_modified
            && (self.kind == LightKind::Dome || self.graph.spatial_varying) {
            // Transform may be baked into the graph (dome / IES / texture).
            self.populate_shader_graph(params);
        }
    }

    /// Build the light shader graph descriptor following the original
    /// node choices: background for dome, falloff node when authored,
    /// emission otherwise; blackbody / IES / texture layered on top.
    pub fn populate_shader_graph(&mut self, p: &LightParams) {
        let mut g = ShaderGraphDesc::default();
        let output_node: &str;
        let mut has_color_temperature = false;
        if self.kind == LightKind::Dome {
            g.node("background"); // strength baked into its colour
            g.connect("background.Background", "output.Surface");
            output_node = "background";
        } else if matches!(p.falloff.as_deref(), Some("Constant" | "Linear" | "Quadratic")) {
            g.node("light_falloff");
            let socket = p.falloff.as_deref().unwrap();
            g.connect(&format!("light_falloff.{socket}"), "output.Surface");
            output_node = "light_falloff";
        } else {
            g.node("emission");
            g.connect("emission.Emission", "output.Surface");
            output_node = "emission";
        }
        if p.enable_color_temperature {
            if let Some(_temp) = p.color_temperature {
                g.node("blackbody");
                if self.kind == LightKind::Dome {
                    g.node("vector_math_multiply");
                    g.connect("blackbody.Color", "vector_math_multiply.Vector1");
                    g.connect("vector_math_multiply.Vector",
                              &format!("{output_node}.Color"));
                } else {
                    g.connect("blackbody.Color", &format!("{output_node}.Color"));
                }
                has_color_temperature = true;
            }
        }
        if let Some(ies) = &p.ies_file {
            if !ies.is_empty() {
                g.node("texture_coordinate"); // object transform, use_transform
                g.node("ies_light");
                g.connect("texture_coordinate.Normal", "ies_light.Vector");
                g.connect("ies_light.Fac", &format!("{output_node}.Strength"));
                g.spatial_varying = true;
            }
        }
        if let Some(tex) = &p.texture_file {
            if !tex.is_empty() {
                if self.kind == LightKind::Dome {
                    g.node("texture_coordinate"); // translation removed
                    g.node("environment_texture");
                    g.connect("texture_coordinate.Object", "environment_texture.Vector");
                    g.spatial_varying = true;
                } else {
                    g.node("geometry");
                    g.node("image_texture");
                    g.connect("geometry.Parametric", "image_texture.Vector");
                }
                let tex_node = if self.kind == LightKind::Dome {
                    "environment_texture" } else { "image_texture" };
                if has_color_temperature || self.kind == LightKind::Dome {
                    g.node("vector_math_multiply");
                    g.connect(&format!("{tex_node}.Color"), "vector_math_multiply.Vector1");
                    g.connect("vector_math_multiply.Vector",
                              &format!("{output_node}.Color"));
                } else {
                    g.connect(&format!("{tex_node}.Color"), &format!("{output_node}.Color"));
                }
            }
        }
        self.graph = g;
    }

    pub fn finalize(&mut self, keep_nodes: bool) {
        if !self.initialized { return; }
        if !keep_nodes { self.deleted = true; } // object before light upstream
        self.initialized = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strength_factors() {
        let p = LightParams::default();
        assert_eq!(compute_strength(LightKind::Distant, &p), [4.0; 3]);
        let s = compute_strength(LightKind::Rect, &p);
        assert!((s[0] - PI).abs() < 1e-6);
        let hidden = LightParams { visible: false, ..Default::default() };
        assert_eq!(compute_strength(LightKind::Rect, &hidden), [0.0; 3]);
    }
    #[test]
    fn sphere_shaping_makes_spot_and_dome_graph() {
        let mut l = HdCyclesLight::new("/l", "sphereLight");
        let p = LightParams { shaping_cone_angle: Some(30.0), radius: Some(0.5),
                              ..Default::default() };
        l.sync(initial_dirty_bits_mask(), &p);
        assert!(l.is_spot && (l.spot_angle_rad - 60f32.to_radians()).abs() < 1e-6);
        let mut dome = HdCyclesLight::new("/d", "domeLight");
        let p = LightParams { texture_file: Some("env.exr".into()), ..Default::default() };
        dome.sync(initial_dirty_bits_mask(), &p);
        assert!(dome.graph.spatial_varying);
        assert!(dome.graph.nodes.iter().any(|n| n == "environment_texture"));
    }
}
