//! Rust port of upstream Blender file `source/blender/functions/intern/multi_function_common.cc`.
//! Common math multi-functions registered by name, with pow/divide specializations.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/multi_function_common.cc";
pub const ORIGINAL_LINES: u32 = 719;
pub const STATUS: &str = "written-partial: exec presets (span-or-single/unroll) not modelled; registry is a local map";

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value { Int(i32), Float(f32), Bool(bool), Vec3([f32; 3]) }
impl Value {
    pub fn as_float(&self) -> f32 {
        match self { Value::Float(v) => *v, Value::Int(v) => *v as f32, _ => panic!("not float") }
    }
    pub fn as_int(&self) -> i32 {
        match self { Value::Int(v) => *v, _ => panic!("not int") }
    }
    pub fn as_bool(&self) -> bool {
        match self { Value::Bool(v) => *v, _ => panic!("not bool") }
    }
    pub fn as_vec3(&self) -> [f32; 3] {
        match self { Value::Vec3(v) => *v, _ => panic!("not float3") }
    }
}

pub struct CommonFunction {
    pub name: String,
    pub input_count: usize,
    pub function: Arc<dyn Fn(&[Value]) -> Value + Send + Sync>,
}
impl CommonFunction {
    /// Element-wise call over a mask; params are input arrays then output.
    pub fn call(&self, mask: &[i64], params: &mut [Vec<Value>]) {
        for &i in mask {
            let inputs: Vec<Value> = (0..self.input_count)
                .map(|p| params[p][i as usize]).collect();
            let result = (self.function)(&inputs);
            params[self.input_count][i as usize] = result;
        }
    }
    pub fn eval(&self, inputs: &[Value]) -> Value { (self.function)(inputs) }
}

