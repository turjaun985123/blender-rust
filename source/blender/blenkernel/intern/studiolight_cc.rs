//! Studio lights for the 3D view: registry of internal/external lights,
//! solid-light (.sl) text format, equirect/matcap image state, lighting
//! evaluation for previews, and 96x96 preview icon rendering.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/studiolight.cc";
pub const ORIGINAL_LINES: u32 = 1038;
pub const STATUS: &str = "written-partial: ImBuf/OpenEXR loading, GPU textures, icon system and appdir scanning are local image buffers/flags and explicit file lists; color management is a plain linear-to-sRGB curve";

pub const STUDIOLIGHT_ICON_ID_TYPE_RADIANCE: i32 = 1 << 0;
pub const STUDIOLIGHT_ICON_ID_TYPE_IRRADIANCE: i32 = 1 << 1;
pub const STUDIOLIGHT_ICON_ID_TYPE_MATCAP: i32 = 1 << 2;
pub const STUDIOLIGHT_ICON_ID_TYPE_MATCAP_FLIPPED: i32 = 1 << 3;
pub const STUDIOLIGHT_MAX_LIGHT: usize = 4;
pub const STUDIOLIGHT_ICON_SIZE: usize = 96;

pub const STUDIOLIGHT_INTERNAL: i32 = 1 << 0;
pub const STUDIOLIGHT_EXTERNAL_FILE: i32 = 1 << 1;
pub const STUDIOLIGHT_TYPE_STUDIO: i32 = 1 << 2;
pub const STUDIOLIGHT_TYPE_WORLD: i32 = 1 << 3;
pub const STUDIOLIGHT_TYPE_MATCAP: i32 = 1 << 4;
pub const STUDIOLIGHT_EXTERNAL_IMAGE_LOADED: i32 = 1 << 5;
pub const STUDIOLIGHT_EQUIRECT_RADIANCE_GPUTEXTURE: i32 = 1 << 6;
pub const STUDIOLIGHT_USER_DEFINED: i32 = 1 << 7;
pub const STUDIOLIGHT_MATCAP_DIFFUSE_GPUTEXTURE: i32 = 1 << 8;
pub const STUDIOLIGHT_MATCAP_SPECULAR_GPUTEXTURE: i32 = 1 << 9;
pub const STUDIOLIGHT_SPECULAR_HIGHLIGHT_PASS: i32 = 1 << 10;

pub const STUDIOLIGHT_WORLD_DEFAULT: &str = "forest.exr";
pub const STUDIOLIGHT_MATCAP_DEFAULT: &str = "basic_1.exr";
pub const STUDIOLIGHT_FILE_VERSION: i32 = 1;

/// Image extensions accepted for external lights (imb_ext_image, without
/// the build-optional formats).
pub const IMAGE_EXTENSIONS: &[&str] = &[
    ".png", ".tga", ".bmp", ".jpg", ".jpeg", ".sgi", ".rgb", ".rgba",
    ".tif", ".tiff", ".tx", ".avif", ".hdr", ".dds", ".exr", ".psd",
    ".pdd", ".psb",
];

/// SolidLight (DNA_userdef_types.h); col/spec/vec are vec4 in DNA, the
/// fourth component is unused by studiolight code.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidLight {
    pub flag: i32,
    pub smooth: f32,
    pub col: [f32; 4],
    pub spec: [f32; 4],
    pub vec: [f32; 4],
}
impl Default for SolidLight {
    fn default() -> Self {
        Self { flag: 0, smooth: 0.0, col: [0.8, 0.8, 0.8, 0.0],
               spec: [0.8, 0.8, 0.8, 0.0], vec: [0.0, 0.0, 1.0, 0.0] }
    }
}

/// Float RGBA image buffer standing in for ImBuf.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageBuffer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[f32; 4]>,
}
impl ImageBuffer {
    pub fn solid(color: [f32; 4]) -> Self {
        Self { width: 1, height: 1, pixels: vec![color] }
    }
    /// Nearest-neighbour sample with border clamping, at pixel coords.
    pub fn sample_nearest_border(&self, x: f32, y: f32) -> [f32; 4] {
        if self.pixels.is_empty() { return [0.0; 4]; }
        let xi = (x.round() as i64).clamp(0, self.width as i64 - 1) as usize;
        let yi = (y.round() as i64).clamp(0, self.height as i64 - 1) as usize;
        self.pixels[yi * self.width + xi]
    }
    /// RGB triples for GPU upload (matcap textures drop alpha).
    pub fn rgb_triples(&self) -> Vec<[f32; 3]> {
        self.pixels.iter().map(|p| [p[0], p[1], p[2]]).collect()
    }
}

