//! Rust port of Blender's light data-block kernel (`light.cc`).
//!
//! Covers the DNA defaults, copy/free/foreach bookkeeping that can be
//! expressed without the ID runtime, the forward-compatibility fields
//! prepared before blend writing, and the power / colour / emitting-area
//! queries. Node-tree construction, preview images, icons and the actual
//! blend-file serialisation belong to subsystems that are not available in
//! this self-contained file; those parts are represented by owned
//! placeholders and named in [`STATUS`].

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/light.cc";
pub const ORIGINAL_LINES: usize = 278;
pub const STATUS: &str = "written-partial: embedded node-tree creation/copy/free, preview-image and icon handling, blend-file read/write, depsgraph evaluation hook, and OCIO rec709-to-scene-linear conversion (blackbody colour is returned in rec709, clamped) are omitted; all light-local logic is implemented";

/// `eLightType` values from `DNA_light_types.h`.
pub mod light_type {
    pub const LA_LOCAL: i16 = 0;
    pub const LA_SUN: i16 = 1;
    pub const LA_SPOT: i16 = 2;
    // 3 was the deprecated hemi type.
    pub const LA_AREA: i16 = 4;
}

/// `eLight_Mode` bits used by this file (full set lives in DNA).
pub mod light_mode {
    pub const LA_SHADOW: i32 = 1 << 0;
    pub const LA_SQUARE: i32 = 1 << 7;
    pub const LA_SHOW_CONE: i32 = 1 << 17;
    pub const LA_CUSTOM_ATTENUATION: i32 = 1 << 20;
    pub const LA_USE_SOFT_FALLOFF: i32 = 1 << 21;
    pub const LA_SHAD_RES_ABSOLUTE: i32 = 1 << 22;
    pub const LA_SHADOW_JITTER: i32 = 1 << 23;
    pub const LA_USE_TEMPERATURE: i32 = 1 << 24;
    pub const LA_UNNORMALIZED: i32 = 1 << 25;
}

/// `eLightAreaShape` values from `DNA_light_types.h`.
pub mod area_shape {
    pub const LA_AREA_SQUARE: i16 = 0;
    pub const LA_AREA_RECT: i16 = 1;
    pub const LA_AREA_DISK: i16 = 4;
    pub const LA_AREA_ELLIPSE: i16 = 5;
}

/// Copy-option bits mirrored from the ID copy flags this file consults.
pub mod copy_flag {
    pub const LIB_ID_CREATE_NO_USER_REFCOUNT: i32 = 1 << 1;
    pub const LIB_ID_CREATE_NO_ALLOCATE: i32 = 1 << 2;
    pub const LIB_ID_CREATE_LOCAL: i32 = 1 << 9;
    pub const LIB_ID_COPY_NO_PREVIEW: i32 = 1 << 17;
}

fn deg2rad(deg: f32) -> f32 {
    deg * (std::f32::consts::PI / 180.0)
}

/// Owned stand-in for the embedded shader node tree. Only identity matters
/// for the copy/foreach logic in this file.
#[derive(Clone, Debug, PartialEq)]
pub struct EmbeddedNodeTree {
    pub name: String,
    /// True when this copy was localised from a linked original.
    pub localized: bool,
}

/// Owned stand-in for a preview image handle.
#[derive(Clone, Debug, PartialEq)]
pub struct PreviewImage {
    pub width: u32,
    pub height: u32,
}

