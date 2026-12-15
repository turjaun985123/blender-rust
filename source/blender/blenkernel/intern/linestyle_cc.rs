//! Rust port of `linestyle.cc`: Freestyle line style data-block and its
//! four modifier stacks (colour, alpha, thickness, geometry).
//!
//! Modifiers are a tagged union instead of the original's
//! struct-per-type allocation; defaults per type, unique naming, copy /
//! remove / move semantics, colour-ramp listing and RNA path lookup, and
//! texture-use detection follow the original. Blend IO and the node
//! system behind the default shader are represented as data.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/linestyle.cc";
pub const ORIGINAL_LINES: usize = 2172;
pub const STATUS: &str = "written-partial: blend-file read/write of modifiers/ramps/curves/textures, embedded node-tree copy/free, and default-shader node construction (returned as a node/link description) are omitted; CurveMapping evaluation is linear between control points; all modifier defaults and list logic are implemented";

/// `eLineStyleModifier_Type`.
pub mod modifier_type {
    pub const LS_MODIFIER_ALONG_STROKE: i32 = 1;
    pub const LS_MODIFIER_DISTANCE_FROM_CAMERA: i32 = 2;
    pub const LS_MODIFIER_DISTANCE_FROM_OBJECT: i32 = 3;
    pub const LS_MODIFIER_MATERIAL: i32 = 4;
    pub const LS_MODIFIER_SAMPLING: i32 = 5;
    pub const LS_MODIFIER_BEZIER_CURVE: i32 = 6;
    pub const LS_MODIFIER_SINUS_DISPLACEMENT: i32 = 7;
    pub const LS_MODIFIER_SPATIAL_NOISE: i32 = 8;
    pub const LS_MODIFIER_PERLIN_NOISE_1D: i32 = 9;
    pub const LS_MODIFIER_PERLIN_NOISE_2D: i32 = 10;
    pub const LS_MODIFIER_BACKBONE_STRETCHER: i32 = 11;
    pub const LS_MODIFIER_TIP_REMOVER: i32 = 12;
    pub const LS_MODIFIER_CALLIGRAPHY: i32 = 13;
    pub const LS_MODIFIER_POLYGONIZATION: i32 = 14;
    pub const LS_MODIFIER_GUIDING_LINES: i32 = 15;
    pub const LS_MODIFIER_BLUEPRINT: i32 = 16;
    pub const LS_MODIFIER_2D_OFFSET: i32 = 17;
    pub const LS_MODIFIER_2D_TRANSFORM: i32 = 18;
    pub const LS_MODIFIER_TANGENT: i32 = 19;
    pub const LS_MODIFIER_NOISE: i32 = 20;
    pub const LS_MODIFIER_CREASE_ANGLE: i32 = 21;
    pub const LS_MODIFIER_SIMPLIFICATION: i32 = 22;
    pub const LS_MODIFIER_CURVATURE_3D: i32 = 23;
    pub const LS_MODIFIER_NUM: i32 = 24;
}

pub const LS_MODIFIER_ENABLED: i32 = 1;
pub const LS_MODIFIER_EXPANDED: i32 = 2;
pub const LS_MODIFIER_USE_RAMP: i32 = 1;
pub const LS_MODIFIER_USE_CURVE: i32 = 1;
pub const LS_MODIFIER_INVERT: i32 = 2;
pub const LS_THICKNESS_ASYMMETRIC: i32 = 1;

/// `eLineStyleBlend`.
pub mod blend {
    pub const LS_VALUE_BLEND: i32 = 0;
    pub const LS_VALUE_ADD: i32 = 1;
    pub const LS_VALUE_MULT: i32 = 2;
    pub const LS_VALUE_SUB: i32 = 3;
    pub const LS_VALUE_DIV: i32 = 4;
    pub const LS_VALUE_DIFF: i32 = 5;
    pub const LS_VALUE_MIN: i32 = 6;
    pub const LS_VALUE_MAX: i32 = 7;
}

/// `eLineStyleMaterialAttr` values used as defaults.
pub mod material_attr {
    pub const LS_MODIFIER_MATERIAL_DIFF: i32 = 1;
    pub const LS_MODIFIER_MATERIAL_LINE: i32 = 11;
    pub const LS_MODIFIER_MATERIAL_LINE_A: i32 = 15;
}

/// `FreestyleLineStyle::flag` bits.
pub mod style_flag {
    pub const LS_DS_EXPAND: i32 = 1 << 0;
    pub const LS_SAME_OBJECT: i32 = 1 << 1;
    pub const LS_DASHED_LINE: i32 = 1 << 2;
    pub const LS_MATERIAL_BOUNDARY: i32 = 1 << 3;
    pub const LS_MIN_2D_LENGTH: i32 = 1 << 4;
    pub const LS_MAX_2D_LENGTH: i32 = 1 << 5;
    pub const LS_NO_CHAINING: i32 = 1 << 6;
    pub const LS_MIN_2D_ANGLE: i32 = 1 << 7;
    pub const LS_MAX_2D_ANGLE: i32 = 1 << 8;
    pub const LS_SPLIT_LENGTH: i32 = 1 << 9;
    pub const LS_SPLIT_PATTERN: i32 = 1 << 10;
    pub const LS_NO_SORTING: i32 = 1 << 11;
    pub const LS_REVERSE_ORDER: i32 = 1 << 12;
    pub const LS_TEXTURE: i32 = 1 << 13;
    pub const LS_CHAIN_COUNT: i32 = 1 << 14;
}

