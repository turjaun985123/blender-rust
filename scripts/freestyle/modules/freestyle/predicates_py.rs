//! Predicates operating on vertices (0D elements) and polylines (1D
//! elements), plus examples of Python predicate definition. Kernel
//! predicates re-exported from `_freestyle` are listed in ALL; the
//! Python-defined classes are extracted as data and their logic
//! implemented over stand-ins (kernel-computed scalars arrive as
//! fields). The `_freestyle` kernel predicates/functions are the
//! named omissions.
pub const ORIGINAL_PATH: &str = "scripts/freestyle/modules/freestyle/predicates.py";
pub const ORIGINAL_LINES: u32 = 670;
pub const STATUS: &str = "written-partial: _freestyle kernel predicates and kernel-computed scalars (density/Z/gradient) (Python-defined logic over stand-ins)";

/// `__all__`, complete, in source order.
pub const ALL: &[&str] = &["AndBP1D", "AndUP1D", "ContourUP1D", "DensityLowerThanUP1D", "EqualToChainingTimeStampUP1D", "EqualToTimeStampUP1D", "ExternalContourUP1D", "FalseBP1D", "FalseUP0D", "FalseUP1D", "Length2DBP1D", "MaterialBP1D", "NotBP1D", "NotUP1D", "ObjectNamesUP1D", "OrBP1D", "OrUP1D", "QuantitativeInvisibilityRangeUP1D", "QuantitativeInvisibilityUP1D", "SameShapeIdBP1D", "ShapeUP1D", "TrueBP1D", "TrueUP0D", "TrueUP1D", "ViewMapGradientNormBP1D", "WithinImageBoundaryUP1D", "pyBackTVertexUP0D", "pyClosedCurveUP1D", "pyDensityFunctorUP1D", "pyDensityUP1D", "pyDensityVariableSigmaUP1D", "pyHighDensityAnisotropyUP1D", "pyHighDirectionalViewMapDensityUP1D", "pyHighSteerableViewMapDensityUP1D", "pyHighViewMapDensityUP1D", "pyHighViewMapGradientNormUP1D", "pyHigherCurvature2DAngleUP0D", "pyHigherLengthUP1D", "pyHigherNumberOfTurnsUP1D", "pyIsInOccludersListUP1D", "pyIsOccludedByIdListUP1D", "pyIsOccludedByItselfUP1D", "pyIsOccludedByUP1D", "pyLengthBP1D", "pyLowDirectionalViewMapDensityUP1D", "pyLowSteerableViewMapDensityUP1D", "pyNFirstUP1D", "pyNatureBP1D", "pyNatureUP1D", "pyParameterUP0D", "pyParameterUP0DGoodOne", "pyProjectedXBP1D", "pyProjectedYBP1D", "pyShapeIdListUP1D", "pyShapeIdUP1D", "pyShuffleBP1D", "pySilhouetteFirstBP1D", "pyUEqualsUP0D", "pyVertexNatureUP0D", "pyViewMapGradientNormBP1D", "pyZBP1D", "pyZDiscontinuityBP1D", "pyZSmallerUP1D"];

