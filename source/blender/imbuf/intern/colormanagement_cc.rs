//! Rust equivalent of upstream `source/blender/imbuf/intern/colormanagement.cc` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/colormanagement.cc";
pub const ORIGINAL_LINES: u32 = 4322;
pub const STATUS: &str = "written-partial: OCIO config parsing/processor, GPU GLSL draw, ICC profile generation and Main working-space conversion behind OcioProcessorProvider trait; config/display/view/look tables, role resolution, validation, matrices, CICP, blackbody/wavelength implemented";

//! Color management implementation: config tables (colorspaces, displays,
//! views, looks), role resolution, settings validation, transform
//! processors, CICP/interop mapping, working-space handling, filepath
//! rules, whitepoint, blackbody and wavelength color tables.

pub const BCM_CONFIG_FILE: &str = "config.ocio";
pub const MAX_COLORSPACE_NAME: usize = 64;
pub const DISPLAY_BUFFER_CHANNELS: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ColorManagedFileOutput { #[default] Image, Video }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum ColorManagedConfigSource {
    EnvBlenderOcio = 0, EnvOcio = 1, Project = 2,
    #[default] Blender = 3, Fallback = 4,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum ColorManagedDisplaySpace {
    #[default] Draw = 0, ImageOutput = 1, VideoOutput = 2,
    ColorInspection = 3, Scope = 4,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorManagedColorspaceSettings { pub name: String, pub interop_id: String }
#[derive(Clone, Debug, PartialEq)]
pub struct ColorManagedViewSettings {
    pub flag: i32, pub look: String, pub view_transform: String,
    pub exposure: f32, pub gamma: f32, pub temperature: f32, pub tint: f32,
}
impl Default for ColorManagedViewSettings {
    fn default() -> Self {
        Self { flag: 0, look: String::new(), view_transform: String::new(),
            exposure: 0.0, gamma: 0.0, temperature: 0.0, tint: 0.0 }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorManagedDisplaySettings {
    pub display_device: String, pub emulation: i8,
}

// ---- Config tables ---------------------------------------------------------
#[derive(Clone, Debug, Default)]
pub struct ColorSpace {
    pub name: String,
    pub family: String,
    pub description: String,
    pub interop_id: String,
    pub is_data: bool,
    pub is_scene_linear: bool,
    pub is_srgb: bool,
    /// Role names this space fills (e.g. "scene_linear").
    pub roles: Vec<String>,
    /// Filepath patterns (glob-ish suffixes) selecting this space.
    pub filepath_patterns: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct View {
    pub name: String,
    pub view_transform: String,
    pub looks: Vec<String>,
    pub max_nits: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Display {
    pub name: String,
    pub views: Vec<View>,
    pub is_hdr: bool,
    pub is_wide_gamut: bool,
    pub colorspace: String,
}
#[derive(Clone, Debug, Default)]
pub struct Look {
    pub name: String,
    /// View names this look is compatible with (empty = all).
    pub compatible_views: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ColorManagedConfig {
    pub colorspaces: Vec<ColorSpace>,
    pub displays: Vec<Display>,
    pub looks: Vec<Look>,
    pub default_display: String,
    pub default_view: String,
    pub default_look: String,
    pub working_space: String,
    pub config_path: String,
    pub config_source: ColorManagedConfigSource,
}
impl ColorManagedConfig {
    pub fn color_space(&self, name_or_role: &str) -> Option<&ColorSpace> {
        self.colorspaces.iter().find(|cs| cs.name == name_or_role)
            .or_else(|| self.colorspaces.iter()
                .find(|cs| cs.roles.iter().any(|r| r == name_or_role)))
    }
    pub fn color_space_by_interop_id(&self, interop_id: &str) -> Option<&ColorSpace> {
        if interop_id.is_empty() { return None; }
        self.colorspaces.iter().find(|cs| cs.interop_id == interop_id)
    }
    pub fn display(&self, name: &str) -> Option<&Display> {
        self.displays.iter().find(|d| d.name == name)
    }
    pub fn all_view_names(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for d in &self.displays {
            for v in &d.views {
                if !names.contains(&v.name) { names.push(v.name.clone()); }
            }
        }
        names
    }
    /// Validation mirroring config load checks: required roles resolvable,
    /// at least one display/look, every display has views.
    pub fn validate(&self) -> bool {
        let mut ok = true;
        for role in ["data", "scene_linear", "color_picking", "texture_paint"] {
            ok &= self.color_space(role).is_some();
        }
        // Roles with backups.
        ok &= self.color_space("default_sequencer").is_some()
            || self.color_space("scene_linear").is_some();
        ok &= self.color_space("default_byte").is_some()
            || self.color_space("texture_paint").is_some();
        ok &= self.color_space("default_float").is_some()
            || self.color_space("scene_linear").is_some();
        if self.displays.is_empty() { ok = false; }
        if self.looks.is_empty() { ok = false; }
        for d in &self.displays {
            if d.views.is_empty() { ok = false; }
        }
        ok
    }
    /// Built-in fallback config (sRGB display, AgX/Standard/Raw views).
    pub fn fallback() -> Self {
        let cs = |name: &str, interop: &str, roles: &[&str],
                  is_data: bool, is_linear: bool, is_srgb: bool| ColorSpace {
            name: name.to_owned(), family: String::new(),
            description: String::new(), interop_id: interop.to_owned(),
            is_data, is_scene_linear: is_linear, is_srgb,
            roles: roles.iter().map(|s| s.to_string()).collect(),
            filepath_patterns: Vec::new(),
        };
        Self {
            colorspaces: vec![
                cs("Linear Rec.709", "lin_rec709_scene",
                   &["scene_linear", "default_float", "default_sequencer"],
                   false, true, false),
                cs("sRGB", "srgb_rec709_display",
                   &["default_byte", "texture_paint", "color_picking"],
                   false, false, true),
                cs("Non-Color", "", &["data"], true, false, false),
                cs("Raw", "", &[], true, false, false),
                cs("ACEScg", "lin_ap1_scene", &["aces_interchange"],
                   false, false, false),
            ],
            displays: vec![Display {
                name: "sRGB".to_owned(), is_hdr: false, is_wide_gamut: false,
                colorspace: "sRGB".to_owned(),
                views: vec![
                    View { name: "AgX".into(), view_transform: "AgX".into(),
                           looks: vec!["None".into()], max_nits: 0 },
                    View { name: "Standard".into(), view_transform: "Standard".into(),
                           looks: vec!["None".into()], max_nits: 0 },
                    View { name: "Raw".into(), view_transform: "Raw".into(),
                           looks: vec!["None".into()], max_nits: 0 },
                ],
            }],
            looks: vec![Look { name: "None".into(), compatible_views: Vec::new() }],
            default_display: "sRGB".into(),
            default_view: "AgX".into(),
            default_look: "None".into(),
            working_space: "Linear Rec.709".into(),
            config_path: String::new(),
            config_source: ColorManagedConfigSource::Fallback,
        }
    }
}

// ---- Roles -----------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum ColorRole {
    Data = 0, SceneLinear = 1, ColorPicking = 2, TexturePainting = 3,
    DefaultSequencer = 4, DefaultFloat = 5, DefaultByte = 6,
    AcesInterchange = 7,
}
impl ColorRole {
    pub fn ocio_name(self) -> &'static str {
        match self {
            Self::Data => "data", Self::SceneLinear => "scene_linear",
            Self::ColorPicking => "color_picking",
            Self::TexturePainting => "texture_paint",
            Self::DefaultSequencer => "default_sequencer",
            Self::DefaultFloat => "default_float",
            Self::DefaultByte => "default_byte",
            Self::AcesInterchange => "aces_interchange",
        }
    }
    pub fn backup(self) -> Option<Self> {
        match self {
            Self::DefaultSequencer | Self::DefaultFloat => Some(Self::SceneLinear),
            Self::DefaultByte => Some(Self::TexturePainting),
            _ => None,
        }
    }
}
/// Role -> colorspace name with backup/default resolution.
pub fn role_colorspace_name(config: &ColorManagedConfig, role: ColorRole)
        -> Option<String> {
    if let Some(cs) = config.color_space(role.ocio_name()) {
        return Some(cs.name.clone());
    }
    if let Some(backup) = role.backup() {
        if let Some(cs) = config.color_space(backup.ocio_name()) {
            return Some(cs.name.clone());
        }
    }
    config.color_space("default").map(|cs| cs.name.clone())
}
pub fn srgb_colorspace_name(config: &ColorManagedConfig) -> Option<String> {
    config.colorspaces.iter().find(|cs| cs.is_srgb).map(|cs| cs.name.clone())
}

// ---- Matrices --------------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3(pub [[f32; 3]; 3]); // column-major
impl Mat3 {
    pub const IDENTITY: Self = Self([[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]);
    pub fn apply(&self, v: [f32; 3]) -> [f32; 3] {
        let c = &self.0;
        [c[0][0]*v[0] + c[1][0]*v[1] + c[2][0]*v[2],
         c[0][1]*v[0] + c[1][1]*v[1] + c[2][1]*v[2],
         c[0][2]*v[0] + c[1][2]*v[1] + c[2][2]*v[2]]
    }
    pub fn mul(&self, o: &Mat3) -> Mat3 {
        let mut cols = [[0.0f32; 3]; 3];
        for (i, col) in cols.iter_mut().enumerate() { *col = self.apply(o.0[i]); }
        Mat3(cols)
    }
    pub fn invert(&self) -> Mat3 {
        let c = &self.0;
        let (a,b,cc) = (c[0][0], c[1][0], c[2][0]);
        let (d,e,f) = (c[0][1], c[1][1], c[2][1]);
        let (g,h,i) = (c[0][2], c[1][2], c[2][2]);
        let det = a*(e*i - f*h) - b*(d*i - f*g) + cc*(d*h - e*g);
        if det == 0.0 { return Mat3::IDENTITY; }
        let inv = 1.0 / det;
        let rows = [
            [(e*i - f*h)*inv, (cc*h - b*i)*inv, (b*f - cc*e)*inv],
            [(f*g - d*i)*inv, (a*i - cc*g)*inv, (cc*d - a*f)*inv],
            [(d*h - e*g)*inv, (b*g - a*h)*inv, (a*e - b*d)*inv],
        ];
        Mat3([[rows[0][0], rows[1][0], rows[2][0]],
              [rows[0][1], rows[1][1], rows[2][1]],
              [rows[0][2], rows[1][2], rows[2][2]]])
    }
    pub fn is_identity(&self, eps: f32) -> bool {
        self.0.iter().enumerate().all(|(i, col)| col.iter().enumerate()
            .all(|(j, v)| (v - if i == j { 1.0 } else { 0.0 }).abs() <= eps))
    }
}
pub const XYZ_TO_REC709: Mat3 = Mat3([
    [3.2409699, -0.9692436, 0.0556301],
    [-1.5373832, 1.8759675, -0.2039770],
    [-0.4986108, 0.0415551, 1.0569715],
]);
pub const XYZ_TO_REC2020: Mat3 = Mat3([
    [1.7166512, -0.6666844, 0.0176399],
    [-0.3556708, 1.6164812, -0.0427706],
    [-0.2533663, 0.0157685, 0.9421031],
]);
pub const ACES_TO_XYZ: Mat3 = Mat3([
    [0.938280, 0.337369, 0.001174],
    [-0.004451, 0.729522, -0.003711],
    [0.016628, -0.066890, 1.091595],
]);
pub const ACESCG_TO_XYZ: Mat3 = Mat3([
    [0.652238, 0.267672, -0.005382],
    [0.128237, 0.674340, 0.001369],
    [0.169983, 0.057988, 1.093071],
]);

#[derive(Clone, Copy, Debug)]
pub struct SceneLinearMatrices {
    pub luma_coefficients: [f32; 3],
    pub xyz_to_scene_linear: Mat3,
    pub scene_linear_to_xyz: Mat3,
    pub scene_linear_to_rec709: Mat3,
    pub rec709_to_scene_linear: Mat3,
    pub scene_linear_to_rec2020: Mat3,
    pub rec2020_to_scene_linear: Mat3,
    pub aces_to_scene_linear: Mat3,
    pub scene_linear_to_aces: Mat3,
    pub acescg_to_scene_linear: Mat3,
    pub scene_linear_to_acescg: Mat3,
    pub scene_linear_is_rec709: bool,
}
impl SceneLinearMatrices {
    pub fn update(xyz_to_scene_linear: Mat3, luma: [f32; 3]) -> Self {
        let scene_linear_to_xyz = xyz_to_scene_linear.invert();
        let scene_linear_to_rec709 = XYZ_TO_REC709.mul(&scene_linear_to_xyz);
        let scene_linear_to_rec2020 = XYZ_TO_REC2020.mul(&scene_linear_to_xyz);
        let aces_to_scene_linear = xyz_to_scene_linear.mul(&ACES_TO_XYZ);
        let acescg_to_scene_linear = xyz_to_scene_linear.mul(&ACESCG_TO_XYZ);
        Self { luma_coefficients: luma, xyz_to_scene_linear, scene_linear_to_xyz,
            rec709_to_scene_linear: scene_linear_to_rec709.invert(),
            scene_linear_is_rec709: scene_linear_to_rec709.is_identity(0.0001),
            scene_linear_to_rec709,
            rec2020_to_scene_linear: scene_linear_to_rec2020.invert(),
            scene_linear_to_rec2020,
            scene_linear_to_aces: aces_to_scene_linear.invert(),
            aces_to_scene_linear,
            scene_linear_to_acescg: acescg_to_scene_linear.invert(),
            acescg_to_scene_linear }
    }
    pub fn rec709_default() -> Self {
        Self::update(XYZ_TO_REC709.invert(), [0.2126, 0.7152, 0.0722])
    }
}

// ---- Global state ----------------------------------------------------------
pub struct ColorManagementState {
    pub config: ColorManagedConfig,
    pub matrices: SceneLinearMatrices,
    pub role_names: [String; 8],
    pub scene_linear_default: String,
    pub initialized: bool,
}
impl Default for ColorManagementState {
    fn default() -> Self {
        Self { config: ColorManagedConfig::fallback(),
            matrices: SceneLinearMatrices::rec709_default(),
            role_names: Default::default(),
            scene_linear_default: String::new(), initialized: false }
    }
}
impl ColorManagementState {
    pub fn init(&mut self) {
        self.load_config(self.config.clone());
        self.initialized = true;
    }
    pub fn exit(&mut self) {
        self.initialized = false;
        self.role_names = Default::default();
    }
    /// Validate then install a config, refreshing roles and matrices.
    pub fn load_config(&mut self, config: ColorManagedConfig) -> bool {
        if !config.validate() { return false; }
        self.config = config;
        for (i, role) in [ColorRole::Data, ColorRole::SceneLinear,
                ColorRole::ColorPicking, ColorRole::TexturePainting,
                ColorRole::DefaultSequencer, ColorRole::DefaultFloat,
                ColorRole::DefaultByte, ColorRole::AcesInterchange]
                .iter().enumerate() {
            self.role_names[i] =
                role_colorspace_name(&self.config, *role).unwrap_or_default();
        }
        self.scene_linear_default =
            self.role_names[ColorRole::SceneLinear as usize].clone();
        true
    }
    pub fn role_name(&self, role: ColorRole) -> &str {
        &self.role_names[role as usize]
    }
    pub fn switch_config(&mut self, filepath: &str,
                         loaded: ColorManagedConfig) -> bool {
        let mut config = loaded;
        config.config_path = filepath.to_owned();
        self.load_config(config)
    }
    pub fn working_space_get(&self) -> &str { &self.config.working_space }
    pub fn working_space_set_from_name(&mut self, name: &str) -> bool {
        if self.config.color_space(name).is_some() {
            self.config.working_space = name.to_owned();
            true
        } else { false }
    }
}

// ---- Settings validation ---------------------------------------------------
pub fn validate_display_settings(config: &ColorManagedConfig,
                                 settings: &mut ColorManagedDisplaySettings) {
    if config.display(&settings.display_device).is_none() {
        settings.display_device = config.default_display.clone();
    }
}
pub fn validate_view_settings(config: &ColorManagedConfig,
        display: &ColorManagedDisplaySettings,
        settings: &mut ColorManagedViewSettings) {
    let Some(disp) = config.display(&display.display_device) else { return };
    if !disp.views.iter().any(|v| v.name == settings.view_transform) {
        settings.view_transform = disp.views.first()
            .map(|v| v.name.clone()).unwrap_or_default();
    }
    settings.look = look_validate_for_view(config, &settings.view_transform,
                                           &settings.look)
        .unwrap_or_else(|| config.default_look.clone());
}
pub fn validate_settings(config: &ColorManagedConfig,
        display: &mut ColorManagedDisplaySettings,
        view: &mut ColorManagedViewSettings) {
    validate_display_settings(config, display);
    validate_view_settings(config, display, view);
}
pub fn init_untonemapped_view_settings(settings: &mut ColorManagedViewSettings) {
    settings.look = "None".to_owned();
    settings.view_transform = "Raw".to_owned();
    settings.exposure = 0.0;
    settings.gamma = 0.0;
}

// ---- Display / view / look lookup ------------------------------------------
pub fn display_get_named_index(config: &ColorManagedConfig, name: &str) -> i32 {
    config.displays.iter().position(|d| d.name == name)
        .map(|i| i as i32).unwrap_or(-1)
}
pub fn display_get_indexed_name(config: &ColorManagedConfig, index: i32)
        -> Option<&str> {
    config.displays.get(index as usize).map(|d| d.name.as_str())
}
pub fn display_get_default_name(config: &ColorManagedConfig) -> &str {
    &config.default_display
}
pub fn display_get_none_name() -> &'static str { "None" }
pub fn display_default_view_transform_name<'a>(config: &'a ColorManagedConfig,
        display_name: &str) -> Option<&'a str> {
    config.display(display_name)
        .and_then(|d| d.views.first()).map(|v| v.name.as_str())
}
pub fn display_is_hdr(config: &ColorManagedConfig,
                      settings: &ColorManagedDisplaySettings) -> bool {
    config.display(&settings.display_device).map(|d| d.is_hdr).unwrap_or(false)
}
pub fn display_is_wide_gamut(config: &ColorManagedConfig,
                             settings: &ColorManagedDisplaySettings) -> bool {
    config.display(&settings.display_device)
        .map(|d| d.is_wide_gamut).unwrap_or(false)
}
pub fn view_max_nits(config: &ColorManagedConfig, display_name: &str,
                     view_name: &str) -> i32 {
    config.display(display_name)
        .and_then(|d| d.views.iter().find(|v| v.name == view_name))
        .map(|v| v.max_nits).unwrap_or(0)
}
pub fn view_get_id_by_name(config: &ColorManagedConfig, name: &str) -> i32 {
    config.all_view_names().iter().position(|n| n == name)
        .map(|i| i as i32).unwrap_or(-1)
}
pub fn view_get_name_by_id(config: &ColorManagedConfig, index: i32) -> Option<String> {
    config.all_view_names().into_iter().nth(index as usize)
}
pub fn view_get_default_name<'a>(config: &'a ColorManagedConfig,
                                 display_name: &str) -> Option<&'a str> {
    display_default_view_transform_name(config, display_name)
}
pub fn view_get_raw_or_default_name<'a>(config: &'a ColorManagedConfig,
                                        display_name: &str) -> Option<&'a str> {
    let disp = config.display(display_name)?;
    disp.views.iter().find(|v| v.name == "Raw")
        .or_else(|| disp.views.first()).map(|v| v.name.as_str())
}
pub fn look_get_named_index(config: &ColorManagedConfig, name: &str) -> i32 {
    config.looks.iter().position(|l| l.name == name)
        .map(|i| i as i32).unwrap_or(-1)
}
pub fn look_get_indexed_name(config: &ColorManagedConfig, index: i32)
        -> Option<&str> {
    config.looks.get(index as usize).map(|l| l.name.as_str())
}
pub fn look_get_default_name(config: &ColorManagedConfig) -> &str {
    &config.default_look
}
pub fn compatible_look(look: &Look, view_name: &str) -> bool {
    look.compatible_views.is_empty()
        || look.compatible_views.iter().any(|v| v == view_name)
}
pub fn use_look(config: &ColorManagedConfig, look_name: &str, view_name: &str)
        -> bool {
    if look_name.is_empty() || look_name == "None" { return false; }
    config.looks.iter().find(|l| l.name == look_name)
        .map(|l| compatible_look(l, view_name)).unwrap_or(false)
}
pub fn look_validate_for_view(config: &ColorManagedConfig, view_name: &str,
                              look_name: &str) -> Option<String> {
    if look_name.is_empty() { return Some(config.default_look.clone()); }
    let look = config.looks.iter().find(|l| l.name == look_name)?;
    if compatible_look(look, view_name) {
        Some(look.name.clone())
    } else {
        Some(config.default_look.clone())
    }
}