/// The `Light` DNA struct, restricted to fields this kernel touches plus
/// the scalar settings that define a light. Defaults match DNA.
#[derive(Clone, Debug, PartialEq)]
pub struct Light {
    pub name: String,
    pub icon_id: i32,
    pub light_type: i16,
    pub flag: i16,
    pub mode: i32,
    pub color: [f32; 3],
    pub temperature: f32,
    pub energy: f32,
    pub exposure: f32,
    pub radius: f32,
    pub spotsize: f32,
    pub spotblend: f32,
    pub area_shape: i16,
    pub area_size: f32,
    pub area_sizey: f32,
    pub area_sizez: f32,
    pub area_spread: f32,
    pub sun_angle: f32,
    pub clipsta: f32,
    pub cascade_max_dist: f32,
    pub cascade_exponent: f32,
    pub cascade_fade: f32,
    pub cascade_count: i32,
    pub diff_fac: f32,
    pub spec_fac: f32,
    pub transmission_fac: f32,
    pub volume_fac: f32,
    pub att_dist: f32,
    pub shadow_filter_radius: f32,
    pub shadow_maximum_resolution: f32,
    pub shadow_jitter_overblur: f32,
    pub preview: Option<PreviewImage>,
    pub nodetree: Option<EmbeddedNodeTree>,
    /// Deprecated mirror of energy, refreshed on blend write.
    pub energy_deprecated: f32,
    /// Deprecated "use nodes" flag, forced on when writing.
    pub use_nodes: bool,
}

impl Default for Light {
    fn default() -> Self {
        Self::new("")
    }
}

impl Light {
    /// `light_init_data`: DNA defaults for a fresh light.
    pub fn new(name: &str) -> Self {
        Light {
            name: name.to_string(),
            icon_id: 0,
            light_type: light_type::LA_LOCAL,
            flag: 0,
            mode: light_mode::LA_SHADOW | light_mode::LA_USE_SOFT_FALLOFF,
            color: [1.0, 1.0, 1.0],
            temperature: 6500.0,
            energy: 10.0,
            exposure: 0.0,
            radius: 0.0,
            spotsize: deg2rad(45.0),
            spotblend: 0.15,
            area_shape: area_shape::LA_AREA_SQUARE,
            area_size: 0.25,
            area_sizey: 0.25,
            area_sizez: 0.25,
            area_spread: deg2rad(180.0),
            sun_angle: deg2rad(0.526),
            clipsta: 0.05,
            cascade_max_dist: 200.0,
            cascade_exponent: 0.8,
            cascade_fade: 0.1,
            cascade_count: 4,
            diff_fac: 1.0,
            spec_fac: 1.0,
            transmission_fac: 1.0,
            volume_fac: 1.0,
            att_dist: 40.0,
            shadow_filter_radius: 1.0,
            shadow_maximum_resolution: 0.001,
            shadow_jitter_overblur: 10.0,
            preview: None,
            nodetree: None,
            energy_deprecated: 10.0,
            use_nodes: false,
        }
    }

    /// `BKE_light_add`: a new light always gets a default shader tree.
    /// The real tree contents are built by the nodes subsystem.
    pub fn add(name: &str) -> Self {
        let mut light = Self::new(name);
        light.nodetree = Some(EmbeddedNodeTree {
            name: "Shader Nodetree".to_string(),
            localized: false,
        });
        light
    }

    /// `light_copy_data`: duplicate embedded data into `self` from `src`.
    /// Scalar fields are assumed already copied by the caller, exactly as
    /// in the original where the DNA struct copy happens before this runs.
    /// Returns the flag set that would be used for the embedded copy:
    /// allocation is forced on and user refcounting forced off.
    pub fn copy_data_from(&mut self, src: &Light, flag: i32) -> i32 {
        let is_localized = flag & copy_flag::LIB_ID_CREATE_LOCAL != 0;
        let flag_embedded = (flag & !copy_flag::LIB_ID_CREATE_NO_ALLOCATE)
            | copy_flag::LIB_ID_CREATE_NO_USER_REFCOUNT;

        self.nodetree = src.nodetree.as_ref().map(|tree| EmbeddedNodeTree {
            name: tree.name.clone(),
            localized: is_localized || tree.localized,
        });

        if flag & copy_flag::LIB_ID_COPY_NO_PREVIEW == 0 {
            self.preview = src.preview.clone();
        } else {
            self.preview = None;
        }
        flag_embedded
    }