/// Imports in source order (module, names).
pub const IMPORTS: &[(&str, &[&str])] = &[
    ("_freestyle", &["ContourUP1D", "DensityLowerThanUP1D", "EqualToChainingTimeStampUP1D", "EqualToTimeStampUP1D", "ExternalContourUP1D", "FalseBP1D", "FalseUP0D", "FalseUP1D", "Length2DBP1D", "QuantitativeInvisibilityUP1D", "SameShapeIdBP1D", "ShapeUP1D", "TrueBP1D", "TrueUP0D", "TrueUP1D", "ViewMapGradientNormBP1D", "WithinImageBoundaryUP1D"]),
    ("freestyle.types", &["BinaryPredicate1D", "Id", "IntegrationType", "Interface0DIterator", "Nature", "TVertex", "UnaryPredicate0D", "UnaryPredicate1D"]),
    ("freestyle.functions", &["Curvature2DAngleF0D", "CurveNatureF1D", "DensityF1D", "GetCompleteViewMapDensityF1D", "GetCurvilinearAbscissaF0D", "GetDirectionalViewMapDensityF1D", "GetOccludersF1D", "GetProjectedXF1D", "GetProjectedYF1D", "GetProjectedZF1D", "GetShapeF1D", "GetSteerableViewMapDensityF1D", "GetZF1D", "QuantitativeInvisibilityF0D", "ZDiscontinuityF1D", "pyCurvilinearLengthF0D", "pyDensityAnisotropyF1D", "pyViewMapGradientNormF1D"]),
    ("freestyle.utils", &["material_from_fedge"]),
    ("", &["random"]),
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
    ClassDef { name: "pyHigherCurvature2DAngleUP0D", bases: &["UnaryPredicate0D"], doc: "",
        init_params: &["self", "a"], init_defaults: &[], methods: &[("__init__", &["self", "a"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyUEqualsUP0D", bases: &["UnaryPredicate0D"], doc: "",
        init_params: &["self", "u", "w"], init_defaults: &[], methods: &[("__init__", &["self", "u", "w"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyVertexNatureUP0D", bases: &["UnaryPredicate0D"], doc: "",
        init_params: &["self", "nature"], init_defaults: &[], methods: &[("__init__", &["self", "nature"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyBackTVertexUP0D", bases: &["UnaryPredicate0D"], doc: "Check whether an Interface0DIterator references a TVertex and is the one that is hidden (inferred from the context).",
        init_params: &["self"], init_defaults: &[], methods: &[("__init__", &["self"], &[]), ("__call__", &["self", "iter"], &[])] },
    ClassDef { name: "pyParameterUP0DGoodOne", bases: &["UnaryPredicate0D"], doc: "",
        init_params: &["self", "pmin", "pmax"], init_defaults: &[], methods: &[("__init__", &["self", "pmin", "pmax"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyParameterUP0D", bases: &["UnaryPredicate0D"], doc: "",
        init_params: &["self", "pmin", "pmax"], init_defaults: &[], methods: &[("__init__", &["self", "pmin", "pmax"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "AndUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "*predicates"], init_defaults: &[], methods: &[("__init__", &["self", "*predicates"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "OrUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "*predicates"], init_defaults: &[], methods: &[("__init__", &["self", "*predicates"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "NotUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "pred"], init_defaults: &[], methods: &[("__init__", &["self", "pred"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "ObjectNamesUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "names", "negative"], init_defaults: &["False"], methods: &[("__init__", &["self", "names", "negative"], &["False"]), ("__call__", &["self", "viewEdge"], &[])] },
    ClassDef { name: "QuantitativeInvisibilityRangeUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "qi_start", "qi_end"], init_defaults: &[], methods: &[("__init__", &["self", "qi_start", "qi_end"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyNFirstUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "n"], init_defaults: &[], methods: &[("__init__", &["self", "n"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyHigherLengthUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "l"], init_defaults: &[], methods: &[("__init__", &["self", "l"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyNatureUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "nature"], init_defaults: &[], methods: &[("__init__", &["self", "nature"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyHigherNumberOfTurnsUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "n", "a"], init_defaults: &[], methods: &[("__init__", &["self", "n", "a"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyDensityUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "wsize", "threshold", "integration", "sampling"], init_defaults: &["IntegrationType.MEAN", "2.0"], methods: &[("__init__", &["self", "wsize", "threshold", "integration", "sampling"], &["IntegrationType.MEAN", "2.0"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyLowSteerableViewMapDensityUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "threshold", "level", "integration"], init_defaults: &["IntegrationType.MEAN"], methods: &[("__init__", &["self", "threshold", "level", "integration"], &["IntegrationType.MEAN"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyLowDirectionalViewMapDensityUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "threshold", "orientation", "level", "integration"], init_defaults: &["IntegrationType.MEAN"], methods: &[("__init__", &["self", "threshold", "orientation", "level", "integration"], &["IntegrationType.MEAN"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyHighSteerableViewMapDensityUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "threshold", "level", "integration"], init_defaults: &["IntegrationType.MEAN"], methods: &[("__init__", &["self", "threshold", "level", "integration"], &["IntegrationType.MEAN"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyHighDirectionalViewMapDensityUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "threshold", "orientation", "level", "integration", "sampling"], init_defaults: &["IntegrationType.MEAN", "2.0"], methods: &[("__init__", &["self", "threshold", "orientation", "level", "integration", "sampling"], &["IntegrationType.MEAN", "2.0"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyHighViewMapDensityUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "threshold", "level", "integration", "sampling"], init_defaults: &["IntegrationType.MEAN", "2.0"], methods: &[("__init__", &["self", "threshold", "level", "integration", "sampling"], &["IntegrationType.MEAN", "2.0"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyDensityFunctorUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "wsize", "threshold", "functor", "funcmin", "funcmax", "integration"], init_defaults: &["0.0", "1.0", "IntegrationType.MEAN"], methods: &[("__init__", &["self", "wsize", "threshold", "functor", "funcmin", "funcmax", "integration"], &["0.0", "1.0", "IntegrationType.MEAN"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyZSmallerUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "z", "integration"], init_defaults: &["IntegrationType.MEAN"], methods: &[("__init__", &["self", "z", "integration"], &["IntegrationType.MEAN"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyIsOccludedByUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "id"], init_defaults: &[], methods: &[("__init__", &["self", "id"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyIsInOccludersListUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "id"], init_defaults: &[], methods: &[("__init__", &["self", "id"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyIsOccludedByItselfUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self"], init_defaults: &[], methods: &[("__init__", &["self"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyIsOccludedByIdListUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "idlist"], init_defaults: &[], methods: &[("__init__", &["self", "idlist"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyShapeIdListUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "idlist"], init_defaults: &[], methods: &[("__init__", &["self", "idlist"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyShapeIdUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "_id"], init_defaults: &[], methods: &[("__init__", &["self", "_id"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyHighDensityAnisotropyUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "threshold", "level", "sampling"], init_defaults: &["2.0"], methods: &[("__init__", &["self", "threshold", "level", "sampling"], &["2.0"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyHighViewMapGradientNormUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "threshold", "l", "sampling"], init_defaults: &["2.0"], methods: &[("__init__", &["self", "threshold", "l", "sampling"], &["2.0"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyDensityVariableSigmaUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "functor", "sigmaMin", "sigmaMax", "lmin", "lmax", "tmin", "tmax", "integration", "sampling"], init_defaults: &["IntegrationType.MEAN", "2.0"], methods: &[("__init__", &["self", "functor", "sigmaMin", "sigmaMax", "lmin", "lmax", "tmin", "tmax", "integration", "sampling"], &["IntegrationType.MEAN", "2.0"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "pyClosedCurveUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "AndBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &["self", "*predicates"], init_defaults: &[], methods: &[("__init__", &["self", "*predicates"], &[]), ("__call__", &["self", "i1", "i2"], &[])] },
    ClassDef { name: "OrBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &["self", "*predicates"], init_defaults: &[], methods: &[("__init__", &["self", "*predicates"], &[]), ("__call__", &["self", "i1", "i2"], &[])] },
    ClassDef { name: "NotBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &["self", "predicate"], init_defaults: &[], methods: &[("__init__", &["self", "predicate"], &[]), ("__call__", &["self", "i1", "i2"], &[])] },
    ClassDef { name: "pyZBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &["self", "iType"], init_defaults: &["IntegrationType.MEAN"], methods: &[("__init__", &["self", "iType"], &["IntegrationType.MEAN"]), ("__call__", &["self", "i1", "i2"], &[])] },
    ClassDef { name: "pyProjectedXBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &["self", "iType"], init_defaults: &["IntegrationType.MEAN"], methods: &[("__init__", &["self", "iType"], &["IntegrationType.MEAN"]), ("__call__", &["self", "i1", "i2"], &[])] },
    ClassDef { name: "pyProjectedYBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &["self", "iType"], init_defaults: &["IntegrationType.MEAN"], methods: &[("__init__", &["self", "iType"], &["IntegrationType.MEAN"]), ("__call__", &["self", "i1", "i2"], &[])] },
    ClassDef { name: "pyZDiscontinuityBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &["self", "iType"], init_defaults: &["IntegrationType.MEAN"], methods: &[("__init__", &["self", "iType"], &["IntegrationType.MEAN"]), ("__call__", &["self", "i1", "i2"], &[])] },
    ClassDef { name: "pyLengthBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "i1", "i2"], &[])] },
    ClassDef { name: "pySilhouetteFirstBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "inter1", "inter2"], &[])] },
    ClassDef { name: "pyNatureBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "inter1", "inter2"], &[])] },
    ClassDef { name: "pyViewMapGradientNormBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &["self", "l", "sampling"], init_defaults: &["2.0"], methods: &[("__init__", &["self", "l", "sampling"], &["2.0"]), ("__call__", &["self", "i1", "i2"], &[])] },
    ClassDef { name: "pyShuffleBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &["self"], init_defaults: &[], methods: &[("__init__", &["self"], &[]), ("__call__", &["self", "inter1", "inter2"], &[])] },
    ClassDef { name: "MaterialBP1D", bases: &["BinaryPredicate1D"], doc: "Checks whether the two supplied ViewEdges have the same material.",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "i1", "i2"], &[])] },
];

pub fn class_def(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

// ---- Logic over stand-ins ----
// Nature is a bitmask (freestyle.types.Nature). Known bits used here:
pub const NATURE_SILHOUETTE: u32 = 1 << 0;
pub const NATURE_T_VERTEX: u32 = 1 << 1;

/// Vertex (0D) stand-in: nature bits, parameter u, curvature angle,
/// quantitative invisibility, curvilinear length t2d.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex0D {
    pub nature: u32,
    pub u: f64,
    pub curvature_angle: f64,
    pub qi: i32,
    pub t2d: f64,
    pub is_end: bool,
}

// 0D predicates.
pub fn higher_curvature_2d_angle(v: &Vertex0D, a: f64) -> bool {
    v.curvature_angle > a
}
/// pyUEqualsUP0D: t2d strictly within (u-w, u+w).
pub fn u_equals(v: &Vertex0D, u: f64, w: f64) -> bool {
    v.t2d > (u - w) && v.t2d < (u + w)
}
pub fn vertex_nature(v: &Vertex0D, nature: u32) -> bool {
    v.nature & nature != 0
}
/// pyBackTVertexUP0D: hidden TVertex (nature bit, not end, QI != 0).
pub fn back_t_vertex(v: &Vertex0D) -> bool {
    if v.nature & NATURE_T_VERTEX == 0 || v.is_end { return false; }
    v.qi != 0
}
/// pyParameterUP0DGoodOne: u within [pmin, pmax].
pub fn parameter_good_one(v: &Vertex0D, pmin: f64, pmax: f64) -> bool {
    v.u >= pmin && v.u <= pmax
}
/// pyParameterUP0D: parameter range AND curvature angle > 0.1.
pub fn parameter(v: &Vertex0D, pmin: f64, pmax: f64) -> bool {
    parameter_good_one(v, pmin, pmax) && v.curvature_angle > 0.1
}

/// Curve (1D) stand-in with the scalar fields predicates read.
/// Kernel-computed values (density, projected Z, gradient norm...)
/// arrive as fields; computing them is the kernel omission.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curve1D {
    pub length_2d: f64,
    pub nature: u32,
    pub qi: i32,
    pub shape_name: String,
    pub shape_ids: Vec<(i64, i64)>,
    pub occluder_ids: Vec<(i64, i64)>,
    pub density: f64,
    pub projected_z: f64,
    pub gradient_norm: f64,
    pub first_vertex_id: (i64, i64),
    pub last_vertex_id: (i64, i64),
}

// Combinators. And/Or require one or more predicates in the source
// (TypeError otherwise); `validate_combinator` mirrors that check.
pub fn validate_combinator(count: usize) -> Result<(), &'static str> {
    if count == 0 { Err("Expected one or more predicates") } else { Ok(()) }
}
pub fn and_up1d(results: &[bool]) -> bool { results.iter().all(|r| *r) }
pub fn or_up1d(results: &[bool]) -> bool { results.iter().any(|r| *r) }
pub fn not_up1d(result: bool) -> bool { !result }
pub fn and_bp1d(results: &[bool]) -> bool { and_up1d(results) }
pub fn or_bp1d(results: &[bool]) -> bool { or_up1d(results) }
pub fn not_bp1d(result: bool) -> bool { !result }

/// ObjectNamesUP1D with optional negation.
pub fn object_names(curve: &Curve1D, names: &[&str], negative: bool) -> bool {
    let found = names.contains(&curve.shape_name.as_str());
    if negative { !found } else { found }
}
/// QuantitativeInvisibilityRangeUP1D: qi_start <= qi <= qi_end.
pub fn qi_range(curve: &Curve1D, qi_start: i32, qi_end: i32) -> bool {
    qi_start <= curve.qi && curve.qi <= qi_end
}
/// pyNFirstUP1D: stateful counter, true for the first n calls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NFirst { pub n: u64, pub count: u64 }
impl NFirst {
    pub fn new(n: u64) -> Self { NFirst { n, count: 0 } }
    pub fn call(&mut self) -> bool {
        self.count += 1;
        self.count <= self.n
    }
}
pub fn higher_length(curve: &Curve1D, l: f64) -> bool { curve.length_2d > l }
pub fn nature_up1d(curve: &Curve1D, nature: u32) -> bool {
    curve.nature & nature != 0
}
/// pyHigherNumberOfTurnsUP1D: count of vertices whose curvature
/// angle exceeds a, strictly more than n.
pub fn higher_number_of_turns(curvature_angles: &[f64], n: usize, a: f64) -> bool {
    curvature_angles.iter().filter(|c| **c > a).count() > n
}
/// Density predicates: pyDensityUP1D and the Low* variants are
/// density < threshold; High* variants are density > threshold.
/// (Steerable/directional/complete density differ only in which
/// kernel function fills `density`.)
pub fn density_lower_than(density: f64, threshold: f64) -> bool { density < threshold }
pub fn density_higher_than(density: f64, threshold: f64) -> bool { density > threshold }
/// pyDensityFunctorUP1D scaling: k = (res-funcmin)/(funcmax-funcmin),
/// predicate is density < threshold*k. (Source references an
/// undefined `func` in the call; the intended DensityF1D value is
/// the `density` argument here.)
pub fn density_functor(density: f64, threshold: f64, functor_result: f64,
                       funcmin: f64, funcmax: f64) -> bool {
    let k = (functor_result - funcmin) / (funcmax - funcmin);
    density < threshold * k
}
pub fn z_smaller(curve: &Curve1D, z: f64) -> bool { curve.projected_z < z }
pub fn high_density_anisotropy(anisotropy: f64, threshold: f64) -> bool {
    anisotropy > threshold
}
pub fn high_gradient_norm(curve: &Curve1D, threshold: f64) -> bool {
    curve.gradient_norm > threshold
}
/// pyDensityVariableSigmaUP1D: sigma and threshold t interpolate
/// linearly with the functor result; sigma is clamped below by
/// sigma_min; predicate is density(sigma) < t. Returns (sigma, t).
pub fn density_variable_sigma_params(
    functor_result: f64, sigma_min: f64, sigma_max: f64,
    lmin: f64, lmax: f64, tmin: f64, tmax: f64,
) -> (f64, f64) {
    let result = functor_result - lmin;
    let sigma = (sigma_max - sigma_min) / (lmax - lmin) * result + sigma_min;
    let t = (tmax - tmin) / (lmax - lmin) * result + tmin;
    (sigma.max(sigma_min), t)
}
/// pyClosedCurveUP1D: first and last vertex ids equal.
pub fn closed_curve(curve: &Curve1D) -> bool {
    curve.first_vertex_id == curve.last_vertex_id
}

// Occlusion / shape-id predicates.
pub fn is_in_occluders_list(curve: &Curve1D, id: (i64, i64)) -> bool {
    curve.occluder_ids.contains(&id)
}
pub fn is_occluded_by_itself(curve: &Curve1D) -> bool {
    curve.occluder_ids.iter().any(|o| curve.shape_ids.contains(o))
}
pub fn is_occluded_by_id_list(curve: &Curve1D, idlist: &[(i64, i64)]) -> bool {
    curve.occluder_ids.iter().any(|o| idlist.contains(o))
}
pub fn shape_id(curve: &Curve1D, id: (i64, i64)) -> bool {
    curve.shape_ids.contains(&id)
}
pub fn shape_id_list(curve: &Curve1D, idlist: &[(i64, i64)]) -> bool {
    idlist.iter().any(|id| shape_id(curve, *id))
}
/// pyIsOccludedByUP1D: false if the curve belongs to the shape;
/// true if either end TVertex has an incident edge of that shape.
/// (Source's second branch references an undefined `tvertex`; both
/// ends are checked symmetrically here.)
pub fn is_occluded_by(
    curve: &Curve1D, id: (i64, i64),
    first_tvertex_edge_ids: Option<&[(i64, i64)]>,
    last_tvertex_edge_ids: Option<&[(i64, i64)]>,
) -> bool {
    if curve.shape_ids.contains(&id) { return false; }
    for edges in [first_tvertex_edge_ids, last_tvertex_edge_ids].into_iter().flatten() {
        if edges.contains(&id) { return true; }
    }
    false
}

// Binary predicates: greater-than comparisons of a scalar function.
pub fn greater_bp1d(value1: f64, value2: f64) -> bool { value1 > value2 }
pub fn length_bp1d(c1: &Curve1D, c2: &Curve1D) -> bool {
    c1.length_2d > c2.length_2d
}
/// pySilhouetteFirstBP1D: same shape required; silhouette nature of
/// the first decides by the second's silhouette bit, otherwise exact
/// nature equality.
pub fn silhouette_first(c1: &Curve1D, c2: &Curve1D, same_shape: bool) -> bool {
    if !same_shape { return false; }
    if c1.nature & NATURE_SILHOUETTE != 0 {
        return c2.nature & NATURE_SILHOUETTE != 0;
    }
    c1.nature == c2.nature
}
/// pyNatureBP1D: shared nature bits (returned as bool; source returns
/// the bitmask itself).
pub fn nature_bp1d(c1: &Curve1D, c2: &Curve1D) -> bool {
    c1.nature & c2.nature != 0
}
/// MaterialBP1D: fewer than two distinct materials among the four
/// end fedges (None counts as a value, as in the source set).
pub fn material_bp1d<T: PartialEq>(materials: &[Option<T>]) -> bool {
    let mut distinct: Vec<&Option<T>> = Vec::new();
    for m in materials {
        if !distinct.contains(&m) { distinct.push(m); }
    }
    distinct.len() < 2
}
/// pyShuffleBP1D: random ordering — true iff first uniform draw is
/// below the second. (Source assigns `random.seed = 1`, which does
/// not seed the generator; draws arrive as arguments here.)
pub fn shuffle_bp1d(draw1: f64, draw2: f64) -> bool { draw1 < draw2 }

/// Predicate family by base class: "0D", "1D" or "BP1D".
pub fn predicate_family(name: &str) -> Option<&'static str> {
    match class_def(name)?.bases.first().copied() {
        Some("UnaryPredicate0D") => Some("0D"),
        Some("UnaryPredicate1D") => Some("1D"),
        Some("BinaryPredicate1D") => Some("BP1D"),
        _ => None,
    }
}
pub fn is_kernel_predicate(name: &str) -> bool {
    ALL.contains(&name) && class_def(name).is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vertex_predicates() {
        let v = Vertex0D { nature: NATURE_T_VERTEX, u: 0.5,
            curvature_angle: 0.2, qi: 1, t2d: 10.0, is_end: false };
        assert!(higher_curvature_2d_angle(&v, 0.1));
        assert!(u_equals(&v, 10.0, 0.5));
        assert!(!u_equals(&v, 10.5, 0.5));
        assert!(back_t_vertex(&v));
        assert!(parameter(&v, 0.0, 1.0));
        assert!(!parameter(&Vertex0D { curvature_angle: 0.05, ..v }, 0.0, 1.0));
    }
    #[test]
    fn combinators_and_state() {
        assert!(and_up1d(&[true, true]));
        assert!(!or_up1d(&[false, false]));
        assert!(validate_combinator(0).is_err());
        let mut n = NFirst::new(2);
        assert!(n.call() && n.call() && !n.call());
    }
    #[test]
    fn curve_predicates() {
        let c = Curve1D { length_2d: 250.0, qi: 1, shape_name: "Cube".into(),
            shape_ids: vec![(1, 1)], occluder_ids: vec![(2, 2)],
            first_vertex_id: (0, 0), last_vertex_id: (0, 0), ..Default::default() };
        assert!(higher_length(&c, 200.0));
        assert!(qi_range(&c, 0, 2));
        assert!(object_names(&c, &["Cube"], false));
        assert!(object_names(&c, &["Sphere"], true));
        assert!(closed_curve(&c));
        assert!(is_in_occluders_list(&c, (2, 2)));
        assert!(!is_occluded_by_itself(&c));
        assert!(is_occluded_by(&c, (9, 9), Some(&[(9, 9)]), None));
        assert!(!is_occluded_by(&c, (1, 1), Some(&[(1, 1)]), None));
    }
    #[test]
    fn variable_sigma_and_functor() {
        let (sigma, t) = density_variable_sigma_params(5.0, 1.0, 3.0, 0.0, 10.0, 0.0, 1.0);
        assert_eq!((sigma, t), (2.0, 0.5));
        let (sigma_lo, _) = density_variable_sigma_params(-5.0, 1.0, 3.0, 0.0, 10.0, 0.0, 1.0);
        assert_eq!(sigma_lo, 1.0);
        assert!(density_functor(0.1, 1.0, 0.5, 0.0, 1.0));
    }
    #[test]
    fn binary_predicates() {
        let c1 = Curve1D { nature: NATURE_SILHOUETTE, length_2d: 10.0, ..Default::default() };
        let c2 = Curve1D { nature: NATURE_SILHOUETTE, length_2d: 5.0, ..Default::default() };
        assert!(length_bp1d(&c1, &c2));
        assert!(silhouette_first(&c1, &c2, true));
        assert!(!silhouette_first(&c1, &c2, false));
        assert!(nature_bp1d(&c1, &c2));
        assert!(material_bp1d(&[Some(1), Some(1), None, Some(1)]) == false);
        assert!(material_bp1d(&[Some(1), Some(1)]));
        assert_eq!(predicate_family("AndUP1D"), Some("1D"));
        assert_eq!(predicate_family("pyBackTVertexUP0D"), Some("0D"));
        assert!(is_kernel_predicate("ContourUP1D"));
    }
}