pub const MAX_MTEX: usize = 18;

fn deg2rad(deg: f32) -> f32 {
    deg * (std::f32::consts::PI / 180.0)
}

/// Default modifier names by type index (1-based; slot 0 unused).
pub fn modifier_default_name(modifier_type_code: i32) -> Option<&'static str> {
    use modifier_type::*;
    Some(match modifier_type_code {
        LS_MODIFIER_ALONG_STROKE => "Along Stroke",
        LS_MODIFIER_DISTANCE_FROM_CAMERA => "Distance from Camera",
        LS_MODIFIER_DISTANCE_FROM_OBJECT => "Distance from Object",
        LS_MODIFIER_MATERIAL => "Material",
        LS_MODIFIER_SAMPLING => "Sampling",
        LS_MODIFIER_BEZIER_CURVE => "Bézier Curve",
        LS_MODIFIER_SINUS_DISPLACEMENT => "Sinus Displacement",
        LS_MODIFIER_SPATIAL_NOISE => "Spatial Noise",
        LS_MODIFIER_PERLIN_NOISE_1D => "Perlin Noise 1D",
        LS_MODIFIER_PERLIN_NOISE_2D => "Perlin Noise 2D",
        LS_MODIFIER_BACKBONE_STRETCHER => "Backbone Stretcher",
        LS_MODIFIER_TIP_REMOVER => "Tip Remover",
        LS_MODIFIER_CALLIGRAPHY => "Calligraphy",
        LS_MODIFIER_POLYGONIZATION => "Polygonalization",
        LS_MODIFIER_GUIDING_LINES => "Guiding Lines",
        LS_MODIFIER_BLUEPRINT => "Blueprint",
        LS_MODIFIER_2D_OFFSET => "2D Offset",
        LS_MODIFIER_2D_TRANSFORM => "2D Transform",
        LS_MODIFIER_TANGENT => "Tangent",
        LS_MODIFIER_NOISE => "Noise",
        LS_MODIFIER_CREASE_ANGLE => "Crease Angle",
        LS_MODIFIER_SIMPLIFICATION => "Simplification",
        LS_MODIFIER_CURVATURE_3D => "Curvature 3D",
        _ => return None,
    })
}

/// Colour ramp (`ColorBand`) reduced to its stops.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorBand {
    /// (position, RGBA) stops.
    pub stops: Vec<(f32, [f32; 4])>,
    pub cur: i32,
}

impl ColorBand {
    /// `BKE_colorband_add(rangetype)`.
    pub fn new(range_type: bool) -> Self {
        let first_alpha = if range_type { 1.0 } else { 0.0 };
        ColorBand {
            stops: vec![
                (0.0, [0.0, 0.0, 0.0, first_alpha]),
                (1.0, [1.0, 1.0, 1.0, 1.0]),
            ],
            cur: 0,
        }
    }

    /// Linear interpolation between stops, clamped at the ends.
    pub fn evaluate(&self, pos: f32) -> [f32; 4] {
        if self.stops.is_empty() {
            return [0.0; 4];
        }
        if pos <= self.stops[0].0 {
            return self.stops[0].1;
        }
        for pair in self.stops.windows(2) {
            let (p0, c0) = pair[0];
            let (p1, c1) = pair[1];
            if pos <= p1 {
                let fac = if p1 > p0 { (pos - p0) / (p1 - p0) } else { 0.0 };
                let mut out = [0.0; 4];
                for i in 0..4 {
                    out[i] = c0[i] + (c1[i] - c0[i]) * fac;
                }
                return out;
            }
        }
        self.stops[self.stops.len() - 1].1
    }
}

/// Curve mapping reduced to control points in a clip rectangle.
/// Evaluation is linear between points (the original uses Bezier
/// segments with a lookup table).
#[derive(Clone, Debug, PartialEq)]
pub struct CurveMapping {
    pub points: Vec<(f32, f32)>,
    pub clip: [f32; 4], // minx, miny, maxx, maxy
}

impl CurveMapping {
    /// `BKE_curvemapping_add(1, 0, 0, 1, 1)` as used for modifiers.
    pub fn new_unit() -> Self {
        CurveMapping { points: vec![(0.0, 0.0), (1.0, 1.0)], clip: [0.0, 0.0, 1.0, 1.0] }
    }