#[derive(Clone, Debug, Default)]
pub struct StudioLightImage {
    pub ibuf: Option<ImageBuffer>,
    pub has_gpu_texture: bool,
}

pub struct StudioLight {
    pub index: i32,
    pub flag: i32,
    pub name: String,
    pub filepath: String,
    pub icon_id_irradiance: i32,
    pub icon_id_radiance: i32,
    pub icon_id_matcap: i32,
    pub icon_id_matcap_flipped: i32,
    pub matcap_diffuse: StudioLightImage,
    pub matcap_specular: StudioLightImage,
    pub equirect_radiance_buffer: Option<ImageBuffer>,
    pub equirect_radiance_gpu_texture: bool,
    pub equirect_working_space: String,
    pub light: [SolidLight; STUDIOLIGHT_MAX_LIGHT],
    pub light_ambient: [f32; 3],
    pub free_function: Option<Box<dyn FnMut(&mut StudioLight)>>,
}

impl StudioLight {
    fn new(index: i32, flag: i32, next_icon_id: &mut i32) -> Self {
        let mut sl = Self {
            index, flag, name: String::new(), filepath: String::new(),
            icon_id_irradiance: 0, icon_id_radiance: 0,
            icon_id_matcap: 0, icon_id_matcap_flipped: 0,
            matcap_diffuse: StudioLightImage::default(),
            matcap_specular: StudioLightImage::default(),
            equirect_radiance_buffer: None, equirect_radiance_gpu_texture: false,
            equirect_working_space: String::new(),
            light: [SolidLight::default(); STUDIOLIGHT_MAX_LIGHT],
            light_ambient: [0.0; 3], free_function: None,
        };
        // Reserve icon ids by type, like BKE_icon_ensure_studio_light.
        let mut ensure = || { *next_icon_id += 1; *next_icon_id };
        if flag & STUDIOLIGHT_TYPE_STUDIO != 0 {
            sl.icon_id_irradiance = ensure();
        } else if flag & STUDIOLIGHT_TYPE_MATCAP != 0 {
            sl.icon_id_matcap = ensure();
            sl.icon_id_matcap_flipped = ensure();
        } else {
            sl.icon_id_radiance = ensure();
        }
        sl
    }

    fn free_image_buffers(&mut self) {
        self.flag &= !STUDIOLIGHT_EXTERNAL_IMAGE_LOADED;
        self.matcap_diffuse.ibuf = None;
        self.matcap_specular.ibuf = None;
        self.equirect_radiance_buffer = None;
    }
    fn free_gpu_textures(&mut self) {
        self.equirect_radiance_gpu_texture = false;
        self.matcap_diffuse.has_gpu_texture = false;
        self.matcap_specular.has_gpu_texture = false;
        self.flag &= !(STUDIOLIGHT_EQUIRECT_RADIANCE_GPUTEXTURE
            | STUDIOLIGHT_MATCAP_DIFFUSE_GPUTEXTURE
            | STUDIOLIGHT_MATCAP_SPECULAR_GPUTEXTURE);
    }
    /// Free temp resources kept only for icons, unless used in a viewport.
    fn free_temp_resources(&mut self) {
        let used_in_viewport = self.flag & (STUDIOLIGHT_EQUIRECT_RADIANCE_GPUTEXTURE
            | STUDIOLIGHT_MATCAP_SPECULAR_GPUTEXTURE
            | STUDIOLIGHT_MATCAP_DIFFUSE_GPUTEXTURE) != 0;
        if !used_in_viewport {
            self.free_image_buffers();
        }
    }
    fn free(&mut self) {
        if let Some(mut f) = self.free_function.take() {
            f(self);
        }
        self.icon_id_radiance = 0;
        self.icon_id_irradiance = 0;
        self.icon_id_matcap = 0;
        self.icon_id_matcap_flipped = 0;
        self.free_image_buffers();
        self.free_gpu_textures();
    }
}

/// The global registry (ListBase upstream) plus id counters.
#[derive(Default)]
pub struct StudioLights {
    pub lights: Vec<StudioLight>,
    last_id: i32,
    next_icon_id: i32,
}

