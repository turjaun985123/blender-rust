//! Stroke shaders for creation of stylized strokes, plus examples of
//! Python shader definition. Kernel shaders re-exported from
//! `_freestyle` are listed in ALL; the Python-defined shaders are
//! extracted as data and their per-vertex formulas implemented over
//! stand-in stroke vertices (kernel-computed inputs — density, Z,
//! normals, curvature, noise turbulence, random draws — arrive as
//! arguments). The `_freestyle` kernel, stroke resampling/removal
//! and bpy debug flag are the named omissions.
pub const ORIGINAL_PATH: &str = "scripts/freestyle/modules/freestyle/shaders.py";
pub const ORIGINAL_LINES: u32 = 1412;
pub const STATUS: &str = "written-partial: _freestyle kernel shaders/functions, Noise turbulence, stroke resample/remove_vertex (Python-defined formulas over stand-ins)";

/// `__all__`, complete, in source order.
pub const ALL: &[&str] = &["BackboneStretcherShader", "BezierCurveShader", "BlenderTextureShader", "CalligraphicShader", "ColorNoiseShader", "ConstantColorShader", "ConstantThicknessShader", "ConstrainedIncreasingThicknessShader", "GuidingLinesShader", "IncreasingColorShader", "IncreasingThicknessShader", "PolygonalizationShader", "RoundCapShader", "SamplingShader", "SmoothingShader", "SpatialNoiseShader", "SquareCapShader", "StrokeTextureStepShader", "ThicknessNoiseShader", "TipRemoverShader", "py2DCurvatureColorShader", "pyBackboneStretcherNoCuspShader", "pyBackboneStretcherShader", "pyBluePrintCirclesShader", "pyBluePrintDirectedSquaresShader", "pyBluePrintEllipsesShader", "pyBluePrintSquaresShader", "pyConstantColorShader", "pyConstantThicknessShader", "pyConstrainedIncreasingThicknessShader", "pyDecreasingThicknessShader", "pyDepthDiscontinuityThicknessShader", "pyDiffusion2Shader", "pyFXSVaryingThicknessWithDensityShader", "pyGuidingLineShader", "pyHLRShader", "pyImportance2DThicknessShader", "pyImportance3DThicknessShader", "pyIncreasingColorShader", "pyIncreasingThicknessShader", "pyInterpolateColorShader", "pyLengthDependingBackboneStretcherShader", "pyMaterialColorShader", "pyModulateAlphaShader", "pyNonLinearVaryingThicknessShader", "pyPerlinNoise1DShader", "pyPerlinNoise2DShader", "pyRandomColorShader", "pySLERPThicknessShader", "pySamplingShader", "pySinusDisplacementShader", "pyTVertexRemoverShader", "pyTVertexThickenerShader", "pyTimeColorShader", "pyTipRemoverShader", "pyZDependingThicknessShader"];

/// Imports in source order (module, names).
pub const IMPORTS: &[(&str, &[&str])] = &[
    ("_freestyle", &["BackboneStretcherShader", "BezierCurveShader", "BlenderTextureShader", "CalligraphicShader", "ColorNoiseShader", "ConstantColorShader", "ConstantThicknessShader", "ConstrainedIncreasingThicknessShader", "GuidingLinesShader", "IncreasingColorShader", "IncreasingThicknessShader", "PolygonalizationShader", "SamplingShader", "SmoothingShader", "SpatialNoiseShader", "StrokeTextureStepShader", "ThicknessNoiseShader", "TipRemoverShader"]),
    ("freestyle.types", &["Interface0DIterator", "Nature", "Noise", "StrokeAttribute", "StrokeShader", "StrokeVertexIterator", "StrokeVertex"]),
    ("freestyle.functions", &["Curvature2DAngleF0D", "DensityF0D", "GetProjectedZF0D", "MaterialF0D", "Normal2DF0D", "Orientation2DF1D", "ZDiscontinuityF0D"]),
    ("freestyle.predicates", &["pyVertexNatureUP0D", "pyUEqualsUP0D"]),
    ("freestyle.utils", &["bound", "BoundingBox", "pairwise", "phase_to_direction"]),
    ("freestyle.utils", &["ContextFunctions as CF"]),
    ("", &["bpy"]),
    ("", &["random"]),
    ("math", &["atan", "cos", "pi", "sin", "sinh", "sqrt"]),
    ("mathutils", &["Vector"]),
    ("random", &["randint"]),
];

/// One Python-defined class: name, bases, docstring summary,
/// __init__ parameters with defaults, and methods
/// (name, parameters, defaults).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub doc: &'static str,
    pub init_params: &'static [&'static str],
    pub init_defaults: &'static [&'static str],
    pub methods: &'static [(&'static str, &'static [&'static str], &'static [&'static str])],
}