// ---- Colorspace lookup -----------------------------------------------------
pub fn colorspace_get_named_index(config: &ColorManagedConfig, name: &str) -> i32 {
    config.colorspaces.iter().position(|cs| cs.name == name)
        .map(|i| i as i32).unwrap_or(-1)
}
pub fn colorspace_get_indexed_name(config: &ColorManagedConfig, index: i32)
        -> Option<&str> {
    config.colorspaces.get(index as usize).map(|cs| cs.name.as_str())
}
pub fn space_is_data(cs: Option<&ColorSpace>) -> bool {
    cs.map(|c| c.is_data).unwrap_or(false)
}
pub fn space_is_scene_linear(cs: Option<&ColorSpace>) -> bool {
    cs.map(|c| c.is_scene_linear).unwrap_or(false)
}
pub fn space_is_srgb(cs: Option<&ColorSpace>) -> bool {
    cs.map(|c| c.is_srgb).unwrap_or(false)
}
pub fn space_is_scene_linear_srgb(cs: Option<&ColorSpace>,
                                  matrices: &SceneLinearMatrices) -> bool {
    space_is_srgb(cs) && matrices.scene_linear_is_rec709
}
pub fn space_name_is_data(config: &ColorManagedConfig, name: &str) -> bool {
    space_is_data(config.color_space(name))
}
pub fn space_from_filepath_rules<'a>(config: &'a ColorManagedConfig,
                                     filepath: &str) -> Option<&'a str> {
    let lower = filepath.to_ascii_lowercase();
    config.colorspaces.iter().find(|cs| {
        cs.filepath_patterns.iter().any(|pat| {
            let pat = pat.to_ascii_lowercase();
            lower.ends_with(pat.trim_start_matches('*'))
                || lower.contains(pat.trim_matches('*'))
        })
    }).map(|cs| cs.name.as_str())
}
pub fn colorspace_settings_set(config: &ColorManagedConfig,
                               settings: &mut ColorManagedColorspaceSettings,
                               name: &str) {
    settings.name = name.chars().take(MAX_COLORSPACE_NAME - 1).collect();
    settings.interop_id = config.color_space(name)
        .map(|cs| cs.interop_id.clone()).unwrap_or_default();
}
pub fn working_space_items(config: &ColorManagedConfig) -> Vec<String> {
    config.colorspaces.iter()
        .filter(|cs| !cs.is_data).map(|cs| cs.name.clone()).collect()
}
pub fn display_items(config: &ColorManagedConfig) -> Vec<String> {
    config.displays.iter().map(|d| d.name.clone()).collect()
}
pub fn view_items(config: &ColorManagedConfig, display_name: &str) -> Vec<String> {
    config.display(display_name)
        .map(|d| d.views.iter().map(|v| v.name.clone()).collect())
        .unwrap_or_default()
}
pub fn look_items(config: &ColorManagedConfig, view_name: &str) -> Vec<String> {
    config.looks.iter().filter(|l| compatible_look(l, view_name))
        .map(|l| l.name.clone()).collect()
}
pub fn colorspace_items(config: &ColorManagedConfig) -> Vec<String> {
    config.colorspaces.iter().map(|cs| cs.name.clone()).collect()
}
pub fn interop_id_items(config: &ColorManagedConfig) -> Vec<String> {
    let mut ids: Vec<String> = config.colorspaces.iter()
        .map(|cs| cs.interop_id.clone()).filter(|s| !s.is_empty()).collect();
    ids.sort();
    ids.dedup();
    ids
}