fn file_part(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}
fn extension_check(name: &str, ext: &str) -> bool {
    name.len() >= ext.len() && name[name.len() - ext.len()..].eq_ignore_ascii_case(ext)
}

/// Parse the .sl text format: `key value` lines; unknown keys ignored,
/// later lines win (the upstream reader rescans all lines per key).
pub fn parse_solid_light(text: &str, light: &mut [SolidLight; 4], ambient: &mut [f32; 3]) {
    let lookup = |key: &str| -> Option<&str> {
        let mut found = None;
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix(key).and_then(|r| r.strip_prefix(' ')) {
                found = Some(rest.trim());
            }
        }
        found
    };
    let fval = |key: &str| lookup(key).and_then(|v| v.parse::<f32>().ok());
    let ival = |key: &str| lookup(key).and_then(|v| v.parse::<i32>().ok());
    for (i, component) in ["x", "y", "z"].iter().enumerate() {
        if let Some(v) = fval(&format!("light_ambient.{component}")) { ambient[i] = v; }
    }
    for i in 0..4 {
        if let Some(v) = ival(&format!("light[{i}].flag")) { light[i].flag = v; }
        if let Some(v) = fval(&format!("light[{i}].smooth")) { light[i].smooth = v; }
        for (j, component) in ["x", "y", "z"].iter().enumerate() {
            if let Some(v) = fval(&format!("light[{i}].col.{component}")) { light[i].col[j] = v; }
            if let Some(v) = fval(&format!("light[{i}].spec.{component}")) { light[i].spec[j] = v; }
            if let Some(v) = fval(&format!("light[{i}].vec.{component}")) { light[i].vec[j] = v; }
        }
    }
}

/// Serialise the .sl text format.
pub fn write_solid_light(light: &[SolidLight; 4], ambient: &[f32; 3]) -> String {
    let mut out = format!("version {STUDIOLIGHT_FILE_VERSION}\n");
    for (i, c) in ["x", "y", "z"].iter().enumerate() {
        out += &format!("light_ambient.{c} {:.6}\n", ambient[i]);
    }
    for i in 0..4 {
        out += &format!("light[{i}].flag {}\n", light[i].flag);
        out += &format!("light[{i}].smooth {:.6}\n", light[i].smooth);
        for (name, vec) in [("col", &light[i].col), ("spec", &light[i].spec), ("vec", &light[i].vec)] {
            for (j, c) in ["x", "y", "z"].iter().enumerate() {
                out += &format!("light[{i}].{name}.{c} {:.6}\n", vec[j]);
            }
        }
    }
    out
}

pub fn direction_to_equirect(dir: [f32; 3]) -> [f32; 2] {
    let pi = std::f32::consts::PI;
    [(dir[1].atan2(dir[0]) - pi) / -(pi * 2.0),
     (dir[2].acos() - pi) / -pi]
}

fn calculate_radiance(ibuf: &ImageBuffer, direction: [f32; 3]) -> [f32; 4] {
    let uv = direction_to_equirect(direction);
    ibuf.sample_nearest_border(uv[0] * ibuf.width as f32, uv[1] * ibuf.height as f32)
}

fn brdf_approx(spec_color: f32, roughness: f32, nv: f32) -> f32 {
    let fresnel = (-8.35 * nv).exp2() * (1.0 - roughness);
    spec_color * (1.0 - fresnel) + fresnel
}

fn wrapped_lighting(nl: f32, w: f32) -> f32 {
    let w1 = w + 1.0;
    ((nl + w) / (w1 * w1)).max(0.0)
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = dot(v, v).sqrt();
    if len == 0.0 { v } else { [v[0] / len, v[1] / len, v[2] / len] }
}
fn reflect(incoming: [f32; 3], normal: [f32; 3]) -> [f32; 3] {
    let d = 2.0 * dot(normal, incoming);
    [incoming[0] - d * normal[0], incoming[1] - d * normal[1], incoming[2] - d * normal[2]]
}