    pub fn evaluate(&self, x: f32) -> f32 {
        let x = x.clamp(self.clip[0], self.clip[2]);
        if self.points.is_empty() {
            return 0.0;
        }
        if x <= self.points[0].0 {
            return self.points[0].1;
        }
        for pair in self.points.windows(2) {
            let (x0, y0) = pair[0];
            let (x1, y1) = pair[1];
            if x <= x1 {
                let fac = if x1 > x0 { (x - x0) / (x1 - x0) } else { 0.0 };
                return (y0 + (y1 - y0) * fac).clamp(self.clip[1], self.clip[3]);
            }
        }
        self.points[self.points.len() - 1].1
    }
}

/// Per-type modifier payload. Fields mirror the DNA structs; variants
/// are shared across categories where the DNA layout is shared.
#[derive(Clone, Debug, PartialEq)]
pub enum ModifierData {
    ColorRamp {
        color_ramp: Option<ColorBand>,
        range: Option<(f32, f32)>,
        target: Option<u64>,
        mat_attr: Option<i32>,
        flags: i32,
        noise: Option<(f32, f32, i32)>, // period, amplitude, seed
        angle_range: Option<(f32, f32)>,
        curvature_range: Option<(f32, f32)>,
    },
    Curve {
        curve: Option<CurveMapping>,
        flags: i32,
        range: Option<(f32, f32)>,
        target: Option<u64>,
        mat_attr: Option<i32>,
        value_range: Option<(f32, f32)>,
        thickness_range: Option<(f32, f32)>,
        angle_range: Option<(f32, f32)>,
        curvature_range: Option<(f32, f32)>,
        noise: Option<(f32, f32, i32)>,
    },
    Calligraphy {
        min_thickness: f32,
        max_thickness: f32,
        orientation: f32,
    },
    ThicknessNoise {
        period: f32,
        amplitude: f32,
        flags: i32,
        seed: i32,
    },
    Sampling {
        sampling: f32,
    },
    Error {
        error: f32,
    },
    SinusDisplacement {
        wavelength: f32,
        amplitude: f32,
        phase: f32,
    },
    SpatialNoise {
        amplitude: f32,
        scale: f32,
        octaves: u32,
        flags: i32,
    },
    PerlinNoise {
        frequency: f32,
        amplitude: f32,
        angle: f32,
        octaves: u32,
        seed: i32,
    },
    BackboneStretcher {
        backbone_length: f32,
    },
    TipRemover {
        tip_length: f32,
    },
    GuidingLines {
        offset: f32,
    },
    Blueprint {
        flags: i32,
        rounds: u32,
        backbone_length: f32,
        random_radius: u32,
        random_center: u32,
        random_backbone: u32,
    },
    Offset2D {
        start: f32,
        end: f32,
        x: f32,
        y: f32,
    },
    Transform2D {
        pivot: i32,
        scale_x: f32,
        scale_y: f32,
        angle: f32,
        pivot_u: f32,
        pivot_x: f32,
        pivot_y: f32,
    },
    Simplification {
        tolerance: f32,
    },
}

impl ModifierData {
    pub fn color_ramp(&self) -> Option<&ColorBand> {
        match self {
            ModifierData::ColorRamp { color_ramp, .. } => color_ramp.as_ref(),
            _ => None,
        }
    }
    pub fn target(&self) -> Option<u64> {
        match self {
            ModifierData::ColorRamp { target, .. } => *target,
            ModifierData::Curve { target, .. } => *target,
            _ => None,
        }
    }
}

/// One modifier in a stack.
#[derive(Clone, Debug, PartialEq)]
pub struct LineStyleModifier {
    pub name: String,
    pub modifier_type: i32,
    pub influence: f32,
    pub flags: i32,
    pub blend: i32,
    pub data: ModifierData,
}

impl LineStyleModifier {
    fn new(name: Option<&str>, modifier_type_code: i32, data: ModifierData) -> Self {
        LineStyleModifier {
            name: name
                .map(|n| n.to_string())
                .unwrap_or_else(|| {
                    modifier_default_name(modifier_type_code)
                        .unwrap_or("Modifier")
                        .to_string()
                }),
            modifier_type: modifier_type_code,
            influence: 1.0,
            flags: LS_MODIFIER_ENABLED | LS_MODIFIER_EXPANDED,
            blend: blend::LS_VALUE_BLEND,
            data,
        }
    }
}

/// Which stack a modifier belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierCategory {
    Color,
    Alpha,
    Thickness,
    Geometry,
}