// ---- CICP ------------------------------------------------------------------
pub const CICP_PRI_REC709: i32 = 1;
pub const CICP_PRI_UNSPECIFIED: i32 = 2;
pub const CICP_PRI_REC2020: i32 = 9;
pub const CICP_PRI_XYZD65: i32 = 10;
pub const CICP_PRI_P3D65: i32 = 12;
pub const CICP_TRC_BT709: i32 = 1;
pub const CICP_TRC_UNSPECIFIED: i32 = 2;
pub const CICP_TRC_G22: i32 = 4;
pub const CICP_TRC_LINEAR: i32 = 8;
pub const CICP_TRC_SRGB: i32 = 13;
pub const CICP_TRC_PQ: i32 = 16;
pub const CICP_TRC_SMPTE428: i32 = 17;
pub const CICP_TRC_HLG: i32 = 18;
pub const CICP_MATRIX_RGB: i32 = 0;
pub const CICP_MATRIX_BT709: i32 = 1;
pub const CICP_MATRIX_REC2020_NCL: i32 = 9;
pub const CICP_RANGE_LIMITED: i32 = 0;
pub const CICP_RANGE_FULL: i32 = 1;

/// Interop id -> CICP [primaries, transfer, matrix, range].
pub fn space_to_cicp(interop_id: &str, output: ColorManagedFileOutput,
                     rgb_matrix: bool, is_video_rec709: bool) -> Option<[i32; 4]> {
    let m709 = if rgb_matrix { CICP_MATRIX_RGB } else { CICP_MATRIX_BT709 };
    let m2020 = if rgb_matrix { CICP_MATRIX_RGB } else { CICP_MATRIX_REC2020_NCL };
    if output == ColorManagedFileOutput::Video && is_video_rec709 {
        return Some([CICP_PRI_REC709, CICP_TRC_BT709, m709,
                     if rgb_matrix { CICP_RANGE_FULL } else { CICP_RANGE_LIMITED }]);
    }
    let (pri, trc, matrix) = match interop_id {
        "pq_rec2020_display" => (CICP_PRI_REC2020, CICP_TRC_PQ, m2020),
        "hlg_rec2020_display" => (CICP_PRI_REC2020, CICP_TRC_HLG, m2020),
        "pq_p3d65_display" => (CICP_PRI_P3D65, CICP_TRC_PQ, m2020),
        "pq_xyzd65_display" => (CICP_PRI_XYZD65, CICP_TRC_PQ, CICP_MATRIX_RGB),
        "g26_xyzd65_display" => (CICP_PRI_XYZD65, CICP_TRC_SMPTE428, CICP_MATRIX_RGB),
        "g26_p3d65_display" => return None,
        "g22_rec709_display" | "g22_rec709_scene" =>
            (CICP_PRI_REC709, CICP_TRC_G22, m709),
        "blender:g24_rec2020_display" | "g24_rec2020_scene" =>
            (CICP_PRI_REC2020, CICP_TRC_BT709, m2020),
        "g24_rec709_display" | "g24_rec709_scene" | "blender:g1961_rec709_display" =>
            (CICP_PRI_REC709, CICP_TRC_BT709, m709),
        "srgb_p3d65_display" | "srgbe_p3d65_display" | "srgb_p3d65_scene" =>
            (CICP_PRI_P3D65, CICP_TRC_SRGB, m709),
        "srgb_rec709_display" | "srgb_rec709_scene" =>
            (CICP_PRI_REC709, CICP_TRC_SRGB, m709),
        "lin_rec709_display" | "lin_rec709_scene" =>
            (CICP_PRI_REC709, CICP_TRC_LINEAR, m709),
        "lin_p3d65_display" | "lin_p3d65_scene" =>
            (CICP_PRI_P3D65, CICP_TRC_LINEAR, m709),
        "lin_rec2020_display" | "lin_rec2020_scene" =>
            (CICP_PRI_REC2020, CICP_TRC_LINEAR, m2020),
        "lin_ciexyzd65_scene" =>
            (CICP_PRI_XYZD65, CICP_TRC_LINEAR, CICP_MATRIX_RGB),
        _ => return None,
    };
    Some([pri, trc, matrix, CICP_RANGE_FULL])
}
/// CICP -> interop id (primaries + transfer decide).
pub fn interop_id_from_cicp(cicp: [i32; 4]) -> Option<&'static str> {
    Some(match (cicp[0], cicp[1]) {
        (CICP_PRI_REC2020, CICP_TRC_PQ) => "pq_rec2020_display",
        (CICP_PRI_REC2020, CICP_TRC_HLG) => "hlg_rec2020_display",
        (CICP_PRI_P3D65, CICP_TRC_PQ) => "pq_p3d65_display",
        (CICP_PRI_XYZD65, CICP_TRC_PQ) => "pq_xyzd65_display",
        (CICP_PRI_XYZD65, CICP_TRC_SMPTE428) => "g26_xyzd65_display",
        (CICP_PRI_REC709, CICP_TRC_G22) => "g22_rec709_display",
        (CICP_PRI_REC2020, CICP_TRC_BT709) => "blender:g24_rec2020_display",
        (CICP_PRI_REC709, CICP_TRC_BT709) => "g24_rec709_display",
        (CICP_PRI_P3D65, CICP_TRC_SRGB) => "srgb_p3d65_display",
        (CICP_PRI_REC709, CICP_TRC_SRGB) => "srgb_rec709_display",
        (CICP_PRI_REC709, CICP_TRC_LINEAR) => "lin_rec709_display",
        (CICP_PRI_P3D65, CICP_TRC_LINEAR) => "lin_p3d65_display",
        (CICP_PRI_REC2020, CICP_TRC_LINEAR) => "lin_rec2020_display",
        (CICP_PRI_XYZD65, CICP_TRC_LINEAR) => "lin_ciexyzd65_scene",
        _ => return None,
    })
}