fn blinn_specular(l: [f32; 3], i: [f32; 3], n: [f32; 3], r: [f32; 3],
                  nl: f32, roughness: f32, wrap: f32) -> f32 {
    let wrapped_nl = dot(l, r);
    let half_dir = normalize([l[0] + i[0], l[1] + i[1], l[2] + i[2]]);
    let spec_angle = dot(half_dir, n).max(0.0);
    let gloss = (1.0 - roughness) * (1.0 - wrap);
    let shininess = (10.0 * gloss + 1.0).exp2();
    let normalization_factor = shininess * 0.125 + 1.0;
    let spec_light = spec_angle.powf(shininess) * nl.max(0.0) * normalization_factor;
    let w = wrap * (1.0 - roughness) + roughness;
    let spec_env = wrapped_lighting(wrapped_nl, w);
    let w2 = wrap * wrap;
    spec_light * (1.0 - w2) + spec_env * w2
}

/// Evaluate solid lights for a normal (kept in sync with the GLSL
/// `get_world_lighting` upstream).
pub fn lights_eval(sl: &StudioLight, normal: [f32; 3]) -> [f32; 3] {
    let i = [0.0, 0.0, 1.0];
    let n = [normal[0], normal[2], -normal[1]];
    let roughness = 0.5;
    let diffuse_color = 0.8;
    let specular_color = brdf_approx(0.05, roughness, n[2]);
    let mut diff_light = sl.light_ambient;
    let mut spec_light = sl.light_ambient;
    let r = reflect(i, n);
    for light in &sl.light {
        if light.flag != 0 {
            let vec = [light.vec[0], light.vec[1], light.vec[2]];
            let nl = dot(vec, n);
            let diff = wrapped_lighting(nl, light.smooth);
            for c in 0..3 { diff_light[c] += light.col[c] * diff; }
            let spec = blinn_specular(vec, i, n, r, nl, roughness, light.smooth);
            for c in 0..3 { spec_light[c] += light.spec[c] * spec; }
        }
    }
    let mut color = [0.0; 3];
    for c in 0..3 {
        color[c] = diff_light[c] * diffuse_color * (1.0 - specular_color)
            + spec_light[c] * specular_color;
    }
    color
}

fn flag_cmp_order(sl: &StudioLight) -> i32 {
    if sl.flag & STUDIOLIGHT_EXTERNAL_FILE != 0 { 1 } else { 0 }
}

/// Default solid lights (BKE_studiolight_default values).
pub fn studiolight_default() -> ([SolidLight; 4], [f32; 3]) {
    let make = |smooth: f32, col: [f32; 3], spec: [f32; 3], vec: [f32; 3]| SolidLight {
        flag: 1, smooth,
        col: [col[0], col[1], col[2], 0.0],
        spec: [spec[0], spec[1], spec[2], 0.0],
        vec: [vec[0], vec[1], vec[2], 0.0],
    };
    ([
        make(0.526620, [0.033103; 3], [0.266761; 3], [-0.352546, 0.170931, -0.920051]),
        make(0.0, [0.521083, 0.538226, 0.538226], [0.599030; 3], [-0.408163, 0.346939, 0.844415]),
        make(0.478261, [0.038403, 0.034357, 0.049530], [0.106102, 0.125981, 0.158523],
             [0.521739, 0.826087, 0.212999]),
        make(0.2, [0.090838, 0.082080, 0.072255], [0.106535, 0.084771, 0.066080],
             [0.624519, -0.562067, -0.542269]),
    ], [0.0; 3])
}

fn alpha_circle_mask(u: f32, v: f32, inner_edge: f32, outer_edge: f32) -> u32 {
    let co = [u - 0.5, v - 0.5];
    let dist = (co[0] * co[0] + co[1] * co[1]).sqrt();
    let alpha = 1.0 + (inner_edge - dist) / (outer_edge - inner_edge);
    let mask = (255.0 * alpha.clamp(0.0, 1.0)).floor() as u32;
    mask << 24
}

const STUDIOLIGHT_DIAMETER: f32 = 0.95;
fn rescale_coord(x: f32) -> f32 {
    x / STUDIOLIGHT_DIAMETER - (1.0 - STUDIOLIGHT_DIAMETER) / 2.0
}
fn sphere_normal_from_uv(u: f32, v: f32) -> [f32; 3] {
    let x = u * 2.0 - 1.0;
    let y = v * 2.0 - 1.0;
    let dist2 = x * x + y * y;
    [x, y, (1.0 - dist2).sqrt()]
}
fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.max(0.0).powf(1.0 / 2.4) - 0.055 }
}
fn rgb_to_cpack(r: f32, g: f32, b: f32) -> u32 {
    let to_byte = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u32;
    to_byte(r) | (to_byte(g) << 8) | (to_byte(b) << 16)
}

