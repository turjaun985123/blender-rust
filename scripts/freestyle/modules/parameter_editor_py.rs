//! Parameter editor: the Freestyle line-style modifier system and
//! `process()` pipeline (selection -> chaining -> splitting ->
//! sorting -> geometry/color/alpha/thickness modifiers -> caps ->
//! dashed line -> create). Classes extracted as data; modifier,
//! predicate and pipeline logic implemented over stand-ins. The
//! `_freestyle` kernel (Operators, Noise, color-ramp/curve-mapping
//! evaluation, blendRamp), bpy scene/lineset/linestyle data and
//! stroke resampling are the named omissions.
pub const ORIGINAL_PATH: &str = "scripts/freestyle/modules/parameter_editor.py";
pub const ORIGINAL_LINES: u32 = 1593;
pub const STATUS: &str = "written-partial: _freestyle kernel (Operators/Noise/ramp+curve evaluation) and bpy lineset/linestyle data (modifier/predicate/process logic over stand-ins)";

/// Imports in source order (module, names).
pub const IMPORTS: &[(&str, &[&str])] = &[
    ("freestyle.types", &["BinaryPredicate1D", "IntegrationType", "Interface0DIterator", "Nature", "Noise", "Operators", "StrokeAttribute", "UnaryPredicate0D", "UnaryPredicate1D", "TVertex", "Material", "ViewEdge"]),
    ("freestyle.chainingiterators", &["ChainPredicateIterator", "ChainSilhouetteIterator", "pySketchyChainSilhouetteIterator", "pySketchyChainingIterator"]),
    ("freestyle.functions", &["Curvature2DAngleF0D", "Normal2DF0D", "QuantitativeInvisibilityF1D", "VertexOrientation2DF0D", "CurveMaterialF0D"]),
    ("freestyle.predicates", &["AndUP1D", "ContourUP1D", "ExternalContourUP1D", "FalseBP1D", "FalseUP1D", "Length2DBP1D", "NotBP1D", "NotUP1D", "OrUP1D", "QuantitativeInvisibilityUP1D", "TrueBP1D", "TrueUP1D", "WithinImageBoundaryUP1D", "pyNFirstUP1D", "pyNatureUP1D", "pyProjectedXBP1D", "pyProjectedYBP1D", "pyZBP1D"]),
    ("freestyle.shaders", &["BackboneStretcherShader", "BezierCurveShader", "BlenderTextureShader", "ConstantColorShader", "GuidingLinesShader", "PolygonalizationShader", "pyBluePrintCirclesShader", "pyBluePrintEllipsesShader", "pyBluePrintSquaresShader", "RoundCapShader", "SamplingShader", "SpatialNoiseShader", "SquareCapShader", "StrokeShader", "StrokeTextureStepShader", "ThicknessNoiseShader as thickness_noise", "TipRemoverShader"]),
    ("freestyle.utils", &["angle_x_normal", "bound", "BoundedProperty", "ContextFunctions", "curvature_from_stroke_vertex", "getCurrentScene", "iter_distance_along_stroke", "iter_distance_from_camera", "iter_distance_from_object", "iter_material_value", "iter_t2d_along_stroke", "normal_at_I0D", "pairwise", "simplify", "stroke_normal"]),
    ("_freestyle", &["blendRamp", "evaluateColorRamp", "evaluateCurveMappingF"]),
    ("", &["time"]),
    ("", &["bpy"]),
    ("mathutils", &["Vector"]),
    ("math", &["pi", "sin", "cos", "acos", "radians"]),
    ("itertools", &["cycle"]),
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
    ClassDef { name: "ColorRampModifier", bases: &["StrokeShader"], doc: "Primitive for the color modifiers.",
        init_params: &["self", "blend", "influence", "ramp"], init_defaults: &[], methods: &[("__init__", &["self", "blend", "influence", "ramp"], &[]), ("evaluate", &["self", "t"], &[]), ("blend_ramp", &["self", "a", "b"], &[])] },
    ClassDef { name: "ScalarBlendModifier", bases: &["StrokeShader"], doc: "Primitive for alpha and thickness modifiers.",
        init_params: &["self", "blend_type", "influence"], init_defaults: &[], methods: &[("__init__", &["self", "blend_type", "influence"], &[]), ("blend", &["self", "v1", "v2"], &[])] },
    ClassDef { name: "CurveMappingModifier", bases: &["ScalarBlendModifier"], doc: "",
        init_params: &["self", "blend", "influence", "mapping", "invert", "curve"], init_defaults: &[], methods: &[("__init__", &["self", "blend", "influence", "mapping", "invert", "curve"], &[]), ("LINEAR", &["self", "t"], &[]), ("CURVE", &["self", "t"], &[])] },
    ClassDef { name: "ThicknessModifierMixIn", bases: &[], doc: "",
        init_params: &["self"], init_defaults: &[], methods: &[("__init__", &["self"], &[]), ("set_thickness", &["self", "sv", "outer", "inner"], &[])] },
    ClassDef { name: "ThicknessBlenderMixIn", bases: &["ThicknessModifierMixIn"], doc: "",
        init_params: &["self", "position", "ratio"], init_defaults: &[], methods: &[("__init__", &["self", "position", "ratio"], &[]), ("blend_thickness", &["self", "svert", "thickness", "asymmetric"], &["False"]), ("blend_thickness_symmetric", &["self", "svert", "v"], &[]), ("blend_thickness_asymmetric", &["self", "svert", "right", "left"], &[])] },
    ClassDef { name: "BaseThicknessShader", bases: &["StrokeShader", "ThicknessModifierMixIn"], doc: "",
        init_params: &["self", "thickness", "position", "ratio"], init_defaults: &[], methods: &[("__init__", &["self", "thickness", "position", "ratio"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "ColorAlongStrokeShader", bases: &["ColorRampModifier"], doc: "Maps a ramp to the color of the stroke, using the curvilinear abscissa (t).",
        init_params: &[], init_defaults: &[], methods: &[("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "AlphaAlongStrokeShader", bases: &["CurveMappingModifier"], doc: "Maps a curve to the alpha/transparency of the stroke, using the curvilinear abscissa (t).",
        init_params: &[], init_defaults: &[], methods: &[("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "ThicknessAlongStrokeShader", bases: &["ThicknessBlenderMixIn", "CurveMappingModifier"], doc: "Maps a curve to the thickness of the stroke, using the curvilinear abscissa (t).",
        init_params: &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "value_min", "value_max"], init_defaults: &[], methods: &[("__init__", &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "value_min", "value_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "ColorDistanceFromCameraShader", bases: &["ColorRampModifier"], doc: "Picks a color value from a ramp based on the vertex' distance from the camera.",
        init_params: &["self", "blend", "influence", "ramp", "range_min", "range_max"], init_defaults: &[], methods: &[("__init__", &["self", "blend", "influence", "ramp", "range_min", "range_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "AlphaDistanceFromCameraShader", bases: &["CurveMappingModifier"], doc: "Picks an alpha value from a curve based on the vertex' distance from the camera",
        init_params: &["self", "blend", "influence", "mapping", "invert", "curve", "range_min", "range_max"], init_defaults: &[], methods: &[("__init__", &["self", "blend", "influence", "mapping", "invert", "curve", "range_min", "range_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "ThicknessDistanceFromCameraShader", bases: &["ThicknessBlenderMixIn", "CurveMappingModifier"], doc: "Picks a thickness value from a curve based on the vertex' distance from the camera.",
        init_params: &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "range_min", "range_max", "value_min", "value_max"], init_defaults: &[], methods: &[("__init__", &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "range_min", "range_max", "value_min", "value_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "ColorDistanceFromObjectShader", bases: &["ColorRampModifier"], doc: "Picks a color value from a ramp based on the vertex' distance from a given object.",
        init_params: &["self", "blend", "influence", "ramp", "target", "range_min", "range_max"], init_defaults: &[], methods: &[("__init__", &["self", "blend", "influence", "ramp", "target", "range_min", "range_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "AlphaDistanceFromObjectShader", bases: &["CurveMappingModifier"], doc: "Picks an alpha value from a curve based on the vertex' distance from a given object.",
        init_params: &["self", "blend", "influence", "mapping", "invert", "curve", "target", "range_min", "range_max"], init_defaults: &[], methods: &[("__init__", &["self", "blend", "influence", "mapping", "invert", "curve", "target", "range_min", "range_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "ThicknessDistanceFromObjectShader", bases: &["ThicknessBlenderMixIn", "CurveMappingModifier"], doc: "Picks a thickness value from a curve based on the vertex' distance from a given object.",
        init_params: &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "target", "range_min", "range_max", "value_min", "value_max"], init_defaults: &[], methods: &[("__init__", &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "target", "range_min", "range_max", "value_min", "value_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "ColorMaterialShader", bases: &["ColorRampModifier"], doc: "Assigns a color to the vertices based on their underlying material.",
        init_params: &["self", "blend", "influence", "ramp", "material_attribute", "use_ramp"], init_defaults: &[], methods: &[("__init__", &["self", "blend", "influence", "ramp", "material_attribute", "use_ramp"], &[]), ("shade", &["self", "stroke", "attributes"], &["{'DIFF', 'SPEC', 'LINE'}"])] },
    ClassDef { name: "AlphaMaterialShader", bases: &["CurveMappingModifier"], doc: "Assigns an alpha value to the vertices based on their underlying material.",
        init_params: &["self", "blend", "influence", "mapping", "invert", "curve", "material_attribute"], init_defaults: &[], methods: &[("__init__", &["self", "blend", "influence", "mapping", "invert", "curve", "material_attribute"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "ThicknessMaterialShader", bases: &["ThicknessBlenderMixIn", "CurveMappingModifier"], doc: "Assigns a thickness value to the vertices based on their underlying material.",
        init_params: &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "material_attribute", "value_min", "value_max"], init_defaults: &[], methods: &[("__init__", &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "material_attribute", "value_min", "value_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "CalligraphicThicknessShader", bases: &["ThicknessBlenderMixIn", "ScalarBlendModifier"], doc: "Thickness modifier for achieving a calligraphy-like effect.",
        init_params: &["self", "thickness_position", "thickness_ratio", "blend_type", "influence", "orientation", "thickness_min", "thickness_max"], init_defaults: &[], methods: &[("__init__", &["self", "thickness_position", "thickness_ratio", "blend_type", "influence", "orientation", "thickness_min", "thickness_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "TangentColorShader", bases: &["ColorRampModifier"], doc: "Color based on the direction of the stroke",
        init_params: &[], init_defaults: &[], methods: &[("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "TangentAlphaShader", bases: &["CurveMappingModifier"], doc: "Alpha transparency based on the direction of the stroke",
        init_params: &[], init_defaults: &[], methods: &[("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "TangentThicknessShader", bases: &["ThicknessBlenderMixIn", "CurveMappingModifier"], doc: "Thickness based on the direction of the stroke",
        init_params: &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "thickness_min", "thickness_max"], init_defaults: &[], methods: &[("__init__", &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "thickness_min", "thickness_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "NoiseShader", bases: &[], doc: "Base class for noise shaders",
        init_params: &["self", "amplitude", "period", "seed"], init_defaults: &["512"], methods: &[("__init__", &["self", "amplitude", "period", "seed"], &["512"]), ("noisegen", &["self", "stroke", "n1", "n2"], &["Noise()", "Noise()"])] },
    ClassDef { name: "ThicknessNoiseShader", bases: &["ThicknessBlenderMixIn", "ScalarBlendModifier", "NoiseShader"], doc: "Thickness based on pseudo-noise",
        init_params: &["self", "thickness_position", "thickness_ratio", "blend_type", "influence", "amplitude", "period", "seed", "asymmetric"], init_defaults: &["512", "True"], methods: &[("__init__", &["self", "thickness_position", "thickness_ratio", "blend_type", "influence", "amplitude", "period", "seed", "asymmetric"], &["512", "True"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "ColorNoiseShader", bases: &["ColorRampModifier", "NoiseShader"], doc: "Color based on pseudo-noise",
        init_params: &["self", "blend", "influence", "ramp", "amplitude", "period", "seed"], init_defaults: &["512"], methods: &[("__init__", &["self", "blend", "influence", "ramp", "amplitude", "period", "seed"], &["512"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "AlphaNoiseShader", bases: &["CurveMappingModifier", "NoiseShader"], doc: "Alpha transparency on based pseudo-noise",
        init_params: &["self", "blend", "influence", "mapping", "invert", "curve", "amplitude", "period", "seed"], init_defaults: &["512"], methods: &[("__init__", &["self", "blend", "influence", "mapping", "invert", "curve", "amplitude", "period", "seed"], &["512"]), ("shade", &["self", "stroke", "n1", "n2"], &["Noise()", "Noise()"])] },
    ClassDef { name: "CreaseAngleColorShader", bases: &["ColorRampModifier"], doc: "Color based on the crease angle between two adjacent faces on the underlying geometry",
        init_params: &["self", "blend", "influence", "ramp", "angle_min", "angle_max"], init_defaults: &[], methods: &[("__init__", &["self", "blend", "influence", "ramp", "angle_min", "angle_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "CreaseAngleAlphaShader", bases: &["CurveMappingModifier"], doc: "Alpha transparency based on the crease angle between two adjacent faces on the underlying geometry",
        init_params: &["self", "blend", "influence", "mapping", "invert", "curve", "angle_min", "angle_max"], init_defaults: &[], methods: &[("__init__", &["self", "blend", "influence", "mapping", "invert", "curve", "angle_min", "angle_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "CreaseAngleThicknessShader", bases: &["ThicknessBlenderMixIn", "CurveMappingModifier"], doc: "Thickness based on the crease angle between two adjacent faces on the underlying geometry",
        init_params: &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "angle_min", "angle_max", "thickness_min", "thickness_max"], init_defaults: &[], methods: &[("__init__", &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "angle_min", "angle_max", "thickness_min", "thickness_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "Curvature3DColorShader", bases: &["ColorRampModifier"], doc: "Color based on the 3D curvature of the underlying geometry",
        init_params: &["self", "blend", "influence", "ramp", "curvature_min", "curvature_max"], init_defaults: &[], methods: &[("__init__", &["self", "blend", "influence", "ramp", "curvature_min", "curvature_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "Curvature3DAlphaShader", bases: &["CurveMappingModifier"], doc: "Alpha based on the 3D curvature of the underlying geometry",
        init_params: &["self", "blend", "influence", "mapping", "invert", "curve", "curvature_min", "curvature_max"], init_defaults: &[], methods: &[("__init__", &["self", "blend", "influence", "mapping", "invert", "curve", "curvature_min", "curvature_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "Curvature3DThicknessShader", bases: &["ThicknessBlenderMixIn", "CurveMappingModifier"], doc: "Alpha based on the 3D curvature of the underlying geometry",
        init_params: &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "curvature_min", "curvature_max", "thickness_min", "thickness_max"], init_defaults: &[], methods: &[("__init__", &["self", "thickness_position", "thickness_ratio", "blend", "influence", "mapping", "invert", "curve", "curvature_min", "curvature_max", "thickness_min", "thickness_max"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "SimplificationShader", bases: &["StrokeShader"], doc: "Simplifies a stroke by merging points together",
        init_params: &["self", "tolerance"], init_defaults: &[], methods: &[("__init__", &["self", "tolerance"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "SinusDisplacementShader", bases: &["StrokeShader"], doc: "Displaces the stroke in a sine wave-like shape.",
        init_params: &["self", "wavelength", "amplitude", "phase"], init_defaults: &[], methods: &[("__init__", &["self", "wavelength", "amplitude", "phase"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "PerlinNoise1DShader", bases: &["StrokeShader"], doc: "Displaces the stroke using the curvilinear abscissa. This means that lines with the same length and sampling interval will be identically distorted.",
        init_params: &["self", "freq", "amp", "oct", "angle", "seed"], init_defaults: &["10", "10", "4", "radians(45)", "-1"], methods: &[("__init__", &["self", "freq", "amp", "oct", "angle", "seed"], &["10", "10", "4", "radians(45)", "-1"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "PerlinNoise2DShader", bases: &["StrokeShader"], doc: "Displaces the stroke using the strokes coordinates. This means that in a scene no strokes will be distorted identically. More information on the noise shaders c",
        init_params: &["self", "freq", "amp", "oct", "angle", "seed"], init_defaults: &["10", "10", "4", "radians(45)", "-1"], methods: &[("__init__", &["self", "freq", "amp", "oct", "angle", "seed"], &["10", "10", "4", "radians(45)", "-1"]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "Offset2DShader", bases: &["StrokeShader"], doc: "Offsets the stroke by a given amount.",
        init_params: &["self", "start", "end", "x", "y"], init_defaults: &[], methods: &[("__init__", &["self", "start", "end", "x", "y"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "Transform2DShader", bases: &["StrokeShader"], doc: "Transforms the stroke (scale, rotation, location) around a given pivot point",
        init_params: &["self", "pivot", "scale_x", "scale_y", "angle", "pivot_u", "pivot_x", "pivot_y"], init_defaults: &[], methods: &[("__init__", &["self", "pivot", "scale_x", "scale_y", "angle", "pivot_u", "pivot_x", "pivot_y"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "QuantitativeInvisibilityRangeUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "qi_start", "qi_end"], init_defaults: &[], methods: &[("__init__", &["self", "qi_start", "qi_end"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "ObjectNamesUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "names", "negative"], init_defaults: &[], methods: &[("__init__", &["self", "names", "negative"], &[]), ("getViewShapeName", &["self", "vs"], &[]), ("__call__", &["self", "viewEdge"], &[])] },
    ClassDef { name: "SplitPatternStartingUP0D", bases: &["UnaryPredicate0D"], doc: "",
        init_params: &["self", "controller"], init_defaults: &[], methods: &[("__init__", &["self", "controller"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "SplitPatternStoppingUP0D", bases: &["UnaryPredicate0D"], doc: "",
        init_params: &["self", "controller"], init_defaults: &[], methods: &[("__init__", &["self", "controller"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "SplitPatternController", bases: &[], doc: "",
        init_params: &["self", "pattern", "sampling"], init_defaults: &[], methods: &[("__init__", &["self", "pattern", "sampling"], &[]), ("init", &["self"], &[]), ("start", &["self"], &[]), ("stop", &["self"], &[])] },
    ClassDef { name: "DashedLineShader", bases: &["StrokeShader"], doc: "",
        init_params: &["self", "pattern"], init_defaults: &[], methods: &[("__init__", &["self", "pattern"], &[]), ("shade", &["self", "stroke"], &[])] },
    ClassDef { name: "AngleLargerThanBP1D", bases: &["BinaryPredicate1D"], doc: "",
        init_params: &["self", "angle"], init_defaults: &[], methods: &[("__init__", &["self", "angle"], &[]), ("__call__", &["self", "i1", "i2"], &[])] },
    ClassDef { name: "LengthThresholdUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &["self", "length_min", "length_max"], init_defaults: &["None", "None"], methods: &[("__init__", &["self", "length_min", "length_max"], &["None", "None"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "FaceMarkBothUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "FaceMarkOneUP1D", bases: &["UnaryPredicate1D"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "MaterialBoundaryUP0D", bases: &["UnaryPredicate0D"], doc: "",
        init_params: &[], init_defaults: &[], methods: &[("__call__", &["self", "it"], &[])] },
    ClassDef { name: "Curvature2DAngleThresholdUP0D", bases: &["UnaryPredicate0D"], doc: "",
        init_params: &["self", "angle_min", "angle_max"], init_defaults: &["None", "None"], methods: &[("__init__", &["self", "angle_min", "angle_max"], &["None", "None"]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "Length2DThresholdUP0D", bases: &["UnaryPredicate0D"], doc: "",
        init_params: &["self", "length_limit"], init_defaults: &[], methods: &[("__init__", &["self", "length_limit"], &[]), ("__call__", &["self", "inter"], &[])] },
    ClassDef { name: "Seed", bases: &[], doc: "",
        init_params: &["self"], init_defaults: &[], methods: &[("__init__", &["self"], &[]), ("get", &["self", "seed"], &[])] },
];

/// Module-level functions (name, parameters, defaults).
pub const FUNCTIONS: &[(&str, &[&str], &[&str])] = &[
    ("crease_angle", &["svert"], &[]),
    ("normalized_absolute_curvature", &["svert", "bounded_curvature"], &[]),
    ("getQualifiedObjectName", &["ob"], &[]),
    ("get_dashed_pattern", &["linestyle"], &[]),
    ("get_grouped_objects", &["group"], &[]),
    ("process", &["layer_name", "lineset_name"], &[]),
];

/// Module-level assignments (target, value source).
pub const ASSIGNMENTS: &[(&str, &str)] = &[
    ("callbacks_lineset_pre", "[]"),
    ("callbacks_modifiers_post", "[]"),
    ("callbacks_lineset_post", "[]"),
    ("_seed", "Seed()"),
    ("integration_types", "{'MEAN': IntegrationType.MEAN, 'MIN': IntegrationType.MIN, 'MAX': IntegrationType.MAX, 'FIRST': IntegrationType.FIRST, '"),
];

pub fn class_def(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

// ---- Logic over stand-ins ----

pub type Vec2 = [f64; 2];
pub type Vec3 = [f64; 3];
pub const NATURE_BORDER: u32 = 1 << 0;
pub const NATURE_SILHOUETTE: u32 = 1 << 1;
pub const NATURE_CREASE: u32 = 1 << 2;

pub fn bound(lower: f64, x: f64, higher: f64) -> f64 {
    if x <= lower { lower } else if x >= higher { higher } else { x }
}

/// BoundedProperty (from freestyle.utils): interpolate maps val in
/// [min, max] to [0, 1] via 1 - bound(0, (max-val)/delta, 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundedProperty { pub min: f64, pub max: f64, pub delta: f64 }
impl BoundedProperty {
    pub fn new(min: f64, max: f64) -> Self {
        BoundedProperty { min, max, delta: (max - min).abs() }
    }
    pub fn interpolate(&self, val: f64) -> f64 {
        1.0 - bound(0.0, (self.max - val) / self.delta, 1.0)
    }
    /// min + evaluate(t) * delta, the thickness/value mapping shape.
    pub fn map_evaluated(&self, evaluated: f64) -> f64 {
        self.min + evaluated * self.delta
    }
}

/// ScalarBlendModifier.blend: eight blend types with influence.
/// Err on unknown type (source raises ValueError).
pub fn scalar_blend(blend_type: &str, influence: f64, v1: f64, v2: f64)
    -> Result<f64, String>
{
    let fac = influence;
    let facm = 1.0 - fac;
    Ok(match blend_type {
        "MIX" => facm * v1 + fac * v2,
        "ADD" => v1 + fac * v2,
        "MULTIPLY" => v1 * (facm + fac * v2),
        "SUBTRACT" => v1 - fac * v2,
        "DIVIDE" => if v2 != 0.0 { facm * v1 + fac * v1 / v2 } else { v1 },
        "DIFFERENCE" => facm * v1 + fac * (v1 - v2).abs(),
        "MINIMUM" => (fac * v2).min(v1),
        "MAXIMUM" => (fac * v2).max(v1),
        other => return Err(format!("unknown curve blend type: {other}")),
    })
}

pub const BLEND_TYPES: &[&str] = &["MIX", "ADD", "MULTIPLY", "SUBTRACT",
    "DIVIDE", "DIFFERENCE", "MINIMUM", "MAXIMUM"];

/// CurveMappingModifier: LINEAR evaluate (with invert); CURVE
/// evaluates the curve mapping and bounds by clip min/max y.
pub fn curve_mapping_linear(t: f64, invert: bool) -> f64 {
    if invert { 1.0 - t } else { t }
}
pub fn curve_mapping_curve(evaluated: f64, clip_min_y: f64, clip_max_y: f64) -> f64 {
    bound(clip_min_y, evaluated, clip_max_y)
}
pub fn valid_mapping(mapping: &str) -> bool {
    matches!(mapping, "LINEAR" | "CURVE")
}

/// Thickness position split of a total thickness into (outer, inner).
/// Err on unknown position.
pub fn thickness_position_split(position: &str, thickness: f64, ratio: f64)
    -> Result<(f64, f64), String>
{
    Ok(match position {
        "CENTER" => { let outer = thickness * 0.5; (outer, thickness - outer) }
        "INSIDE" => (0.0, thickness),
        "OUTSIDE" => (thickness, 0.0),
        "RELATIVE" => { let outer = thickness * ratio; (outer, thickness - outer) }
        other => return Err(format!("unknown thickness position: {other}")),
    })
}

/// ThicknessModifierMixIn.set_thickness orientation rules:
/// BORDER: swap when the visible side is the back (dir < 0, dir from
/// perspective view direction or normal.z); SILHOUETTE smooth: swap;
/// otherwise average both sides.
pub fn set_thickness(nature: u32, is_smooth: bool, dir: f64,
                     outer: f64, inner: f64) -> (f64, f64) {
    if nature & NATURE_BORDER != 0 {
        if dir < 0.0 { (inner, outer) } else { (outer, inner) }
    } else if nature & NATURE_SILHOUETTE != 0 {
        if is_smooth { (inner, outer) } else { (outer, inner) }
    } else {
        let avg = (outer + inner) / 2.0;
        (avg, avg)
    }
}
/// View direction factor for border edges: perspective uses
/// (-point_3d.normalized()).dot(normal), ortho uses normal.z.
pub fn border_dir(persp_camera: bool, point_3d: Vec3, normal: Vec3) -> f64 {
    if persp_camera {
        let l = (point_3d[0].powi(2) + point_3d[1].powi(2) + point_3d[2].powi(2)).sqrt();
        if l == 0.0 { return 0.0; }
        -(point_3d[0] / l) * normal[0]
            - (point_3d[1] / l) * normal[1]
            - (point_3d[2] / l) * normal[2]
    } else {
        normal[2]
    }
}

/// ThicknessBlenderMixIn symmetric blend: blend total thickness,
/// then split by position. (Source error path references an
/// undefined `position`; the message uses the actual value here.)
pub fn blend_thickness_symmetric(
    blend_type: &str, influence: f64, position: &str, ratio: f64,
    old: (f64, f64), value: f64,
) -> Result<(f64, f64), String> {
    let v = scalar_blend(blend_type, influence, old.0 + old.1, value)?;
    thickness_position_split(position, v, ratio)
}
/// Asymmetric blend: blend each side, swap on back-facing border /
/// smooth silhouette.
pub fn blend_thickness_asymmetric(
    blend_type: &str, influence: f64, nature: u32, is_smooth: bool, dir: f64,
    old: (f64, f64), new: (f64, f64),
) -> Result<(f64, f64), String> {
    let right = scalar_blend(blend_type, influence, old.0, new.0)?;
    let left = scalar_blend(blend_type, influence, old.1, new.1)?;
    let swap = (nature & NATURE_BORDER != 0 && dir < 0.0)
        || (nature & NATURE_SILHOUETTE != 0 && is_smooth);
    Ok(if swap { (left, right) } else { (right, left) })
}

/// Calligraphic thickness: fac = |orthogonal(dir) . orientation|,
/// thickness = min + fac*delta; zero direction gives min.
pub fn calligraphic_thickness(dir: Vec2, orientation_angle: f64,
                              thickness: BoundedProperty) -> f64 {
    let l = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
    if l == 0.0 { return thickness.min; }
    let d = [dir[0] / l, dir[1] / l];
    let orth = [-d[1], d[0]];
    let o = [orientation_angle.cos(), orientation_angle.sin()];
    let fac = (orth[0] * o[0] + orth[1] * o[1]).abs();
    thickness.min + fac * thickness.delta
}

/// Tangent modifiers evaluate at angle/pi.
pub fn tangent_fac(angle_x_normal: f64) -> f64 {
    angle_x_normal / std::f64::consts::PI
}

/// NoiseShader: scale = 1/period/seed (seed default 512); noise
/// position for color/alpha is abs(n1 + n2); thickness adds
/// noise*amplitude per side (left from n1, right from n2).
pub fn noise_scale(period: f64, seed: f64) -> f64 { 1.0 / period / seed }
pub fn noise_position(n1: f64, n2: f64) -> f64 { (n1 + n2).abs() }
pub fn noise_thickness(old: (f64, f64), n1: f64, n2: f64, amplitude: f64)
    -> (f64, f64)
{
    (old.0 + n2 * amplitude, old.1 + n1 * amplitude)
}

/// crease_angle: None unless a sharp crease fedge; else
/// acos(bound(-1, -normal_left.normal_right, 1)).
pub fn crease_angle(has_fedge: bool, is_smooth: bool, nature: u32,
                    normal_left: Vec3, normal_right: Vec3) -> Option<f64> {
    if !has_fedge || is_smooth || nature & NATURE_CREASE == 0 {
        return None;
    }
    let dot = normal_left[0] * normal_right[0]
        + normal_left[1] * normal_right[1]
        + normal_left[2] * normal_right[2];
    Some(bound(-1.0, -dot, 1.0).acos())
}

/// normalized_absolute_curvature: 0 when curvature is None.
pub fn normalized_absolute_curvature(curvature: Option<f64>,
                                     bounded: BoundedProperty) -> f64 {
    match curvature {
        None => 0.0,
        Some(kr) => bounded.interpolate(kr.abs()),
    }
}

// Geometry modifiers.

/// SinusDisplacementShader: phase = phase/wavelength*2pi,
/// offset = normal * amplitude * cos(distance*2pi/wavelength + phase).
pub fn sinus_offset(normal: Vec2, distance: f64, wavelength: f64,
                    amplitude: f64, phase: f64) -> Vec2 {
    let phase_rad = phase / wavelength * 2.0 * std::f64::consts::PI;
    let coeff = 1.0 / wavelength * 2.0 * std::f64::consts::PI;
    let s = amplitude * (distance * coeff + phase_rad).cos();
    [normal[0] * s, normal[1] * s]
}
/// Perlin direction vector (angle default 45 degrees).
pub fn perlin_direction(angle: f64) -> Vec2 { [angle.cos(), angle.sin()] }
/// Offset2DShader: point += normal*(start + u*(end-start)) + xy.
pub fn offset_2d(point: Vec2, normal: Vec2, u: f64, start: f64, end: f64,
                 xy: Vec2) -> Vec2 {
    let a = start + u * (end - start);
    [point[0] + normal[0] * a + xy[0], point[1] + normal[1] * a + xy[1]]
}
/// Transform2DShader pivot resolution.
pub fn transform_pivot(pivot: &str, points: &[Vec2], us: &[f64],
                       pivot_u: f64, pivot_x: f64, pivot_y: f64)
    -> Result<Vec2, String>
{
    Ok(match pivot {
        "START" => points[0],
        "END" => points[points.len() - 1],
        "CENTER" => {
            let n = points.len() as f64;
            [points.iter().map(|p| p[0]).sum::<f64>() / n,
             points.iter().map(|p| p[1]).sum::<f64>() / n]
        }
        "ABSOLUTE" => [pivot_x, pivot_y],
        "PARAM" => {
            if pivot_u < us[0] {
                points[0]
            } else {
                let mut idx = points.len() - 1;
                for i in 1..points.len() {
                    if pivot_u < us[i] { idx = i; break; }
                }
                let (prev, svert) = (points[idx - 1], points[idx]);
                let t = us[idx] - pivot_u;
                [svert[0] + t * (prev[0] - svert[0]),
                 svert[1] + t * (prev[1] - svert[1])]
            }
        }
        other => return Err(format!(
            "expected pivot in {{'START', 'END', 'CENTER', 'ABSOLUTE', 'PARAM'}}, not{other}")),
    })
}
/// Transform2DShader point transform: scale then rotate about pivot.
pub fn transform_point(point: Vec2, pivot: Vec2, scale: Vec2, angle: f64) -> Vec2 {
    let p = [point[0] - pivot[0], point[1] - pivot[1]];
    let (x, y) = (p[0] * scale[0], p[1] * scale[1]);
    let (c, s) = (angle.cos(), angle.sin());
    [x * c - y * s + pivot[0], x * s + y * c + pivot[1]]
}

// Predicates and helpers.

pub fn qi_range(qi: i32, qi_start: i32, qi_end: i32) -> bool {
    qi_start <= qi && qi <= qi_end
}
/// getQualifiedObjectName / getViewShapeName.
pub fn qualified_name(library_path: Option<&str>, name: &str) -> String {
    match library_path {
        Some(path) if !path.is_empty() => format!("{path}/{name}"),
        _ => name.to_string(),
    }
}
pub fn object_names(found_name: &str, names: &[&str], negative: bool) -> bool {
    let found = names.contains(&found_name);
    if negative { !found } else { found }
}

/// SplitPatternController: dash/gap pattern pairs; start positions
/// are cumulative dash+gap, stop positions the dash lengths.
#[derive(Clone, Debug, PartialEq)]
pub struct SplitPatternController {
    pub sampling: f64,
    pub start_pos: Vec<f64>,
    pub stop_pos: Vec<f64>,
    pub start_len: f64,
    pub start_idx: usize,
    pub stop_len: f64,
    pub stop_idx: usize,
}
impl SplitPatternController {
    pub fn new(pattern: &[f64], sampling: f64) -> Self {
        let n = (pattern.len() / 2) * 2;
        let start_pos = (0..n).step_by(2).map(|i| pattern[i] + pattern[i + 1]).collect();
        let stop_pos = (0..n).step_by(2).map(|i| pattern[i]).collect();
        let mut c = SplitPatternController { sampling, start_pos, stop_pos,
            start_len: 0.0, start_idx: 0, stop_len: 0.0, stop_idx: 0 };
        c.init();
        c
    }
    pub fn init(&mut self) {
        self.start_len = 0.0;
        self.start_idx = 0;
        self.stop_len = self.sampling;
        self.stop_idx = 0;
    }
    pub fn start(&mut self) -> bool {
        self.start_len += self.sampling;
        if (self.start_len - self.start_pos[self.start_idx]).abs() < self.sampling / 2.0 {
            self.start_len = 0.0;
            self.start_idx = (self.start_idx + 1) % self.start_pos.len();
            return true;
        }
        false
    }
    pub fn stop(&mut self) -> bool {
        if self.start_len > 0.0 { self.init(); }
        self.stop_len += self.sampling;
        if (self.stop_len - self.stop_pos[self.stop_idx]).abs() < self.sampling / 2.0 {
            self.stop_len = self.sampling;
            self.stop_idx = (self.stop_idx + 1) % self.stop_pos.len();
            return true;
        }
        false
    }
}

/// DashedLineShader visibility per sampled position (sampling 1.0):
/// toggle when pos - start + sampling exceeds the current pattern
/// length, cycling the pattern.
pub fn dashed_visibility(positions: &[f64], pattern: &[f64]) -> Vec<bool> {
    let sampling = 1.0;
    let mut start = 0.0;
    let mut visible = true;
    let mut idx = 0usize;
    positions.iter().map(|pos| {
        if pos - start + sampling > pattern[idx % pattern.len()] {
            start = *pos;
            idx += 1;
            visible = !visible;
        }
        visible
    }).collect()
}

/// AngleLargerThanBP1D: angle at the shared endpoint of two edges.
pub fn angle_larger_than(
    a1: Vec2, b1: Vec2, a2: Vec2, b2: Vec2, angle: f64,
) -> bool {
    let dist = |p: Vec2, q: Vec2| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt();
    let sub = |p: Vec2, q: Vec2| [p[0] - q[0], p[1] - q[1]];
    let (dir1, dir2) = if dist(a1, a2) < 1e-6 {
        (sub(a1, b1), sub(b2, a2))
    } else if dist(b1, b2) < 1e-6 {
        (sub(b1, a1), sub(a2, b2))
    } else if dist(a1, b2) < 1e-6 {
        (sub(a1, b1), sub(a2, b2))
    } else if dist(b1, a2) < 1e-6 {
        (sub(b1, a1), sub(b2, a2))
    } else {
        return false;
    };
    let denom = dist(dir1, [0.0, 0.0]) * dist(dir2, [0.0, 0.0]);
    if denom < 1e-6 { return false; }
    let x = (dir1[0] * dir2[0] + dir1[1] * dir2[1]) / denom;
    bound(-1.0, x, 1.0).acos() > angle
}

/// LengthThresholdUP1D.
pub fn length_threshold(length: f64, min: Option<f64>, max: Option<f64>) -> bool {
    if let Some(min) = min { if length < min { return false; } }
    if let Some(max) = max { if length > max { return false; } }
    true
}

/// FaceMark predicates over an fedge chain:
/// (is_smooth, nature, face_mark, face_mark_left, face_mark_right).
pub type FaceMarkEdge = (bool, u32, bool, bool, bool);
pub fn face_mark_both(edges: &[FaceMarkEdge]) -> bool {
    edges.iter().any(|&(smooth, nature, mark, left, right)| {
        if smooth { mark }
        else if nature & NATURE_BORDER != 0 { left }
        else { right && left }
    })
}
pub fn face_mark_one(edges: &[FaceMarkEdge]) -> bool {
    edges.iter().any(|&(smooth, nature, mark, left, right)| {
        if smooth { mark }
        else if nature & NATURE_BORDER != 0 { left }
        else { right || left }
    })
}

/// MaterialBoundaryUP0D: interior vertex whose two fedge material
/// indices (left index for sharp edges) differ.
pub fn material_boundary(is_begin: bool, at_last: bool, is_end: bool,
                         idx1: i32, idx2: i32) -> bool {
    if is_begin || at_last || is_end { return false; }
    idx1 != idx2
}
/// Curvature2DAngleThresholdUP0D: angle = pi - curvature angle;
/// split when outside [angle_min, angle_max] bounds given.
pub fn curvature_angle_threshold(curvature_angle: f64,
                                 angle_min: Option<f64>,
                                 angle_max: Option<f64>) -> bool {
    let angle = std::f64::consts::PI - curvature_angle;
    if let Some(min) = angle_min { if angle < min { return true; } }
    if let Some(max) = angle_max { if angle > max { return true; } }
    false
}
/// Length2DThresholdUP0D: stateful split every length_limit of
/// curvilinear abscissa; resets when t goes backwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Length2DThreshold { pub length_limit: f64, pub t: f64 }
impl Length2DThreshold {
    pub fn new(length_limit: f64) -> Self {
        Length2DThreshold { length_limit, t: 0.0 }
    }
    pub fn call(&mut self, t: f64) -> bool {
        if t < self.t {
            self.t = 0.0;
            return false;
        }
        if t - self.t < self.length_limit { return false; }
        self.t = t;
        true
    }
}

/// Seed: t_max = 2^15, t starts at time % t_max; negative seed
/// requests advance and return the counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seed { pub t_max: i64, pub t: i64 }
impl Seed {
    pub fn new(time_secs: i64) -> Self {
        let t_max = 1 << 15;
        Seed { t_max, t: time_secs % t_max }
    }
    pub fn get(&mut self, seed: i64) -> i64 {
        if seed < 0 {
            self.t = (self.t + 1) % self.t_max;
            self.t
        } else {
            seed
        }
    }
}

/// get_dashed_pattern: (dash, gap) pairs with both > 0, up to 3.
pub fn dashed_pattern(pairs: [(f64, f64); 3]) -> Vec<f64> {
    let mut pattern = Vec::new();
    for (dash, gap) in pairs {
        if dash > 0.0 && gap > 0.0 {
            pattern.push(dash);
            pattern.push(gap);
        }
    }
    pattern
}

/// get_grouped_objects: flatten collection instances recursively.
/// Node: (name, instance_collection children or None).
#[derive(Clone, Debug, PartialEq)]
pub struct GroupNode {
    pub name: String,
    pub instance_collection: Option<Vec<GroupNode>>,
}
pub fn grouped_objects(nodes: &[GroupNode]) -> Vec<String> {
    let mut out = Vec::new();
    for node in nodes {
        match &node.instance_collection {
            Some(children) => out.extend(grouped_objects(children)),
            None => out.push(node.name.clone()),
        }
    }
    out
}

/// integration_types dict.
pub const INTEGRATION_TYPES: &[(&str, &str)] = &[
    ("MEAN", "IntegrationType.MEAN"), ("MIN", "IntegrationType.MIN"),
    ("MAX", "IntegrationType.MAX"), ("FIRST", "IntegrationType.FIRST"),
    ("LAST", "IntegrationType.LAST"),
];
pub fn integration_type(name: &str) -> &'static str {
    INTEGRATION_TYPES.iter().find(|(k, _)| *k == name)
        .map(|(_, v)| *v).unwrap_or("IntegrationType.MEAN")
}

/// Callback lists (experimental, used by render_freestyle_svg):
/// lineset pre, modifiers post, lineset post — all start empty.
pub const CALLBACK_LISTS: &[&str] = &[
    "callbacks_lineset_pre", "callbacks_modifiers_post", "callbacks_lineset_post",
];

// ---- process() pipeline as data ----

/// Edge-type selection: (lineset flag, nature/predicate, exclude flag).
pub const EDGE_TYPE_SELECTION: &[(&str, &str, &str)] = &[
    ("select_silhouette", "Nature.SILHOUETTE", "exclude_silhouette"),
    ("select_border", "Nature.BORDER", "exclude_border"),
    ("select_crease", "Nature.CREASE", "exclude_crease"),
    ("select_ridge_valley", "Nature.RIDGE", "exclude_ridge_valley"),
    ("select_suggestive_contour", "Nature.SUGGESTIVE_CONTOUR", "exclude_suggestive_contour"),
    ("select_material_boundary", "Nature.MATERIAL_BOUNDARY", "exclude_material_boundary"),
    ("select_edge_mark", "Nature.EDGE_MARK", "exclude_edge_mark"),
    ("select_contour", "ContourUP1D", "exclude_contour"),
    ("select_external_contour", "ExternalContourUP1D", "exclude_external_contour"),
];

/// Visibility selection predicate by lineset.visibility.
pub fn visibility_predicate(visibility: &str) -> Option<&'static str> {
    match visibility {
        "VISIBLE" => Some("QuantitativeInvisibilityUP1D(0)"),
        "HIDDEN" => Some("NotUP1D(QuantitativeInvisibilityUP1D(0))"),
        "RANGE" => Some("QuantitativeInvisibilityRangeUP1D(qi_start, qi_end)"),
        _ => None,
    }
}

/// Chaining step choice: (operator, iterator description).
pub fn chaining_step(use_chaining: bool, chaining: &str, use_same_object: bool)
    -> (&'static str, &'static str)
{
    if !use_chaining {
        return ("chain", "ChainPredicateIterator(FalseUP1D(), FalseBP1D())");
    }
    match (chaining, use_same_object) {
        ("PLAIN", true) => ("bidirectional_chain", "ChainSilhouetteIterator()"),
        ("PLAIN", false) => ("bidirectional_chain",
            "ChainPredicateIterator(upred, TrueBP1D())"),
        ("SKETCHY", true) => ("bidirectional_chain",
            "pySketchyChainSilhouetteIterator(rounds)"),
        ("SKETCHY", false) => ("bidirectional_chain",
            "pySketchyChainingIterator(rounds)"),
        _ => ("none", ""),
    }
}

/// Thickness position applies only without chaining or with PLAIN +
/// same object; otherwise forced CENTER (with a debug warning).
pub fn effective_thickness_position(use_chaining: bool, chaining: &str,
                                    use_same_object: bool,
                                    position: &'static str) -> &'static str {
    if !use_chaining || (chaining == "PLAIN" && use_same_object) {
        position
    } else {
        "CENTER"
    }
}

/// Sort binary predicate by sort_key; REVERSE wraps in NotBP1D.
pub fn sort_predicate(sort_key: &str) -> Option<&'static str> {
    match sort_key {
        "DISTANCE_FROM_CAMERA" => Some("pyZBP1D(integration)"),
        "2D_LENGTH" => Some("Length2DBP1D()"),
        "PROJECTED_X" => Some("pyProjectedXBP1D(integration)"),
        "PROJECTED_Y" => Some("pyProjectedYBP1D(integration)"),
        _ => None,
    }
}

/// Modifier type -> shader class, per modifier list, complete.
/// BLUEPRINT dispatches further on shape (see blueprint_shader).
pub const GEOMETRY_MODIFIERS: &[(&str, &str)] = &[
    ("SAMPLING", "SamplingShader"), ("BEZIER_CURVE", "BezierCurveShader"),
    ("SIMPLIFICATION", "SimplificationShader"),
    ("SINUS_DISPLACEMENT", "SinusDisplacementShader"),
    ("SPATIAL_NOISE", "SpatialNoiseShader"),
    ("PERLIN_NOISE_1D", "PerlinNoise1DShader"),
    ("PERLIN_NOISE_2D", "PerlinNoise2DShader"),
    ("BACKBONE_STRETCHER", "BackboneStretcherShader"),
    ("TIP_REMOVER", "TipRemoverShader"),
    ("POLYGONIZATION", "PolygonalizationShader"),
    ("GUIDING_LINES", "GuidingLinesShader"),
    ("BLUEPRINT", "pyBluePrint*Shader"),
    ("2D_OFFSET", "Offset2DShader"), ("2D_TRANSFORM", "Transform2DShader"),
];
pub fn blueprint_shader(shape: &str) -> Option<&'static str> {
    match shape {
        "CIRCLES" => Some("pyBluePrintCirclesShader"),
        "ELLIPSES" => Some("pyBluePrintEllipsesShader"),
        "SQUARES" => Some("pyBluePrintSquaresShader"),
        _ => None,
    }
}
pub const COLOR_MODIFIERS: &[(&str, &str)] = &[
    ("ALONG_STROKE", "ColorAlongStrokeShader"),
    ("DISTANCE_FROM_CAMERA", "ColorDistanceFromCameraShader"),
    ("DISTANCE_FROM_OBJECT", "ColorDistanceFromObjectShader"),
    ("MATERIAL", "ColorMaterialShader"), ("TANGENT", "TangentColorShader"),
    ("CREASE_ANGLE", "CreaseAngleColorShader"),
    ("CURVATURE_3D", "Curvature3DColorShader"), ("NOISE", "ColorNoiseShader"),
];
pub const ALPHA_MODIFIERS: &[(&str, &str)] = &[
    ("ALONG_STROKE", "AlphaAlongStrokeShader"),
    ("DISTANCE_FROM_CAMERA", "AlphaDistanceFromCameraShader"),
    ("DISTANCE_FROM_OBJECT", "AlphaDistanceFromObjectShader"),
    ("MATERIAL", "AlphaMaterialShader"), ("TANGENT", "TangentAlphaShader"),
    ("CREASE_ANGLE", "CreaseAngleAlphaShader"),
    ("CURVATURE_3D", "Curvature3DAlphaShader"), ("NOISE", "AlphaNoiseShader"),
];
pub const THICKNESS_MODIFIERS: &[(&str, &str)] = &[
    ("ALONG_STROKE", "ThicknessAlongStrokeShader"),
    ("DISTANCE_FROM_CAMERA", "ThicknessDistanceFromCameraShader"),
    ("DISTANCE_FROM_OBJECT", "ThicknessDistanceFromObjectShader"),
    ("MATERIAL", "ThicknessMaterialShader"),
    ("CALLIGRAPHY", "CalligraphicThicknessShader"),
    ("TANGENT", "TangentThicknessShader"),
    ("NOISE", "ThicknessNoiseShader"),
    ("CREASE_ANGLE", "CreaseAngleThicknessShader"),
    ("CURVATURE_3D", "Curvature3DThicknessShader"),
];
/// Unknown thickness modifier type raises RuntimeError in process();
/// other lists silently skip unknown types. DISTANCE_FROM_OBJECT
/// modifiers are skipped when target is None (all three lists).
pub fn modifier_shader(list: &str, modifier_type: &str) -> Option<&'static str> {
    let table = match list {
        "geometry" => GEOMETRY_MODIFIERS,
        "color" => COLOR_MODIFIERS,
        "alpha" => ALPHA_MODIFIERS,
        "thickness" => THICKNESS_MODIFIERS,
        _ => return None,
    };
    table.iter().find(|(k, _)| *k == modifier_type).map(|(_, v)| *v)
}

/// process() stage order.
pub const PROCESS_STAGES: &[&str] = &[
    "callbacks_lineset_pre",
    "selection criteria (visibility/edge types/face marks/collection/image border)",
    "Operators.select(AndUP1D(criteria) or TrueUP1D)",
    "chaining (bidirectional_chain or chain)",
    "sequential_split (material boundary / angle / length / pattern)",
    "Operators.sort (optional)",
    "chain selection (length threshold / chain count)",
    "geometry modifiers",
    "ConstantColorShader + BaseThicknessShader",
    "color modifiers", "alpha modifiers", "thickness modifiers",
    "BlenderTextureShader + StrokeTextureStepShader (optional)",
    "callbacks_modifiers_post",
    "caps (ROUND/SQUARE)", "DashedLineShader (optional)",
    "Operators.create(TrueUP1D(), shaders_list)",
    "callbacks_lineset_post",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blend_modes() {
        assert_eq!(scalar_blend("MIX", 0.25, 0.0, 1.0), Ok(0.25));
        assert_eq!(scalar_blend("ADD", 0.5, 1.0, 2.0), Ok(2.0));
        assert_eq!(scalar_blend("DIVIDE", 1.0, 1.0, 0.0), Ok(1.0));
        assert_eq!(scalar_blend("MINIMUM", 0.5, 10.0, 4.0), Ok(2.0));
        assert!(scalar_blend("NOPE", 0.5, 1.0, 2.0).is_err());
    }
    #[test]
    fn thickness_rules() {
        assert_eq!(thickness_position_split("RELATIVE", 10.0, 0.3), Ok((3.0, 7.0)));
        assert_eq!(set_thickness(NATURE_BORDER, false, -1.0, 3.0, 7.0), (7.0, 3.0));
        assert_eq!(set_thickness(0, false, 1.0, 3.0, 7.0), (5.0, 5.0));
        assert_eq!(set_thickness(NATURE_SILHOUETTE, true, 1.0, 3.0, 7.0), (7.0, 3.0));
        assert_eq!(blend_thickness_symmetric("MIX", 1.0, "CENTER", 0.5,
            (1.0, 1.0), 10.0), Ok((5.0, 5.0)));
    }
    #[test]
    fn split_pattern_and_dashed() {
        let mut c = SplitPatternController::new(&[10.0, 5.0], 1.0);
        assert_eq!(c.start_pos, [15.0]);
        assert_eq!(c.stop_pos, [10.0]);
        let mut starts = 0;
        for _ in 0..30 { if c.start() { starts += 1; } }
        assert_eq!(starts, 2);
        let vis = dashed_visibility(&[0.0, 5.0, 10.0, 15.0, 20.0], &[10.0, 5.0]);
        assert_eq!(vis, [true, true, false, true, true]);
    }
    #[test]
    fn predicates_and_helpers() {
        assert!(length_threshold(5.0, Some(1.0), Some(10.0)));
        assert!(!length_threshold(0.5, Some(1.0), None));
        assert!(face_mark_both(&[(false, 0, false, true, true)]));
        assert!(!face_mark_both(&[(false, 0, false, true, false)]));
        assert!(face_mark_one(&[(false, 0, false, true, false)]));
        assert!(curvature_angle_threshold(0.0, None, Some(1.0)));
        let mut lt = Length2DThreshold::new(10.0);
        assert!(!lt.call(5.0));
        assert!(lt.call(10.0));
        assert!(!lt.call(15.0));
        assert!(lt.call(20.0));
        let mut seed = Seed::new(100);
        assert_eq!(seed.get(7), 7);
        assert_eq!(seed.get(-1), 101);
        assert_eq!(dashed_pattern([(10.0, 5.0), (0.0, 5.0), (3.0, 2.0)]),
            [10.0, 5.0, 3.0, 2.0]);
        assert_eq!(qualified_name(Some("/lib.blend"), "Cube"), "/lib.blend/Cube");
        assert_eq!(qualified_name(None, "Cube"), "Cube");
    }
    #[test]
    fn geometry_and_process_tables() {
        let pivot = transform_pivot("CENTER", &[[0.0, 0.0], [10.0, 0.0]],
            &[0.0, 1.0], 0.0, 0.0, 0.0).unwrap();
        assert_eq!(pivot, [5.0, 0.0]);
        let p = transform_point([10.0, 0.0], pivot, [1.0, 1.0],
            std::f64::consts::FRAC_PI_2);
        assert!((p[0] - 5.0).abs() < 1e-9 && (p[1] - 5.0).abs() < 1e-9);
        assert_eq!(chaining_step(true, "PLAIN", true).0, "bidirectional_chain");
        assert_eq!(effective_thickness_position(true, "SKETCHY", true, "INSIDE"),
            "CENTER");
        assert_eq!(modifier_shader("thickness", "CALLIGRAPHY"),
            Some("CalligraphicThicknessShader"));
        assert_eq!(blueprint_shader("SQUARES"), Some("pyBluePrintSquaresShader"));
        assert_eq!(EDGE_TYPE_SELECTION.len(), 9);
    }
    #[test]
    fn crease_and_curvature() {
        let angle = crease_angle(true, false, NATURE_CREASE,
            [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert!((angle.unwrap() - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        assert_eq!(crease_angle(true, true, NATURE_CREASE,
            [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), None);
        let bp = BoundedProperty::new(0.0, 2.0);
        assert_eq!(normalized_absolute_curvature(None, bp), 0.0);
        assert_eq!(normalized_absolute_curvature(Some(-1.0), bp), 0.5);
    }
}
