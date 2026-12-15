// Rust equivalent of upstream `source/blender/imbuf/IMB_colormanagement.hh` (Blender 7d892b4e), written from
// scratch; no upstream code copied. Self-contained: cross-module types are
// duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/IMB_colormanagement.hh";
pub const ORIGINAL_LINES: u32 = 683;
pub const STATUS: &str = "written-partial: OCIO processor/GPU GLSL behind OcioProcessorProvider trait; settings, matrices, luminance and transfer math implemented";

// Color-management public API: display/view/colorspace settings, config
// source, processors, scene-linear conversion matrices, luminance.

pub const BCM_CONFIG_FILE: &str = "config.ocio";
pub const MAX_COLORSPACE_NAME: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum ColorManagedDisplaySpace {
    #[default] Draw = 0,
    ImageOutput = 1,
    VideoOutput = 2,
    ColorInspection = 3,
    Scope = 4,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ColorManagedFileOutput { #[default] Image, Video }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum ColorManagedConfigSource {
    EnvBlenderOcio = 0,
    EnvOcio = 1,
    Project = 2,
    #[default] Blender = 3,
    Fallback = 4,
}
impl ColorManagedConfigSource {
    pub fn identifier(self) -> &'static str {
        match self {
            Self::EnvBlenderOcio => "BLENDER_OCIO",
            Self::EnvOcio => "OCIO",
            Self::Project => "PROJECT",
            Self::Blender => "BLENDER",
            Self::Fallback => "FALLBACK",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorManagedColorspaceSettings {
    pub name: String,
    pub interop_id: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ColorManagedViewSettings {
    pub flag: i32,
    pub look: String,
    pub view_transform: String,
    pub exposure: f32,
    pub gamma: f32,
    pub temperature: f32,
    pub tint: f32,
    pub has_curve_mapping: bool,
}
impl Default for ColorManagedViewSettings {
    fn default() -> Self {
        Self { flag: 0, look: String::new(), view_transform: String::new(),
            exposure: 0.0, gamma: 0.0, temperature: 0.0, tint: 0.0,
            has_curve_mapping: false }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorManagedDisplaySettings {
    pub display_device: String,
    pub emulation: i8,
}

/// 3x3 matrix, column-major (columns as in upstream float3x3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3(pub [[f32; 3]; 3]);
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
        for (i, col) in cols.iter_mut().enumerate() {
            *col = self.apply(o.0[i]);
        }
        Mat3(cols)
    }
    pub fn invert(&self) -> Mat3 {
        let c = &self.0;
        // Rows of the matrix.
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
        self.0.iter().enumerate().all(|(i, col)| {
            col.iter().enumerate().all(|(j, v)| {
                (v - if i == j { 1.0 } else { 0.0 }).abs() <= eps
            })
        })
    }
}

// Verified upstream matrices (column-major triples).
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

/// Scene-linear conversion state derived from the active config
/// (upstream `colorspace::` globals).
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
    /// Derive all matrices from xyz->scene-linear + luma (upstream
    /// colormanage_update_matrices).
    pub fn update(xyz_to_scene_linear: Mat3, luma: [f32; 3]) -> Self {
        let scene_linear_to_xyz = xyz_to_scene_linear.invert();
        let scene_linear_to_rec709 = XYZ_TO_REC709.mul(&scene_linear_to_xyz);
        let scene_linear_to_rec2020 = XYZ_TO_REC2020.mul(&scene_linear_to_xyz);
        let aces_to_scene_linear = xyz_to_scene_linear.mul(&ACES_TO_XYZ);
        let acescg_to_scene_linear = xyz_to_scene_linear.mul(&ACESCG_TO_XYZ);
        Self {
            luma_coefficients: luma,
            xyz_to_scene_linear,
            scene_linear_to_xyz,
            rec709_to_scene_linear: scene_linear_to_rec709.invert(),
            scene_linear_is_rec709: scene_linear_to_rec709.is_identity(0.0001),
            scene_linear_to_rec709,
            rec2020_to_scene_linear: scene_linear_to_rec2020.invert(),
            scene_linear_to_rec2020,
            scene_linear_to_aces: aces_to_scene_linear.invert(),
            aces_to_scene_linear,
            scene_linear_to_acescg: acescg_to_scene_linear.invert(),
            acescg_to_scene_linear,
        }
    }
    /// Default working space: scene-linear == linear Rec.709, so
    /// xyz->scene-linear is XYZ_TO_REC709 itself (upstream fallback
    /// config default), not its inverse.
    pub fn rec709_default() -> Self {
        Self::update(XYZ_TO_REC709, [0.2126, 0.7152, 0.0722])
    }
    pub fn luminance(&self, rgb: [f32; 3]) -> f32 {
        rgb[0] * self.luma_coefficients[0]
            + rgb[1] * self.luma_coefficients[1]
            + rgb[2] * self.luma_coefficients[2]
    }
    pub fn luminance_byte(&self, rgb: [u8; 3]) -> u8 {
        (self.luminance([rgb[0] as f32, rgb[1] as f32, rgb[2] as f32]) + 0.5)
            .clamp(0.0, 255.0) as u8
    }
    pub fn xyz_to_scene_linear(&self, xyz: [f32; 3]) -> [f32; 3] {
        self.xyz_to_scene_linear.apply(xyz)
    }
    pub fn scene_linear_to_xyz(&self, rgb: [f32; 3]) -> [f32; 3] {
        self.scene_linear_to_xyz.apply(rgb)
    }
    pub fn rec709_to_scene_linear(&self, rgb: [f32; 3]) -> [f32; 3] {
        self.rec709_to_scene_linear.apply(rgb)
    }
    pub fn scene_linear_to_rec709(&self, rgb: [f32; 3]) -> [f32; 3] {
        self.scene_linear_to_rec709.apply(rgb)
    }
}

/// sRGB transfer functions.
pub fn srgb_to_linear(v: f32) -> f32 {
    if v < 0.04045 { v.max(0.0) / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}
pub fn linear_to_srgb(v: f32) -> f32 {
    if v < 0.0031308 { v.max(0.0) * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

/// OCIO processor backend.
pub trait OcioProcessorProvider {
    fn apply_v4(&self, pixel: &mut [f32; 4]);
    fn is_noop(&self) -> bool;
    fn is_data_result(&self) -> bool;
}

/// A color transform: provider processor plus exposure/gamma/curve stages
/// applied around it (display transform order upstream).
pub struct ColormanageProcessor<P: OcioProcessorProvider> {
    pub provider: Option<P>,
    pub exposure: f32,
    pub gamma: f32,
    pub data_result: bool,
}
impl<P: OcioProcessorProvider> ColormanageProcessor<P> {
    pub fn new(provider: Option<P>) -> Self {
        Self { provider, exposure: 0.0, gamma: 0.0, data_result: false }
    }
    pub fn is_noop(&self) -> bool {
        self.exposure == 0.0 && self.gamma == 0.0
            && self.provider.as_ref().map(|p| p.is_noop()).unwrap_or(true)
    }
    pub fn is_data_result(&self) -> bool {
        self.data_result
            || self.provider.as_ref().map(|p| p.is_data_result()).unwrap_or(false)
    }
    /// Exposure exponent: 2^exposure, gamma exponent 1/gamma when set.
    pub fn apply_v4(&self, pixel: &mut [f32; 4]) {
        if self.exposure != 0.0 {
            let scale = 2.0f32.powf(self.exposure);
            for c in 0..3 { pixel[c] *= scale; }
        }
        if let Some(p) = &self.provider { p.apply_v4(pixel); }
        if self.gamma != 0.0 && self.gamma != 1.0 {
            let exponent = 1.0 / self.gamma;
            for c in 0..3 {
                pixel[c] = pixel[c].max(0.0).powf(exponent);
            }
        }
    }
    pub fn apply_v3(&self, pixel: &mut [f32; 3]) {
        let mut p4 = [pixel[0], pixel[1], pixel[2], 1.0];
        self.apply_v4(&mut p4);
        pixel.copy_from_slice(&p4[..3]);
    }
    /// Predivide by alpha, transform, re-multiply.
    pub fn apply_v4_predivide(&self, pixel: &mut [f32; 4]) {
        let a = pixel[3];
        if a != 0.0 && a != 1.0 {
            for c in 0..3 { pixel[c] /= a; }
            self.apply_v4(pixel);
            for c in 0..3 { pixel[c] *= a; }
        } else {
            self.apply_v4(pixel);
        }
    }
    pub fn apply(&self, buffer: &mut [f32], width: usize, height: usize,
                 channels: usize, predivide: bool) {
        for px in buffer.chunks_exact_mut(channels).take(width * height) {
            let mut p4 = [0.0f32; 4];
            p4[..channels.min(4)].copy_from_slice(&px[..channels.min(4)]);
            if channels < 4 { p4[3] = 1.0; }
            if predivide { self.apply_v4_predivide(&mut p4); }
            else { self.apply_v4(&mut p4); }
            px[..channels.min(4)].copy_from_slice(&p4[..channels.min(4)]);
        }
    }
    pub fn apply_byte(&self, buffer: &mut [u8], width: usize, height: usize,
                      channels: usize) {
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

/// Untonemapped view settings (Raw view, no look).
pub fn init_untonemapped_view_settings(settings: &mut ColorManagedViewSettings) {
    settings.look.clear();
    settings.view_transform = "Raw".to_owned();
    settings.exposure = 0.0;
    settings.gamma = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn matrices() {
        let m = SceneLinearMatrices::rec709_default();
        assert!(m.scene_linear_is_rec709);
        let rgb = [0.2, 0.4, 0.6];
        let xyz = m.scene_linear_to_xyz(rgb);
        let back = m.xyz_to_scene_linear(xyz);
        for c in 0..3 { assert!((back[c] - rgb[c]).abs() < 1e-5); }
        assert!((m.luminance([1.0, 1.0, 1.0]) - 1.0).abs() < 1e-6);
        assert_eq!(m.luminance_byte([255, 255, 255]), 255);
        assert!((srgb_to_linear(linear_to_srgb(0.18)) - 0.18).abs() < 1e-6);
    }
    #[test] fn processor_exposure() {
        let mut proc = ColormanageProcessor::<Noop>::new(None);
        proc.exposure = 1.0;
        let mut px = [0.25, 0.5, 0.125, 1.0];
        proc.apply_v4(&mut px);
        assert_eq!(px[0], 0.5);
    }
    struct Noop;
    impl OcioProcessorProvider for Noop {
        fn apply_v4(&self, _p: &mut [f32; 4]) {}
        fn is_noop(&self) -> bool { true }
        fn is_data_result(&self) -> bool { false }
    }
}