fn color_data(modifier_type_code: i32) -> Option<ModifierData> {
    use modifier_type::*;
    let ramp = || Some(ColorBand::new(true));
    let base = |range, target, mat_attr, noise, angle_range, curvature_range| {
        ModifierData::ColorRamp {
            color_ramp: ramp(),
            range,
            target,
            mat_attr,
            flags: 0,
            noise,
            angle_range,
            curvature_range,
        }
    };
    Some(match modifier_type_code {
        LS_MODIFIER_ALONG_STROKE | LS_MODIFIER_TANGENT => {
            base(None, None, None, None, None, None)
        }
        LS_MODIFIER_DISTANCE_FROM_CAMERA => {
            base(Some((0.0, 10000.0)), None, None, None, None, None)
        }
        LS_MODIFIER_DISTANCE_FROM_OBJECT => {
            base(Some((0.0, 10000.0)), None, None, None, None, None)
        }
        LS_MODIFIER_MATERIAL => base(
            None,
            None,
            Some(material_attr::LS_MODIFIER_MATERIAL_LINE),
            None,
            None,
            None,
        ),
        LS_MODIFIER_NOISE => base(None, None, None, Some((10.0, 10.0, 512)), None, None),
        LS_MODIFIER_CREASE_ANGLE => {
            base(None, None, None, None, Some((0.0, deg2rad(180.0))), None)
        }
        LS_MODIFIER_CURVATURE_3D => {
            base(None, None, None, None, None, Some((0.0, 0.5)))
        }
        _ => return None,
    })
}

fn curve_data(category: ModifierCategory, modifier_type_code: i32) -> Option<ModifierData> {
    use modifier_type::*;
    let thickness = category == ModifierCategory::Thickness;
    let base = |range, mat_attr, value_range, thickness_range, angle_range, curvature_range, noise| {
        ModifierData::Curve {
            curve: Some(CurveMapping::new_unit()),
            flags: 0,
            range,
            target: None,
            mat_attr,
            value_range,
            thickness_range,
            angle_range,
            curvature_range,
            noise,
        }
    };
    Some(match modifier_type_code {
        LS_MODIFIER_ALONG_STROKE => base(
            None,
            None,
            thickness.then_some((0.0, 1.0)),
            None,
            None,
            None,
            None,
        ),
        LS_MODIFIER_DISTANCE_FROM_CAMERA | LS_MODIFIER_DISTANCE_FROM_OBJECT => base(
            Some((0.0, if thickness { 1000.0 } else { 10000.0 })),
            None,
            thickness.then_some((0.0, 1.0)),
            None,
            None,
            None,
            None,
        ),
        LS_MODIFIER_MATERIAL => base(
            None,
            Some(if thickness {
                material_attr::LS_MODIFIER_MATERIAL_LINE
            } else {
                material_attr::LS_MODIFIER_MATERIAL_LINE_A
            }),
            thickness.then_some((0.0, 1.0)),
            None,
            None,
            None,
            None,
        ),
        LS_MODIFIER_TANGENT => base(
            None,
            None,
            None,
            thickness.then_some((1.0, 10.0)),
            None,
            None,
            None,
        ),
        LS_MODIFIER_NOISE => {
            if thickness {
                ModifierData::ThicknessNoise {
                    period: 10.0,
                    amplitude: 10.0,
                    flags: LS_THICKNESS_ASYMMETRIC,
                    seed: 512,
                }
            } else {
                base(None, None, None, None, None, None, Some((10.0, 10.0, 512)))
            }
        }
        LS_MODIFIER_CREASE_ANGLE => base(
            None,
            None,
            None,
            thickness.then_some((1.0, 10.0)),
            Some((0.0, deg2rad(180.0))),
            None,
            None,
        ),
        LS_MODIFIER_CURVATURE_3D => base(
            None,
            None,
            None,
            thickness.then_some((1.0, 10.0)),
            None,
            Some((0.0, 0.5)),
            None,
        ),
        LS_MODIFIER_CALLIGRAPHY if thickness => ModifierData::Calligraphy {
            min_thickness: 1.0,
            max_thickness: 10.0,
            orientation: deg2rad(60.0),
        },
        _ => return None,
    })
}

fn geometry_data(modifier_type_code: i32) -> Option<ModifierData> {
    use modifier_type::*;
    Some(match modifier_type_code {
        LS_MODIFIER_SAMPLING => ModifierData::Sampling { sampling: 10.0 },
        LS_MODIFIER_BEZIER_CURVE | LS_MODIFIER_POLYGONIZATION => {
            ModifierData::Error { error: 10.0 }
        }
        LS_MODIFIER_SINUS_DISPLACEMENT => ModifierData::SinusDisplacement {
            wavelength: 20.0,
            amplitude: 5.0,
            phase: 0.0,
        },
        LS_MODIFIER_SPATIAL_NOISE => ModifierData::SpatialNoise {
            amplitude: 5.0,
            scale: 20.0,
            octaves: 4,
            flags: 1 | 2, // smooth | pure-random
        },
        LS_MODIFIER_PERLIN_NOISE_1D | LS_MODIFIER_PERLIN_NOISE_2D => {
            ModifierData::PerlinNoise {
                frequency: 10.0,
                amplitude: 10.0,
                angle: deg2rad(45.0),
                octaves: 4,
                seed: 0,
            }
        }
        LS_MODIFIER_BACKBONE_STRETCHER => {
            ModifierData::BackboneStretcher { backbone_length: 10.0 }
        }
        LS_MODIFIER_TIP_REMOVER => ModifierData::TipRemover { tip_length: 10.0 },
        LS_MODIFIER_GUIDING_LINES => ModifierData::GuidingLines { offset: 0.0 },
        LS_MODIFIER_BLUEPRINT => ModifierData::Blueprint {
            flags: 1, // circles
            rounds: 1,
            backbone_length: 10.0,
            random_radius: 3,
            random_center: 5,
            random_backbone: 5,
        },
        LS_MODIFIER_2D_OFFSET => {
            ModifierData::Offset2D { start: 0.0, end: 0.0, x: 0.0, y: 0.0 }
        }
        LS_MODIFIER_2D_TRANSFORM => ModifierData::Transform2D {
            pivot: 1, // center
            scale_x: 1.0,
            scale_y: 1.0,
            angle: 0.0,
            pivot_u: 0.5,
            pivot_x: 0.0,
            pivot_y: 0.0,
        },
        LS_MODIFIER_SIMPLIFICATION => ModifierData::Simplification { tolerance: 0.1 },
        _ => return None,
    })
}

