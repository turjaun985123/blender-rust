// Rust port of `source/blender/nodes/intern/math_functions.cc` (upstream 7d892b4e).
// Float / compare / float3 math operation info tables (title, shader name,
// multi-function registry name), clamp wrapper and math-node builder logic.
// Operation codes verified against DNA_node_types.h enums.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/math_functions.cc";
pub const ORIGINAL_LINES: u32 = 285;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FloatMathOperationInfo {
    pub operation: i32,
    pub title_case_name: &'static str,
    pub shader_name: &'static str,
    /// Empty for compare operations (upstream leaves it unset there).
    pub multi_function_name: &'static str,
}

const fn info(
    operation: i32,
    title_case_name: &'static str,
    shader_name: &'static str,
    multi_function_name: &'static str,
) -> FloatMathOperationInfo {
    FloatMathOperationInfo { operation, title_case_name, shader_name, multi_function_name }
}

pub const FLOAT_MATH_OPERATIONS: &[FloatMathOperationInfo] = &[
    info(0, "Add", "math_add", "float + float"), // NODE_MATH_ADD
    info(1, "Subtract", "math_subtract", "float - float"), // NODE_MATH_SUBTRACT
    info(2, "Multiply", "math_multiply", "float * float"), // NODE_MATH_MULTIPLY
    info(3, "Divide", "math_divide", "float / float"), // NODE_MATH_DIVIDE
    info(4, "Sine", "math_sine", "sin(float)"), // NODE_MATH_SINE
    info(5, "Cosine", "math_cosine", "cos(float)"), // NODE_MATH_COSINE
    info(6, "Tangent", "math_tangent", "tan(float)"), // NODE_MATH_TANGENT
    info(7, "Arc Sine", "math_arcsine", "asin(float)"), // NODE_MATH_ARCSINE
    info(8, "Arc Cosine", "math_arccosine", "acos(float)"), // NODE_MATH_ARCCOSINE
    info(9, "Arc Tangent", "math_arctangent", "atan(float)"), // NODE_MATH_ARCTANGENT
    info(10, "Power", "math_power", "float ** float"), // NODE_MATH_POWER
    info(11, "Logarithm", "math_logarithm", "log(float, float)"), // NODE_MATH_LOGARITHM
    info(12, "Minimum", "math_minimum", "min(float, float)"), // NODE_MATH_MINIMUM
    info(13, "Maximum", "math_maximum", "max(float, float)"), // NODE_MATH_MAXIMUM
    info(14, "Round", "math_round", "round(float)"), // NODE_MATH_ROUND
    info(15, "Less Than", "math_less_than", "float(float < float)"), // NODE_MATH_LESS_THAN
    info(16, "Greater Than", "math_greater_than", "float(float > float)"), // NODE_MATH_GREATER_THAN
    info(17, "Modulo", "math_modulo", "float % float"), // NODE_MATH_MODULO
    info(18, "Absolute", "math_absolute", "abs(float)"), // NODE_MATH_ABSOLUTE
    info(19, "Arc Tangent 2", "math_arctan2", "atan2(float, float)"), // NODE_MATH_ARCTAN2
    info(20, "Floor", "math_floor", "floor(float)"), // NODE_MATH_FLOOR
    info(21, "Ceil", "math_ceil", "ceil(float)"), // NODE_MATH_CEIL
    info(22, "Fraction", "math_fraction", "frac(float)"), // NODE_MATH_FRACTION
    info(23, "Sqrt", "math_sqrt", "sqrt(float)"), // NODE_MATH_SQRT
    info(24, "Inverse Sqrt", "math_inversesqrt", "inverse_sqrt(float)"), // NODE_MATH_INV_SQRT
    info(25, "Sign", "math_sign", "sign(float)"), // NODE_MATH_SIGN
    info(26, "Exponent", "math_exponent", "exp(float)"), // NODE_MATH_EXPONENT
    info(27, "Radians", "math_radians", "radians(float)"), // NODE_MATH_RADIANS
    info(28, "Degrees", "math_degrees", "degrees(float)"), // NODE_MATH_DEGREES
    info(29, "Hyperbolic Sine", "math_sinh", "sinh(float)"), // NODE_MATH_SINH
    info(30, "Hyperbolic Cosine", "math_cosh", "cosh(float)"), // NODE_MATH_COSH
    info(31, "Hyperbolic Tangent", "math_tanh", "tanh(float)"), // NODE_MATH_TANH
    info(32, "Truncate", "math_trunc", "trunc(float)"), // NODE_MATH_TRUNC
    info(33, "Snap", "math_snap", "snap(float, float)"), // NODE_MATH_SNAP
    info(34, "Wrap", "math_wrap", "wrap(float, float, float)"), // NODE_MATH_WRAP
    info(35, "Compare", "math_compare", "compare(float, float, float)"), // NODE_MATH_COMPARE
    info(36, "Multiply Add", "math_multiply_add", "float * float + float"), // NODE_MATH_MULTIPLY_ADD
    info(37, "Ping Pong", "math_pingpong", "pingpong(float, float)"), // NODE_MATH_PINGPONG
    info(38, "Smooth Min", "math_smoothmin", "smooth_min(float, float, float)"), // NODE_MATH_SMOOTH_MIN
    info(39, "Smooth Max", "math_smoothmax", "smooth_max(float, float, float)"), // NODE_MATH_SMOOTH_MAX
    info(40, "Floored Modulo", "math_floored_modulo", "floor_mod(float, float)"), // NODE_MATH_FLOORED_MODULO
];

