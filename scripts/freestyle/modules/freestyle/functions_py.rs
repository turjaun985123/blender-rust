//! Functions operating on vertices (0D elements) and polylines (1D
//! elements), plus examples of Python function definition. Kernel
//! functions re-exported from `_freestyle` are listed in ALL; the
//! Python-defined classes are extracted as data and their formulas
//! implemented over stand-ins. The `_freestyle` kernel functions and
//! ContextFunctions pixel reads (bpy/freestyle bindings) are the
//! named omissions.
pub const ORIGINAL_PATH: &str = "scripts/freestyle/modules/freestyle/functions.py";
pub const ORIGINAL_LINES: u32 = 313;
pub const STATUS: &str = "written-partial: _freestyle kernel functions and ContextFunctions view-map reads (Python-defined formulas over stand-ins)";

/// `__all__`, complete, in source order.
pub const ALL: &[&str] = &["ChainingTimeStampF1D", "Curvature2DAngleF0D", "Curvature2DAngleF1D", "CurveMaterialF0D", "CurveNatureF0D", "CurveNatureF1D", "DensityF0D", "DensityF1D", "GetCompleteViewMapDensityF1D", "GetCurvilinearAbscissaF0D", "GetDirectionalViewMapDensityF1D", "GetOccludeeF0D", "GetOccludeeF1D", "GetOccludersF0D", "GetOccludersF1D", "GetParameterF0D", "GetProjectedXF0D", "GetProjectedXF1D", "GetProjectedYF0D", "GetProjectedYF1D", "GetProjectedZF0D", "GetProjectedZF1D", "GetShapeF0D", "GetShapeF1D", "GetSteerableViewMapDensityF1D", "GetViewMapGradientNormF0D", "GetViewMapGradientNormF1D", "GetXF0D", "GetXF1D", "GetYF0D", "GetYF1D", "GetZF0D", "GetZF1D", "IncrementChainingTimeStampF1D", "LocalAverageDepthF0D", "LocalAverageDepthF1D", "MaterialF0D", "Normal2DF0D", "Normal2DF1D", "Orientation2DF1D", "Orientation3DF1D", "QuantitativeInvisibilityF0D", "QuantitativeInvisibilityF1D", "ReadCompleteViewMapPixelF0D", "ReadMapPixelF0D", "ReadSteerableViewMapPixelF0D", "ShapeIdF0D", "TimeStampF1D", "VertexOrientation2DF0D", "VertexOrientation3DF0D", "ZDiscontinuityF0D", "ZDiscontinuityF1D", "pyCurvilinearLengthF0D", "pyDensityAnisotropyF0D", "pyDensityAnisotropyF1D", "pyGetInverseProjectedZF1D", "pyGetSquareInverseProjectedZF1D", "pyInverseCurvature2DAngleF0D", "pyViewMapGradientNormF0D", "pyViewMapGradientNormF1D", "pyViewMapGradientVectorF0D"];