fn default_data(category: ModifierCategory, modifier_type_code: i32) -> Option<ModifierData> {
    match category {
        ModifierCategory::Color => color_data(modifier_type_code),
        ModifierCategory::Alpha | ModifierCategory::Thickness => {
            curve_data(category, modifier_type_code)
        }
        ModifierCategory::Geometry => geometry_data(modifier_type_code),
    }
}

/// Make `name` unique within a stack by appending `.001`, `.002`, ...
/// (`BLI_uniquename` with the type's default name as base).
fn uniquify_name(stack: &[LineStyleModifier], name: &str, modifier_type_code: i32) -> String {
    if !stack.iter().any(|m| m.name == name) {
        return name.to_string();
    }
    let base = modifier_default_name(modifier_type_code).unwrap_or(name);
    for n in 1.. {
        let candidate = format!("{base}.{n:03}");
        if !stack.iter().any(|m| m.name == candidate) {
            return candidate;
        }
    }
    unreachable!()
}

/// Texture slot stand-in (`MTex`): only presence matters here.
#[derive(Clone, Debug, PartialEq)]
pub struct MTex {
    pub texture: Option<u64>,
}

/// Embedded node tree stand-in: node classes present, for texture checks.
#[derive(Clone, Debug, PartialEq)]
pub struct EmbeddedNodeTree {
    pub name: String,
    pub node_classes: Vec<i32>,
}

pub const NODE_CLASS_TEXTURE: i32 = 13;

/// `FreestyleLineStyle` with DNA defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct FreestyleLineStyle {
    pub name: String,
    pub color: [f32; 3],
    pub alpha: f32,
    pub thickness: f32,
    pub thickness_position: i32,
    pub thickness_ratio: f32,
    pub flag: i32,
    pub caps: i32,
    pub chaining: i32,
    pub rounds: u32,
    pub split_length: f32,
    pub min_angle: f32,
    pub max_angle: f32,
    pub min_length: f32,
    pub max_length: f32,
    pub chain_count: u32,
    pub split_dash: [u16; 3],
    pub split_gap: [u16; 3],
    pub sort_key: i32,
    pub integration_type: i32,
    pub texstep: f32,
    pub texact: i16,
    pub pr_texture: i16,
    pub use_nodes: bool,
    pub dash: [u16; 3],
    pub gap: [u16; 3],
    pub panel: i32,
    pub mtex: Vec<Option<MTex>>,
    pub nodetree: Option<EmbeddedNodeTree>,
    pub color_modifiers: Vec<LineStyleModifier>,
    pub alpha_modifiers: Vec<LineStyleModifier>,
    pub thickness_modifiers: Vec<LineStyleModifier>,
    pub geometry_modifiers: Vec<LineStyleModifier>,
}

impl FreestyleLineStyle {
    /// `linestyle_init_data` / `BKE_linestyle_new`: DNA defaults plus a
    /// default Sampling geometry modifier.
    pub fn new(name: &str) -> Self {
        let mut style = FreestyleLineStyle {
            name: name.to_string(),
            color: [0.0, 0.0, 0.0],
            alpha: 1.0,
            thickness: 3.0,
            thickness_position: 1, // center
            thickness_ratio: 0.5,
            flag: style_flag::LS_SAME_OBJECT
                | style_flag::LS_NO_SORTING
                | style_flag::LS_TEXTURE,
            caps: 1,     // butt
            chaining: 1, // plain
            rounds: 3,
            split_length: 100.0,
            min_angle: 0.0,
            max_angle: 0.0,
            min_length: 0.0,
            max_length: 10000.0,
            chain_count: 10,
            split_dash: [0; 3],
            split_gap: [0; 3],
            sort_key: 1,         // distance from camera
            integration_type: 1, // mean
            texstep: 1.0,
            texact: 0,
            pr_texture: 0,
            use_nodes: false,
            dash: [0; 3],
            gap: [0; 3],
            panel: 1, // strokes
            mtex: (0..MAX_MTEX).map(|_| None).collect(),
            nodetree: None,
            color_modifiers: Vec::new(),
            alpha_modifiers: Vec::new(),
            thickness_modifiers: Vec::new(),
            geometry_modifiers: Vec::new(),
        };
        style.modifier_add(
            ModifierCategory::Geometry,
            None,
            modifier_type::LS_MODIFIER_SAMPLING,
        );
        style
    }