// ---- Processor -------------------------------------------------------------
/// OCIO CPU processor backend.
pub trait OcioProcessorProvider {
    fn apply_v4(&self, pixel: &mut [f32; 4]);
    fn is_noop(&self) -> bool;
    fn is_data_result(&self) -> bool;
}
pub struct ColormanageProcessor<P: OcioProcessorProvider> {
    pub provider: Option<P>,
    pub exposure: f32,
    pub gamma: f32,
    pub data_result: bool,
    pub from_colorspace: String,
    pub to_colorspace: String,
}
impl<P: OcioProcessorProvider> ColormanageProcessor<P> {
    pub fn colorspace_processor_new(provider: Option<P>, from: &str, to: &str)
            -> Self {
        Self { provider, exposure: 0.0, gamma: 0.0, data_result: false,
               from_colorspace: from.to_owned(), to_colorspace: to.to_owned() }
    }
    pub fn display_processor_new(provider: Option<P>,
            view: &ColorManagedViewSettings) -> Self {
        Self { provider, exposure: view.exposure, gamma: view.gamma,
               data_result: false, from_colorspace: "scene_linear".into(),
               to_colorspace: view.view_transform.clone() }
    }
    pub fn is_noop(&self) -> bool {
        self.exposure == 0.0 && self.gamma == 0.0
            && self.provider.as_ref().map(|p| p.is_noop()).unwrap_or(true)
            && self.from_colorspace == self.to_colorspace
    }
    pub fn is_data_result(&self) -> bool {
        self.data_result
            || self.provider.as_ref().map(|p| p.is_data_result()).unwrap_or(false)
    }
    pub fn apply_v4(&self, pixel: &mut [f32; 4]) {
        if self.exposure != 0.0 {
            let scale = 2.0f32.powf(self.exposure);
            for c in 0..3 { pixel[c] *= scale; }
        }
        if let Some(p) = &self.provider { p.apply_v4(pixel); }
        if self.gamma != 0.0 && self.gamma != 1.0 {
            let exponent = colormanage_exponent(self.gamma);
            for c in 0..3 { pixel[c] = pixel[c].max(0.0).powf(exponent); }
        }
    }
    pub fn apply_v4_predivide(&self, pixel: &mut [f32; 4]) {
        let a = pixel[3];
        if a != 0.0 && a != 1.0 {
            for c in 0..3 { pixel[c] /= a; }
            self.apply_v4(pixel);
            for c in 0..3 { pixel[c] *= a; }
        } else { self.apply_v4(pixel); }
    }
    pub fn apply_v3(&self, pixel: &mut [f32; 3]) {
        let mut p4 = [pixel[0], pixel[1], pixel[2], 1.0];
        self.apply_v4(&mut p4);
        pixel.copy_from_slice(&p4[..3]);
    }
    pub fn apply_pixel(&self, pixel: &mut [f32]) {
        let channels = pixel.len().min(4);
        let mut p4 = [0.0f32; 4];
        p4[..channels].copy_from_slice(&pixel[..channels]);
        if channels < 4 { p4[3] = 1.0; }
        self.apply_v4(&mut p4);
        pixel[..channels].copy_from_slice(&p4[..channels]);
    }
    pub fn apply(&self, buffer: &mut [f32], width: usize, height: usize,
                 channels: usize, predivide: bool) {
        if channels == 0 { return; }
        for px in buffer.chunks_exact_mut(channels).take(width * height) {
            let mut p4 = [0.0f32; 4];
            let n = channels.min(4);
            p4[..n].copy_from_slice(&px[..n]);
            if channels < 4 { p4[3] = 1.0; }
            if predivide { self.apply_v4_predivide(&mut p4); }
            else { self.apply_v4(&mut p4); }
            px[..n].copy_from_slice(&p4[..n]);
        }
    }
    pub fn apply_byte(&self, buffer: &mut [u8], width: usize, height: usize,
                      channels: usize) {
        if channels == 0 { return; }
        for px in buffer.chunks_exact_mut(channels).take(width * height) {
            let mut p4 = [0.0f32; 4];
            for c in 0..channels.min(4) { p4[c] = px[c] as f32 / 255.0; }
            if channels < 4 { p4[3] = 1.0; }
            self.apply_v4(&mut p4);
            for c in 0..channels.min(4) {
                px[c] = (p4[c].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }
    }
}
pub fn colormanage_exponent(gamma: f32) -> f32 {
    if gamma == 0.0 { 1.0 } else { 1.0 / gamma }
}

/// Transform a float buffer between named spaces via a provider processor.
pub fn transform_float<P: OcioProcessorProvider>(buffer: &mut [f32],
        width: usize, height: usize, channels: usize,
        processor: &ColormanageProcessor<P>, predivide: bool) {
    processor.apply(buffer, width, height, channels, predivide);
}
pub fn transform_byte<P: OcioProcessorProvider>(buffer: &mut [u8],
        width: usize, height: usize, channels: usize,
        processor: &ColormanageProcessor<P>) {
    processor.apply_byte(buffer, width, height, channels);
}
pub fn transform_byte_to_float<P: OcioProcessorProvider>(float_buffer: &mut [f32],
        byte_buffer: &[u8], width: usize, height: usize, channels: usize,
        processor: &ColormanageProcessor<P>) {
    for (d, s) in float_buffer.iter_mut().zip(byte_buffer.iter()) {
        *d = *s as f32 / 255.0;
    }
    processor.apply(float_buffer, width, height, channels, false);
}

// ---- Transfer helpers ------------------------------------------------------
pub fn srgb_to_linear(v: f32) -> f32 {
    if v < 0.04045 { v.max(0.0) / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}
pub fn linear_to_srgb(v: f32) -> f32 {
    if v < 0.0031308 { v.max(0.0) * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}
pub fn scene_linear_to_color_picking_v3(matrices: &SceneLinearMatrices,
                                        color: [f32; 3]) -> [f32; 3] {
    // Color picking space is sRGB-encoded Rec.709 in the fallback config.
    matrices.scene_linear_to_rec709.apply(color).map(linear_to_srgb)
}
pub fn color_picking_to_scene_linear_v3(matrices: &SceneLinearMatrices,
                                        color: [f32; 3]) -> [f32; 3] {
    matrices.rec709_to_scene_linear.apply(color.map(srgb_to_linear))
}

/// Whitepoint (XYZ) from temperature/tint: Planckian approximation via
/// blackbody RGB converted through Rec.709 primaries.
pub fn get_whitepoint(temperature: f32, tint: f32) -> [f32; 3] {
    let rgb = blackbody_temperature_to_rec709(temperature);
    let tinted = [rgb[0], rgb[1] * (1.0 + tint * 0.1), rgb[2]];
    XYZ_TO_REC709.invert().apply(tinted)
}
pub fn set_whitepoint(whitepoint: [f32; 3]) -> Option<(f32, f32)> {
    // Invert by searching temperature for closest chromaticity.
    if whitepoint[1] == 0.0 { return None; }
    let target = [whitepoint[0] / whitepoint[1], whitepoint[2] / whitepoint[1]];
    let mut best = (6500.0f32, f32::MAX);
    let mut t = 1000.0f32;
    while t <= 12000.0 {
        let wp = get_whitepoint(t, 0.0);
        if wp[1] != 0.0 {
            let err = (wp[0] / wp[1] - target[0]).powi(2)
                + (wp[2] / wp[1] - target[1]).powi(2);
            if err < best.1 { best = (t, err); }
        }
        t += 50.0;
    }
    Some((best.0, 0.0))
}

// ---- Blackbody -------------------------------------------------------------
const BLACKBODY_TABLE_R: [[f32; 3]; 7] = [
    [1.61919106e+03, -2.05010916e-03, 5.02995757e+00],
    [2.48845471e+03, -1.11330907e-03, 3.22621544e+00],
    [3.34143193e+03, -4.86551192e-04, 1.76486769e+00],
    [4.09461742e+03, -1.27446582e-04, 7.25731635e-01],
    [4.67028036e+03, 2.91258199e-05, 1.26703442e-01],
    [4.59509185e+03, 2.87495649e-05, 1.50345020e-01],
    [3.78717450e+03, 9.35907826e-06, 3.99075871e-01],
];
const BLACKBODY_TABLE_G: [[f32; 3]; 7] = [
    [-4.88999748e+02, 6.04330754e-04, -7.55807526e-02],
    [-7.55994277e+02, 3.16730098e-04, 4.78306139e-01],
    [-1.02363977e+03, 1.20223470e-04, 9.36662319e-01],
    [-1.26571316e+03, 4.87340896e-06, 1.27054498e+00],
    [-1.42529332e+03, -4.01150431e-05, 1.43972784e+00],
    [-1.17554822e+03, -2.16378048e-05, 1.30408023e+00],
    [-5.00799571e+02, -4.59832026e-06, 1.09098763e+00],
];
const BLACKBODY_TABLE_B: [[f32; 4]; 7] = [
    [5.96945309e-11, -4.85742887e-08, -9.70622247e-05, -4.07936148e-03],
    [2.40430366e-11, 5.55021075e-08, -1.98503712e-04, 2.89312858e-02],
    [-1.40949732e-11, 1.89878968e-07, -3.56632824e-04, 9.10767778e-02],
    [-3.61460868e-11, 2.84822009e-07, -4.93211319e-04, 1.56723440e-01],
    [-1.97075738e-11, 1.75359352e-07, -2.50542825e-04, -2.22783266e-02],
    [-1.61997957e-13, -1.64216008e-08, 3.86216271e-04, -7.38077418e-01],
    [6.72650283e-13, -2.73078809e-08, 4.24098264e-04, -7.52335691e-01],
];
pub fn blackbody_temperature_to_rec709(t: f32) -> [f32; 3] {
    if t >= 12000.0 {
        [0.8262954810464208, 0.9945080501520986, 1.566307710274283]
    } else if t < 800.0 {
        [5.413294490189271, -0.20319390035873933, -0.0822535242887164]
    } else {
        let i = if t >= 6365.0 { 6 } else if t >= 3315.0 { 5 }
            else if t >= 1902.0 { 4 } else if t >= 1449.0 { 3 }
            else if t >= 1167.0 { 2 } else if t >= 965.0 { 1 } else { 0 };
        let (r, g, b) = (&BLACKBODY_TABLE_R[i], &BLACKBODY_TABLE_G[i],
                          &BLACKBODY_TABLE_B[i]);
        let t_inv = 1.0 / t;
        [r[0] * t_inv + r[1] * t + r[2],
         g[0] * t_inv + g[1] * t + g[2],
         ((b[0] * t + b[1]) * t + b[2]) * t + b[3]]
    }
}
pub fn blackbody_temperature_to_rgb(matrices: &SceneLinearMatrices,
                                    value: f32) -> [f32; 4] {
    let rec709 = blackbody_temperature_to_rec709(value);
    let rgb = matrices.rec709_to_scene_linear.apply(rec709);
    [rgb[0].max(0.0), rgb[1].max(0.0), rgb[2].max(0.0), 1.0]
}
pub fn blackbody_temperature_to_rgb_table(matrices: &SceneLinearMatrices,
        width: usize, min: f32, max: f32) -> Vec<f32> {
    let mut table = Vec::with_capacity(width * 4);
    for i in 0..width {
        let temperature = min + (max - min) / width as f32 * i as f32;
        table.extend_from_slice(&blackbody_temperature_to_rgb(matrices, temperature));
    }
    table
}

// ---- Wavelength ------------------------------------------------------------
/// CIE 1931 color-matching functions, 380..780 nm in 5 nm steps (81 x XYZ).
pub const CIE_COLOR_MATCH: [f32; 243] = [0.0014, 0.0000, 0.0065, 0.0022, 0.0001, 0.0105, 0.0042, 0.0001, 0.0201, 0.0076, 0.0002, 0.0362, 0.0143, 0.0004, 0.0679, 0.0232, 0.0006, 0.1102, 0.0435, 0.0012, 0.2074, 0.0776, 0.0022, 0.3713, 0.1344, 0.0040, 0.6456, 0.2148, 0.0073, 1.0391, 0.2839, 0.0116, 1.3856, 0.3285, 0.0168, 1.6230, 0.3483, 0.0230, 1.7471, 0.3481, 0.0298, 1.7826, 0.3362, 0.0380, 1.7721, 0.3187, 0.0480, 1.7441, 0.2908, 0.0600, 1.6692, 0.2511, 0.0739, 1.5281, 0.1954, 0.0910, 1.2876, 0.1421, 0.1126, 1.0419, 0.0956, 0.1390, 0.8130, 0.0580, 0.1693, 0.6162, 0.0320, 0.2080, 0.4652, 0.0147, 0.2586, 0.3533, 0.0049, 0.3230, 0.2720, 0.0024, 0.4073, 0.2123, 0.0093, 0.5030, 0.1582, 0.0291, 0.6082, 0.1117, 0.0633, 0.7100, 0.0782, 0.1096, 0.7932, 0.0573, 0.1655, 0.8620, 0.0422, 0.2257, 0.9149, 0.0298, 0.2904, 0.9540, 0.0203, 0.3597, 0.9803, 0.0134, 0.4334, 0.9950, 0.0087, 0.5121, 1.0000, 0.0057, 0.5945, 0.9950, 0.0039, 0.6784, 0.9786, 0.0027, 0.7621, 0.9520, 0.0021, 0.8425, 0.9154, 0.0018, 0.9163, 0.8700, 0.0017, 0.9786, 0.8163, 0.0014, 1.0263, 0.7570, 0.0011, 1.0567, 0.6949, 0.0010, 1.0622, 0.6310, 0.0008, 1.0456, 0.5668, 0.0006, 1.0026, 0.5030, 0.0003, 0.9384, 0.4412, 0.0002, 0.8544, 0.3810, 0.0002, 0.7514, 0.3210, 0.0001, 0.6424, 0.2650, 0.0000, 0.5419, 0.2170, 0.0000, 0.4479, 0.1750, 0.0000, 0.3608, 0.1382, 0.0000, 0.2835, 0.1070, 0.0000, 0.2187, 0.0816, 0.0000, 0.1649, 0.0610, 0.0000, 0.1212, 0.0446, 0.0000, 0.0874, 0.0320, 0.0000, 0.0636, 0.0232, 0.0000, 0.0468, 0.0170, 0.0000, 0.0329, 0.0119, 0.0000, 0.0227, 0.0082, 0.0000, 0.0158, 0.0057, 0.0000, 0.0114, 0.0041, 0.0000, 0.0081, 0.0029, 0.0000, 0.0058, 0.0021, 0.0000, 0.0041, 0.0015, 0.0000, 0.0029, 0.0010, 0.0000, 0.0020, 0.0007, 0.0000, 0.0014, 0.0005, 0.0000, 0.0010, 0.0004, 0.0000, 0.0007, 0.0002, 0.0000, 0.0005, 0.0002, 0.0000, 0.0003, 0.0001, 0.0000, 0.0002, 0.0001, 0.0000, 0.0002, 0.0001, 0.0000, 0.0001, 0.0000, 0.0000, 0.0001, 0.0000, 0.0000, 0.0001, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000];
pub fn wavelength_to_xyz(lambda_nm: f32) -> [f32; 3] {
    let mut ii = (lambda_nm - 380.0) * (1.0 / 5.0);
    let i = ii as i32;
    if !(0..80).contains(&i) {
        [0.0, 0.0, 0.0]
    } else {
        ii -= i as f32;
        let c = &CIE_COLOR_MATCH[i as usize * 3..];
        [c[0] + ii * (c[3] - c[0]),
         c[1] + ii * (c[4] - c[1]),
         c[2] + ii * (c[5] - c[2])]
    }
}
pub fn wavelength_to_rgb(matrices: &SceneLinearMatrices, value: f32) -> [f32; 4] {
    let xyz = wavelength_to_xyz(value);
    let rgb = matrices.xyz_to_scene_linear.apply(xyz);
    [rgb[0].max(0.0), rgb[1].max(0.0), rgb[2].max(0.0), 1.0]
}
pub fn wavelength_to_rgb_table(matrices: &SceneLinearMatrices,
                               width: usize) -> Vec<f32> {
    let mut table = Vec::with_capacity(width * 4);
    for i in 0..width {
        let wavelength = 380.0 + 400.0 / width as f32 * i as f32;
        table.extend_from_slice(&wavelength_to_rgb(matrices, wavelength));
    }
    table
}

/// Convert a color between working spaces via XYZ (working-space change).
pub fn working_space_convert_color(from: &SceneLinearMatrices,
        to: &SceneLinearMatrices, color: [f32; 3]) -> [f32; 3] {
    to.xyz_to_scene_linear.apply(from.scene_linear_to_xyz.apply(color))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fallback_config_validates() {
        let mut state = ColorManagementState::default();
        state.init();
        assert!(state.initialized);
        assert_eq!(state.role_name(ColorRole::SceneLinear), "Linear Rec.709");
        assert_eq!(state.role_name(ColorRole::DefaultByte), "sRGB");
        assert_eq!(display_get_named_index(&state.config, "sRGB"), 0);
        assert_eq!(view_get_id_by_name(&state.config, "Raw"), 2);
        let mut display = ColorManagedDisplaySettings::default();
        let mut view = ColorManagedViewSettings::default();
        validate_settings(&state.config, &mut display, &mut view);
        assert_eq!(display.display_device, "sRGB");
        assert!(!view.view_transform.is_empty());
    }
    #[test] fn cicp_round_trip() {
        let cicp = space_to_cicp("srgb_rec709_display",
            ColorManagedFileOutput::Image, true, false).unwrap();
        assert_eq!(cicp, [1, 13, 0, 1]);
        assert_eq!(interop_id_from_cicp(cicp), Some("srgb_rec709_display"));
        assert!(space_to_cicp("g26_p3d65_display",
            ColorManagedFileOutput::Image, true, false).is_none());
        let video = space_to_cicp("", ColorManagedFileOutput::Video, false, true)
            .unwrap();
        assert_eq!(video, [1, 1, 1, 0]); // limited range for video Rec.709
    }
    #[test] fn blackbody_and_wavelength() {
        let m = SceneLinearMatrices::rec709_default();
        let warm = blackbody_temperature_to_rgb(&m, 2000.0);
        assert!(warm[0] > warm[2]);
        let table = blackbody_temperature_to_rgb_table(&m, 8, 1000.0, 12000.0);
        assert_eq!(table.len(), 32);
        // 555 nm is near peak green sensitivity.
        let xyz = wavelength_to_xyz(555.0);
        assert!(xyz[1] > 0.99);
        assert_eq!(wavelength_to_xyz(200.0), [0.0, 0.0, 0.0]);
        assert_eq!(wavelength_to_rgb_table(&m, 4).len(), 16);
    }
    #[test] fn processor_and_picking() {
        struct Noop;
        impl OcioProcessorProvider for Noop {
            fn apply_v4(&self, _p: &mut [f32; 4]) {}
            fn is_noop(&self) -> bool { true }
            fn is_data_result(&self) -> bool { false }
        }
        let view = ColorManagedViewSettings { exposure: 1.0, gamma: 2.0,
            ..Default::default() };
        let proc = ColormanageProcessor::display_processor_new(Some(Noop), &view);
        let mut px = [0.25, 0.25, 0.25, 1.0];
        proc.apply_v4(&mut px);
        assert!((px[0] - 0.5f32.sqrt()).abs() < 1e-6);
        let m = SceneLinearMatrices::rec709_default();
        let picked = scene_linear_to_color_picking_v3(&m, [0.18, 0.18, 0.18]);
        let back = color_picking_to_scene_linear_v3(&m, picked);
        assert!((back[0] - 0.18).abs() < 1e-5);
    }
}
