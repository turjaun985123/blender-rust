//! Rust port of upstream Blender file `intern/cycles/util/colorspace.cpp` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/colorspace.cpp";
pub const ORIGINAL_LINES: u32 = 963;
pub const STATUS: &str = "written-partial: OpenColorIO config/processors replaced by local registry with matrix processors; TBB parallel_for replaced by sequential chunking";

//! Colorspace manager: builtin spaces, detection, interop IDs, pixel
//! conversion to scene linear, and XYZ matrices. OpenColorIO is replaced
//! by a local config registry (spaces with data flag, aliases and an
//! optional matrix processor); all decision logic follows upstream.
use std::collections::HashMap;
use std::sync::Mutex;

pub const U_COLORSPACE_AUTO: &str = "";
pub const U_COLORSPACE_DATA: &str = "data";
pub const U_COLORSPACE_SCENE_LINEAR: &str = "scene_linear";
pub const U_COLORSPACE_SCENE_LINEAR_SRGB: &str = "scene_linear_srgb";
pub const U_COLORSPACE_SRGB: &str = "__builtin_srgb";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub x: [f32; 4], pub y: [f32; 4], pub z: [f32; 4] }
impl Transform {
    pub const IDENTITY: Self = Self { x: [1.0,0.0,0.0,0.0], y: [0.0,1.0,0.0,0.0], z: [0.0,0.0,1.0,0.0] };
    pub fn rows(&self) -> [[f32; 4]; 3] { [self.x, self.y, self.z] }
    pub fn mul(&self, o: &Transform) -> Transform {
        // (self * o) applies o first, matching transform composition upstream.
        let a = self.rows(); let b = o.rows();
        let mut r = [[0.0f32; 4]; 3];
        for i in 0..3 {
            for j in 0..3 {
                r[i][j] = a[i][0]*b[0][j] + a[i][1]*b[1][j] + a[i][2]*b[2][j];
            }
            r[i][3] = a[i][0]*b[0][3] + a[i][1]*b[1][3] + a[i][2]*b[2][3] + a[i][3];
        }
        Transform { x: r[0], y: r[1], z: r[2] }
    }
    pub fn inverse(&self) -> Transform {
        let m = self.rows();
        let (a,b,c) = (m[0][0],m[0][1],m[0][2]);
        let (d,e,f) = (m[1][0],m[1][1],m[1][2]);
        let (g,h,i) = (m[2][0],m[2][1],m[2][2]);
        let det = a*(e*i-f*h) - b*(d*i-f*g) + c*(d*h-e*g);
        let s = if det != 0.0 { 1.0 / det } else { 0.0 };
        let inv = [
            [(e*i-f*h)*s, (c*h-b*i)*s, (b*f-c*e)*s],
            [(f*g-d*i)*s, (a*i-c*g)*s, (c*d-a*f)*s],
            [(d*h-e*g)*s, (b*g-a*h)*s, (a*e-b*d)*s],
        ];
        let t = [m[0][3], m[1][3], m[2][3]];
        let mut r = [[0.0f32; 4]; 3];
        for row in 0..3 {
            r[row][..3].copy_from_slice(&inv[row]);
            r[row][3] = -(inv[row][0]*t[0] + inv[row][1]*t[1] + inv[row][2]*t[2]);
        }
        Transform { x: r[0], y: r[1], z: r[2] }
    }
    pub fn transposed_inverse(&self) -> Transform {
        let inv = self.inverse().rows();
        Transform {
            x: [inv[0][0], inv[1][0], inv[2][0], 0.0],
            y: [inv[0][1], inv[1][1], inv[2][1], 0.0],
            z: [inv[0][2], inv[1][2], inv[2][2], 0.0],
        }
    }
    pub fn apply_rgb(&self, c: [f32; 3]) -> [f32; 3] {
        self.rows().map(|r| r[0]*c[0] + r[1]*c[1] + r[2]*c[2] + r[3])
    }
    pub fn equal_threshold(&self, o: &Transform, eps: f32) -> bool {
        self.rows().iter().zip(o.rows()).all(|(a, b)|
            a.iter().zip(b).all(|(x, y)| (x - y).abs() <= eps))
    }
}
pub fn make_transform(v: [f32; 12]) -> Transform {
    Transform { x: [v[0],v[1],v[2],v[3]], y: [v[4],v[5],v[6],v[7]], z: [v[8],v[9],v[10],v[11]] }
}