    fn stack(&self, category: ModifierCategory) -> &Vec<LineStyleModifier> {
        match category {
            ModifierCategory::Color => &self.color_modifiers,
            ModifierCategory::Alpha => &self.alpha_modifiers,
            ModifierCategory::Thickness => &self.thickness_modifiers,
            ModifierCategory::Geometry => &self.geometry_modifiers,
        }
    }
    fn stack_mut(&mut self, category: ModifierCategory) -> &mut Vec<LineStyleModifier> {
        match category {
            ModifierCategory::Color => &mut self.color_modifiers,
            ModifierCategory::Alpha => &mut self.alpha_modifiers,
            ModifierCategory::Thickness => &mut self.thickness_modifiers,
            ModifierCategory::Geometry => &mut self.geometry_modifiers,
        }
    }

    /// `BKE_linestyle_*_modifier_add`. Returns the new modifier's index,
    /// or `None` for a type that does not belong to the category.
    pub fn modifier_add(
        &mut self,
        category: ModifierCategory,
        name: Option<&str>,
        modifier_type_code: i32,
    ) -> Option<usize> {
        let data = default_data(category, modifier_type_code)?;
        let mut modifier = LineStyleModifier::new(name, modifier_type_code, data);
        let stack = self.stack_mut(category);
        modifier.name = uniquify_name(stack, &modifier.name, modifier_type_code);
        stack.push(modifier);
        Some(stack.len() - 1)
    }

    /// `BKE_linestyle_*_modifier_copy`: deep copy appended to the stack
    /// (ramps/curves cloned, target reference kept).
    pub fn modifier_copy(
        &mut self,
        category: ModifierCategory,
        index: usize,
    ) -> Option<usize> {
        let source = self.stack(category).get(index)?.clone();
        // Validate the type belongs to this category, as alloc would.
        default_data(category, source.modifier_type)?;
        let stack = self.stack_mut(category);
        let mut copy = source;
        copy.name = uniquify_name(stack, &copy.name, copy.modifier_type);
        stack.push(copy);
        Some(stack.len() - 1)
    }

    /// `BKE_linestyle_*_modifier_remove`: 0 on success, -1 when absent.
    pub fn modifier_remove(&mut self, category: ModifierCategory, index: usize) -> i32 {
        let stack = self.stack_mut(category);
        if index >= stack.len() {
            return -1;
        }
        stack.remove(index);
        0
    }

    /// `BKE_linestyle_*_modifier_move`: move one step in `direction`
    /// (negative = up). False when already at the end.
    pub fn modifier_move(
        &mut self,
        category: ModifierCategory,
        index: usize,
        direction: i32,
    ) -> bool {
        let stack = self.stack_mut(category);
        if index >= stack.len() || direction == 0 {
            return false;
        }
        let target = index as i32 + direction.signum();
        if target < 0 || target as usize >= stack.len() {
            return false;
        }
        stack.swap(index, target as usize);
        true
    }

    /// Copy whole style (`linestyle_copy_data`): modifier stacks and
    /// texture slots deep-copied, node tree cloned as embedded data.
    pub fn copy_data(&self) -> Self {
        self.clone()
    }

    /// `linestyle_free_data`.
    pub fn free_data(&mut self) {
        for slot in &mut self.mtex {
            *slot = None;
        }
        self.nodetree = None;
        self.color_modifiers.clear();
        self.alpha_modifiers.clear();
        self.thickness_modifiers.clear();
        self.geometry_modifiers.clear();
    }

    /// `linestyle_foreach_id`: texture IDs, embedded tree, and
    /// distance-from-object targets across the three value stacks.
    pub fn foreach_id<F: FnMut(ForeachId)>(&self, mut f: F) {
        for slot in &self.mtex {
            if let Some(mtex) = slot {
                if let Some(texture) = mtex.texture {
                    f(ForeachId::Texture(texture));
                }
            }
        }
        if self.nodetree.is_some() {
            f(ForeachId::EmbeddedNodeTree);
        }
        for category in [
            ModifierCategory::Color,
            ModifierCategory::Alpha,
            ModifierCategory::Thickness,
        ] {
            for modifier in self.stack(category) {
                if modifier.modifier_type == modifier_type::LS_MODIFIER_DISTANCE_FROM_OBJECT {
                    if let Some(target) = modifier.data.target() {
                        f(ForeachId::Target(target));
                    }
                }
            }
        }
    }