// Safe math helpers mirroring the upstream safe_* variants.
pub fn safe_sqrt(x: f32) -> f32 { if x <= 0.0 { 0.0 } else { x.sqrt() } }
pub fn safe_inverse_sqrt(x: f32) -> f32 { if x <= 0.0 { 0.0 } else { 1.0 / x.sqrt() } }
pub fn safe_asin(x: f32) -> f32 { x.clamp(-1.0, 1.0).asin() }
pub fn safe_acos(x: f32) -> f32 { x.clamp(-1.0, 1.0).acos() }
pub fn safe_divide(a: f32, b: f32) -> f32 { if b == 0.0 { 0.0 } else { a / b } }
pub fn safe_log(a: f32, b: f32) -> f32 {
    if a > 0.0 && b > 0.0 && b != 1.0 { a.ln() / b.ln() } else { 0.0 }
}
pub fn safe_mod(a: f32, b: f32) -> f32 { if b == 0.0 { 0.0 } else { a % b } }
pub fn safe_floored_mod(a: f32, b: f32) -> f32 {
    if b == 0.0 { 0.0 } else { a - b * (a / b).floor() }
}
pub fn pingpong(a: f32, b: f32) -> f32 {
    if b == 0.0 { return 0.0; }
    let period = 2.0 * b.abs();
    let t = safe_floored_mod(a, period);
    if t <= b.abs() { t } else { period - t }
}
pub fn wrap(a: f32, b: f32, c: f32) -> f32 {
    let range = b - c;
    if range == 0.0 { c } else { c + safe_floored_mod(a - c, range) }
}
pub fn smooth_min(a: f32, b: f32, c: f32) -> f32 {
    if c == 0.0 { return a.min(b); }
    let h = (0.5 + 0.5 * (b - a) / c).clamp(0.0, 1.0);
    b * (1.0 - h) + a * h - c * h * (1.0 - h)
}
pub fn sign_float(x: f32) -> f32 {
    if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 }
}
fn vec3_map(a: [f32; 3], f: impl Fn(f32) -> f32) -> [f32; 3] {
    [f(a[0]), f(a[1]), f(a[2])]
}
fn vec3_zip(a: [f32; 3], b: [f32; 3], f: impl Fn(f32, f32) -> f32) -> [f32; 3] {
    [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn length(a: [f32; 3]) -> f32 { dot(a, a).sqrt() }
fn normalize(a: [f32; 3]) -> [f32; 3] {
    let len = length(a);
    if len == 0.0 { [0.0; 3] } else { vec3_map(a, |c| c / len) }
}
fn gcd(a: i32, b: i32) -> i32 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 { let r = a % b; a = b; b = r; }
    a as i32
}
fn int_pow(base: i32, exponent: i32) -> i32 {
    if exponent < 0 {
        if base == 1 { return 1; }
        if base == -1 { return if exponent % 2 != 0 { -1 } else { 1 }; }
        return 0;
    }
    base.wrapping_pow(exponent as u32)
}
fn divide_floor(a: i32, b: i32) -> i32 { a.div_euclid(b) }

fn f1(name: &str, f: fn(f32) -> f32) -> CommonFunction {
    CommonFunction { name: name.into(), input_count: 1,
        function: Arc::new(move |i| Value::Float(f(i[0].as_float()))) }
}
fn f2(name: &str, f: fn(f32, f32) -> f32) -> CommonFunction {
    CommonFunction { name: name.into(), input_count: 2,
        function: Arc::new(move |i| Value::Float(f(i[0].as_float(), i[1].as_float()))) }
}
fn f3(name: &str, f: fn(f32, f32, f32) -> f32) -> CommonFunction {
    CommonFunction { name: name.into(), input_count: 3,
        function: Arc::new(move |i| Value::Float(f(i[0].as_float(), i[1].as_float(), i[2].as_float()))) }
}
fn v1(name: &str, f: fn([f32; 3]) -> [f32; 3]) -> CommonFunction {
    CommonFunction { name: name.into(), input_count: 1,
        function: Arc::new(move |i| Value::Vec3(f(i[0].as_vec3()))) }
}
fn v2(name: &str, f: fn([f32; 3], [f32; 3]) -> [f32; 3]) -> CommonFunction {
    CommonFunction { name: name.into(), input_count: 2,
        function: Arc::new(move |i| Value::Vec3(f(i[0].as_vec3(), i[1].as_vec3()))) }
}
fn i1(name: &str, f: fn(i32) -> i32) -> CommonFunction {
    CommonFunction { name: name.into(), input_count: 1,
        function: Arc::new(move |i| Value::Int(f(i[0].as_int()))) }
}
fn i2(name: &str, f: fn(i32, i32) -> i32) -> CommonFunction {
    CommonFunction { name: name.into(), input_count: 2,
        function: Arc::new(move |i| Value::Int(f(i[0].as_int(), i[1].as_int()))) }
}
fn b2(name: &str, f: fn(bool, bool) -> bool) -> CommonFunction {
    CommonFunction { name: name.into(), input_count: 2,
        function: Arc::new(move |i| Value::Bool(f(i[0].as_bool(), i[1].as_bool()))) }
}

/// Which specialization a pow/divide call took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Specialization { Generic, Pow2, Pow3, MultiplyByInverse }

/// `float ** float`: a constant exponent of 2 or 3 dispatches to the
/// cheaper registered specialization.
pub fn pow_function(mask: &[i64], bases: &[Value], exponents: &[Value],
                    result: &mut [Value]) -> Specialization {
    let single_exponent = mask.first().map(|&i| exponents[i as usize].as_float())
        .filter(|e| mask.iter().all(|&i| exponents[i as usize].as_float() == *e));
    let specialization = match single_exponent {
        Some(e) if e == 2.0 => Specialization::Pow2,
        Some(e) if e == 3.0 => Specialization::Pow3,
        _ => Specialization::Generic,
    };
    for &i in mask {
        let base = bases[i as usize].as_float();
        result[i as usize] = Value::Float(match specialization {
            Specialization::Pow2 => base * base,
            Specialization::Pow3 => base * base * base,
            _ => base.powf(exponents[i as usize].as_float()),
        });
    }
    specialization
}

fn is_inverse_exact(x: f32) -> bool {
    // Exact when x is a power of two (frexp fraction is 0.5).
    if x == 0.0 || !x.is_finite() { return false; }
    let bits = x.to_bits();
    bits & 0x007f_ffff == 0
}

/// `float / float`: a constant divisor with an exact inverse becomes
/// a multiplication.
pub fn divide_function(mask: &[i64], dividends: &[Value], divisors: &[Value],
                       result: &mut [Value]) -> Specialization {
    let single_divisor = mask.first().map(|&i| divisors[i as usize].as_float())
        .filter(|d| mask.iter().all(|&i| divisors[i as usize].as_float() == *d));
    if let Some(divisor) = single_divisor {
        if is_inverse_exact(divisor) {
            let inverse = 1.0 / divisor;
            for &i in mask {
                result[i as usize] = Value::Float(dividends[i as usize].as_float() * inverse);
            }
            return Specialization::MultiplyByInverse;
        }
    }
    for &i in mask {
        result[i as usize] = Value::Float(safe_divide(
            dividends[i as usize].as_float(), divisors[i as usize].as_float()));
    }
    Specialization::Generic
}

fn build_common_functions() -> Vec<CommonFunction> {
    let mut functions = vec![
        f1("float ** 2", |a| a * a),
        f1("float ** 3", |a| a * a * a),
        f1("exp(float)", |a| a.exp()),
        f1("sqrt(float)", safe_sqrt),
        f1("inverse_sqrt(float)", safe_inverse_sqrt),
        f1("abs(float)", |a| a.abs()),
        f1("radians(float)", |a| a.to_radians()),
        f1("degrees(float)", |a| a.to_degrees()),
        f1("sign(float)", sign_float),
        f1("round(float)", |a| (a + 0.5).floor()),
        f1("floor(float)", |a| a.floor()),
        f1("ceil(float)", |a| a.ceil()),
        f1("frac(float)", |a| a - a.floor()),
        f1("trunc(float)", |a| if a >= 0.0 { a.floor() } else { a.ceil() }),
        f1("sin(float)", |a| a.sin()),
        f1("cos(float)", |a| a.cos()),
        f1("tan(float)", |a| a.tan()),
        f1("sinh(float)", |a| a.sinh()),
        f1("cosh(float)", |a| a.cosh()),
        f1("tanh(float)", |a| a.tanh()),
        f1("asin(float)", safe_asin),
        f1("acos(float)", safe_acos),
        f1("atan(float)", |a| a.atan()),
        f2("float + float", |a, b| a + b),
        f2("float - float", |a, b| a - b),
        f2("float * float", |a, b| a * b),
        f2("log(float, float)", safe_log),
        f2("min(float, float)", |a, b| a.min(b)),
        f2("max(float, float)", |a, b| a.max(b)),
        f2("float(float < float)", |a, b| if a < b { 1.0 } else { 0.0 }),
        f2("float(float > float)", |a, b| if a > b { 1.0 } else { 0.0 }),
        f2("float % float", safe_mod),
        f2("floor_mod(float, float)", safe_floored_mod),
        f2("snap(float, float)", |a, b| safe_divide(a, b).floor() * b),
        f2("atan2(float, float)", |a, b| a.atan2(b)),
        f2("pingpong(float, float)", pingpong),
        f3("float * float + float", |a, b, c| a * b + c),
        f3("compare(float, float, float)", |a, b, c| {
            if a == b || (a - b).abs() <= c.max(f32::EPSILON) { 1.0 } else { 0.0 }
        }),
        f3("smooth_min(float, float, float)", smooth_min),
        f3("smooth_max(float, float, float)", |a, b, c| -smooth_min(-a, -b, c)),
        f3("wrap(float, float, float)", wrap),
        v2("float3 + float3", |a, b| vec3_zip(a, b, |x, y| x + y)),
        v2("float3 - float3", |a, b| vec3_zip(a, b, |x, y| x - y)),
        v2("float3 * float3", |a, b| vec3_zip(a, b, |x, y| x * y)),
        v2("float3 / float3", |a, b| vec3_zip(a, b, safe_divide)),
        v2("cross_product(float3, float3)", |a, b| [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]),
        v2("project(float3, float3)", |a, b| {
            let scale = safe_divide(dot(a, b), dot(b, b));
            vec3_map(b, |c| c * scale)
        }),
        v2("reflect(float3, float3)", |a, b| {
            let n = normalize(b);
            let d = 2.0 * dot(a, n);
            vec3_zip(a, n, |x, y| x - d * y)
        }),
        v2("snap(float3, float3)", |a, b| vec3_zip(a, b, |x, y| safe_divide(x, y).floor() * y)),
        v2("float3 % float3", |a, b| vec3_zip(a, b, safe_mod)),
        v2("min(float3, float3)", |a, b| vec3_zip(a, b, |x, y| x.min(y))),
        v2("max(float3, float3)", |a, b| vec3_zip(a, b, |x, y| x.max(y))),
        v2("float3 ** float3", |a, b| vec3_zip(a, b, |x, y| x.powf(y))),
        CommonFunction { name: "dot_product(float3, float3)".into(), input_count: 2,
            function: Arc::new(|i| Value::Float(dot(i[0].as_vec3(), i[1].as_vec3()))) },
        CommonFunction { name: "distance(float3, float3)".into(), input_count: 2,
            function: Arc::new(|i| Value::Float(length(vec3_zip(
                i[0].as_vec3(), i[1].as_vec3(), |x, y| x - y)))) },
        CommonFunction { name: "float3 * float3 + float3".into(), input_count: 3,
            function: Arc::new(|i| Value::Vec3([
                i[0].as_vec3()[0] * i[1].as_vec3()[0] + i[2].as_vec3()[0],
                i[0].as_vec3()[1] * i[1].as_vec3()[1] + i[2].as_vec3()[1],
                i[0].as_vec3()[2] * i[1].as_vec3()[2] + i[2].as_vec3()[2],
            ])) },
        CommonFunction { name: "wrap(float3, float3, float3)".into(), input_count: 3,
            function: Arc::new(|i| Value::Vec3([
                wrap(i[0].as_vec3()[0], i[1].as_vec3()[0], i[2].as_vec3()[0]),
                wrap(i[0].as_vec3()[1], i[1].as_vec3()[1], i[2].as_vec3()[1]),
                wrap(i[0].as_vec3()[2], i[1].as_vec3()[2], i[2].as_vec3()[2]),
            ])) },
        CommonFunction { name: "faceforward(float3, float3, float3)".into(), input_count: 3,
            function: Arc::new(|i| {
                let a = i[0].as_vec3();
                if dot(i[1].as_vec3(), i[2].as_vec3()) < 0.0 { Value::Vec3(a) }
                else { Value::Vec3(vec3_map(a, |c| -c)) }
            }) },
        CommonFunction { name: "refract(float3, float3, float)".into(), input_count: 3,
            function: Arc::new(|i| {
                let incident = i[0].as_vec3();
                let normal = normalize(i[1].as_vec3());
                let eta = i[2].as_float();
                let cos_i = -dot(normal, incident);
                let k = 1.0 - eta * eta * (1.0 - cos_i * cos_i);
                if k < 0.0 { Value::Vec3([0.0; 3]) }
                else {
                    let scale = eta * cos_i - k.sqrt();
                    Value::Vec3(vec3_zip(incident, normal, |x, y| eta * x + scale * y))
                }
            }) },
        CommonFunction { name: "length(float3)".into(), input_count: 1,
            function: Arc::new(|i| Value::Float(length(i[0].as_vec3()))) },
        CommonFunction { name: "float3 * float".into(), input_count: 2,
            function: Arc::new(|i| Value::Vec3(vec3_map(i[0].as_vec3(), |c| c * i[1].as_float()))) },
        v1("normalize(float3)", normalize),
        v1("round(float3)", |a| vec3_map(a, |c| (c + 0.5).floor())),
        v1("floor(float3)", |a| vec3_map(a, |c| c.floor())),
        v1("ceil(float3)", |a| vec3_map(a, |c| c.ceil())),
        v1("frac(float3)", |a| vec3_map(a, |c| c - c.floor())),
        v1("abs(float3)", |a| vec3_map(a, |c| c.abs())),
        v1("sign(float3)", |a| vec3_map(a, sign_float)),
        v1("sin(float3)", |a| vec3_map(a, |c| c.sin())),
        v1("cos(float3)", |a| vec3_map(a, |c| c.cos())),
        v1("tan(float3)", |a| vec3_map(a, |c| c.tan())),
        i2("int + int", |a, b| a.wrapping_add(b)),
        i2("int - int", |a, b| a.wrapping_sub(b)),
        i2("int * int", |a, b| a.wrapping_mul(b)),
        i2("int / int", |a, b| if b == 0 { 0 } else { a / b }),
        i2("floor(int, int)", |a, b| if b == 0 { 0 } else { divide_floor(a, b) }),
        i2("divide_ceil(int, int)", |a, b| if b == 0 { 0 } else { -divide_floor(a, -b) }),
        CommonFunction { name: "divide_round(int, int)".into(), input_count: 2,
            function: Arc::new(|i| {
                let (a, b) = (i[0].as_int(), i[1].as_int());
                if b == 0 { return Value::Int(0); }
                let c = b.abs();
                let rounded = if a >= 0 { (2 * a + c) / (2 * c) } else { -((2 * (-a) + c) / (2 * c)) };
                Value::Int(rounded * b.signum())
            }) },
        i2("int ** int", int_pow),
        CommonFunction { name: "int * int + int".into(), input_count: 3,
            function: Arc::new(|i| Value::Int(
                i[0].as_int().wrapping_mul(i[1].as_int()).wrapping_add(i[2].as_int()))) },
        i2("mod_periodic(int, int)", |a, b| if b == 0 { 0 } else { a.rem_euclid(b) }),
        i2("int % int", |a, b| if b == 0 { 0 } else { a % b }),
        i1("abs(int)", |a| a.abs()),
        i1("sign(int)", |a| a.signum()),
        i2("min(int, int)", |a, b| a.min(b)),
        i2("max(int, int)", |a, b| a.max(b)),
        i2("gcd(int, int)", gcd),
        i2("lcm(int, int)", |a, b| {
            let g = gcd(a, b);
            if g == 0 { 0 } else { (a / g).wrapping_mul(b).abs() }
        }),
        i1("-int", |a| -a),
        b2("bool && bool", |a, b| a && b),
        b2("bool || bool", |a, b| a || b),
        CommonFunction { name: "!bool".into(), input_count: 1,
            function: Arc::new(|i| Value::Bool(!i[0].as_bool())) },
        b2("!(bool && bool)", |a, b| !(a && b)),
        b2("!(bool || bool)", |a, b| !(a || b)),
        b2("bool == bool", |a, b| a == b),
        b2("bool != bool", |a, b| a != b),
        b2("!bool || bool", |a, b| !a || b),
        b2("bool && !bool", |a, b| a && !b),
        i2("int & int", |a, b| a & b),
        i2("int | int", |a, b| a | b),
        i2("int ^ int", |a, b| a ^ b),
        i1("~int", |a| !a),
        i2("shift(int, int)", |a, b| {
            let shift = b.clamp(-32, 32);
            let wide = (a as u32 as u64) << 16;
            let result = if shift > 0 { wide << shift } else { wide >> (-shift) };
            (result >> 16) as u32 as i32
        }),
        i2("rotate(int, int)", |a, b| {
            (a as u32).rotate_left(b.rem_euclid(32) as u32) as i32
        }),
        CommonFunction { name: "float3[int]".into(), input_count: 2,
            function: Arc::new(|i| {
                let index = i[1].as_int();
                if (0..3).contains(&index) {
                    Value::Float(i[0].as_vec3()[index as usize])
                } else {
                    Value::Float(0.0)
                }
            }) },
    ];
    // Pow and divide go through their specializing wrappers.
    functions.push(CommonFunction { name: "float ** float".into(), input_count: 2,
        function: Arc::new(|i| {
            let mut out = [Value::Float(0.0)];
            pow_function(&[0], &[i[0]], &[i[1]], &mut out);
            out[0]
        }) });
    functions.push(CommonFunction { name: "float / float".into(), input_count: 2,
        function: Arc::new(|i| {
            let mut out = [Value::Float(0.0)];
            divide_function(&[0], &[i[0]], &[i[1]], &mut out);
            out[0]
        }) });
    functions
}

fn registry() -> &'static Mutex<HashMap<String, Arc<CommonFunction>>> {
    static REGISTRY: OnceLock<Mutex<HashMap<String, Arc<CommonFunction>>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Register all common functions; only happens once.
pub fn register_common_functions() {
    let mut map = registry().lock().unwrap();
    if !map.is_empty() { return; }
    for function in build_common_functions() {
        map.insert(function.name.clone(), Arc::new(function));
    }
}
pub fn lookup(name: &str) -> Arc<CommonFunction> {
    register_common_functions();
    registry().lock().unwrap().get(name).cloned()
        .unwrap_or_else(|| panic!("common function does not exist: {name}"))
}
pub fn registered_names() -> Vec<String> {
    register_common_functions();
    let mut names: Vec<String> = registry().lock().unwrap().keys().cloned().collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_and_math() {
        register_common_functions();
        register_common_functions();
        let names = registered_names();
        assert!(names.len() >= 100, "got {}", names.len());
        for expected in ["float ** float", "float / float", "!bool", "float3[int]",
                         "shift(int, int)", "rotate(int, int)", "wrap(float, float, float)"] {
            assert!(names.iter().any(|n| n == expected), "missing {expected}");
        }
        assert_eq!(lookup("sqrt(float)").eval(&[Value::Float(-4.0)]), Value::Float(0.0));
        assert_eq!(lookup("int / int").eval(&[Value::Int(7), Value::Int(0)]), Value::Int(0));
        assert_eq!(lookup("gcd(int, int)").eval(&[Value::Int(12), Value::Int(18)]), Value::Int(6));
        assert_eq!(lookup("float3[int]").eval(&[Value::Vec3([1.0, 2.0, 3.0]), Value::Int(5)]),
            Value::Float(0.0));
        assert_eq!(lookup("cross_product(float3, float3)").eval(
            &[Value::Vec3([1.0, 0.0, 0.0]), Value::Vec3([0.0, 1.0, 0.0])]),
            Value::Vec3([0.0, 0.0, 1.0]));
    }
    #[test]
    fn specializations() {
        let mut out = vec![Value::Float(0.0); 2];
        let spec = pow_function(&[0, 1],
            &[Value::Float(3.0), Value::Float(4.0)],
            &[Value::Float(2.0), Value::Float(2.0)], &mut out);
        assert_eq!(spec, Specialization::Pow2);
        assert_eq!(out, vec![Value::Float(9.0), Value::Float(16.0)]);
        let spec = divide_function(&[0, 1],
            &[Value::Float(8.0), Value::Float(6.0)],
            &[Value::Float(2.0), Value::Float(2.0)], &mut out);
        assert_eq!(spec, Specialization::MultiplyByInverse);
        assert_eq!(out, vec![Value::Float(4.0), Value::Float(3.0)]);
    }
}