// ---- local OCIO stand-in ----
#[derive(Clone, Debug)]
pub struct ColorSpace {
    pub name: String,
    pub is_data: bool,
    pub aliases: Vec<String>,
    /// Matrix converting this space to scene linear, if representable.
    pub to_scene_linear: Option<Transform>,
}
#[derive(Clone, Debug, Default)]
pub struct Config {
    pub spaces: Vec<ColorSpace>,
    pub roles: HashMap<String, String>,
    pub scene_linear_name: String,
}
impl Config {
    pub fn get_color_space(&self, name: &str) -> Option<&ColorSpace> {
        self.spaces.iter().find(|s| s.name == name || s.aliases.iter().any(|a| a == name))
    }
    pub fn has_role(&self, role: &str) -> bool { self.roles.contains_key(role) }
    pub fn role_colorspace(&self, role: &str) -> Option<&str> {
        self.roles.get(role).map(|s| s.as_str())
    }
    /// Raw fallback config: scene_linear is linear Rec.709, no other spaces.
    pub fn create_raw() -> Self {
        let mut roles = HashMap::new();
        roles.insert("scene_linear".to_string(), "scene_linear".to_string());
        Self {
            spaces: vec![ColorSpace { name: "scene_linear".into(), is_data: false,
                aliases: vec!["lin_rec709_scene".into()],
                to_scene_linear: Some(Transform::IDENTITY) }],
            roles,
            scene_linear_name: "scene_linear".into(),
        }
    }
}
static CURRENT_CONFIG: Mutex<Option<Config>> = Mutex::new(None);
pub fn set_current_config(c: Option<Config>) {
    *CURRENT_CONFIG.lock().unwrap() = c;
    check_invalidate_caches();
}
fn current_config() -> Option<Config> { CURRENT_CONFIG.lock().unwrap().clone() }

// ---- caches ----
#[derive(Default)]
struct Caches {
    processors: HashMap<String, Option<Transform>>,
    colorspaces: HashMap<String, String>,
    xyz_hash: String,
    interop_done: bool,
    interop: &'static str,
    interop_srgb: &'static str,
    config_scene_linear: String,
    config_id: usize,
}
static CACHES: Mutex<Option<Caches>> = Mutex::new(None);
static CONFIG_COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn with_caches<R>(f: impl FnOnce(&mut Caches) -> R) -> R {
    let mut g = CACHES.lock().unwrap();
    f(g.get_or_insert_with(Caches::default))
}
fn check_invalidate_caches() {
    let Some(config) = current_config() else { return };
    let Some(scene_linear) = config.get_color_space("scene_linear") else { return };
    let name = scene_linear.name.clone();
    with_caches(|c| {
        if c.config_scene_linear != name {
            c.config_scene_linear = name;
            c.config_id = CONFIG_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            c.processors.clear();
            c.colorspaces.clear();
            c.interop_done = false;
            c.interop = "";
            c.interop_srgb = "";
            c.xyz_hash.clear();
        }
    });
}