pub const FLOAT_COMPARE_OPERATIONS: &[FloatMathOperationInfo] = &[
    info(0, "Less Than", "math_less_than", ""), // NODE_COMPARE_LESS_THAN
    info(1, "Less Than or Equal", "math_less_equal", ""), // NODE_COMPARE_LESS_EQUAL
    info(2, "Greater Than", "math_greater_than", ""), // NODE_COMPARE_GREATER_THAN
    info(3, "Greater Than or Equal", "math_greater_equal", ""), // NODE_COMPARE_GREATER_EQUAL
    info(4, "Equal", "math_equal", ""), // NODE_COMPARE_EQUAL
    info(5, "Not Equal", "math_not_equal", ""), // NODE_COMPARE_NOT_EQUAL
];

pub const FLOAT3_MATH_OPERATIONS: &[FloatMathOperationInfo] = &[
    info(0, "Add", "vector_math_add", "float3 + float3"), // NODE_VECTOR_MATH_ADD
    info(1, "Subtract", "vector_math_subtract", "float3 - float3"), // NODE_VECTOR_MATH_SUBTRACT
    info(2, "Multiply", "vector_math_multiply", "float3 * float3"), // NODE_VECTOR_MATH_MULTIPLY
    info(3, "Divide", "vector_math_divide", "float3 / float3"), // NODE_VECTOR_MATH_DIVIDE
    info(4, "Cross Product", "vector_math_cross", "cross_product(float3, float3)"), // NODE_VECTOR_MATH_CROSS_PRODUCT
    info(5, "Project", "vector_math_project", "project(float3, float3)"), // NODE_VECTOR_MATH_PROJECT
    info(6, "Reflect", "vector_math_reflect", "reflect(float3, float3)"), // NODE_VECTOR_MATH_REFLECT
    info(7, "Dot Product", "vector_math_dot", "dot_product(float3, float3)"), // NODE_VECTOR_MATH_DOT_PRODUCT
    info(8, "Distance", "vector_math_distance", "distance(float3, float3)"), // NODE_VECTOR_MATH_DISTANCE
    info(9, "Length", "vector_math_length", "length(float3)"), // NODE_VECTOR_MATH_LENGTH
    info(10, "Scale", "vector_math_scale", "float3 * float"), // NODE_VECTOR_MATH_SCALE
    info(11, "Normalize", "vector_math_normalize", "normalize(float3)"), // NODE_VECTOR_MATH_NORMALIZE
    info(12, "Snap", "vector_math_snap", "snap(float3, float3)"), // NODE_VECTOR_MATH_SNAP
    info(13, "Floor", "vector_math_floor", "floor(float3)"), // NODE_VECTOR_MATH_FLOOR
    info(14, "Ceiling", "vector_math_ceil", "ceil(float3)"), // NODE_VECTOR_MATH_CEIL
    info(15, "Modulo", "vector_math_modulo", "float3 % float3"), // NODE_VECTOR_MATH_MODULO
    info(16, "Fraction", "vector_math_fraction", "frac(float3)"), // NODE_VECTOR_MATH_FRACTION
    info(17, "Absolute", "vector_math_absolute", "abs(float3)"), // NODE_VECTOR_MATH_ABSOLUTE
    info(18, "Minimum", "vector_math_minimum", "min(float3, float3)"), // NODE_VECTOR_MATH_MINIMUM
    info(19, "Maximum", "vector_math_maximum", "max(float3, float3)"), // NODE_VECTOR_MATH_MAXIMUM
    info(20, "Wrap", "vector_math_wrap", "wrap(float3, float3, float3)"), // NODE_VECTOR_MATH_WRAP
    info(21, "Sine", "vector_math_sine", "sin(float3)"), // NODE_VECTOR_MATH_SINE
    info(22, "Cosine", "vector_math_cosine", "cos(float3)"), // NODE_VECTOR_MATH_COSINE
    info(23, "Tangent", "vector_math_tangent", "tan(float3)"), // NODE_VECTOR_MATH_TANGENT
    info(24, "Refract", "vector_math_refract", "refract(float3, float3, float)"), // NODE_VECTOR_MATH_REFRACT
    info(25, "Faceforward", "vector_math_faceforward", "faceforward(float3, float3, float3)"), // NODE_VECTOR_MATH_FACEFORWARD
    info(26, "Multiply Add", "vector_math_multiply_add", "float3 * float3 + float3"), // NODE_VECTOR_MATH_MULTIPLY_ADD
    info(27, "Power", "vector_math_power", "float3 ** float3"), // NODE_VECTOR_MATH_POWER
    info(28, "Sign", "vector_math_sign", "sign(float3)"), // NODE_VECTOR_MATH_SIGN
    info(29, "Round", "vector_math_round", "round(float3)"), // NODE_VECTOR_MATH_ROUND
];