/// Imports in source order (module, names).
pub const IMPORTS: &[(&str, &[&str])] = &[
    ("_freestyle", &["ChainingTimeStampF1D", "Curvature2DAngleF0D", "Curvature2DAngleF1D", "CurveNatureF0D", "CurveNatureF1D", "DensityF0D", "DensityF1D", "GetCompleteViewMapDensityF1D", "GetCurvilinearAbscissaF0D", "GetDirectionalViewMapDensityF1D", "GetOccludeeF0D", "GetOccludeeF1D", "GetOccludersF0D", "GetOccludersF1D", "GetParameterF0D", "GetProjectedXF0D", "GetProjectedXF1D", "GetProjectedYF0D", "GetProjectedYF1D", "GetProjectedZF0D", "GetProjectedZF1D", "GetShapeF0D", "GetShapeF1D", "GetSteerableViewMapDensityF1D", "GetViewMapGradientNormF0D", "GetViewMapGradientNormF1D", "GetXF0D", "GetXF1D", "GetYF0D", "GetYF1D", "GetZF0D", "GetZF1D", "IncrementChainingTimeStampF1D", "LocalAverageDepthF0D", "LocalAverageDepthF1D", "MaterialF0D", "Normal2DF0D", "Normal2DF1D", "Orientation2DF1D", "Orientation3DF1D", "QuantitativeInvisibilityF0D", "QuantitativeInvisibilityF1D", "ReadCompleteViewMapPixelF0D", "ReadMapPixelF0D", "ReadSteerableViewMapPixelF0D", "ShapeIdF0D", "TimeStampF1D", "VertexOrientation2DF0D", "VertexOrientation3DF0D", "ZDiscontinuityF0D", "ZDiscontinuityF1D"]),
    ("freestyle.types", &["CurvePoint", "IntegrationType", "UnaryFunction0DDouble", "UnaryFunction0DMaterial", "UnaryFunction0DVec2f", "UnaryFunction1DDouble"]),
    ("freestyle.utils", &["ContextFunctions as CF"]),
    ("freestyle.utils", &["integrate"]),
    ("mathutils", &["Vector"]),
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
    ClassDef { name: "CurveMaterialF0D", bases: &["UnaryFunction0DMaterial"], doc: "A replacement of the built-in MaterialF0D for stroke creation. MaterialF0D does not work with Curves and Strokes. Line color priority is used to pick one of the",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyInverseCurvature2DAngleF0D", bases: &["UnaryFunction0DDouble"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyCurvilinearLengthF0D", bases: &["UnaryFunction0DDouble"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyDensityAnisotropyF0D", bases: &["UnaryFunction0DDouble"], doc: "Estimates the anisotropy of density.",
        init_params: &["self", "level"], init_defaults: &[], methods: &[("__init__", &["self", "level"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyViewMapGradientVectorF0D", bases: &["UnaryFunction0DVec2f"], doc: "Returns the gradient vector for a pixel. .. method:: __init__(level) Builds a pyViewMapGradientVectorF0D object. :param level: the level at which to compute the",
        init_params: &["self", "level"], init_defaults: &[], methods: &[("__init__", &["self", "level"], &[]), ("__call__", &["self", "iter"], &[])] },
    ClassDef { name: "pyViewMapGradientNormF0D", bases: &["UnaryFunction0DDouble"], doc: "",
        init_params: &["self", "l"], init_defaults: &[], methods: &[("__init__", &["self", "l"], &[]), ("__call__", &["self", "iter"], &[])] },
    ClassDef { name: "pyGetInverseProjectedZF1D", bases: &["UnaryFunction1DDouble"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyGetSquareInverseProjectedZF1D", bases: &["UnaryFunction1DDouble"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyDensityAnisotropyF1D", bases: &["UnaryFunction1DDouble"], doc: "",
        init_params: &["self", "level", "integrationType", "sampling"], init_defaults: &["IntegrationType.MEAN", "2.0"], methods: &[("__init__", &["self", "level", "integrationType", "sampling"], &["IntegrationType.MEAN", "2.0"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyViewMapGradientNormF1D", bases: &["UnaryFunction1DDouble"], doc: "",
        init_params: &["self", "l", "integrationType", "sampling"], init_defaults: &["2.0"], methods: &[("__init__", &["self", "l", "integrationType", "sampling"], &["2.0"]), ("__call__", &["self", "inter"], &[])] },
];

pub fn class_def(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

// ---- Logic over stand-ins ----

/// Integration types (freestyle.types.IntegrationType).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntegrationType { Mean, Min, Max, First, Last }

impl IntegrationType {
    pub fn name(self) -> &'static str {
        match self { IntegrationType::Mean => "MEAN", IntegrationType::Min => "MIN",
            IntegrationType::Max => "MAX", IntegrationType::First => "FIRST",
            IntegrationType::Last => "LAST" }
    }
}

/// `integrate` semantics over sampled values (kernel function in the
/// source; the reduction itself is this).
pub fn integrate(samples: &[f64], integration: IntegrationType) -> f64 {
    if samples.is_empty() { return 0.0; }
    match integration {
        IntegrationType::Mean => samples.iter().sum::<f64>() / samples.len() as f64,
        IntegrationType::Min => samples.iter().cloned().fold(f64::INFINITY, f64::min),
        IntegrationType::Max => samples.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        IntegrationType::First => samples[0],
        IntegrationType::Last => samples[samples.len() - 1],
    }
}

/// Material stand-in with line-color priority.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub diffuse: [f64; 4],
    pub line: [f64; 4],
    pub priority: i32,
}

/// FEdge stand-in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FEdge {
    pub is_smooth: bool,
    pub material: Material,
    pub material_right: Material,
    pub material_left: Material,
}

/// CurveMaterialF0D: replacement of MaterialF0D for stroke creation;
/// None when no fedge, smooth -> its material, else higher line-color
/// priority of right/left (right only when strictly higher).
pub fn curve_material_f0d(fedge: Option<&FEdge>) -> Option<Material> {
    let fe = fedge?;
    if fe.is_smooth { Some(fe.material) }
    else if fe.material_right.priority > fe.material_left.priority {
        Some(fe.material_right)
    } else { Some(fe.material_left) }
}

/// pyInverseCurvature2DAngleF0D: 3.1415 - curvature angle (the source
/// uses the truncated constant, preserved).
pub fn inverse_curvature_2d_angle(curvature_angle: f64) -> f64 {
    3.1415 - curvature_angle
}

/// pyCurvilinearLengthF0D: the CurvePoint's t2d.
pub fn curvilinear_length(t2d: f64) -> f64 { t2d }

/// pyDensityAnisotropyF0D core: (max-min of the 4 steerable densities)
/// / isotropic density, 0 when isotropic is 0.
pub fn density_anisotropy(iso: f64, steerable: [f64; 4]) -> f64 {
    if iso == 0.0 { return 0.0; }
    let cmax = steerable.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let cmin = steerable.iter().cloned().fold(f64::INFINITY, f64::min);
    (cmax - cmin) / iso
}

/// View-map pixel reader stand-in for
/// ContextFunctions.read_complete_view_map_pixel(level, x, y).
pub trait ViewMapPixels {
    fn read_complete(&self, level: i32, x: i32, y: i32) -> f64;
}

/// pyViewMapGradientVectorF0D: forward differences with step 2^level,
/// sampling at int(p + step) / int(p) (truncation as in the source).
pub fn view_map_gradient_vector(
    pixels: &dyn ViewMapPixels, level: i32, point_2d: [f64; 2],
) -> [f64; 2] {
    let step = 2f64.powi(level);
    let (px, py) = (point_2d[0], point_2d[1]);
    let base = pixels.read_complete(level, px as i32, py as i32);
    let gx = pixels.read_complete(level, (px + step) as i32, py as i32) - base;
    let gy = pixels.read_complete(level, px as i32, (py + step) as i32) - base;
    [gx, gy]
}

/// pyViewMapGradientNormF0D: length of the gradient vector.
pub fn view_map_gradient_norm(
    pixels: &dyn ViewMapPixels, level: i32, point_2d: [f64; 2],
) -> f64 {
    let g = view_map_gradient_vector(pixels, level, point_2d);
    (g[0] * g[0] + g[1] * g[1]).sqrt()
}

/// pyGetInverseProjectedZF1D: 1 - z.
pub fn inverse_projected_z(z: f64) -> f64 { 1.0 - z }
/// pyGetSquareInverseProjectedZF1D: 1 - z^2.
pub fn square_inverse_projected_z(z: f64) -> f64 { 1.0 - z * z }

/// 1D variants (pyDensityAnisotropyF1D / pyViewMapGradientNormF1D):
/// integrate the 0D function over the curve's sampled points.
/// Defaults: integration MEAN (anisotropy) / required (gradient norm),
/// sampling 2.0.
pub fn integrate_over_points(
    values: &[f64], integration: IntegrationType,
) -> f64 {
    integrate(values, integration)
}

pub const DEFAULT_SAMPLING: f64 = 2.0;

/// Whether a name is a kernel (`_freestyle`) function vs one of the
/// Python-defined classes in this module.
pub fn is_python_defined(name: &str) -> bool { class_def(name).is_some() }
pub fn is_kernel_function(name: &str) -> bool {
    ALL.contains(&name) && !is_python_defined(name)
}

/// Base-class family of a Python-defined function:
/// (dimension, result type) parsed from UnaryFunction{0D,1D}<Result>.
pub fn function_family(name: &str) -> Option<(u32, &'static str)> {
    let base = class_def(name)?.bases.first()?;
    let rest = base.strip_prefix("UnaryFunction")?;
    if let Some(r) = rest.strip_prefix("0D") { return Some((0, r)); }
    if let Some(r) = rest.strip_prefix("1D") { return Some((1, r)); }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Ramp;
    impl ViewMapPixels for Ramp {
        fn read_complete(&self, _level: i32, x: i32, y: i32) -> f64 {
            x as f64 + 10.0 * y as f64
        }
    }
    #[test]
    fn formulas() {
        assert_eq!(inverse_curvature_2d_angle(0.1415), 3.0);
        assert_eq!(inverse_projected_z(0.25), 0.75);
        assert_eq!(square_inverse_projected_z(0.5), 0.75);
        assert_eq!(density_anisotropy(0.0, [1.0, 2.0, 3.0, 4.0]), 0.0);
        assert_eq!(density_anisotropy(2.0, [1.0, 2.0, 3.0, 5.0]), 2.0);
    }
    #[test]
    fn gradient_uses_power_of_two_step() {
        // level 1 -> step 2: gx = 2, gy = 20.
        assert_eq!(view_map_gradient_vector(&Ramp, 1, [3.7, 4.2]), [2.0, 20.0]);
        let n = view_map_gradient_norm(&Ramp, 0, [0.0, 0.0]);
        assert!((n - 101f64.sqrt()).abs() < 1e-12);
    }
    #[test]
    fn integration_modes() {
        let v = [1.0, 2.0, 6.0];
        assert_eq!(integrate(&v, IntegrationType::Mean), 3.0);
        assert_eq!(integrate(&v, IntegrationType::Min), 1.0);
        assert_eq!(integrate(&v, IntegrationType::Max), 6.0);
        assert_eq!(integrate(&v, IntegrationType::First), 1.0);
        assert_eq!(integrate(&v, IntegrationType::Last), 6.0);
    }
    #[test]
    fn material_priority() {
        let lo = Material { diffuse: [0.0; 4], line: [0.0; 4], priority: 1 };
        let hi = Material { priority: 2, ..lo };
        let fe = FEdge { is_smooth: false, material: lo, material_right: hi, material_left: lo };
        assert_eq!(curve_material_f0d(Some(&fe)), Some(hi));
        let fe2 = FEdge { material_right: lo, material_left: hi, ..fe };
        assert_eq!(curve_material_f0d(Some(&fe2)), Some(hi));
        assert_eq!(curve_material_f0d(None), None);
    }
    #[test]
    fn families() {
        assert_eq!(function_family("pyDensityAnisotropyF0D"), Some((0, "Double")));
        assert_eq!(function_family("CurveMaterialF0D"), Some((0, "Material")));
        assert!(is_kernel_function("DensityF1D"));
        assert!(is_python_defined("pyViewMapGradientVectorF0D"));
    }
}