pub struct ColorSpaceManager;
impl ColorSpaceManager {
    /// Processor matrix for a space, None for data/scene-linear/unknown.
    fn get_processor(colorspace: &str) -> Option<Transform> {
        debug_assert!(colorspace != U_COLORSPACE_SCENE_LINEAR_SRGB
                      && colorspace != U_COLORSPACE_AUTO);
        if colorspace == U_COLORSPACE_DATA || colorspace == U_COLORSPACE_SCENE_LINEAR {
            return None;
        }
        let config = current_config()?;
        let scene_linear_interop_id = Self::get_scene_linear_interop_id(false);
        if let Some(cached) = with_caches(|c| c.processors.get(colorspace).copied()) {
            return cached;
        }
        let result = if colorspace == U_COLORSPACE_SRGB {
            // sRGB transfer handled separately; only primaries matrix here.
            if scene_linear_interop_id == "lin_rec709_scene" {
                None
            } else {
                Some(Self::get_xyz_to_scene_linear_rgb()
                    .mul(&Self::get_xyz_to_rec709().inverse()))
            }
        } else {
            config.get_color_space(colorspace).and_then(|s| s.to_scene_linear)
        };
        with_caches(|c| { c.processors.insert(colorspace.to_string(), result); });
        result
    }
    fn has_processor(colorspace: &str) -> bool {
        // Upstream distinguishes "processor exists" from identity matrix;
        // a known space with a matrix (even identity) counts.
        if Self::get_processor(colorspace).is_some() { return true; }
        current_config().map_or(false, |c| c.get_color_space(colorspace)
            .map_or(false, |s| s.to_scene_linear.is_some()))
    }
    pub fn colorspace_is_data(colorspace: &str) -> bool {
        if colorspace == U_COLORSPACE_DATA { return true; }
        if [U_COLORSPACE_AUTO, U_COLORSPACE_SCENE_LINEAR,
            U_COLORSPACE_SCENE_LINEAR_SRGB, U_COLORSPACE_SRGB].contains(&colorspace) {
            return false;
        }
        current_config().and_then(|c| c.get_color_space(colorspace).map(|s| s.is_data))
            .unwrap_or(false)
    }
    pub fn colorspace_interop_id(colorspace: &str) -> Option<&'static str> {
        if colorspace == U_COLORSPACE_AUTO { return None; }
        if colorspace == U_COLORSPACE_DATA { return Some("data"); }
        if colorspace == U_COLORSPACE_SRGB { return Some("srgb_rec709_scene"); }
        if colorspace == U_COLORSPACE_SCENE_LINEAR {
            let id = Self::get_scene_linear_interop_id(false);
            if id != "unknown" { return Some(id); }
        } else if colorspace == U_COLORSPACE_SCENE_LINEAR_SRGB {
            let id = Self::get_scene_linear_interop_id(true);
            if id != "unknown" { return Some(id); }
        }
        let config = current_config()?;
        let space = config.get_color_space(colorspace)?;
        if space.is_data { return Some("data"); }
        const INTEROP_IDS: &[&str] = &[
            "lin_rec709_scene", "lin_p3d65_scene", "lin_rec2020_scene",
            "lin_adobergb_scene", "lin_ap1_scene", "lin_ap0_scene",
            "lin_ciexyzd65_scene", "srgb_rec709_scene", "g22_rec709_scene",
            "g18_rec709_scene", "srgb_ap1_scene", "g22_ap1_scene",
            "srgb_p3d65_scene", "g22_adobergb_scene",
        ];
        for id in INTEROP_IDS {
            if space.aliases.iter().any(|a| a.eq_ignore_ascii_case(id)) {
                return Some(id);
            }
        }
        None
    }
    pub fn detect_known_colorspace(colorspace_in: &str, file_colorspace: &str,
                                   _file_format: &str, is_float: bool) -> String {
        let mut colorspace = colorspace_in.to_string();
        let config = current_config();
        if let Some(config) = &config {
            if colorspace == U_COLORSPACE_AUTO {
                if !file_colorspace.is_empty()
                    && config.get_color_space(file_colorspace).is_some() {
                    colorspace = file_colorspace.to_string();
                } else {
                    let role = if is_float { "default_float" } else { "default_byte" };
                    let role_cs = config.role_colorspace(role)
                        .or_else(|| config.role_colorspace("default"));
                    if let Some(cs) = role_cs { colorspace = cs.to_string(); }
                }
            }
        }
        if colorspace == U_COLORSPACE_AUTO {
            let is_srgb = !is_float
                || file_colorspace == "srgb_rec709_scene"
                || file_colorspace == "srgb_rec709_display";
            colorspace = if !is_srgb {
                U_COLORSPACE_SCENE_LINEAR.into()
            } else if Self::get_scene_linear_interop_id(false) == "lin_rec709_scene" {
                U_COLORSPACE_SCENE_LINEAR_SRGB.into()
            } else {
                U_COLORSPACE_SRGB.into()
            };
        }
        if [U_COLORSPACE_SRGB, U_COLORSPACE_SCENE_LINEAR,
            U_COLORSPACE_SCENE_LINEAR_SRGB, U_COLORSPACE_DATA]
            .contains(&colorspace.as_str()) {
            return colorspace;
        }
        if Self::colorspace_is_data(&colorspace) {
            return U_COLORSPACE_DATA.into();
        }
        if config.is_none() {
            // Built without OCIO upstream: warn and fall back.
            return U_COLORSPACE_SCENE_LINEAR.into();
        }
        check_invalidate_caches();
        if let Some(cached) = with_caches(|c| c.colorspaces.get(&colorspace).cloned()) {
            return cached;
        }
        let (is_scene_linear, is_scene_linear_srgb) = Self::is_builtin_colorspace(&colorspace);
        let result = if is_scene_linear {
            U_COLORSPACE_SCENE_LINEAR.to_string()
        } else if is_scene_linear_srgb {
            U_COLORSPACE_SCENE_LINEAR_SRGB.to_string()
        } else if !Self::has_processor(&colorspace) {
            U_COLORSPACE_SCENE_LINEAR.to_string()
        } else {
            colorspace.clone()
        };
        with_caches(|c| { c.colorspaces.insert(colorspace, result.clone()); });
        result
    }
    fn is_builtin_colorspace(colorspace: &str) -> (bool, bool) {
        let Some(processor) = Self::get_processor(colorspace) else {
            return (false, false);
        };
        let mut is_scene_linear = true;
        let mut is_scene_linear_srgb = true;
        for i in 0..256 {
            let v = i as f32 / 255.0;
            let cr = processor.apply_rgb([v, 0.0, 0.0]);
            let cg = processor.apply_rgb([0.0, v, 0.0]);
            let cb = processor.apply_rgb([0.0, 0.0, v]);
            let cw = processor.apply_rgb([v, v, v]);
            if cr[1].abs() > 1e-5 || cr[2].abs() > 1e-5 || cg[0].abs() > 1e-5
                || cg[2].abs() > 1e-5 || cb[0].abs() > 1e-5 || cb[1].abs() > 1e-5 {
                return (false, false);
            }
            if !compare_floats(cr[0], cw[0]) || !compare_floats(cg[1], cw[1])
                || !compare_floats(cb[2], cw[2]) {
                return (false, false);
            }
            if !compare_floats(cw[0], cw[1]) || !compare_floats(cw[1], cw[2]) {
                return (false, false);
            }
            let out_v = (cw[0] + cw[1] + cw[2]) / 3.0;
            if !compare_floats_eps(v, out_v, 1e-6) { is_scene_linear = false; }
            if !compare_floats_eps(srgb_to_linear(v), out_v, 1e-4) {
                is_scene_linear_srgb = false;
            }
        }
        (is_scene_linear, is_scene_linear_srgb)
    }
    pub fn to_scene_linear<T: Pixel>(colorspace: &str, pixels: &mut [T],
        width: i64, height: i64, y_stride: i64, is_rgba: bool,
        compress_as_srgb: bool, ignore_alpha: bool)
    {
        if current_config().is_none() && colorspace != U_COLORSPACE_SRGB {
            // No OCIO upstream: no-op. Builtin sRGB still converts here,
            // which is the useful subset of the OCIO path.
            if colorspace == U_COLORSPACE_DATA
                || colorspace == U_COLORSPACE_SCENE_LINEAR {
                // Still need compress handling below via processor_apply.
            } else {
                return;
            }
        }
        let processor = Self::get_processor(colorspace);
        let expand_from_srgb = colorspace == U_COLORSPACE_SRGB;
        processor_apply_pixels(processor, pixels, width, height, y_stride,
                               is_rgba, ignore_alpha, compress_as_srgb, expand_from_srgb);
    }
    pub fn free_memory() {
        with_caches(|c| {
            c.colorspaces.clear();
            c.processors.clear();
        });
        set_current_config(None);
    }
    pub fn init_fallback_config() {
        set_current_config(Some(Config::create_raw()));
    }
    pub fn get_xyz_to_rec709() -> Transform {
        make_transform([3.2409699,-1.5373832,-0.4986108,0.0,
                        -0.9692436,1.8759675,0.0415551,0.0,
                        0.0556301,-0.2039770,1.0569715,0.0])
    }
    pub fn get_xyz_to_rec2020() -> Transform {
        make_transform([1.7166512,-0.3556708,-0.2533663,0.0,
                        -0.6666844,1.6164812,0.0157685,0.0,
                        0.0176399,-0.0427706,0.9421031,0.0])
    }
    pub fn get_xyz_to_acescg() -> Transform {
        make_transform([0.652238,0.128237,0.169983,0.0,
                        0.267672,0.674340,0.057988,0.0,
                        -0.005382,0.001369,1.093071,0.0]).inverse()
    }
    fn to_scene_linear_transform(config: &Config, colorspace: &str) -> Option<Transform> {
        // Processor from scene_linear to `colorspace`, probed on basis rows
        // then transposed-inverted, as upstream.
        let space = config.get_color_space(colorspace)?;
        let to_scene = space.to_scene_linear?;
        let from_scene = to_scene.inverse();
        let mut probed = Transform::IDENTITY;
        probed.x[..3].copy_from_slice(&from_scene.apply_rgb([1.0, 0.0, 0.0]));
        probed.y[..3].copy_from_slice(&from_scene.apply_rgb([0.0, 1.0, 0.0]));
        probed.z[..3].copy_from_slice(&from_scene.apply_rgb([0.0, 0.0, 1.0]));
        Some(probed.transposed_inverse())
    }
    pub fn get_xyz_to_scene_linear_rgb() -> Transform {
        let xyz_to_rgb = Self::get_xyz_to_rec709();
        let Some(config) = current_config() else { return xyz_to_rgb };
        if !config.has_role("scene_linear") { return xyz_to_rgb; }
        if config.has_role("aces_interchange") {
            let Some(aces_to_rgb) = Self::to_scene_linear_transform(&config, "aces_interchange")
                else { return xyz_to_rgb };
            let aces_ap0_to_xyz = make_transform(
                [0.938280,-0.004451,0.016628,0.0,
                 0.337369,0.729522,-0.066890,0.0,
                 0.001174,-0.003711,1.091595,0.0]);
            return aces_to_rgb.mul(&aces_ap0_to_xyz.inverse());
        }
        if config.has_role("XYZ") {
            if let Some(t) = Self::to_scene_linear_transform(&config, "XYZ") {
                return t;
            }
        }
        xyz_to_rgb
    }
    pub fn get_xyz_to_scene_linear_rgb_string() -> String {
        check_invalidate_caches();
        with_caches(|c| {
            if c.xyz_hash.is_empty() {
                let t = Self::get_xyz_to_scene_linear_rgb();
                let vals: Vec<String> = t.rows().iter().flatten()
                    .map(|v| format_g4(*v)).collect();
                c.xyz_hash = vals.join("_");
            }
            c.xyz_hash.clone()
        })
    }
    pub fn get_scene_linear_interop_id(srgb_encoded: bool) -> &'static str {
        if current_config().is_none() {
            return "lin_rec709_scene";
        }
        check_invalidate_caches();
        with_caches(|c| {
            if !c.interop_done {
                let xyz = Self::get_xyz_to_scene_linear_rgb();
                let (lin, srgb) =
                    if xyz.equal_threshold(&Self::get_xyz_to_rec709(), 0.0001) {
                        ("lin_rec709_scene", "srgb_rec709_scene")
                    } else if xyz.equal_threshold(&Self::get_xyz_to_rec2020(), 0.0001) {
                        ("lin_rec2020_scene", "srgb_rec2020_scene")
                    } else if xyz.equal_threshold(&Self::get_xyz_to_acescg(), 0.0001) {
                        ("lin_ap1_scene", "srgb_ap1_scene")
                    } else {
                        ("unknown", "unknown")
                    };
                c.interop = lin;
                c.interop_srgb = srgb;
                c.interop_done = true;
            }
            if srgb_encoded { c.interop_srgb } else { c.interop }
        })
    }
}
fn compare_floats(a: f32, b: f32) -> bool { compare_floats_eps(a, b, 1e-6) }
fn compare_floats_eps(a: f32, b: f32, eps: f32) -> bool {
    // compare_floats(a, b, eps, 64): relative eps or 64 ULP, approximated.
    (a - b).abs() <= eps * a.abs().max(b.abs()).max(1.0)
        || (a.to_bits() as i64 - b.to_bits() as i64).abs() <= 64
}
pub fn srgb_to_linear(c: f32) -> f32 {
    if c < 0.04045 { if c < 0.0 { 0.0 } else { c / 12.92 } }
    else { ((c + 0.055) / 1.055).powf(2.4) }
}
pub fn linear_to_srgb(c: f32) -> f32 {
    if c < 0.0031308 { if c < 0.0 { 0.0 } else { c * 12.92 } }
    else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}