/// Python-defined classes in source order, complete.
pub const CLASSES: &[ClassDef] = &[
    ClassDef { name: "pyDepthDiscontinuityThicknessShader", bases: &["StrokeShader"], doc: "Assigns a thickness to the stroke based on the stroke's distance to the camera (Z-value).",
        init_params: &["self", "min", "max"], init_defaults: &[], methods: &[("__init__", &["self", "min", "max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyConstantThicknessShader", bases: &["StrokeShader"], doc: "Assigns a constant thickness along the stroke.",
        init_params: &["self", "thickness"], init_defaults: &[], methods: &[("__init__", &["self", "thickness"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyFXSVaryingThicknessWithDensityShader", bases: &["StrokeShader"], doc: "Assigns thickness to a stroke based on the density of the diffuse map.",
        init_params: &["self", "wsize", "threshold_min", "threshold_max", "thicknessMin", "thicknessMax"], init_defaults: &[], methods: &[("__init__", &["self", "wsize", "threshold_min", "threshold_max", "thicknessMin", "thicknessMax"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyIncreasingThicknessShader", bases: &["StrokeShader"], doc: "Increasingly thickens the stroke.",
        init_params: &["self", "thicknessMin", "thicknessMax"], init_defaults: &[], methods: &[("__init__", &["self", "thicknessMin", "thicknessMax"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyConstrainedIncreasingThicknessShader", bases: &["StrokeShader"], doc: "Increasingly thickens the stroke, constrained by a ratio of the stroke's length.",
        init_params: &["self", "thicknessMin", "thicknessMax", "ratio"], init_defaults: &[], methods: &[("__init__", &["self", "thicknessMin", "thicknessMax", "ratio"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyDecreasingThicknessShader", bases: &["StrokeShader"], doc: "Inverse of pyIncreasingThicknessShader, decreasingly thickens the stroke.",
        init_params: &["self", "thicknessMin", "thicknessMax"], init_defaults: &[], methods: &[("__init__", &["self", "thicknessMin", "thicknessMax"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyNonLinearVaryingThicknessShader", bases: &["StrokeShader"], doc: "Assigns thickness to a stroke based on an exponential function.",
        init_params: &["self", "thicknessExtremity", "thicknessMiddle", "exponent"], init_defaults: &[], methods: &[("__init__", &["self", "thicknessExtremity", "thicknessMiddle", "exponent"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pySLERPThicknessShader", bases: &["StrokeShader"], doc: "Assigns thickness to a stroke based on spherical linear interpolation.",
        init_params: &["self", "thicknessMin", "thicknessMax", "omega"], init_defaults: &["1.2"], methods: &[("__init__", &["self", "thicknessMin", "thicknessMax", "omega"], &["1.2"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyTVertexThickenerShader", bases: &["StrokeShader"], doc: "Thickens TVertices (visual intersections between two edges).",
        init_params: &["self", "a", "n"], init_defaults: &["1.5", "3"], methods: &[("__init__", &["self", "a", "n"], &["1.5", "3"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyImportance2DThicknessShader", bases: &["StrokeShader"], doc: "Assigns thickness based on distance to a given point in 2D space. the thickness is inverted, so the vertices closest to the specified point have the lowest thic",
        init_params: &["self", "x", "y", "w", "kmin", "kmax"], init_defaults: &[], methods: &[("__init__", &["self", "x", "y", "w", "kmin", "kmax"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyImportance3DThicknessShader", bases: &["StrokeShader"], doc: "Assigns thickness based on distance to a given point in 3D space.",
        init_params: &["self", "x", "y", "z", "w", "kmin", "kmax"], init_defaults: &[], methods: &[("__init__", &["self", "x", "y", "z", "w", "kmin", "kmax"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyZDependingThicknessShader", bases: &["StrokeShader"], doc: "Assigns thickness based on an object's local Z depth (point closest to camera is 1, point furthest from camera is zero).",
        init_params: &["self", "min", "max"], init_defaults: &[], methods: &[("__init__", &["self", "min", "max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyConstantColorShader", bases: &["StrokeShader"], doc: "Assigns a constant color to the stroke.",
        init_params: &["self", "r", "g", "b", "a"], init_defaults: &["1"], methods: &[("__init__", &["self", "r", "g", "b", "a"], &["1"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyIncreasingColorShader", bases: &["StrokeShader"], doc: "Fades from one color to another along the stroke.",
        init_params: &["self", "r1", "g1", "b1", "a1", "r2", "g2", "b2", "a2"], init_defaults: &[], methods: &[("__init__", &["self", "r1", "g1", "b1", "a1", "r2", "g2", "b2", "a2"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyInterpolateColorShader", bases: &["StrokeShader"], doc: "Fades from one color to another and back.",
        init_params: &["self", "r1", "g1", "b1", "a1", "r2", "g2", "b2", "a2"], init_defaults: &[], methods: &[("__init__", &["self", "r1", "g1", "b1", "a1", "r2", "g2", "b2", "a2"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyModulateAlphaShader", bases: &["StrokeShader"], doc: "Limits the stroke's alpha between a min and max value.",
        init_params: &["self", "min", "max"], init_defaults: &["0", "1"], methods: &[("__init__", &["self", "min", "max"], &["0", "1"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyMaterialColorShader", bases: &["StrokeShader"], doc: "Assigns the color of the underlying material to the stroke.",
        init_params: &["self", "threshold"], init_defaults: &["50"], methods: &[("__init__", &["self", "threshold"], &["50"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyRandomColorShader", bases: &["StrokeShader"], doc: "Assigns a color to the stroke based on given seed.",
        init_params: &["self", "s"], init_defaults: &["1"], methods: &[("__init__", &["self", "s"], &["1"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "py2DCurvatureColorShader", bases: &["StrokeShader"], doc: "Assigns a color (grayscale) to the stroke based on the curvature. A higher curvature will yield a brighter color.",
        init_params: &[], init_defaults: &[], methods: &[("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyTimeColorShader", bases: &["StrokeShader"], doc: "Assigns a grayscale value that increases for every vertex. The brightness will increase along the stroke.",
        init_params: &["self", "step"], init_defaults: &["0.01"], methods: &[("__init__", &["self", "step"], &["0.01"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pySamplingShader", bases: &["StrokeShader"], doc: "Resamples the stroke, which gives the stroke the amount of vertices specified.",
        init_params: &["self", "sampling"], init_defaults: &[], methods: &[("__init__", &["self", "sampling"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyBackboneStretcherShader", bases: &["StrokeShader"], doc: "Stretches the stroke's backbone by a given length (in pixels).",
        init_params: &["self", "l"], init_defaults: &[], methods: &[("__init__", &["self", "l"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyLengthDependingBackboneStretcherShader", bases: &["StrokeShader"], doc: "Stretches the stroke's backbone proportional to the stroke's length NOTE: you'll probably want an l somewhere between (0.5 - 0). A value that is too high may yi",
        init_params: &["self", "l"], init_defaults: &[], methods: &[("__init__", &["self", "l"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyGuidingLineShader", bases: &["StrokeShader"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyBackboneStretcherNoCuspShader", bases: &["StrokeShader"], doc: "Stretches the stroke's backbone, excluding cusp vertices (end junctions).",
        init_params: &["self", "l"], init_defaults: &[], methods: &[("__init__", &["self", "l"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyDiffusion2Shader", bases: &["StrokeShader"], doc: "Iteratively adds an offset to the position of each stroke vertex in the direction perpendicular to the stroke direction at the point. The offset is scaled by th",
        init_params: &["self", "lambda1", "nbIter"], init_defaults: &[], methods: &[("__init__", &["self", "lambda1", "nbIter"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyTipRemoverShader", bases: &["StrokeShader"], doc: "Removes the tips of the stroke.",
        init_params: &["self", "l"], init_defaults: &[], methods: &[("__init__", &["self", "l"], &[]), ("check_vertex", &["v", "length"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyTVertexRemoverShader", bases: &["StrokeShader"], doc: "Removes t-vertices from the stroke.",
        init_params: &[], init_defaults: &[], methods: &[("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyHLRShader", bases: &["StrokeShader"], doc: "Controls visibility based upon the quantitative invisibility (QI) based on hidden line removal (HLR).",
        init_params: &[], init_defaults: &[], methods: &[("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pySinusDisplacementShader", bases: &["StrokeShader"], doc: "Displaces the stroke in the shape of a sine wave.",
        init_params: &["self", "f", "a"], init_defaults: &[], methods: &[("__init__", &["self", "f", "a"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyPerlinNoise1DShader", bases: &["StrokeShader"], doc: "Displaces the stroke using the curvilinear abscissa. This means that lines with the same length and sampling interval will be identically distorted.",
        init_params: &["self", "freq", "amp", "oct", "seed"], init_defaults: &["10", "10", "4", "-1"], methods: &[("__init__", &["self", "freq", "amp", "oct", "seed"], &["10", "10", "4", "-1"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyPerlinNoise2DShader", bases: &["StrokeShader"], doc: "Displaces the stroke using the strokes coordinates. This means that in a scene no strokes will be distorted identically. More information on the noise shaders c",
        init_params: &["self", "freq", "amp", "oct", "seed"], init_defaults: &["10", "10", "4", "-1"], methods: &[("__init__", &["self", "freq", "amp", "oct", "seed"], &["10", "10", "4", "-1"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyBluePrintCirclesShader", bases: &["StrokeShader"], doc: "Draws the silhouette of the object as a circle.",
        init_params: &["self", "turns", "random_radius", "random_center"], init_defaults: &["1", "3", "5"], methods: &[("__init__", &["self", "turns", "random_radius", "random_center"], &["1", "3", "5"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyBluePrintEllipsesShader", bases: &["StrokeShader"], doc: "",
        init_params: &["self", "turns", "random_radius", "random_center"], init_defaults: &["1", "3", "5"], methods: &[("__init__", &["self", "turns", "random_radius", "random_center"], &["1", "3", "5"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyBluePrintSquaresShader", bases: &["StrokeShader"], doc: "",
        init_params: &["self", "turns", "bb_len", "bb_rand"], init_defaults: &["1", "10", "0"], methods: &[("__init__", &["self", "turns", "bb_len", "bb_rand"], &["1", "10", "0"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "pyBluePrintDirectedSquaresShader", bases: &["StrokeShader"], doc: "Replaces the stroke with a directed square.",
        init_params: &["self", "turns", "bb_len", "mult"], init_defaults: &["1", "10", "1"], methods: &[("__init__", &["self", "turns", "bb_len", "mult"], &["1", "10", "1"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "RoundCapShader", bases: &["StrokeShader"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("round_cap_thickness", &["self", "x"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "SquareCapShader", bases: &["StrokeShader"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("shade", &["self", "stroke"], &[])] },
];

/// Module-level functions (name, parameters, defaults).
pub const FUNCTIONS: &[(&str, &[&str], &[&str])] = &[
    ("iter_stroke_vertices", &["stroke", "epsilon"], &["1e-06"]),
];

pub fn class_def(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

// ---- Logic over stand-ins ----

pub type Vec2 = [f64; 2];
pub const NATURE_T_VERTEX: u32 = 1 << 0;
pub const NATURE_CUSP: u32 = 1 << 1;
pub const NATURE_VIEW_VERTEX: u32 = 1 << 2;

fn sub(a: Vec2, b: Vec2) -> Vec2 { [a[0] - b[0], a[1] - b[1]] }
fn add(a: Vec2, b: Vec2) -> Vec2 { [a[0] + b[0], a[1] + b[1]] }
fn scale(a: Vec2, s: f64) -> Vec2 { [a[0] * s, a[1] * s] }
fn length(a: Vec2) -> f64 { (a[0] * a[0] + a[1] * a[1]).sqrt() }
fn normalized(a: Vec2) -> Vec2 {
    let l = length(a);
    if l == 0.0 { [0.0, 0.0] } else { scale(a, 1.0 / l) }
}
pub fn bound(lower: f64, x: f64, higher: f64) -> f64 {
    if x <= lower { lower } else if x >= higher { higher } else { x }
}

/// StrokeVertex stand-in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVert {
    pub point: Vec2,
    pub u: f64,
    pub nature: u32,
    pub thickness: (f64, f64),
    pub color: [f64; 3],
    pub alpha: f64,
    pub visible: bool,
    pub curvilinear_abscissa: f64,
}
impl Default for SVert {
    fn default() -> Self { SVert { point: [0.0, 0.0], u: 0.0, nature: 0,
        thickness: (0.0, 0.0), color: [0.0; 3], alpha: 1.0, visible: true,
        curvilinear_abscissa: 0.0 } }
}

pub fn stroke_length(points: &[Vec2]) -> f64 {
    points.windows(2).map(|w| length(sub(w[1], w[0]))).sum()
}
fn set_thickness(v: &mut SVert, t: f64) { v.thickness = (t / 2.0, t / 2.0); }

// -- Thickness shaders --

/// pyDepthDiscontinuityThicknessShader: thickness = (max-min)*z + min
/// (not halved, unlike most thickness shaders).
pub fn depth_discontinuity_thickness(z_values: &[f64], min: f64, max: f64) -> Vec<(f64, f64)> {
    let (a, b) = (max - min, min);
    z_values.iter().map(|z| { let t = a * z + b; (t, t) }).collect()
}
/// pyConstantThicknessShader.
pub fn constant_thickness(stroke: &mut [SVert], thickness: f64) {
    for v in stroke { v.thickness = (thickness / 2.0, thickness / 2.0); }
}
/// pyFXSVaryingThicknessWithDensityShader.
pub fn fxs_thickness(densities: &[f64], threshold_min: f64, threshold_max: f64,
                     thickness_min: f64, thickness_max: f64) -> Vec<(f64, f64)> {
    let d_thr = threshold_max - threshold_min;
    let d_thick = thickness_max - thickness_min;
    densities.iter().map(|c| {
        let c = bound(threshold_min, *c, threshold_max);
        let t = (threshold_max - c) / d_thr * d_thick + thickness_min;
        (t / 2.0, t / 2.0)
    }).collect()
}
/// Shared tent profile of increasing/constrained/SLERP shaders:
/// c = i/n; first half lerps min->max, second half max->min.
fn tent(i: usize, n: usize, lo: f64, hi: f64) -> f64 {
    let c = i as f64 / n as f64;
    if (i as f64) < n as f64 * 0.5 {
        (1.0 - c) * lo + c * hi
    } else {
        (1.0 - c) * hi + c * lo
    }
}
/// pyIncreasingThicknessShader.
pub fn increasing_thickness(stroke: &mut [SVert], tmin: f64, tmax: f64) {
    let n = stroke.len();
    for i in 0..n { let t = tent(i, n, tmin, tmax); set_thickness(&mut stroke[i], t); }
}
/// pyConstrainedIncreasingThicknessShader: max capped by ratio*length;
/// last vertex forced to thicknessMin.
pub fn constrained_increasing_thickness(stroke: &mut [SVert], tmin: f64, tmax: f64,
                                        ratio: f64, length_2d: f64) {
    let n = stroke.len();
    let max_t = (ratio * length_2d).min(tmax);
    for i in 0..n {
        if i == n - 1 { set_thickness(&mut stroke[i], tmin); }
        else { let t = tent(i, n, tmin, max_t); set_thickness(&mut stroke[i], t); }
    }
}
/// pyDecreasingThicknessShader: caps 0.33*l / 0.10*l, linear falloff.
pub fn decreasing_thickness(stroke: &mut [SVert], tmin: f64, tmax: f64, length_2d: f64) {
    let n = stroke.len();
    let t_max = tmax.min(0.33 * length_2d);
    let t_min = tmin.min(0.10 * length_2d);
    for i in 0..n {
        let c = i as f64 / n as f64;
        let t = (1.0 - c) * t_max + c * t_min;
        set_thickness(&mut stroke[i], t);
    }
}
/// pyNonLinearVaryingThicknessShader (note swapped min/max naming in
/// the source: extremity is the max, middle the min).
pub fn nonlinear_thickness(stroke: &mut [SVert], extremity: f64, middle: f64, exponent: f64) {
    let n = stroke.len();
    for i in 0..n {
        let mut c = if (i as f64) < n as f64 / 2.0 {
            i as f64 / n as f64
        } else {
            (n - i) as f64 / n as f64
        };
        c = c.powf(exponent) * 2f64.powf(exponent);
        let t = (1.0 - c) * extremity + c * middle;
        set_thickness(&mut stroke[i], t);
    }
}
/// pySLERPThicknessShader (omega default 1.2; note sin/sinh mix).
pub fn slerp_thickness(stroke: &mut [SVert], tmin: f64, tmax: f64, omega: f64,
                       length_2d: f64) {
    let n = stroke.len();
    let max_t = tmax.min(0.33 * length_2d);
    let sinhyp = omega.sinh();
    for i in 0..n {
        let c = i as f64 / n as f64;
        let t = if (i as f64) < n as f64 * 0.5 {
            ((1.0 - c) * omega).sin() / sinhyp * tmin
                + (c * omega).sin() / sinhyp * max_t
        } else {
            ((1.0 - c) * omega).sin() / sinhyp * max_t
                + (c * omega).sin() / sinhyp * tmin
        };
        set_thickness(&mut stroke[i], t);
    }
}
/// pyTVertexThickenerShader factor for position count in 0..n:
/// r = term*(n/(count+1)-1)+1 with term = (a-1)/(n-1).
pub fn tvertex_thickener_factor(a: f64, n: usize, count: usize) -> f64 {
    let term = (a - 1.0) / (n as f64 - 1.0);
    term * (n as f64 / (count as f64 + 1.0) - 1.0) + 1.0
}
pub fn tvertex_thickener(stroke: &mut [SVert], a: f64, n: usize) {
    if stroke.is_empty() { return; }
    if stroke[0].nature & NATURE_T_VERTEX != 0 {
        for count in 0..n.min(stroke.len()) {
            let r = tvertex_thickener_factor(a, n, count);
            let (tr, tl) = stroke[count].thickness;
            stroke[count].thickness = (r * tr, r * tl);
        }
    }
    let last = stroke.len() - 1;
    if stroke[last].nature & NATURE_T_VERTEX != 0 {
        for count in 0..n.min(stroke.len()) {
            let r = tvertex_thickener_factor(a, n, count);
            let (tr, tl) = stroke[last - count].thickness;
            stroke[last - count].thickness = (r * tr, r * tl);
        }
    }
}
/// Importance thickness factor (2D and 3D variants share it):
/// kmin beyond w, else linear blend; applied as k*t/2.
pub fn importance_factor(distance: f64, w: f64, kmin: f64, kmax: f64) -> f64 {
    if distance > w { kmin }
    else { (kmax * (w - distance) + kmin * distance) / w }
}
/// pyZDependingThicknessShader: z normalized against
/// [min(1, zs), max(0, zs)]; thickness (1-z)*max + z*min, not halved.
pub fn z_depending_thickness(z_indices: &[f64], min: f64, max: f64) -> Vec<(f64, f64)> {
    let z_min = z_indices.iter().cloned().fold(1.0f64, f64::min);
    let z_max = z_indices.iter().cloned().fold(0.0f64, f64::max);
    let z_diff = 1.0 / (z_max - z_min);
    z_indices.iter().map(|zi| {
        let z = (zi - z_min) * z_diff;
        let t = (1.0 - z) * max + z * min;
        (t, t)
    }).collect()
}

// -- Color & alpha shaders --

pub fn constant_color(stroke: &mut [SVert], rgb: [f64; 3], alpha: f64) {
    for v in stroke { v.color = rgb; v.alpha = alpha; }
}
fn lerp_color(c1: [f64; 4], c2: [f64; 4], c: f64) -> [f64; 4] {
    let mut out = [0.0; 4];
    for i in 0..4 { out[i] = (1.0 - c) * c1[i] + c * c2[i]; }
    out
}
/// pyIncreasingColorShader: c = i/(n-1).
pub fn increasing_color(stroke: &mut [SVert], c1: [f64; 4], c2: [f64; 4]) {
    let n = stroke.len().saturating_sub(1);
    for (i, v) in stroke.iter_mut().enumerate() {
        let color = lerp_color(c1, c2, i as f64 / n as f64);
        v.color = [color[0], color[1], color[2]];
        v.alpha = color[3];
    }
}
/// pyInterpolateColorShader: tent c = 1 - 2*|i/(n-1) - 0.5|.
pub fn interpolate_color(stroke: &mut [SVert], c1: [f64; 4], c2: [f64; 4]) {
    let n = stroke.len().saturating_sub(1);
    for (i, v) in stroke.iter_mut().enumerate() {
        let c = 1.0 - 2.0 * ((i as f64 / n as f64) - 0.5).abs();
        let color = lerp_color(c1, c2, c);
        v.color = [color[0], color[1], color[2]];
        v.alpha = color[3];
    }
}
/// pyModulateAlphaShader: alpha = bound(min, alpha*y*0.0025, max).
pub fn modulate_alpha(stroke: &mut [SVert], min: f64, max: f64) {
    for v in stroke {
        v.alpha = bound(min, v.alpha * v.point[1] * 0.0025, max);
    }
}
/// pyMaterialColorShader: diffuse RGB -> CIE LUV, lightness adjusted
/// around the threshold (default 50), back to RGB clamped at 0.
pub fn material_color(diffuse: [f64; 4], threshold: f64) -> [f64; 3] {
    let (xn, yn, yn_lum) = (0.312713, 0.329016, 1.0);
    let denom_n = -2.0 * xn + 12.0 * yn + 3.0;
    let un = 4.0 * xn / denom_n;
    let vn = 9.0 * yn / denom_n;
    let (r, g, b) = (diffuse[0], diffuse[1], diffuse[2]);
    let (mut x, mut y, mut z) = (
        0.412453 * r + 0.35758 * g + 0.180423 * b,
        0.212671 * r + 0.71516 * g + 0.072169 * b,
        0.019334 * r + 0.11919 * g + 0.950227 * b,
    );
    if x == 0.0 && y == 0.0 && z == 0.0 { x = 0.01; y = 0.01; z = 0.01; }
    let u = 4.0 * x / (x + 15.0 * y + 3.0 * z);
    let v = 9.0 * y / (x + 15.0 * y + 3.0 * z);
    let mut l = 116.0 * (y / yn_lum).powf(1.0 / 3.0) - 16.0;
    let mut uu = 13.0 * l * (u - un);
    let mut vv = 13.0 * l * (v - vn);
    if l > threshold {
        l /= 1.3;
        uu += 10.0;
    } else {
        l += 2.5 * (100.0 - l) * 0.2;
        uu /= 3.0;
        vv /= 3.0;
    }
    let u2 = uu / (13.0 * l) + un;
    let v2 = vv / (13.0 * l) + vn;
    let y2 = yn_lum * ((l + 16.0) / 116.0).powi(3);
    let x2 = -9.0 * y2 * u2 / ((u2 - 4.0) * v2 - u2 * v2);
    let z2 = (9.0 * y2 - 15.0 * v2 * y2 - v2 * x2) / (3.0 * v2);
    [
        (3.240479 * x2 - 1.53715 * y2 - 0.498535 * z2).max(0.0),
        (-0.969256 * x2 + 1.875991 * y2 + 0.041556 * z2).max(0.0),
        (0.055648 * x2 - 0.204043 * y2 + 1.057311 * z2).max(0.0),
    ]
}
/// pyRandomColorShader channel: uniform(15,75)*0.01 per channel.
/// (Source assigns `random.seed = s`, not seeding; draws injected.)
pub fn random_color_channel(uniform_15_75: f64) -> f64 { uniform_15_75 * 0.01 }
/// py2DCurvatureColorShader grayscale: 10*c/pi.
pub fn curvature_color(curvature_angle: f64) -> [f64; 3] {
    let c = 10.0 * curvature_angle / std::f64::consts::PI;
    [c, c, c]
}
/// pyTimeColorShader: grayscale i*step (default step 0.01).
pub fn time_color(stroke: &mut [SVert], step: f64) {
    for (i, v) in stroke.iter_mut().enumerate() {
        let c = i as f64 * step;
        v.color = [c, c, c];
    }
}

// -- Geometry shaders --

/// pyBackboneStretcherShader: extend both ends along end directions.
/// Length-dependent variant scales l by stroke length first.
pub fn backbone_stretcher(points: &mut [Vec2], l: f64) {
    let n = points.len();
    if n < 2 { return; }
    let d1 = normalized(sub(points[0], points[1]));
    let dn = normalized(sub(points[n - 1], points[n - 2]));
    points[0] = add(points[0], scale(d1, l));
    points[n - 1] = add(points[n - 1], scale(dn, l));
}
/// pyBackboneStretcherNoCuspShader: skip an end whose first two
/// vertices share the CUSP nature bit.
pub fn backbone_stretcher_no_cusp(stroke: &mut [SVert], l: f64) {
    let n = stroke.len();
    if n < 2 { return; }
    if stroke[0].nature & stroke[1].nature & NATURE_CUSP == 0 {
        let d1 = normalized(sub(stroke[0].point, stroke[1].point));
        stroke[0].point = add(stroke[0].point, scale(d1, l));
    }
    if stroke[n - 1].nature & stroke[n - 2].nature & NATURE_CUSP == 0 {
        let dn = normalized(sub(stroke[n - 1].point, stroke[n - 2].point));
        stroke[n - 1].point = add(stroke[n - 1].point, scale(dn, l));
    }
}
/// pyGuidingLineShader: project all vertices onto the end-to-end
/// tangent through the middle vertex (first with u >= 0.5).
pub fn guiding_line(stroke: &mut [SVert]) {
    if stroke.is_empty() { return; }
    let t = sub(stroke[stroke.len() - 1].point, stroke[0].point);
    let middle = stroke.iter().position(|v| v.u >= 0.5)
        .unwrap_or(stroke.len() - 1);
    let (center_point, center_u) = (stroke[middle].point, stroke[middle].u);
    for v in stroke.iter_mut() {
        v.point = add(center_point, scale(t, v.u - center_u));
    }
}
/// pyDiffusion2Shader: nb_iter-1 passes of
/// point += normal * lambda * curvature (kernel values injected).
pub fn diffusion2(points: &mut [Vec2], normals: &[Vec2], curvatures: &[f64],
                  lambda: f64, nb_iter: usize) {
    for _ in 1..nb_iter {
        for i in 0..points.len() {
            points[i] = add(points[i], scale(normals[i], lambda * curvatures[i]));
        }
    }
}
/// pyTipRemoverShader.check_vertex.
pub fn tip_check(curvilinear_abscissa: f64, stroke_length: f64, l: f64) -> bool {
    curvilinear_abscissa < l || stroke_length - curvilinear_abscissa < l
}
/// Tip remover guard: needs >= 4 vertices and >= 2 survivors.
pub fn tip_remover_applies(n: usize, remove_count: usize) -> bool {
    n >= 4 && n - remove_count >= 2
}
/// pyTVertexRemoverShader: indices to remove (ends with T_VERTEX),
/// only for strokes of >= 4 vertices.
pub fn tvertex_remover_indices(stroke: &[SVert]) -> Vec<usize> {
    if stroke.len() < 4 { return Vec::new(); }
    let mut out = Vec::new();
    if stroke[0].nature & NATURE_T_VERTEX != 0 { out.push(0); }
    if stroke[stroke.len() - 1].nature & NATURE_T_VERTEX != 0 {
        out.push(stroke.len() - 1);
    }
    out
}
/// pyHLRShader visibility per segment start: visible = !(qi != 0)
/// of the connecting viewedge, updated only at VIEW_VERTEX starts
/// (source carries the previous value otherwise). None for < 4 verts.
pub fn hlr_visibility(natures: &[u32], segment_qi: &[i32]) -> Option<Vec<bool>> {
    if natures.len() < 4 { return None; }
    let mut visible = false;
    let mut out = Vec::new();
    for i in 0..segment_qi.len() {
        if natures[i] & NATURE_VIEW_VERTEX != 0 {
            visible = segment_qi[i] != 0;
        }
        out.push(!visible);
    }
    Some(out)
}
/// pySinusDisplacementShader offset: normal * a*(1-2|u-0.5|) *
/// cos(f*u*6.28) (truncated 2pi preserved).
pub fn sinus_displacement(normal: Vec2, u: f64, f: f64, a: f64) -> Vec2 {
    let amp = a * (1.0 - 2.0 * (u - 0.5).abs());
    scale(normal, amp * (f * u * 6.28).cos())
}
/// Perlin shaders: point = projected + turbulence result on both axes.
/// 1D turbulence input s = projected_x + projected_y.
pub fn perlin_displaced(projected: Vec2, turbulence: f64) -> Vec2 {
    [projected[0] + turbulence, projected[1] + turbulence]
}

// -- Blueprint shaders --

pub fn bounding_corners(points: &[Vec2]) -> (Vec2, Vec2) {
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for p in points {
        for i in 0..2 { min[i] = min[i].min(p[i]); max[i] = max[i].max(p[i]); }
    }
    (min, max)
}
fn phase_direction(i: usize, n: usize) -> (f64, Vec2) {
    let phase = i as f64 / (n - 1) as f64;
    let a = 2.0 * std::f64::consts::PI * phase;
    (phase, [a.cos(), a.sin()])
}
/// pyBluePrintCirclesShader geometry for one turn: center/radius
/// lerp from previous to randomized next over 32 phases; random
/// offsets injected (randint draws).
pub fn blueprint_circle_turn(
    center: Vec2, radius: f64, radius_offset: f64, center_offset: Vec2,
    segments: usize,
) -> Vec<Vec2> {
    let next_center = add(center, center_offset);
    let next_radius = radius + radius_offset;
    (0..segments).map(|i| {
        let (phase, dir) = phase_direction(i, segments);
        let r = radius + (next_radius - radius) * phase;
        let c = add(center, scale(sub(next_center, center), phase));
        add(c, scale(dir, r))
    }).collect()
}
/// Circle radius from bounding box: ((cx-minx)+(cy-miny))/2.
pub fn blueprint_circle_radius(p_min: Vec2, p_max: Vec2) -> (Vec2, f64) {
    let center = scale(add(p_min, p_max), 0.5);
    (center, ((center[0] - p_min[0]) + (center[1] - p_min[1])) / 2.0)
}
/// pyBluePrintEllipsesShader one turn (per-axis radius).
pub fn blueprint_ellipse_turn(
    center: Vec2, radius: Vec2, radius_offset: Vec2, center_offset: Vec2,
    segments: usize,
) -> Vec<Vec2> {
    let next_center = add(center, center_offset);
    let next_radius = add(radius, radius_offset);
    (0..segments).map(|i| {
        let (phase, dir) = phase_direction(i, segments);
        let r = add(radius, scale(sub(next_radius, radius), phase));
        let c = add(center, scale(sub(next_center, center), phase));
        [c[0] + r[0] * dir[0], c[1] + r[1] * dir[1]]
    }).collect()
}
/// Square blueprint backbone points (8) from bounding box + bb_len.
pub fn blueprint_square_points(p_min: Vec2, p_max: Vec2, bb_len: f64) -> [Vec2; 8] {
    [
        [p_min[0] - bb_len, p_min[1]],
        [p_max[0] + bb_len, p_min[1]],
        [p_max[0], p_min[1] - bb_len],
        [p_max[0], p_max[1] + bb_len],
        [p_max[0] + bb_len, p_max[1]],
        [p_min[0] - bb_len, p_max[1]],
        [p_min[0], p_max[1] + bb_len],
        [p_min[0], p_min[1] - bb_len],
    ]
}
/// Directed-square eigen decomposition: mean, variances, eigenvalues
/// (clamped >= 1e-12), theta, and axis vectors e1/e2.
pub fn directed_square_axes(points: &[Vec2], mult: f64) -> (Vec2, Vec2, Vec2, f64, f64) {
    let n = points.len() as f64;
    let mut mean = [0.0, 0.0];
    for p in points { mean = add(mean, *p); }
    mean = scale(mean, 1.0 / n);
    let (mut var, mut var_xy) = ([0.0, 0.0], 0.0);
    for p in points {
        let d = sub(*p, mean);
        var = add(var, [d[0] * d[0], d[1] * d[1]]);
        var_xy += d[0] * d[1];
    }
    var = scale(var, 1.0 / n);
    var_xy /= n;
    let trace = var[0] + var[1];
    let det = var[0] * var[1] - var_xy * var_xy;
    let sqrt_coeff = (trace * trace - 4.0 * det).sqrt();
    let lambda1 = ((trace + sqrt_coeff) / 2.0).max(1e-12);
    let lambda2 = ((trace - sqrt_coeff) / 2.0).max(1e-12);
    let theta = (2.0 * var_xy / (var[0] - var[1])).atan() / 2.0;
    let pi = std::f64::consts::PI;
    let (e1, e2) = if var[1] > var[0] {
        (scale([(theta + pi / 2.0).cos(), (theta + pi / 2.0).sin()], lambda1.sqrt() * mult),
         scale([(theta + pi).cos(), (theta + pi).sin()], lambda2.sqrt() * mult))
    } else {
        (scale([theta.cos(), theta.sin()], lambda1.sqrt() * mult),
         scale([(theta + pi / 2.0).cos(), (theta + pi / 2.0).sin()], lambda2.sqrt() * mult))
    };
    (mean, e1, e2, lambda1, lambda2)
}
/// Square/directed-square segment placement: 4 sides, corner index
/// boundaries at f, 2f, 3f, num_segments; the vertex just before
/// each corner is invisible. Returns (point, visible) per segment
/// index, or None for excess vertices to remove.
pub fn square_segment_point(
    i: usize, num_segments: usize, points: &[Vec2; 4], old_vecs: &[Vec2; 4],
) -> Option<(Vec2, bool)> {
    let f = num_segments / 4;
    let (first, second, third, fourth) = (f, f * 2, f * 3, num_segments);
    let (side, start, denom) = if i < first {
        (0, 0, first - 1)
    } else if i < second {
        (1, first, second - first - 1)
    } else if i < third {
        (2, second, third - second - 1)
    } else if i < fourth {
        (3, third, fourth - third - 1)
    } else {
        return None;
    };
    let t = (i - start) as f64 / denom as f64;
    let visible = i != [first, second, third, fourth][side] - 1;
    Some((add(points[side], scale(old_vecs[side], t)), visible))
}

// -- Cap shaders --

/// iter_stroke_vertices: first vertex plus those farther than
/// epsilon (default 1e-6) from their predecessor. Returns indices.
pub fn iter_stroke_vertex_indices(points: &[Vec2], epsilon: f64) -> Vec<usize> {
    let mut out = vec![0];
    for i in 1..points.len() {
        if length(sub(points[i - 1], points[i])) > epsilon { out.push(i); }
    }
    out
}
/// RoundCapShader.round_cap_thickness: sqrt(1-x^2), x clamped.
pub fn round_cap_thickness(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    (1.0 - x * x).powf(0.5)
}
/// Cap vertex count: max(5, int(total thickness)).
pub fn round_cap_vertex_count(thickness: (f64, f64)) -> usize {
    5.max((thickness.0 + thickness.1) as usize)
}
/// SquareCapShader cap length: total thickness / 2, one extra vertex.
pub fn square_cap_length(thickness: (f64, f64)) -> f64 {
    (thickness.0 + thickness.1) / 2.0
}

pub fn is_kernel_shader(name: &str) -> bool {
    ALL.contains(&name) && class_def(name).is_none()
}
/// Shader category by source section, from the class name.
pub fn shader_category(name: &str) -> &'static str {
    if name.contains("Thickness") || name.contains("Thickener") {
        "thickness"
    } else if name.contains("Color") || name.contains("Alpha") {
        "color"
    } else if name.contains("Cap") {
        "cap"
    } else {
        "geometry"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stroke(n: usize) -> Vec<SVert> { vec![SVert::default(); n] }
    #[test]
    fn thickness_profiles() {
        let mut s = stroke(5);
        increasing_thickness(&mut s, 0.0, 10.0);
        assert_eq!(s[0].thickness, (0.0, 0.0));
        // i=2 of 5: c=0.4 first half: t=0.6*0+0.4*10=4 -> halved 2.
        assert_eq!(s[2].thickness, (2.0, 2.0));
        let mut s2 = stroke(3);
        constant_thickness(&mut s2, 4.0);
        assert_eq!(s2[1].thickness, (2.0, 2.0));
        assert_eq!(depth_discontinuity_thickness(&[0.5], 2.0, 6.0), [(4.0, 4.0)]);
        assert_eq!(z_depending_thickness(&[0.0, 1.0], 2.0, 6.0),
            [(6.0, 6.0), (2.0, 2.0)]);
    }
    #[test]
    fn color_profiles() {
        let mut s = stroke(3);
        increasing_color(&mut s, [0.0, 0.0, 0.0, 0.0], [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(s[1].color, [0.5, 0.5, 0.5]);
        assert_eq!(s[2].alpha, 1.0);
        let mut s2 = stroke(3);
        interpolate_color(&mut s2, [0.0; 4], [1.0; 4]);
        assert_eq!(s2[1].color, [1.0, 1.0, 1.0]);
        assert_eq!(s2[0].color, [0.0, 0.0, 0.0]);
        assert_eq!(curvature_color(std::f64::consts::PI), [10.0, 10.0, 10.0]);
    }
    #[test]
    fn material_color_is_finite_and_clamped() {
        let c = material_color([0.8, 0.2, 0.1, 1.0], 50.0);
        assert!(c.iter().all(|v| v.is_finite() && *v >= 0.0));
        let black = material_color([0.0, 0.0, 0.0, 1.0], 50.0);
        assert!(black.iter().all(|v| v.is_finite() && *v >= 0.0));
    }
    #[test]
    fn geometry_shaders() {
        let mut pts = vec![[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]];
        backbone_stretcher(&mut pts, 0.5);
        assert_eq!(pts[0], [-0.5, 0.0]);
        assert_eq!(pts[2], [2.5, 0.0]);
        assert!(tip_check(1.0, 100.0, 5.0));
        assert!(!tip_check(50.0, 100.0, 5.0));
        assert_eq!(round_cap_thickness(0.0), 1.0);
        assert_eq!(round_cap_thickness(1.0), 0.0);
        assert_eq!(round_cap_vertex_count((1.0, 1.0)), 5);
        assert_eq!(iter_stroke_vertex_indices(
            &[[0.0, 0.0], [0.0, 0.0], [1.0, 0.0]], 1e-6), [0, 2]);
    }
    #[test]
    fn blueprint_geometry() {
        let (center, radius) = blueprint_circle_radius([0.0, 0.0], [10.0, 20.0]);
        assert_eq!(center, [5.0, 10.0]);
        assert_eq!(radius, 7.5);
        let pts = blueprint_square_points([0.0, 0.0], [10.0, 10.0], 2.0);
        assert_eq!(pts[0], [-2.0, 0.0]);
        let (mean, e1, _e2, l1, l2) = directed_square_axes(
            &[[0.0, 0.0], [10.0, 0.0], [10.0, 2.0], [0.0, 2.0]], 1.0);
        assert_eq!(mean, [5.0, 1.0]);
        assert!(l1 > l2);
        assert!(length(e1) > 0.0);
    }
    #[test]
    fn hlr_and_categories() {
        let natures = [NATURE_VIEW_VERTEX, 0, NATURE_VIEW_VERTEX, 0];
        assert_eq!(hlr_visibility(&natures, &[0, 5, 1]),
            Some(vec![true, true, false]));
        assert_eq!(shader_category("pyConstantThicknessShader"), "thickness");
        assert_eq!(shader_category("RoundCapShader"), "cap");
        assert!(is_kernel_shader("ConstantColorShader"));
    }
}