    /// `BKE_linestyle_modifier_list_color_ramps`. Note upstream only
    /// lists four of the eight ramp-carrying types here; preserved.
    pub fn modifier_list_color_ramps(&self) -> Vec<&ColorBand> {
        use modifier_type::*;
        self.color_modifiers
            .iter()
            .filter(|m| {
                matches!(
                    m.modifier_type,
                    LS_MODIFIER_ALONG_STROKE
                        | LS_MODIFIER_DISTANCE_FROM_CAMERA
                        | LS_MODIFIER_DISTANCE_FROM_OBJECT
                        | LS_MODIFIER_MATERIAL
                )
            })
            .filter_map(|m| m.data.color_ramp())
            .collect()
    }

    /// `BKE_linestyle_path_to_color_ramp`: RNA path for a ramp identified
    /// by pointer identity, searching all eight ramp types.
    pub fn path_to_color_ramp(&self, color_ramp: &ColorBand) -> Option<String> {
        for modifier in &self.color_modifiers {
            if let Some(ramp) = modifier.data.color_ramp() {
                if std::ptr::eq(ramp, color_ramp) {
                    return Some(format!(
                        "color_modifiers[\"{}\"].color_ramp",
                        escape_rna_name(&modifier.name)
                    ));
                }
            }
        }
        None
    }

    /// `BKE_linestyle_use_textures`.
    pub fn use_textures(&self, use_shading_nodes: bool) -> bool {
        if use_shading_nodes {
            if self.use_nodes {
                if let Some(tree) = &self.nodetree {
                    return tree.node_classes.contains(&NODE_CLASS_TEXTURE);
                }
            }
            false
        } else {
            self.flag & style_flag::LS_TEXTURE != 0
                && self.mtex.first().map(|slot| slot.is_some()).unwrap_or(false)
        }
    }
}

/// ID references reported by [`FreestyleLineStyle::foreach_id`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForeachId {
    Texture(u64),
    EmbeddedNodeTree,
    Target(u64),
}

fn escape_rna_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch == '"' || ch == '\\' {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

/// Active line style of a view layer: the active lineset's style, if any.
pub fn active_from_linesets<'a>(
    linesets: &'a [Option<&'a FreestyleLineStyle>],
    active_index: Option<usize>,
) -> Option<&'a FreestyleLineStyle> {
    active_index.and_then(|i| linesets.get(i).copied().flatten())
}