    /// `light_free_data`: release embedded tree, preview and icon.
    pub fn free_data(&mut self) {
        self.nodetree = None;
        self.preview = None;
        self.icon_id = 0;
    }

    /// `light_foreach_id`: the embedded tree is owned sub-data, reported
    /// once when present.
    pub fn foreach_embedded_id<F: FnMut(&EmbeddedNodeTree)>(&self, mut f: F) {
        if let Some(tree) = &self.nodetree {
            f(tree);
        }
    }

    /// `light_foreach_working_space_color`: the RGB triple is the single
    /// working-space colour of a light.
    pub fn foreach_working_space_color<F: FnMut(&mut [f32; 3])>(&mut self, mut f: F) {
        f(&mut self.color);
    }

    /// Field updates `light_blend_write` performs before serialising, so
    /// older readers still see a sane energy and node usage.
    pub fn prepare_blend_write(&mut self) {
        self.energy_deprecated = self.energy * self.exposure.exp2();
        if self.light_type == light_type::LA_AREA {
            // pi/4, matching the area normalisation older files expect.
            self.energy_deprecated /= std::f32::consts::FRAC_PI_4;
        }
        self.use_nodes = true;
    }

    /// `BKE_light_power`: energy scaled by the exposure stops.
    pub fn power(&self) -> f32 {
        self.energy * self.exposure.exp2()
    }

    /// `BKE_light_color`: base colour, optionally tinted by the blackbody
    /// colour of the configured temperature.
    pub fn color(&self) -> [f32; 3] {
        let mut color = self.color;
        if self.mode & light_mode::LA_USE_TEMPERATURE != 0 {
            let temp = blackbody_temperature_to_rgb(self.temperature);
            for i in 0..3 {
                color[i] *= temp[i];
            }
        }
        color
    }

    /// `BKE_light_area`: emitting area used to keep illumination power
    /// constant across light shapes. `object_to_world` is column-major,
    /// as in Blender's `float4x4`.
    pub fn area(&self, object_to_world: &[[f32; 4]; 4]) -> f32 {
        match self.light_type {
            light_type::LA_AREA => {
                let scale = matrix_scale(object_to_world);
                let size_x = self.area_size * scale[0];
                let size_y = if self.area_shape == area_shape::LA_AREA_RECT
                    || self.area_shape == area_shape::LA_AREA_ELLIPSE
                {
                    self.area_sizey
                } else {
                    self.area_size
                } * scale[1];
                let mut area = size_x * size_y;
                if self.area_shape == area_shape::LA_AREA_DISK
                    || self.area_shape == area_shape::LA_AREA_ELLIPSE
                {
                    area *= std::f32::consts::PI / 4.0;
                }
                area
            }
            light_type::LA_LOCAL | light_type::LA_SPOT => {
                // Sphere area; object scale is deliberately ignored here
                // for legacy compatibility.
                if self.radius > 0.0 {
                    4.0 * std::f32::consts::PI * self.radius * self.radius
                } else {
                    4.0
                }
            }
            light_type::LA_SUN => {
                let angle = self.sun_angle / 2.0;
                if angle > 0.0 {
                    std::f32::consts::PI * angle.sin() * angle.sin()
                } else {
                    1.0
                }
            }
            _ => 1.0,
        }
    }
}

/// Per-axis scale of a column-major 4x4 matrix: lengths of the basis
/// columns (Blender's `math::to_scale` on the upper 3x3).
fn matrix_scale(m: &[[f32; 4]; 4]) -> [f32; 3] {
    let mut scale = [0.0; 3];
    for (i, col) in m.iter().take(3).enumerate() {
        scale[i] = (col[0] * col[0] + col[1] * col[1] + col[2] * col[2]).sqrt();
    }
    scale
}