/// Loaded image data handed to ensure_flag (ImBuf/OpenEXR upstream).
#[derive(Default)]
pub struct LoadedImage {
    pub diffuse: Option<ImageBuffer>,
    pub specular: Option<ImageBuffer>,
    pub failed: bool,
}

impl StudioLights {
    fn create(&mut self, flag: i32) -> usize {
        self.last_id += 1;
        let sl = StudioLight::new(self.last_id, flag, &mut self.next_icon_id);
        self.lights.push(sl);
        self.lights.len() - 1
    }

    /// Add a file if its extension fits the type; `.sl` content is passed
    /// in `solid_light_text` for studio lights. Returns the index.
    pub fn add_file(&mut self, filepath: &str, flag: i32,
                    solid_light_text: Option<&str>) -> Option<usize> {
        let filename = file_part(filepath);
        let is_studio_sl = flag & STUDIOLIGHT_TYPE_STUDIO != 0 && extension_check(filename, ".sl");
        let is_image = IMAGE_EXTENSIONS.iter().any(|ext| extension_check(filename, ext));
        if !(is_studio_sl || is_image) {
            return None;
        }
        let index = self.create(STUDIOLIGHT_EXTERNAL_FILE | flag);
        let sl = &mut self.lights[index];
        sl.name = filename.to_string();
        sl.filepath = filepath.to_string();
        if flag & STUDIOLIGHT_TYPE_STUDIO != 0 {
            if let Some(text) = solid_light_text {
                let (mut light, mut ambient) = (sl.light, sl.light_ambient);
                parse_solid_light(text, &mut light, &mut ambient);
                sl.light = light;
                sl.light_ambient = ambient;
            }
        }
        Some(index)
    }

    fn add_files(&mut self, files: &[(&str, Option<&str>)], flag: i32) {
        for (path, text) in files {
            self.add_file(path, flag, *text);
        }
    }