/// Description of the default stroke shader `BKE_linestyle_default_shader`
/// builds: three nodes and two links.
#[derive(Clone, Debug, PartialEq)]
pub struct DefaultShader {
    pub tree_name: String,
    pub nodes: Vec<DefaultShaderNode>,
    /// (from node, from socket, to node, to socket)
    pub links: Vec<(usize, usize, usize, usize)>,
    pub active_node: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DefaultShaderNode {
    pub node_type: &'static str,
    pub location: [f32; 2],
    pub custom1: i32,
    pub custom2: i32,
}

/// Build the default-shader description and attach it as the style's
/// embedded tree. Upstream asserts no tree exists yet.
pub fn default_shader(style: &mut FreestyleLineStyle) -> DefaultShader {
    debug_assert!(style.nodetree.is_none());
    let shader = DefaultShader {
        tree_name: "stroke_shader".to_string(),
        nodes: vec![
            DefaultShaderNode {
                node_type: "ShaderNodeUVAlongStroke",
                location: [-200.0, 100.0],
                custom1: 0, // use_tips off
                custom2: 0,
            },
            DefaultShaderNode {
                node_type: "ShaderNodeTexImage",
                location: [0.0, 100.0],
                custom1: 0,
                custom2: 0,
            },
            DefaultShaderNode {
                node_type: "ShaderNodeOutputLineStyle",
                location: [300.0, 100.0],
                custom1: 0, // MA_RAMP_BLEND
                custom2: 0, // use_clamp off
            },
        ],
        links: vec![(0, 0, 1, 0), (1, 0, 2, 0)],
        active_node: 1,
    };
    style.nodetree = Some(EmbeddedNodeTree {
        name: shader.tree_name.clone(),
        node_classes: vec![NODE_CLASS_TEXTURE],
    });
    shader
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_style_defaults_and_sampling() {
        let style = FreestyleLineStyle::new("LineStyle");
        assert_eq!(style.thickness, 3.0);
        assert_eq!(style.alpha, 1.0);
        assert_eq!(style.geometry_modifiers.len(), 1);
        let sampling = &style.geometry_modifiers[0];
        assert_eq!(sampling.name, "Sampling");
        assert_eq!(sampling.influence, 1.0);
        assert_eq!(sampling.flags, LS_MODIFIER_ENABLED | LS_MODIFIER_EXPANDED);
        assert!(matches!(
            sampling.data,
            ModifierData::Sampling { sampling } if sampling == 10.0
        ));
    }

    #[test]
    fn add_defaults_per_category() {
        let mut style = FreestyleLineStyle::new("S");
        let i = style
            .modifier_add(ModifierCategory::Color, None, modifier_type::LS_MODIFIER_NOISE)
            .unwrap();
        match &style.color_modifiers[i].data {
            ModifierData::ColorRamp { noise, color_ramp, .. } => {
                assert_eq!(*noise, Some((10.0, 10.0, 512)));
                assert!(color_ramp.is_some());
            }
            other => panic!("unexpected data {other:?}"),
        }
        // Wrong-category types are rejected.
        assert!(style
            .modifier_add(ModifierCategory::Color, None, modifier_type::LS_MODIFIER_SAMPLING)
            .is_none());
        assert!(style
            .modifier_add(ModifierCategory::Alpha, None, modifier_type::LS_MODIFIER_CALLIGRAPHY)
            .is_none());
        let i = style
            .modifier_add(
                ModifierCategory::Thickness,
                None,
                modifier_type::LS_MODIFIER_CALLIGRAPHY,
            )
            .unwrap();
        match &style.thickness_modifiers[i].data {
            ModifierData::Calligraphy { min_thickness, max_thickness, orientation } => {
                assert_eq!((*min_thickness, *max_thickness), (1.0, 10.0));
                assert!((orientation - deg2rad(60.0)).abs() < 1e-6);
            }
            other => panic!("unexpected data {other:?}"),
        }
        // Alpha material defaults to line alpha; thickness to line colour.
        let i = style
            .modifier_add(ModifierCategory::Alpha, None, modifier_type::LS_MODIFIER_MATERIAL)
            .unwrap();
        match &style.alpha_modifiers[i].data {
            ModifierData::Curve { mat_attr, .. } => {
                assert_eq!(*mat_attr, Some(material_attr::LS_MODIFIER_MATERIAL_LINE_A))
            }
            other => panic!("unexpected data {other:?}"),
        }
    }

    #[test]
    fn unique_names_copy_move_remove() {
        let mut style = FreestyleLineStyle::new("S");
        style.modifier_add(ModifierCategory::Color, None, modifier_type::LS_MODIFIER_TANGENT);
        style.modifier_add(ModifierCategory::Color, None, modifier_type::LS_MODIFIER_TANGENT);
        assert_eq!(style.color_modifiers[0].name, "Tangent");
        assert_eq!(style.color_modifiers[1].name, "Tangent.001");
        let copied = style.modifier_copy(ModifierCategory::Color, 0).unwrap();
        assert_eq!(style.color_modifiers[copied].name, "Tangent.002");
        assert!(style.modifier_move(ModifierCategory::Color, copied, -1));
        assert_eq!(style.color_modifiers[1].name, "Tangent.002");
        assert!(!style.modifier_move(ModifierCategory::Color, 0, -1));
        assert_eq!(style.modifier_remove(ModifierCategory::Color, 0), 0);
        assert_eq!(style.modifier_remove(ModifierCategory::Color, 99), -1);
        assert_eq!(style.color_modifiers.len(), 2);
    }

    #[test]
    fn color_ramps_listing_and_path() {
        let mut style = FreestyleLineStyle::new("S");
        style.modifier_add(ModifierCategory::Color, None, modifier_type::LS_MODIFIER_TANGENT);
        style.modifier_add(
            ModifierCategory::Color,
            None,
            modifier_type::LS_MODIFIER_ALONG_STROKE,
        );
        // Listing covers Along Stroke but not Tangent (upstream quirk).
        assert_eq!(style.modifier_list_color_ramps().len(), 1);
        // Path lookup covers both.
        let ramp_ptr: *const ColorBand =
            style.color_modifiers[0].data.color_ramp().unwrap();
        // SAFETY: pointer into style, used only for identity comparison
        // while style is alive and unmodified.
        let ramp = unsafe { &*ramp_ptr };
        assert_eq!(
            style.path_to_color_ramp(ramp).as_deref(),
            Some("color_modifiers[\"Tangent\"].color_ramp")
        );
        let foreign = ColorBand::new(true);
        assert!(style.path_to_color_ramp(&foreign).is_none());
    }

    #[test]
    fn use_textures_both_modes() {
        let mut style = FreestyleLineStyle::new("S");
        assert!(!style.use_textures(false));
        style.mtex[0] = Some(MTex { texture: Some(5) });
        assert!(style.use_textures(false));
        style.flag &= !style_flag::LS_TEXTURE;
        assert!(!style.use_textures(false));
        assert!(!style.use_textures(true));
        let shader = default_shader(&mut style);
        assert_eq!(shader.nodes.len(), 3);
        assert_eq!(shader.links, vec![(0, 0, 1, 0), (1, 0, 2, 0)]);
        style.use_nodes = true;
        assert!(style.use_textures(true));
    }

    #[test]
    fn ramp_and_curve_evaluation() {
        let ramp = ColorBand::new(true);
        assert_eq!(ramp.evaluate(0.0), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(ramp.evaluate(0.5), [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(ramp.evaluate(2.0), [1.0, 1.0, 1.0, 1.0]);
        let curve = CurveMapping::new_unit();
        assert_eq!(curve.evaluate(0.25), 0.25);
        assert_eq!(curve.evaluate(-1.0), 0.0);
    }
}