/// %.4g formatting for the texture-cache hash string.
pub fn format_g4(v: f32) -> String {
    if v == 0.0 { return "0".to_string(); }
    let a = (v as f64).abs();
    if (0.0001..10000.0).contains(&a) {
        let decimals = (3 - a.log10().floor() as i32).max(0) as usize;
        let s = format!("{:.*}", decimals, v);
        let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
        if s == "-0" { "0".to_string() } else { s }
    } else {
        let s = format!("{:.3e}", v);
        let (mant, exp) = s.split_once('e').unwrap();
        let mant = mant.trim_end_matches('0').trim_end_matches('.');
        format!("{}e{:+03}", mant, exp.parse::<i32>().unwrap_or(0))
    }
}
pub trait Pixel: Copy {
    fn to_float(self) -> f32;
    fn from_float(v: f32) -> Self;
}
impl Pixel for u8 {
    fn to_float(self) -> f32 { self as f32 / 255.0 }
    fn from_float(v: f32) -> Self { (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8 }
}
impl Pixel for u16 {
    fn to_float(self) -> f32 { self as f32 / 65535.0 }
    fn from_float(v: f32) -> Self { (v.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16 }
}
impl Pixel for f32 {
    fn to_float(self) -> f32 { self }
    fn from_float(v: f32) -> Self { v }
}
/// Half pixel wrapper (upstream instantiates uchar/ushort/half/float).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HalfPixel(pub u16);
impl Pixel for HalfPixel {
    fn to_float(self) -> f32 {
        let bits = self.0 as u32;
        let sign = (bits & 0x8000) << 16;
        let em = ((bits & 0x7fff) << 13) as i32;
        let normal = f32::from_bits((em + (112 << 23)) as u32);
        let denorm = f32::from_bits((em + (113 << 23)) as u32)
            - f32::from_bits((113 << 23) as u32);
        let f = if em < (1 << 23) { denorm } else { normal };
        f32::from_bits(f.to_bits() | sign)
    }
    fn from_float(v: f32) -> Self {
        let f_i = v.to_bits();
        let sign = f_i & 0x8000_0000;
        let abs_i = (f_i ^ sign) as i32;
        let res: u16 = if abs_i >= (127 + 16) << 23 {
            0x7c00
        } else if abs_i < (127 - 14) << 23 {
            let magic = ((127 - 15) + 14) << 23;
            let d = f32::from_bits(abs_i as u32) + f32::from_bits(magic as u32);
            (d.to_bits() as i32 - magic) as u16
        } else {
            let mant_odd = ((abs_i as u32 >> 13) & 1) as i32;
            ((abs_i + (0xfff - ((127 - 15) << 23)) + mant_odd) >> 13) as u16
        };
        HalfPixel(res | (sign >> 16) as u16)
    }
}
fn divide_up(a: i64, b: i64) -> i64 { (a + b - 1) / b }
fn processor_apply_pixels<T: Pixel>(processor: Option<Transform>, pixels: &mut [T],
    width: i64, height: i64, y_stride: i64, is_rgba: bool, ignore_alpha: bool,
    compress_as_srgb: bool, expand_from_srgb: bool)
{
    if width == 0 || height == 0 { return; }
    // Chunked like upstream (1M pixels) to bound temporary memory;
    // sequential here instead of parallel_for.
    let chunk_rows = divide_up((1024 * 1024i64).min(width * height), width).max(1);
    let num_chunks = divide_up(height, chunk_rows);
    for chunk in 0..num_chunks {
        let row = chunk * chunk_rows;
        let num_rows = chunk_rows.min(height - row);
        if is_rgba {
            let mut float_pixels = vec![[0.0f32; 4]; (num_rows * width) as usize];
            for j in 0..num_rows {
                for i in 0..width {
                    let idx = ((row + j) * y_stride + i * 4) as usize;
                    let mut v = [pixels[idx].to_float(), pixels[idx+1].to_float(),
                                 pixels[idx+2].to_float(), pixels[idx+3].to_float()];
                    if !ignore_alpha && !(v[3] <= 0.0 || v[3] == 1.0) {
                        let inv = 1.0 / v[3];
                        v[0] *= inv; v[1] *= inv; v[2] *= inv;
                    }
                    if expand_from_srgb {
                        v[0] = srgb_to_linear(v[0]);
                        v[1] = srgb_to_linear(v[1]);
                        v[2] = srgb_to_linear(v[2]);
                    }
                    float_pixels[(j * width + i) as usize] = v;
                }
            }
            if let Some(p) = processor {
                for v in &mut float_pixels {
                    let rgb = p.apply_rgb([v[0], v[1], v[2]]);
                    v[0] = rgb[0]; v[1] = rgb[1]; v[2] = rgb[2];
                }
            }
            for j in 0..num_rows {
                for i in 0..width {
                    let idx = ((row + j) * y_stride + i * 4) as usize;
                    let mut v = float_pixels[(j * width + i) as usize];
                    if compress_as_srgb {
                        v[0] = linear_to_srgb(v[0]);
                        v[1] = linear_to_srgb(v[1]);
                        v[2] = linear_to_srgb(v[2]);
                    }
                    if !ignore_alpha && !(v[3] <= 0.0 || v[3] == 1.0) {
                        v[0] *= v[3]; v[1] *= v[3]; v[2] *= v[3];
                    }
                    for k in 0..4 { pixels[idx + k] = T::from_float(v[k]); }
                }
            }
        } else {
            let mut float_pixels = vec![[0.0f32; 3]; (num_rows * width) as usize];
            for j in 0..num_rows {
                for i in 0..width {
                    let idx = ((row + j) * y_stride + i) as usize;
                    let mut f = pixels[idx].to_float();
                    if expand_from_srgb { f = srgb_to_linear(f); }
                    float_pixels[(j * width + i) as usize] = [f, f, f];
                }
            }
            if let Some(p) = processor {
                for v in &mut float_pixels { *v = p.apply_rgb(*v); }
            }
            for j in 0..num_rows {
                for i in 0..width {
                    let idx = ((row + j) * y_stride + i) as usize;
                    let v = float_pixels[(j * width + i) as usize];
                    let mut f = (v[0] + v[1] + v[2]) / 3.0;
                    if compress_as_srgb { f = linear_to_srgb(f); }
                    pixels[idx] = T::from_float(f);
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn matrices_and_ids() {
        ColorSpaceManager::init_fallback_config();
        assert_eq!(ColorSpaceManager::get_scene_linear_interop_id(false), "lin_rec709_scene");
        assert_eq!(ColorSpaceManager::get_scene_linear_interop_id(true), "srgb_rec709_scene");
        assert_eq!(ColorSpaceManager::detect_known_colorspace("", "", "", false),
                   "scene_linear_srgb");
        assert_eq!(ColorSpaceManager::detect_known_colorspace("", "", "", true),
                   "scene_linear");
        assert!(ColorSpaceManager::colorspace_is_data("data"));
        assert_eq!(ColorSpaceManager::colorspace_interop_id("__builtin_srgb"),
                   Some("srgb_rec709_scene"));
        let s = ColorSpaceManager::get_xyz_to_scene_linear_rgb_string();
        assert!(s.starts_with("3.241_-1.537"), "{s}");
        assert_eq!(format_g4(0.0415551), "0.04156");
        assert_eq!(format_g4(1.0), "1");
    }
    #[test] fn srgb_pixels() {
        ColorSpaceManager::init_fallback_config();
        let mut px: Vec<f32> = vec![0.5, 0.5, 0.5, 1.0];
        ColorSpaceManager::to_scene_linear("__builtin_srgb", &mut px, 1, 1, 4,
                                           true, false, false);
        assert!((px[0] - srgb_to_linear(0.5)).abs() < 1e-6);
        assert_eq!(px[3], 1.0);
    }
}