    /// Initialise: default internal light plus user/system datafile
    /// folders (file lists supplied by the caller), sorted internal-first
    /// then case-insensitive name.
    pub fn init(&mut self, user_studio: &[(&str, Option<&str>)], user_world: &[(&str, Option<&str>)],
                user_matcap: &[(&str, Option<&str>)], system_studio: &[(&str, Option<&str>)],
                system_world: &[(&str, Option<&str>)], system_matcap: &[(&str, Option<&str>)]) {
        let default_index = self.create(
            STUDIOLIGHT_INTERNAL | STUDIOLIGHT_TYPE_STUDIO | STUDIOLIGHT_SPECULAR_HIGHLIGHT_PASS);
        self.lights[default_index].name = "Default".to_string();
        self.add_files(user_studio, STUDIOLIGHT_TYPE_STUDIO | STUDIOLIGHT_USER_DEFINED
            | STUDIOLIGHT_SPECULAR_HIGHLIGHT_PASS);
        self.add_files(user_world, STUDIOLIGHT_TYPE_WORLD | STUDIOLIGHT_USER_DEFINED);
        self.add_files(user_matcap, STUDIOLIGHT_TYPE_MATCAP | STUDIOLIGHT_USER_DEFINED);
        self.add_files(system_studio, STUDIOLIGHT_TYPE_STUDIO | STUDIOLIGHT_SPECULAR_HIGHLIGHT_PASS);
        self.add_files(system_world, STUDIOLIGHT_TYPE_WORLD);
        self.add_files(system_matcap, STUDIOLIGHT_TYPE_MATCAP);
        self.lights.sort_by(|a, b| {
            flag_cmp_order(a).cmp(&flag_cmp_order(b))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        let (light, ambient) = studiolight_default();
        // The default light is the internal one named "Default".
        if let Some(sl) = self.lights.iter_mut()
            .find(|sl| sl.flag & STUDIOLIGHT_INTERNAL != 0 && sl.name == "Default") {
            sl.light = light;
            sl.light_ambient = ambient;
        }
    }

    pub fn free_all(&mut self) {
        for sl in &mut self.lights { sl.free(); }
        self.lights.clear();
    }
    pub fn refresh(&mut self) {
        // Caller re-runs init with fresh folder listings after this.
        self.free_all();
    }

    pub fn find_default(&self, flag: i32) -> Option<usize> {
        let default_name = if flag & STUDIOLIGHT_TYPE_WORLD != 0 {
            STUDIOLIGHT_WORLD_DEFAULT
        } else if flag & STUDIOLIGHT_TYPE_MATCAP != 0 {
            STUDIOLIGHT_MATCAP_DEFAULT
        } else { "" };
        self.lights.iter().position(|sl| sl.flag & flag != 0 && sl.name == default_name)
            .or_else(|| self.lights.iter().position(|sl| sl.flag & flag != 0))
    }

    pub fn find(&self, name: &str, flag: i32) -> Option<usize> {
        for (i, sl) in self.lights.iter().enumerate() {
            if sl.name == name {
                if sl.flag & flag != 0 { return Some(i); }
                return self.find_default(flag);
            }
        }
        self.find_default(flag)
    }

    pub fn find_index(&self, index: i32, flag: i32) -> Option<usize> {
        self.lights.iter().position(|sl| sl.index == index)
            .or_else(|| self.find_default(flag))
    }

    /// Ensure image/GPU state for `flag`; `load` supplies image data when
    /// the external image must be (re)loaded, and `working_space` is the
    /// current color-management working space name.
    pub fn ensure_flag<F: FnMut(&StudioLight) -> LoadedImage>(
        &mut self, index: usize, flag: i32, working_space: &str, mut load: F) {
        let sl = &mut self.lights[index];
        if sl.equirect_working_space != working_space {
            sl.free_image_buffers();
            sl.free_gpu_textures();
            sl.equirect_working_space = working_space.to_string();
        }
        if sl.flag & flag == flag { return; }
        if flag & STUDIOLIGHT_EXTERNAL_IMAGE_LOADED != 0 {
            let loaded = load(sl);
            Self::load_equirect_image(sl, loaded);
        }
        if flag & STUDIOLIGHT_EQUIRECT_RADIANCE_GPUTEXTURE != 0 {
            if sl.flag & STUDIOLIGHT_EXTERNAL_FILE != 0 {
                // Texture creation from the radiance buffer upstream.
                sl.equirect_radiance_gpu_texture = sl.equirect_radiance_buffer.is_some();
            }
            sl.flag |= STUDIOLIGHT_EQUIRECT_RADIANCE_GPUTEXTURE;
        }
        if flag & STUDIOLIGHT_MATCAP_DIFFUSE_GPUTEXTURE != 0 {
            if sl.flag & STUDIOLIGHT_EXTERNAL_FILE != 0 && sl.flag & STUDIOLIGHT_TYPE_MATCAP != 0 {
                sl.matcap_diffuse.has_gpu_texture = sl.matcap_diffuse.ibuf.is_some();
            }
            sl.flag |= STUDIOLIGHT_MATCAP_DIFFUSE_GPUTEXTURE;
        }
        if flag & STUDIOLIGHT_MATCAP_SPECULAR_GPUTEXTURE != 0 {
            if sl.flag & STUDIOLIGHT_EXTERNAL_FILE != 0 && sl.flag & STUDIOLIGHT_TYPE_MATCAP != 0
                && sl.matcap_specular.ibuf.is_some() {
                sl.matcap_specular.has_gpu_texture = true;
            }
            sl.flag |= STUDIOLIGHT_MATCAP_SPECULAR_GPUTEXTURE;
        }
    }

    fn load_equirect_image(sl: &mut StudioLight, loaded: LoadedImage) {
        if sl.flag & STUDIOLIGHT_EXTERNAL_FILE != 0 {
            let diffuse = match loaded.diffuse {
                Some(buffer) => buffer,
                None => {
                    // 1x1 fallback: magenta on failure/no passes, black
                    // when only a specular pass exists.
                    let color = if loaded.failed || loaded.specular.is_none() {
                        [1.0, 0.0, 1.0, 1.0]
                    } else { [0.0, 0.0, 0.0, 1.0] };
                    ImageBuffer::solid(color)
                }
            };
            if sl.flag & STUDIOLIGHT_TYPE_MATCAP != 0 {
                sl.matcap_diffuse.ibuf = Some(diffuse);
                if loaded.specular.is_some() {
                    sl.flag |= STUDIOLIGHT_SPECULAR_HIGHLIGHT_PASS;
                }
                sl.matcap_specular.ibuf = loaded.specular;
            } else {
                sl.equirect_radiance_buffer = Some(diffuse);
            }
        }
        sl.flag |= STUDIOLIGHT_EXTERNAL_IMAGE_LOADED;
    }

    /// Render a 96x96 preview icon; image data must already be ensured.
    pub fn preview(&mut self, index: usize, icon_id_type: i32) -> Vec<u32> {
        let size = STUDIOLIGHT_ICON_SIZE;
        let texel = 1.0 / size as f32;
        let mut buffer = vec![0u32; size * size];
        let sl = &self.lights[index];
        for py in 0..size {
            for px in 0..size {
                let x = (px as f32 + 0.5) * texel;
                let y = (py as f32 + 0.5) * texel;
                let dx = rescale_coord(x);
                let dy = rescale_coord(y);
                let pixel = &mut buffer[py * size + px];
                match icon_id_type {
                    STUDIOLIGHT_ICON_ID_TYPE_IRRADIANCE => {
                        let mask = alpha_circle_mask(dx, dy, 0.5 - texel, 0.5);
                        if mask != 0 {
                            let mut normal = sphere_normal_from_uv(dx, dy);
                            normal.swap(1, 2);
                            normal[1] = -normal[1];
                            let color = lights_eval(sl, normal);
                            *pixel = rgb_to_cpack(linear_to_srgb(color[0]),
                                                  linear_to_srgb(color[1]),
                                                  linear_to_srgb(color[2])) | mask;
                        }
                    }
                    STUDIOLIGHT_ICON_ID_TYPE_MATCAP | STUDIOLIGHT_ICON_ID_TYPE_MATCAP_FLIPPED => {
                        let flipped = icon_id_type == STUDIOLIGHT_ICON_ID_TYPE_MATCAP_FLIPPED;
                        let mdx = if flipped { 1.0 - dx } else { dx };
                        if let Some(diffuse) = &sl.matcap_diffuse.ibuf {
                            let u = mdx * diffuse.width as f32 - 1.0;
                            let v = dy * diffuse.height as f32 - 1.0;
                            let mut color = diffuse.sample_nearest_border(u, v);
                            if let Some(specular) = &sl.matcap_specular.ibuf {
                                let spec = specular.sample_nearest_border(u, v);
                                for c in 0..3 { color[c] += spec[c]; }
                            }
                            let mask = alpha_circle_mask(dx, dy, 0.5 - texel, 0.5);
                            *pixel = rgb_to_cpack(linear_to_srgb(color[0]),
                                                  linear_to_srgb(color[1]),
                                                  linear_to_srgb(color[2])) | mask;
                        }
                    }
                    _ => { // radiance
                        let mask = alpha_circle_mask(dx, dy, 0.5 - texel, 0.5);
                        if mask != 0 {
                            if let Some(ibuf) = &sl.equirect_radiance_buffer {
                                let normal = sphere_normal_from_uv(dx, dy);
                                let mut direction = reflect([0.0, 0.0, -1.0], normal);
                                direction.swap(1, 2);
                                direction[1] = -direction[1];
                                let color = calculate_radiance(ibuf, direction);
                                *pixel = rgb_to_cpack(linear_to_srgb(color[0]),
                                                      linear_to_srgb(color[1]),
                                                      linear_to_srgb(color[2])) | mask;
                            }
                        }
                    }
                }
            }
        }
        self.lights[index].free_temp_resources();
        buffer
    }

    /// Remove a user-defined light; others are kept.
    pub fn remove(&mut self, index: usize) -> bool {
        if self.lights[index].flag & STUDIOLIGHT_USER_DEFINED != 0 {
            let mut sl = self.lights.remove(index);
            sl.free();
            true
        } else { false }
    }

    pub fn load(&mut self, filepath: &str, light_type: i32,
                solid_light_text: Option<&str>) -> Option<usize> {
        self.add_file(filepath, light_type | STUDIOLIGHT_USER_DEFINED, solid_light_text)
    }

    /// Create a user studio light and return (index, .sl text to write).
    pub fn create_user(&mut self, filepath: &str, light: [SolidLight; 4],
                       ambient: [f32; 3]) -> (usize, String) {
        let index = self.create(STUDIOLIGHT_EXTERNAL_FILE | STUDIOLIGHT_USER_DEFINED
            | STUDIOLIGHT_TYPE_STUDIO | STUDIOLIGHT_SPECULAR_HIGHLIGHT_PASS);
        let sl = &mut self.lights[index];
        sl.name = file_part(filepath).to_string();
        sl.filepath = filepath.to_string();
        sl.light = light;
        sl.light_ambient = ambient;
        (index, write_solid_light(&light, &ambient))
    }

    pub fn set_free_function(&mut self, index: usize,
                             free_function: Option<Box<dyn FnMut(&mut StudioLight)>>) {
        self.lights[index].free_function = free_function;
    }

    pub fn unset_icon_id(&mut self, index: usize, icon_id: i32) {
        let sl = &mut self.lights[index];
        if sl.icon_id_radiance == icon_id { sl.icon_id_radiance = 0; }
        if sl.icon_id_irradiance == icon_id { sl.icon_id_irradiance = 0; }
        if sl.icon_id_matcap == icon_id { sl.icon_id_matcap = 0; }
        if sl.icon_id_matcap_flipped == icon_id { sl.icon_id_matcap_flipped = 0; }
    }
}

/// Editing stand-in from user preferences (BKE_studiolight_studio_edit_get).
pub fn studio_edit_get(user_light: [SolidLight; 4], user_ambient: [f32; 3]) -> StudioLight {
    let mut next_icon = 0;
    let mut sl = StudioLight::new(0, STUDIOLIGHT_TYPE_STUDIO
        | STUDIOLIGHT_SPECULAR_HIGHLIGHT_PASS, &mut next_icon);
    sl.light = user_light;
    sl.light_ambient = user_ambient;
    sl
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sl_round_trip() {
        let (light, ambient) = studiolight_default();
        let text = write_solid_light(&light, &[0.1, 0.2, 0.3]);
        let mut parsed = [SolidLight::default(); 4];
        let mut parsed_ambient = [0.0; 3];
        parse_solid_light(&text, &mut parsed, &mut parsed_ambient);
        assert_eq!(parsed_ambient, [0.1, 0.2, 0.3]);
        assert!((parsed[1].col[0] - light[1].col[0]).abs() < 1e-6);
        assert_eq!(parsed[0].flag, 1);
        let _ = ambient;
    }
    #[test]
    fn registry_find_and_defaults() {
        let mut lights = StudioLights::default();
        lights.init(&[], &[("world/forest.exr", None)], &[("matcap/basic_1.exr", None)],
                    &[], &[("world/city.exr", None)], &[]);
        assert_eq!(lights.lights[0].name, "Default"); // internal first
        let world = lights.find_default(STUDIOLIGHT_TYPE_WORLD).unwrap();
        assert_eq!(lights.lights[world].name, "forest.exr");
        let matcap = lights.find("missing.exr", STUDIOLIGHT_TYPE_MATCAP).unwrap();
        assert_eq!(lights.lights[matcap].name, "basic_1.exr");
        // Wrong type for an existing name falls back to that type's default.
        let fallback = lights.find("forest.exr", STUDIOLIGHT_TYPE_MATCAP).unwrap();
        assert_eq!(lights.lights[fallback].name, "basic_1.exr");
        assert!(lights.add_file("notes.txt", STUDIOLIGHT_TYPE_WORLD, None).is_none());
    }
    #[test]
    fn ensure_flag_fallback_and_preview() {
        let mut lights = StudioLights::default();
        let index = lights.load("matcap/thing.exr", STUDIOLIGHT_TYPE_MATCAP, None).unwrap();
        lights.ensure_flag(index, STUDIOLIGHT_EXTERNAL_IMAGE_LOADED, "Linear", |_sl| {
            LoadedImage { diffuse: None, specular: None, failed: true }
        });
        let sl = &lights.lights[index];
        assert_eq!(sl.matcap_diffuse.ibuf.as_ref().unwrap().pixels[0], [1.0, 0.0, 1.0, 1.0]);
        let icon = lights.preview(index, STUDIOLIGHT_ICON_ID_TYPE_MATCAP);
        assert_eq!(icon.len(), 96 * 96);
        assert_ne!(icon[48 * 96 + 48] & 0xff00_0000, 0); // centre has alpha
        // Temp resources freed after preview (not used in viewport).
        assert!(lights.lights[index].matcap_diffuse.ibuf.is_none());
    }
    #[test]
    fn lights_eval_and_direction() {
        let (light, ambient) = studiolight_default();
        let sl = studio_edit_get(light, ambient);
        let color = lights_eval(&sl, [0.0, 0.0, 1.0]);
        assert!(color.iter().all(|c| c.is_finite() && *c >= 0.0));
        let uv = direction_to_equirect([0.0, 0.0, 1.0]);
        assert!((uv[1] - 1.0).abs() < 1e-6);
    }
}