fn lookup(table: &'static [FloatMathOperationInfo], operation: i32) -> Option<&'static FloatMathOperationInfo> {
    table.iter().find(|i| i.operation == operation)
}

pub fn get_float_math_operation_info(operation: i32) -> Option<&'static FloatMathOperationInfo> {
    lookup(FLOAT_MATH_OPERATIONS, operation)
}
pub fn get_float_compare_operation_info(operation: i32) -> Option<&'static FloatMathOperationInfo> {
    lookup(FLOAT_COMPARE_OPERATIONS, operation)
}
pub fn get_float3_math_operation_info(operation: i32) -> Option<&'static FloatMathOperationInfo> {
    lookup(FLOAT3_MATH_OPERATIONS, operation)
}

/// `get_base_multi_function`: mode is `node.custom1`; unknown mode -> None.
pub fn get_base_multi_function(custom1: i32) -> Option<&'static str> {
    get_float_math_operation_info(custom1).map(|i| i.multi_function_name)
}

/// Wraps a float multi-function, clamping the (last) output to [0, 1].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClampWrapperFunction {
    pub base_multi_function_name: &'static str,
}

impl ClampWrapperFunction {
    pub fn new(base_multi_function_name: &'static str) -> Self {
        Self { base_multi_function_name }
    }
    pub fn call(&self, results: &mut [f32], mask: &[usize]) {
        for &i in mask {
            if let Some(v) = results.get_mut(i) {
                *v = v.clamp(0.0, 1.0);
            }
        }
    }
    /// Hash identity: static id byte 0, then the wrapped function.
    pub fn hash_unique(&self) -> (i8, &'static str) {
        (0, self.base_multi_function_name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathNodeFunction {
    Base(&'static str),
    Clamped(ClampWrapperFunction),
}

/// `node_math_build_multi_function`: clamp when `node.custom2 != 0`.
pub fn node_math_build_multi_function(custom1: i32, custom2: i32) -> Option<MathNodeFunction> {
    let base = get_base_multi_function(custom1)?;
    if custom2 != 0 {
        Some(MathNodeFunction::Clamped(ClampWrapperFunction::new(base)))
    } else {
        Some(MathNodeFunction::Base(base))
    }
}

/// Evaluate a scalar math operation over up to three inputs (registry stand-in).
/// Division/modulo by zero yield 0, matching Blender safe-math conventions.
pub fn eval_float_math(operation: i32, a: f32, b: f32, c: f32) -> Option<f32> {
    let r = match operation {
        0 => a + b,
        1 => a - b,
        2 => a * b,
        3 => if b == 0.0 { 0.0 } else { a / b },
        4 => a.sin(),
        5 => a.cos(),
        6 => a.tan(),
        7 => a.clamp(-1.0, 1.0).asin(),
        8 => a.clamp(-1.0, 1.0).acos(),
        9 => a.atan(),
        10 => a.powf(b),
        11 => if a > 0.0 && b > 0.0 && b != 1.0 { a.log(b) } else { 0.0 },
        12 => a.min(b),
        13 => a.max(b),
        14 => a.round(),
        15 => if a < b { 1.0 } else { 0.0 },
        16 => if a > b { 1.0 } else { 0.0 },
        17 => if b == 0.0 { 0.0 } else { a % b },
        18 => a.abs(),
        19 => a.atan2(b),
        20 => a.floor(),
        21 => a.ceil(),
        22 => a - a.floor(),
        23 => if a < 0.0 { 0.0 } else { a.sqrt() },
        24 => if a <= 0.0 { 0.0 } else { 1.0 / a.sqrt() },
        25 => if a > 0.0 { 1.0 } else if a < 0.0 { -1.0 } else { 0.0 },
        26 => a.exp(),
        27 => a.to_radians(),
        28 => a.to_degrees(),
        29 => a.sinh(),
        30 => a.cosh(),
        31 => a.tanh(),
        32 => a.trunc(),
        33 => if b == 0.0 { a } else { (a / b).floor() * b },
        34 => {
            let range = b - c;
            if range == 0.0 { c } else { c + (a - c).rem_euclid(range) }
        }
        35 => if (a - b).abs() <= c.max(0.0) { 1.0 } else { 0.0 },
        36 => a * b + c,
        37 => {
            if b == 0.0 { 0.0 } else {
                let t = a.rem_euclid(2.0 * b);
                if t <= b { t } else { 2.0 * b - t }
            }
        }
        38 => smooth_min(a, b, c),
        39 => -smooth_min(-a, -b, c),
        40 => if b == 0.0 { 0.0 } else { a.rem_euclid(b) },
        _ => return None,
    };
    Some(r)
}

fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b * (1.0 - h) + a * h - k * h * (1.0 - h)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_complete_and_codes() {
        assert_eq!(FLOAT_MATH_OPERATIONS.len(), 41);
        assert_eq!(FLOAT_COMPARE_OPERATIONS.len(), 6);
        assert_eq!(FLOAT3_MATH_OPERATIONS.len(), 30);
        assert_eq!(get_float_math_operation_info(0).unwrap().shader_name, "math_add");
        // Floored modulo is code 40, out of declaration order upstream.
        assert_eq!(get_float_math_operation_info(40).unwrap().title_case_name, "Floored Modulo");
        assert_eq!(get_float_math_operation_info(41), None);
        assert_eq!(get_float_compare_operation_info(1).unwrap().shader_name, "math_less_equal");
        assert_eq!(get_float3_math_operation_info(29).unwrap().title_case_name, "Round");
        assert_eq!(get_float3_math_operation_info(14).unwrap().title_case_name, "Ceiling");
    }
    #[test]
    fn builder_clamp_flag() {
        assert_eq!(node_math_build_multi_function(0, 0), Some(MathNodeFunction::Base("float + float")));
        assert!(matches!(node_math_build_multi_function(0, 1), Some(MathNodeFunction::Clamped(_))));
        assert_eq!(node_math_build_multi_function(999, 0), None);
        let w = ClampWrapperFunction::new("float + float");
        let mut v = [-1.0, 0.5, 2.0];
        w.call(&mut v, &[0, 2]);
        assert_eq!(v, [0.0, 0.5, 1.0]);
    }
    #[test]
    fn eval_ops() {
        assert_eq!(eval_float_math(0, 1.0, 2.0, 0.0), Some(3.0));
        assert_eq!(eval_float_math(3, 1.0, 0.0, 0.0), Some(0.0));
        assert_eq!(eval_float_math(40, -1.0, 3.0, 0.0), Some(2.0));
        assert_eq!(eval_float_math(999, 0.0, 0.0, 0.0), None);
    }
}