// Piecewise rational/polynomial fit of blackbody colour in rec709 over
// 800K..12000K, as used by the colour-management subsystem. Coefficients
// are data, reproduced so the temperature tint matches.
const BLACKBODY_R: [[f32; 3]; 7] = [
    [1.61919106e3, -2.05010916e-3, 5.02995757],
    [2.48845471e3, -1.11330907e-3, 3.22621544],
    [3.34143193e3, -4.86551192e-4, 1.76486769],
    [4.09461742e3, -1.27446582e-4, 7.25731635e-1],
    [4.67028036e3, 2.91258199e-5, 1.26703442e-1],
    [4.59509185e3, 2.87495649e-5, 1.50345020e-1],
    [3.78717450e3, 9.35907826e-6, 3.99075871e-1],
];
const BLACKBODY_G: [[f32; 3]; 7] = [
    [-4.88999748e2, 6.04330754e-4, -7.55807526e-2],
    [-7.55994277e2, 3.16730098e-4, 4.78306139e-1],
    [-1.02363977e3, 1.20223470e-4, 9.36662319e-1],
    [-1.26571316e3, 4.87340896e-6, 1.27054498],
    [-1.42529332e3, -4.01150431e-5, 1.43972784],
    [-1.17554822e3, -2.16378048e-5, 1.30408023],
    [-5.00799571e2, -4.59832026e-6, 1.09098763],
];
const BLACKBODY_B: [[f32; 4]; 7] = [
    [5.96945309e-11, -4.85742887e-8, -9.70622247e-5, -4.07936148e-3],
    [2.40430366e-11, 5.55021075e-8, -1.98503712e-4, 2.89312858e-2],
    [-1.40949732e-11, 1.89878968e-7, -3.56632824e-4, 9.10767778e-2],
    [-3.61460868e-11, 2.84822009e-7, -4.93211319e-4, 1.56723440e-1],
    [-1.97075738e-11, 1.75359352e-7, -2.50542825e-4, -2.22783266e-2],
    [-1.61997957e-13, -1.64216008e-8, 3.86216271e-4, -7.38077418e-1],
    [6.72650283e-13, -2.73078809e-8, 4.24098264e-4, -7.52335691e-1],
];

/// Blackbody colour for a temperature in Kelvin, clamped to be
/// non-negative. The original additionally converts rec709 into the scene
/// linear working space through OCIO; that step is omitted here.
pub fn blackbody_temperature_to_rgb(t: f32) -> [f32; 3] {
    let rec709 = if t >= 12000.0 {
        [0.8262954810464208, 0.9945080501520986, 1.566307710274283]
    } else if t < 800.0 {
        [5.413294490189271, -0.20319390035873933, -0.0822535242887164]
    } else {
        let i = if t >= 6365.0 {
            6
        } else if t >= 3315.0 {
            5
        } else if t >= 1902.0 {
            4
        } else if t >= 1449.0 {
            3
        } else if t >= 1167.0 {
            2
        } else if t >= 965.0 {
            1
        } else {
            0
        };
        let r = BLACKBODY_R[i];
        let g = BLACKBODY_G[i];
        let b = BLACKBODY_B[i];
        let t_inv = 1.0 / t;
        [
            r[0] * t_inv + r[1] * t + r[2],
            g[0] * t_inv + g[1] * t + g[2],
            ((b[0] * t + b[1]) * t + b[2]) * t + b[3],
        ]
    };
    [
        rec709[0].max(0.0),
        rec709[1].max(0.0),
        rec709[2].max(0.0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> [[f32; 4]; 4] {
        [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }

    #[test]
    fn defaults_match_dna() {
        let light = Light::new("Lamp");
        assert_eq!(light.light_type, light_type::LA_LOCAL);
        assert_eq!(light.energy, 10.0);
        assert_eq!(light.temperature, 6500.0);
        assert_eq!(light.mode & light_mode::LA_SHADOW, light_mode::LA_SHADOW);
        assert!(light.nodetree.is_none());
        assert!(Light::add("Lamp").nodetree.is_some());
    }

    #[test]
    fn power_uses_exposure_stops() {
        let mut light = Light::new("L");
        light.energy = 100.0;
        light.exposure = 2.0;
        assert_eq!(light.power(), 400.0);
        light.exposure = -1.0;
        assert_eq!(light.power(), 50.0);
    }

    #[test]
    fn area_light_area_shapes() {
        let mut light = Light::new("L");
        light.light_type = light_type::LA_AREA;
        light.area_size = 2.0;
        light.area_sizey = 3.0;
        // Square ignores sizey.
        assert_eq!(light.area(&identity()), 4.0);
        light.area_shape = area_shape::LA_AREA_RECT;
        assert_eq!(light.area(&identity()), 6.0);
        light.area_shape = area_shape::LA_AREA_ELLIPSE;
        let ellipse = light.area(&identity());
        assert!((ellipse - 6.0 * std::f32::consts::PI / 4.0).abs() < 1e-6);
        // Object scale multiplies each side.
        let mut m = identity();
        m[0][0] = 2.0;
        m[1][1] = 0.5;
        light.area_shape = area_shape::LA_AREA_RECT;
        assert_eq!(light.area(&m), 6.0);
    }

    #[test]
    fn point_spot_and_sun_area() {
        let mut light = Light::new("L");
        assert_eq!(light.area(&identity()), 4.0);
        light.radius = 0.5;
        let sphere = light.area(&identity());
        assert!((sphere - std::f32::consts::PI).abs() < 1e-6);
        light.light_type = light_type::LA_SUN;
        light.sun_angle = 0.0;
        assert_eq!(light.area(&identity()), 1.0);
        light.sun_angle = std::f32::consts::PI;
        let disk = light.area(&identity());
        assert!((disk - std::f32::consts::PI).abs() < 1e-6);
    }

    #[test]
    fn temperature_tint_only_when_enabled() {
        let mut light = Light::new("L");
        light.color = [1.0, 1.0, 1.0];
        assert_eq!(light.color(), [1.0, 1.0, 1.0]);
        light.mode |= light_mode::LA_USE_TEMPERATURE;
        light.temperature = 2000.0;
        let warm = light.color();
        assert!(warm[0] > warm[1] && warm[1] > warm[2]);
        // Very cold clamps the negative green/blue fit values to zero.
        light.temperature = 500.0;
        let cold = light.color();
        assert_eq!(cold[1], 0.0);
        assert_eq!(cold[2], 0.0);
    }

    #[test]
    fn copy_and_free_data() {
        let mut src = Light::add("Src");
        src.preview = Some(PreviewImage {
            width: 32,
            height: 32,
        });
        let mut dst = Light::new("Dst");
        let embedded_flag = dst.copy_data_from(
            &src,
            copy_flag::LIB_ID_CREATE_NO_ALLOCATE | copy_flag::LIB_ID_CREATE_LOCAL,
        );
        assert_eq!(embedded_flag & copy_flag::LIB_ID_CREATE_NO_ALLOCATE, 0);
        assert_ne!(
            embedded_flag & copy_flag::LIB_ID_CREATE_NO_USER_REFCOUNT,
            0
        );
        assert!(dst.nodetree.as_ref().unwrap().localized);
        assert!(dst.preview.is_some());

        let mut dst2 = Light::new("Dst2");
        dst2.copy_data_from(&src, copy_flag::LIB_ID_COPY_NO_PREVIEW);
        assert!(dst2.preview.is_none());

        dst.icon_id = 7;
        dst.free_data();
        assert!(dst.nodetree.is_none() && dst.preview.is_none() && dst.icon_id == 0);
    }

    #[test]
    fn blend_write_preparation() {
        let mut light = Light::new("L");
        light.energy = 8.0;
        light.exposure = 1.0;
        light.prepare_blend_write();
        assert_eq!(light.energy_deprecated, 16.0);
        assert!(light.use_nodes);
        light.light_type = light_type::LA_AREA;
        light.prepare_blend_write();
        let expected = 16.0 / std::f32::consts::FRAC_PI_4;
        assert!((light.energy_deprecated - expected).abs() < 1e-5);
    }
}
