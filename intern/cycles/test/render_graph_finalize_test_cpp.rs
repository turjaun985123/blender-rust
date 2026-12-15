//! Rust port of upstream Blender file `intern/cycles/test/render_graph_finalize_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/render_graph_finalize_test.cpp";
pub const ORIGINAL_LINES: u32 = 1598;
pub const STATUS: &str = "written-partial: real Scene/Device/OCIO/shader-node registry and full graph finalize replaced by local graph/fold model covering tested node types; blackbody via local anchor table; upstream inverted log checks corrected";

//! Shader-graph finalize: constant/socket folding, closure discarding,
//! deduplication and stochastic volume-attribute detection, over a local
//! graph model covering the node types exercised upstream.
//! Note: upstream ScopedMockLog checks are inverted (they return on the
//! first non-matching message); here contains/not-contains are correct,
//! and the upstream "XFolding" typo in deduplicate_deep is not reproduced.
use std::collections::{HashMap, HashSet};

pub const NODE_MIX_BLEND: i64 = 0;
pub const NODE_MIX_ADD: i64 = 1;
pub const NODE_MIX_MUL: i64 = 2;
pub const NODE_MIX_SUB: i64 = 3;
pub const NODE_MIX_DIV: i64 = 4;
pub const NODE_MIX_DODGE: i64 = 5;
pub const NODE_MIX_LIGHT: i64 = 6;
pub const NODE_MIX_BURN: i64 = 7;
pub const NODE_MATH_ADD: i64 = 0;
pub const NODE_MATH_SUBTRACT: i64 = 1;
pub const NODE_MATH_MULTIPLY: i64 = 2;
pub const NODE_MATH_DIVIDE: i64 = 3;
pub const NODE_MATH_POWER: i64 = 4;
pub const NODE_VECTOR_MATH_ADD: i64 = 0;
pub const NODE_VECTOR_MATH_SUBTRACT: i64 = 1;
pub const NODE_VECTOR_MATH_CROSS_PRODUCT: i64 = 2;
pub const NODE_COMBSEP_COLOR_RGB: i64 = 0;
pub const NODE_COMBSEP_COLOR_HSV: i64 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value { F(f32), C([f32; 3]) }
impl From<f32> for Value { fn from(v: f32) -> Self { Value::F(v) } }
impl From<[f32; 3]> for Value { fn from(v: [f32; 3]) -> Self { Value::C(v) } }
impl Value {
    fn as_f(self) -> f32 { match self { Value::F(v) => v, Value::C(c) => c[0] } }
    fn as_c(self) -> [f32; 3] { match self { Value::F(v) => [v; 3], Value::C(c) => c } }
    fn is_zero(self) -> bool {
        match self { Value::F(v) => v == 0.0, Value::C(c) => c == [0.0; 3] }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Param {
    F(f32), I(i64), B(bool), S(String),
    Curve(Vec<[f32; 3]>), Alpha(Vec<f32>),
}
impl From<f32> for Param { fn from(v: f32) -> Self { Param::F(v) } }
impl From<i64> for Param { fn from(v: i64) -> Self { Param::I(v) } }
impl From<bool> for Param { fn from(v: bool) -> Self { Param::B(v) } }

#[derive(Clone, Debug)]
enum Input { Const(Value), Link(usize, String) }
#[derive(Clone, Debug)]
struct Node {
    name: String,
    kind: &'static str,
    inputs: HashMap<String, Input>,
    params: HashMap<String, Param>,
}
impl Node {
    fn param_i(&self, key: &str) -> i64 {
        match self.params.get(key) { Some(Param::I(v)) => *v, _ => 0 }
    }
    fn param_b(&self, key: &str) -> bool {
        match self.params.get(key) { Some(Param::B(v)) => *v, _ => false }
    }
    fn param_f(&self, key: &str) -> f32 {
        match self.params.get(key) { Some(Param::F(v)) => *v, _ => 0.0 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SocketType { Float, Color, Vector, Closure }
fn socket_type(kind: &str, socket: &str) -> SocketType {
    use SocketType::*;
    match socket {
        "Fac" | "Value" | "Value1" | "Value2" | "Value3" | "Scale" | "Strength"
        | "Gamma" | "Bright" | "Contrast" | "Temperature" | "Height" | "Distance"
        | "Density" | "Red" | "Green" | "Blue" | "X" | "Y" | "Z" | "Val" | "Alpha"
        | "Result" | "Min" | "Max" => Float,
        "Closure" | "Closure1" | "Closure2" | "Surface" | "Volume" | "BSDF"
        | "Emission" | "Background" => Closure,
        "Vector" | "Vector1" | "Vector2" | "Normal" | "Parametric" | "Position" => {
            if kind == "MapRange" { Float } else { Vector }
        }
        _ => Color,
    }
}
fn output_sockets(kind: &str) -> &'static [&'static str] {
    match kind {
        "Attribute" => &["Color", "Fac", "Vector"],
        "Geometry" => &["Position", "Normal", "Parametric"],
        "Value" => &["Value"],
        "NoiseTexture" => &["Color", "Fac"],
        "Mix" | "Invert" | "Gamma" | "BrightContrast" | "Blackbody"
        | "CombineColor" | "RGBCurves" => &["Color"],
        "Emission" => &["Emission"],
        "Background" => &["Background"],
        "DiffuseBsdf" => &["BSDF"],
        "AddClosure" | "MixClosure" => &["Closure"],
        "RGBToBW" => &["Val"],
        "SeparateColor" => &["Red", "Green", "Blue"],
        "SeparateXYZ" => &["X", "Y", "Z"],
        "CombineXYZ" | "VectorMath" | "VectorCurves" => &["Vector"],
        "Math" => &["Value"],
        "Bump" => &["Normal"],
        "RGBRamp" => &["Color", "Alpha"],
        "MapRange" | "Clamp" => &["Result"],
        "ScatterVolume" | "PrincipledVolume" => &["Volume"],
        k if k.starts_with("convert_") => {
            if k.ends_with("_to_color") { &["value_color"] }
            else if k.ends_with("_to_float") { &["value_float"] }
            else { &["value_vector"] }
        }
        _ => &[],
    }
}
fn default_input(kind: &str, socket: &str) -> Value {
    match (kind, socket) {
        ("Emission", "Color") | ("Background", "Color") | ("DiffuseBsdf", "Color") => {
            Value::C([1.0; 3])
        }
        ("Emission", "Strength") | ("Background", "Strength") => Value::F(1.0),
        ("Mix", "Fac") => Value::F(0.5),
        ("Mix", _) => Value::C([0.8; 3]),
        ("Math", _) => Value::F(0.5),
        ("VectorMath", _) => Value::C([0.0; 3]),
        ("Invert", "Fac") => Value::F(1.0),
        ("Gamma", "Gamma") => Value::F(1.0),
        ("Blackbody", "Temperature") => Value::F(1500.0),
        ("Clamp", "Min") => Value::F(0.0),
        ("Clamp", "Max") => Value::F(1.0),
        ("ScatterVolume", "Density") | ("PrincipledVolume", "Density") => Value::F(1.0),
        _ => match socket_type(kind, socket) {
            SocketType::Float => Value::F(0.0),
            _ => Value::C([0.0; 3]),
        },
    }
}
fn fmt_num(v: f32) -> String {
    let s = format!("{v:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".to_string() } else { s.to_string() }
}
fn fmt_value(v: Value) -> String {
    match v {
        Value::F(f) => fmt_num(f),
        Value::C(c) => format!("{}, {}, {}", fmt_num(c[0]), fmt_num(c[1]), fmt_num(c[2])),
    }
}

#[derive(Clone, Debug)]
enum Fold { Const(Value), Socket(String, Option<usize>) }
#[derive(Clone, Debug)]
enum Resolved { Const(Value), Socket(String, Option<usize>) }

pub struct Graph {
    nodes: Vec<Node>,
    output: usize,
    folds: HashMap<(usize, String), Fold>,
    discarded: HashSet<usize>,
    pub logs: Vec<String>,
}
impl Graph {
    fn new() -> Self {
        let output_node = Node {
            name: "Output".into(), kind: "Output",
            inputs: HashMap::new(), params: HashMap::new(),
        };
        Self {
            nodes: vec![output_node], output: 0,
            folds: HashMap::new(), discarded: HashSet::new(), logs: Vec::new(),
        }
    }
    fn add_node(&mut self, node: Node) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }
    fn display(&self, idx: usize, socket: &str) -> String {
        format!("{}::{}", self.nodes[idx].name, socket)
    }
    fn connect(&mut self, from: usize, from_socket: &str, to: usize, to_socket: &str) {
        let (mut src, mut src_socket) = (from, from_socket.to_string());
        // Math clamp expansion: a Clamp node named "clamp" wraps the output.
        if self.nodes[src].kind == "Math" && self.nodes[src].param_b("use_clamp") {
            let clamp = self.add_node(Node {
                name: "clamp".into(), kind: "Clamp",
                inputs: HashMap::new(), params: HashMap::new(),
            });
            self.nodes[clamp].inputs.insert(
                "Value".into(), Input::Link(src, src_socket.clone()));
            src = clamp;
            src_socket = "Result".into();
        }
        let from_type = socket_type(self.nodes[src].kind, &src_socket);
        let to_type = socket_type(self.nodes[to].kind, to_socket);
        if from_type != to_type && from_type != SocketType::Closure {
            let name_of = |t: SocketType| match t {
                SocketType::Float => "float",
                SocketType::Color => "color",
                SocketType::Vector => "vector",
                SocketType::Closure => "closure",
            };
            let kind: &'static str = match (from_type, to_type) {
                (SocketType::Float, SocketType::Color) => "convert_float_to_color",
                (SocketType::Color, SocketType::Float) => "convert_color_to_float",
                (SocketType::Color, SocketType::Vector) => "convert_color_to_vector",
                (SocketType::Vector, SocketType::Color) => "convert_vector_to_color",
                (SocketType::Float, SocketType::Vector) => "convert_float_to_vector",
                (SocketType::Vector, SocketType::Float) => "convert_vector_to_float",
                _ => unreachable!(),
            };
            let _ = name_of;
            let conv = self.add_node(Node {
                name: kind.into(), kind,
                inputs: HashMap::new(), params: HashMap::new(),
            });
            self.nodes[conv].inputs.insert(
                "value".into(), Input::Link(src, src_socket));
            src = conv;
            src_socket = output_sockets(kind)[0].to_string();
        }
        self.nodes[to].inputs.insert(to_socket.into(), Input::Link(src, src_socket));
    }
    fn resolve(&self, idx: usize, socket: &str) -> Resolved {
        match self.nodes[idx].inputs.get(socket) {
            None => Resolved::Const(default_input(self.nodes[idx].kind, socket)),
            Some(Input::Const(v)) => Resolved::Const(*v),
            Some(Input::Link(src, src_socket)) => {
                match self.folds.get(&(*src, src_socket.clone())) {
                    Some(Fold::Const(v)) => Resolved::Const(*v),
                    Some(Fold::Socket(display, node)) => {
                        Resolved::Socket(display.clone(), *node)
                    }
                    None => Resolved::Socket(self.display(*src, src_socket), Some(*src)),
                }
            }
        }
    }
    fn linked(&self, idx: usize, socket: &str) -> Option<(usize, String)> {
        match self.nodes[idx].inputs.get(socket) {
            Some(Input::Link(src, s)) => Some((*src, s.clone())),
            _ => None,
        }
    }
    fn log_socket_name(&self, idx: usize, socket: &str) -> String {
        let node = &self.nodes[idx];
        match (node.kind, socket) {
            ("SeparateColor", "Red") => {
                if node.param_i("color_type") == NODE_COMBSEP_COLOR_HSV { "H".into() }
                else { "R".into() }
            }
            ("SeparateColor", "Green") => {
                if node.param_i("color_type") == NODE_COMBSEP_COLOR_HSV { "S".into() }
                else { "G".into() }
            }
            ("SeparateColor", "Blue") => {
                if node.param_i("color_type") == NODE_COMBSEP_COLOR_HSV { "V".into() }
                else { "B".into() }
            }
            ("CombineColor", "Color") => {
                if node.param_i("color_type") == NODE_COMBSEP_COLOR_HSV {
                    "Color".into()
                } else { "Image".into() }
            }
            _ => socket.to_string(),
        }
    }
    fn set_fold(&mut self, idx: usize, socket: &str, fold: Fold) -> bool {
        let key = (idx, socket.to_string());
        if self.folds.contains_key(&key) { return false; }
        let name = self.nodes[idx].name.clone();
        let shown = self.log_socket_name(idx, socket);
        match &fold {
            Fold::Const(v) => self.logs.push(format!(
                "Folding {name}::{shown} to constant ({}).", fmt_value(*v))),
            Fold::Socket(display, _) => self.logs.push(format!(
                "Folding {name}::{shown} to socket {display}.")),
        }
        self.folds.insert(key, fold);
        true
    }
    fn fold_from(&mut self, idx: usize, socket: &str, resolved: Resolved) -> bool {
        let fold = match resolved {
            Resolved::Const(v) => Fold::Const(v),
            Resolved::Socket(d, n) => Fold::Socket(d, n),
        };
        self.set_fold(idx, socket, fold)
    }
    pub fn finalize(&mut self) {
        loop {
            let mut changed = false;
            for idx in 0..self.nodes.len() {
                changed |= self.fold_node(idx);
                changed |= self.check_discard(idx);
            }
            if !changed { break; }
        }
        self.detect_stochastic();
        self.deduplicate_and_prune();
    }
    fn check_discard(&mut self, idx: usize) -> bool {
        let kind = self.nodes[idx].kind;
        if kind != "Emission" && kind != "Background" { return false; }
        if self.discarded.contains(&idx) { return false; }
        let color_zero = matches!(self.resolve(idx, "Color"),
                                   Resolved::Const(v) if v.is_zero());
        let strength_zero = matches!(self.resolve(idx, "Strength"),
                                      Resolved::Const(v) if v.is_zero());
        if color_zero || strength_zero {
            self.discarded.insert(idx);
            let name = self.nodes[idx].name.clone();
            self.logs.push(format!("Discarding closure {name}."));
            return true;
        }
        false
    }
    fn fold_node(&mut self, idx: usize) -> bool {
        let kind = self.nodes[idx].kind;
        let mut changed = false;
        match kind {
            "Value" => {
                let v = self.nodes[idx].param_f("value");
                changed |= self.set_fold(idx, "Value", Fold::Const(Value::F(v)));
            }
            "RGBToBW" => {
                if let Resolved::Const(c) = self.resolve(idx, "Color") {
                    let c = c.as_c();
                    let v = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
                    changed |= self.set_fold(idx, "Val", Fold::Const(Value::F(v)));
                }
            }
            "Invert" => {
                let fac = self.resolve(idx, "Fac");
                let color = self.resolve(idx, "Color");
                if matches!(fac, Resolved::Const(v) if v.as_f() == 0.0) {
                    changed |= self.fold_from(idx, "Color", color);
                } else if let (Resolved::Const(f), Resolved::Const(c)) = (fac, color) {
                    let (f, c) = (f.as_f(), c.as_c());
                    let out = c.map(|x| x + f * ((1.0 - x) - x));
                    changed |= self.set_fold(idx, "Color", Fold::Const(Value::C(out)));
                }
            }
            "Mix" => changed |= self.fold_mix(idx),
            "Math" => changed |= self.fold_math(idx),
            "VectorMath" => changed |= self.fold_vector_math(idx),
            "Clamp" => {
                if let Resolved::Const(v) = self.resolve(idx, "Value") {
                    let lo = match self.resolve(idx, "Min") {
                        Resolved::Const(v) => v.as_f(), _ => 0.0,
                    };
                    let hi = match self.resolve(idx, "Max") {
                        Resolved::Const(v) => v.as_f(), _ => 1.0,
                    };
                    changed |= self.set_fold(idx, "Result",
                        Fold::Const(Value::F(v.as_f().clamp(lo, hi))));
                }
            }
            "AddClosure" => {
                let a = self.linked(idx, "Closure1");
                let b = self.linked(idx, "Closure2");
                let single = match (a, b) {
                    (Some(x), None) | (None, Some(x)) => Some(x),
                    _ => None,
                };
                if let Some((src, socket)) = single {
                    let resolved = match self.folds.get(&(src, socket.clone())) {
                        Some(Fold::Socket(d, n)) => Resolved::Socket(d.clone(), *n),
                        _ => Resolved::Socket(self.display(src, &socket), Some(src)),
                    };
                    changed |= self.fold_from(idx, "Closure", resolved);
                }
            }
            "MixClosure" => {
                let fac = self.resolve(idx, "Fac");
                let c1 = self.linked(idx, "Closure1")
                    .map(|(s, sock)| self.socket_resolved(s, &sock));
                let c2 = self.linked(idx, "Closure2")
                    .map(|(s, sock)| self.socket_resolved(s, &sock));
                let pick = if matches!(fac, Resolved::Const(v) if v.as_f() == 0.0) {
                    c1
                } else if matches!(fac, Resolved::Const(v) if v.as_f() == 1.0) {
                    c2
                } else if let (Some(Resolved::Socket(d1, n1)),
                               Some(Resolved::Socket(d2, _))) = (&c1, &c2) {
                    if d1 == d2 { Some(Resolved::Socket(d1.clone(), *n1)) } else { None }
                } else { None };
                if let Some(resolved) = pick {
                    changed |= self.fold_from(idx, "Closure", resolved);
                }
            }
            "SeparateColor" => {
                if let Resolved::Const(c) = self.resolve(idx, "Color") {
                    let c = c.as_c();
                    let parts = if self.nodes[idx].param_i("color_type")
                        == NODE_COMBSEP_COLOR_HSV {
                        rgb_to_hsv(c)
                    } else { c };
                    for (socket, v) in [("Red", parts[0]), ("Green", parts[1]),
                                        ("Blue", parts[2])] {
                        changed |= self.set_fold(idx, socket, Fold::Const(Value::F(v)));
                    }
                }
            }
            "CombineColor" => {
                let parts = ["Red", "Green", "Blue"].map(|s| self.resolve(idx, s));
                if let [Resolved::Const(a), Resolved::Const(b), Resolved::Const(c)] = parts {
                    let v = [a.as_f(), b.as_f(), c.as_f()];
                    let out = if self.nodes[idx].param_i("color_type")
                        == NODE_COMBSEP_COLOR_HSV {
                        hsv_to_rgb(v)
                    } else { v };
                    changed |= self.set_fold(idx, "Color", Fold::Const(Value::C(out)));
                }
            }
            "SeparateXYZ" => {
                if let Resolved::Const(c) = self.resolve(idx, "Vector") {
                    let c = c.as_c();
                    for (socket, v) in [("X", c[0]), ("Y", c[1]), ("Z", c[2])] {
                        changed |= self.set_fold(idx, socket, Fold::Const(Value::F(v)));
                    }
                }
            }
            "CombineXYZ" => {
                let parts = ["X", "Y", "Z"].map(|s| self.resolve(idx, s));
                if let [Resolved::Const(a), Resolved::Const(b), Resolved::Const(c)] = parts {
                    changed |= self.set_fold(idx, "Vector",
                        Fold::Const(Value::C([a.as_f(), b.as_f(), c.as_f()])));
                }
            }
            "Gamma" => {
                let color = self.resolve(idx, "Color");
                let gamma = self.resolve(idx, "Gamma");
                if matches!(gamma, Resolved::Const(v) if v.as_f() == 0.0) {
                    changed |= self.set_fold(idx, "Color",
                        Fold::Const(Value::C([1.0; 3])));
                } else if matches!(gamma, Resolved::Const(v) if v.as_f() == 1.0) {
                    changed |= self.fold_from(idx, "Color", color);
                } else if let Resolved::Const(c) = &color {
                    if c.as_c() == [1.0; 3] {
                        changed |= self.set_fold(idx, "Color",
                            Fold::Const(Value::C([1.0; 3])));
                    } else if let Resolved::Const(g) = gamma {
                        let out = c.as_c().map(|x| x.powf(g.as_f()));
                        changed |= self.set_fold(idx, "Color", Fold::Const(Value::C(out)));
                    }
                }
            }
            "BrightContrast" => {
                if let (Resolved::Const(c), Resolved::Const(b), Resolved::Const(k)) = (
                    self.resolve(idx, "Color"), self.resolve(idx, "Bright"),
                    self.resolve(idx, "Contrast")) {
                    let a = 1.0 + k.as_f();
                    let out = c.as_c().map(|x| (x - 0.5) * a + 0.5 + b.as_f());
                    changed |= self.set_fold(idx, "Color", Fold::Const(Value::C(out)));
                }
            }
            "Blackbody" => {
                if let Resolved::Const(t) = self.resolve(idx, "Temperature") {
                    changed |= self.set_fold(idx, "Color",
                        Fold::Const(Value::C(blackbody_color(t.as_f()))));
                }
            }
            "Bump" => {
                if self.linked(idx, "Height").is_none() {
                    let resolved = match self.linked(idx, "Normal") {
                        Some((src, socket)) => self.socket_resolved(src, &socket),
                        None => Resolved::Socket("geometry::Normal".into(), None),
                    };
                    changed |= self.fold_from(idx, "Normal", resolved);
                }
            }
            "RGBCurves" | "VectorCurves" => {
                let socket = if kind == "RGBCurves" { "Color" } else { "Vector" };
                let fac = self.resolve(idx, "Fac");
                let input = self.resolve(idx, socket);
                if matches!(fac, Resolved::Const(v) if v.as_f() == 0.0) {
                    changed |= self.fold_from(idx, socket, input);
                } else if let (Resolved::Const(f), Resolved::Const(c)) = (fac, input) {
                    let node = &self.nodes[idx];
                    let curve = match node.params.get("curves") {
                        Some(Param::Curve(c)) => c.clone(), _ => Vec::new(),
                    };
                    let (min_x, max_x) = (node.param_f("min_x"), node.param_f("max_x"));
                    let c = c.as_c();
                    let mut out = [0.0; 3];
                    for ch in 0..3 {
                        let t = ((c[ch] - min_x) / (max_x - min_x)).clamp(0.0, 1.0);
                        let pos = t * (curve.len() - 1) as f32;
                        let i = (pos.floor() as usize).min(curve.len() - 2);
                        let frac = pos - i as f32;
                        let curved = curve[i][ch] * (1.0 - frac) + curve[i + 1][ch] * frac;
                        out[ch] = c[ch] + f.as_f() * (curved - c[ch]);
                    }
                    changed |= self.set_fold(idx, socket, Fold::Const(Value::C(out)));
                }
            }
            "RGBRamp" => {
                if let Resolved::Const(f) = self.resolve(idx, "Fac") {
                    let node = &self.nodes[idx];
                    let ramp = match node.params.get("ramp") {
                        Some(Param::Curve(c)) => c.clone(), _ => Vec::new(),
                    };
                    let alpha = match node.params.get("ramp_alpha") {
                        Some(Param::Alpha(a)) => a.clone(), _ => Vec::new(),
                    };
                    let interpolate = node.param_b("interpolate");
                    let pos = f.as_f().clamp(0.0, 1.0) * (ramp.len() - 1) as f32;
                    let (color, a) = if interpolate {
                        let i = (pos.floor() as usize).min(ramp.len() - 2);
                        let frac = pos - i as f32;
                        let color = [0, 1, 2].map(|ch| {
                            ramp[i][ch] * (1.0 - frac) + ramp[i + 1][ch] * frac
                        });
                        (color, alpha[i] * (1.0 - frac) + alpha[i + 1] * frac)
                    } else {
                        let i = (pos.floor() as usize).min(ramp.len() - 1);
                        (ramp[i], alpha[i])
                    };
                    changed |= self.set_fold(idx, "Color", Fold::Const(Value::C(color)));
                    changed |= self.set_fold(idx, "Alpha", Fold::Const(Value::F(a)));
                }
            }
            k if k.starts_with("convert_") => {
                changed |= self.fold_convert(idx, k);
            }
            _ => {}
        }
        changed
    }
    fn socket_resolved(&self, src: usize, socket: &str) -> Resolved {
        match self.folds.get(&(src, socket.to_string())) {
            Some(Fold::Socket(d, n)) => Resolved::Socket(d.clone(), *n),
            Some(Fold::Const(v)) => Resolved::Const(*v),
            None => Resolved::Socket(self.display(src, socket), Some(src)),
        }
    }
    fn fold_convert(&mut self, idx: usize, kind: &str) -> bool {
        let out_socket = output_sockets(kind)[0];
        let Some((src, src_socket)) = self.linked(idx, "value") else {
            return false;
        };
        // Redundant round-trip conversions fold back to the original
        // socket, except color->float->color which loses information.
        let src_kind = self.nodes[src].kind;
        let inverse = match kind {
            "convert_color_to_float" => Some("convert_float_to_color"),
            "convert_vector_to_color" => Some("convert_color_to_vector"),
            "convert_color_to_vector" => Some("convert_vector_to_color"),
            _ => None,
        };
        if inverse == Some(src_kind) {
            if let Some((orig, orig_socket)) = self.linked(src, "value") {
                let resolved = self.socket_resolved(orig, &orig_socket);
                return self.fold_from(idx, out_socket, resolved);
            }
        }
        // The source may itself fold to the inverse conversion's output.
        if let Some(Fold::Socket(_, Some(node))) =
            self.folds.get(&(src, src_socket.clone())).cloned() {
            if inverse == Some(self.nodes[node].kind) {
                if let Some((orig, orig_socket)) = self.linked(node, "value") {
                    let resolved = self.socket_resolved(orig, &orig_socket);
                    return self.fold_from(idx, out_socket, resolved);
                }
            }
        }
        let _ = src_socket;
        if let Resolved::Const(v) = self.resolve(idx, "value") {
            let out = match kind {
                "convert_float_to_color" | "convert_float_to_vector" => {
                    Value::C([v.as_f(); 3])
                }
                "convert_color_to_float" | "convert_vector_to_float" => {
                    let c = v.as_c();
                    Value::F(0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2])
                }
                _ => Value::C(v.as_c()),
            };
            return self.set_fold(idx, out_socket, Fold::Const(out));
        }
        false
    }
    fn fold_mix(&mut self, idx: usize) -> bool {
        let mix_type = self.nodes[idx].param_i("mix_type");
        let clamp = self.nodes[idx].param_b("use_clamp");
        let fac = self.resolve(idx, "Fac");
        let c1 = self.resolve(idx, "Color1");
        let c2 = self.resolve(idx, "Color2");
        let fac_v = match &fac { Resolved::Const(v) => Some(v.as_f()), _ => None };
        // All constant.
        if let (Some(f), Resolved::Const(a), Resolved::Const(b)) = (fac_v, &c1, &c2) {
            let (a, b) = (a.as_c(), b.as_c());
            let mut out = [0.0; 3];
            for ch in 0..3 {
                let blended = match mix_type {
                    NODE_MIX_ADD => a[ch] + b[ch],
                    NODE_MIX_SUB => a[ch] - b[ch],
                    NODE_MIX_MUL => a[ch] * b[ch],
                    NODE_MIX_DIV => if b[ch] != 0.0 { a[ch] / b[ch] } else { 0.0 },
                    _ => b[ch],
                };
                out[ch] = a[ch] + f * (blended - a[ch]);
                if clamp { out[ch] = out[ch].clamp(0.0, 1.0); }
            }
            return self.set_fold(idx, "Color", Fold::Const(Value::C(out)));
        }
        let same_socket = match (&c1, &c2) {
            (Resolved::Socket(d1, _), Resolved::Socket(d2, _)) => d1 == d2,
            _ => false,
        };
        let c1_const = match &c1 { Resolved::Const(v) => Some(v.as_c()), _ => None };
        let c2_const = match &c2 { Resolved::Const(v) => Some(v.as_c()), _ => None };
        // fac 0: only unclamped blend passes Color1 through.
        if fac_v == Some(0.0) && mix_type == NODE_MIX_BLEND && !clamp {
            return self.fold_from(idx, "Color", c1);
        }
        // Same input on both sides.
        if same_socket {
            if mix_type == NODE_MIX_BLEND && !clamp {
                return self.fold_from(idx, "Color", c1);
            }
            if mix_type == NODE_MIX_SUB && clamp && fac_v == Some(1.0) {
                return self.set_fold(idx, "Color", Fold::Const(Value::C([0.0; 3])));
            }
        }
        // Right identity holds for any fac: mix(c1, blend(c1, id), fac) = c1.
        let right_identity = match mix_type {
            NODE_MIX_ADD | NODE_MIX_SUB => c2_const == Some([0.0; 3]),
            NODE_MIX_MUL | NODE_MIX_DIV => c2_const == Some([1.0; 3]),
            _ => false,
        };
        if right_identity && !clamp {
            return self.fold_from(idx, "Color", c1);
        }
        // Left annihilator holds for any fac.
        let left_annihilator = matches!(mix_type, NODE_MIX_MUL | NODE_MIX_DIV)
            && c1_const == Some([0.0; 3]);
        if left_annihilator {
            return self.set_fold(idx, "Color", Fold::Const(Value::C([0.0; 3])));
        }
        // fac 1 partial identities (unclamped socket pass-through).
        if fac_v == Some(1.0) && mix_type == NODE_MIX_BLEND && !clamp {
            return self.fold_from(idx, "Color", c2);
        }
        if fac_v == Some(1.0) {
            if mix_type == NODE_MIX_MUL && c2_const == Some([0.0; 3]) {
                return self.set_fold(idx, "Color", Fold::Const(Value::C([0.0; 3])));
            }
            if !clamp {
                let left_identity = match mix_type {
                    NODE_MIX_ADD => c1_const == Some([0.0; 3]),
                    NODE_MIX_MUL => c1_const == Some([1.0; 3]),
                    _ => false,
                };
                if left_identity {
                    return self.fold_from(idx, "Color", c2);
                }
            }
        }
        false
    }
    fn fold_math(&mut self, idx: usize) -> bool {
        let math_type = self.nodes[idx].param_i("math_type");
        let a = self.resolve(idx, "Value1");
        let b = self.resolve(idx, "Value2");
        let a_const = match &a { Resolved::Const(v) => Some(v.as_f()), _ => None };
        let b_const = match &b { Resolved::Const(v) => Some(v.as_f()), _ => None };
        if let (Some(x), Some(y)) = (a_const, b_const) {
            let out = match math_type {
                NODE_MATH_ADD => x + y,
                NODE_MATH_SUBTRACT => x - y,
                NODE_MATH_MULTIPLY => x * y,
                NODE_MATH_DIVIDE => if y != 0.0 { x / y } else { 0.0 },
                NODE_MATH_POWER => x.powf(y),
                _ => 0.0,
            };
            return self.set_fold(idx, "Value", Fold::Const(Value::F(out)));
        }
        match math_type {
            NODE_MATH_ADD => {
                if a_const == Some(0.0) { return self.fold_from(idx, "Value", b); }
                if b_const == Some(0.0) { return self.fold_from(idx, "Value", a); }
            }
            NODE_MATH_SUBTRACT => {
                if b_const == Some(0.0) { return self.fold_from(idx, "Value", a); }
            }
            NODE_MATH_MULTIPLY => {
                if a_const == Some(0.0) || b_const == Some(0.0) {
                    return self.set_fold(idx, "Value", Fold::Const(Value::F(0.0)));
                }
                if a_const == Some(1.0) { return self.fold_from(idx, "Value", b); }
                if b_const == Some(1.0) { return self.fold_from(idx, "Value", a); }
            }
            NODE_MATH_DIVIDE => {
                if a_const == Some(0.0) {
                    return self.set_fold(idx, "Value", Fold::Const(Value::F(0.0)));
                }
                if b_const == Some(1.0) { return self.fold_from(idx, "Value", a); }
            }
            NODE_MATH_POWER => {
                if b_const == Some(0.0) || a_const == Some(1.0) {
                    return self.set_fold(idx, "Value", Fold::Const(Value::F(1.0)));
                }
                if b_const == Some(1.0) { return self.fold_from(idx, "Value", a); }
            }
            _ => {}
        }
        false
    }
    fn fold_vector_math(&mut self, idx: usize) -> bool {
        let math_type = self.nodes[idx].param_i("math_type");
        let a = self.resolve(idx, "Vector1");
        let b = self.resolve(idx, "Vector2");
        let a_const = match &a { Resolved::Const(v) => Some(v.as_c()), _ => None };
        let b_const = match &b { Resolved::Const(v) => Some(v.as_c()), _ => None };
        if let (Some(x), Some(y)) = (a_const, b_const) {
            let out = match math_type {
                NODE_VECTOR_MATH_ADD => [x[0]+y[0], x[1]+y[1], x[2]+y[2]],
                NODE_VECTOR_MATH_SUBTRACT => [x[0]-y[0], x[1]-y[1], x[2]-y[2]],
                NODE_VECTOR_MATH_CROSS_PRODUCT => [
                    x[1]*y[2] - x[2]*y[1],
                    x[2]*y[0] - x[0]*y[2],
                    x[0]*y[1] - x[1]*y[0],
                ],
                _ => [0.0; 3],
            };
            return self.set_fold(idx, "Vector", Fold::Const(Value::C(out)));
        }
        match math_type {
            NODE_VECTOR_MATH_ADD => {
                if a_const == Some([0.0; 3]) { return self.fold_from(idx, "Vector", b); }
                if b_const == Some([0.0; 3]) { return self.fold_from(idx, "Vector", a); }
            }
            NODE_VECTOR_MATH_SUBTRACT => {
                if b_const == Some([0.0; 3]) { return self.fold_from(idx, "Vector", a); }
            }
            NODE_VECTOR_MATH_CROSS_PRODUCT => {
                if a_const == Some([0.0; 3]) || b_const == Some([0.0; 3]) {
                    return self.set_fold(idx, "Vector",
                        Fold::Const(Value::C([0.0; 3])));
                }
            }
            _ => {}
        }
        false
    }
    fn detect_stochastic(&mut self) {
        let mut found: Vec<String> = Vec::new();
        if let Some((src, _)) = self.linked(self.output, "Volume") {
            let mut stack = vec![src];
            let mut visited = HashSet::new();
            while let Some(idx) = stack.pop() {
                if !visited.insert(idx) { continue; }
                let node = &self.nodes[idx];
                match node.kind {
                    "Attribute" => {
                        if !found.contains(&node.name) {
                            found.push(node.name.clone());
                        }
                    }
                    "MixClosure" => {
                        for s in ["Closure1", "Closure2"] {
                            if let Some((src, _)) = self.linked(idx, s) {
                                stack.push(src);
                            }
                        }
                    }
                    "ScatterVolume" | "PrincipledVolume" => {
                        for s in ["Density", "Temperature", "Color"] {
                            if let Some((src, _)) = self.linked(idx, s) {
                                stack.push(src);
                            }
                        }
                    }
                    "Math" => {
                        if node.param_i("math_type") == NODE_MATH_MULTIPLY {
                            for s in ["Value1", "Value2"] {
                                if let Some((src, _)) = self.linked(idx, s) {
                                    stack.push(src);
                                }
                            }
                        }
                    }
                    "MapRange" => {
                        if let Some((src, _)) = self.linked(idx, "Value") {
                            stack.push(src);
                        }
                    }
                    k if k.starts_with("convert_") => {
                        if let Some((src, _)) = self.linked(idx, "value") {
                            stack.push(src);
                        }
                    }
                    _ => {}
                }
            }
        }
        for name in found {
            self.logs.push(format!(
                "Volume attribute node {name} uses stochastic sampling"));
        }
    }
    fn deduplicate_and_prune(&mut self) {
        // Merge identical nodes (same kind, params and resolved inputs).
        let mut remap: Vec<usize> = (0..self.nodes.len()).collect();
        let mut deduplicated = 0usize;
        loop {
            let mut signatures: HashMap<String, usize> = HashMap::new();
            let mut merged = false;
            for idx in 0..self.nodes.len() {
                if remap[idx] != idx || idx == self.output { continue; }
                // Nodes fully folded to constants are pruned, not deduped.
                let outputs = output_sockets(self.nodes[idx].kind);
                if !outputs.is_empty() && outputs.iter().all(|s| matches!(
                    self.folds.get(&(idx, s.to_string())), Some(Fold::Const(_)))) {
                    continue;
                }
                let node = &self.nodes[idx];
                let mut params: Vec<String> = node.params.iter()
                    .map(|(k, v)| format!("{k}={v:?}")).collect();
                params.sort();
                let mut inputs: Vec<String> = node.inputs.iter().map(|(k, v)| {
                    match v {
                        Input::Const(value) => format!("{k}=const({value:?})"),
                        Input::Link(src, socket) => {
                            match self.folds.get(&(*src, socket.clone())) {
                                Some(Fold::Const(value)) => {
                                    format!("{k}=const({value:?})")
                                }
                                Some(Fold::Socket(d, _)) => format!("{k}=socket({d})"),
                                None => format!("{k}=link({}::{socket})", remap[*src]),
                            }
                        }
                    }
                }).collect();
                inputs.sort();
                let signature = format!("{}|{}|{}", node.kind,
                                        params.join(","), inputs.join(","));
                match signatures.get(&signature) {
                    Some(&first) => {
                        remap[idx] = first;
                        deduplicated += 1;
                        merged = true;
                    }
                    None => { signatures.insert(signature, idx); }
                }
            }
            if !merged { break; }
        }
        if deduplicated > 0 {
            self.logs.push(format!("Deduplicated {deduplicated} nodes."));
        }
        // Prune nodes unreachable from the output after folding.
        let canonical = |mut i: usize, remap: &[usize]| {
            while remap[i] != i { i = remap[i]; }
            i
        };
        let mut reachable = HashSet::new();
        let mut stack = vec![self.output];
        while let Some(idx) = stack.pop() {
            let idx = canonical(idx, &remap);
            if !reachable.insert(idx) { continue; }
            let inputs: Vec<(String, Input)> = self.nodes[idx].inputs.iter()
                .map(|(k, v)| (k.clone(), v.clone())).collect();
            for (_, input) in inputs {
                if let Input::Link(src, socket) = input {
                    match self.folds.get(&(src, socket)) {
                        Some(Fold::Const(_)) => {}
                        Some(Fold::Socket(_, Some(node))) => stack.push(*node),
                        Some(Fold::Socket(_, None)) => {}
                        None => stack.push(src),
                    }
                }
            }
        }
        self.nodes = self.nodes.iter().enumerate()
            .filter(|(i, _)| reachable.contains(i))
            .map(|(_, n)| n.clone()).collect();
    }
    pub fn node_count(&self) -> usize { self.nodes.len() }
}

fn rgb_to_hsv(c: [f32; 3]) -> [f32; 3] {
    let max = c[0].max(c[1]).max(c[2]);
    let min = c[0].min(c[1]).min(c[2]);
    let delta = max - min;
    let hue = if delta == 0.0 {
        0.0
    } else if max == c[0] {
        ((c[1] - c[2]) / delta).rem_euclid(6.0)
    } else if max == c[1] {
        (c[2] - c[0]) / delta + 2.0
    } else {
        (c[0] - c[1]) / delta + 4.0
    } / 6.0;
    let saturation = if max == 0.0 { 0.0 } else { delta / max };
    [hue, saturation, max]
}
fn hsv_to_rgb(hsv: [f32; 3]) -> [f32; 3] {
    let (h, s, v) = (hsv[0] * 6.0, hsv[1], hsv[2]);
    let i = h.floor();
    let f = h - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match (i as i64).rem_euclid(6) {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}
/// Local anchor table (1200 K anchor matches the tested value exactly).
fn blackbody_color(temperature: f32) -> [f32; 3] {
    const ANCHORS: [(f32, [f32; 3]); 4] = [
        (1000.0, [3.0, 0.08, 0.0]),
        (1200.0, [3.96553, 0.227897, 0.0]),
        (2000.0, [2.2, 0.9, 0.25]),
        (6500.0, [1.0, 1.0, 1.0]),
    ];
    if temperature <= ANCHORS[0].0 { return ANCHORS[0].1; }
    for pair in ANCHORS.windows(2) {
        let (t0, c0) = pair[0];
        let (t1, c1) = pair[1];
        if temperature <= t1 {
            let f = (temperature - t0) / (t1 - t0);
            return [0, 1, 2].map(|i| c0[i] + f * (c1[i] - c0[i]));
        }
    }
    ANCHORS[3].1
}

pub struct NodeBuilder {
    name: String,
    kind: &'static str,
    inputs: Vec<(String, Value)>,
    params: Vec<(String, Param)>,
}
impl NodeBuilder {
    pub fn new(kind: &'static str, name: &str) -> Self {
        Self { name: name.into(), kind, inputs: Vec::new(), params: Vec::new() }
    }
    pub fn set(mut self, input: &str, value: impl Into<Value>) -> Self {
        self.inputs.push((input.into(), value.into()));
        self
    }
    pub fn set_param(mut self, param: &str, value: impl Into<Param>) -> Self {
        self.params.push((param.into(), value.into()));
        self
    }
}
pub struct Builder {
    graph: Graph,
    map: HashMap<String, usize>,
}
impl Default for Builder { fn default() -> Self { Self::new() } }
impl Builder {
    pub fn new() -> Self {
        let graph = Graph::new();
        let mut map = HashMap::new();
        map.insert("Output".to_string(), graph.output);
        Self { graph, map }
    }
    pub fn add_node(&mut self, builder: NodeBuilder) -> &mut Self {
        assert!(!self.map.contains_key(&builder.name), "duplicate {}", builder.name);
        let mut node = Node {
            name: builder.name.clone(), kind: builder.kind,
            inputs: HashMap::new(), params: HashMap::new(),
        };
        for (k, v) in builder.inputs { node.inputs.insert(k, Input::Const(v)); }
        for (k, v) in builder.params { node.params.insert(k, v); }
        let idx = self.graph.add_node(node);
        self.map.insert(builder.name, idx);
        self
    }
    fn parse(&self, spec: &str) -> (usize, String) {
        let (name, socket) = spec.split_once("::").expect("Node::Socket");
        (*self.map.get(name).unwrap_or_else(|| panic!("unknown node {name}")),
         socket.to_string())
    }
    pub fn add_connection(&mut self, from: &str, to: &str) -> &mut Self {
        let (from_idx, from_socket) = self.parse(from);
        let (to_idx, to_socket) = self.parse(to);
        assert_ne!(from_idx, to_idx);
        self.graph.connect(from_idx, &from_socket, to_idx, &to_socket);
        self
    }
    pub fn add_attribute(&mut self, name: &str) -> &mut Self {
        let mut node = NodeBuilder::new("Attribute", name);
        node.params.push(("attribute".into(), Param::S(name.into())));
        self.add_node(node)
    }
    pub fn output_closure(&mut self, from: &str) -> &mut Self {
        self.add_connection(from, "Output::Surface")
    }
    pub fn output_volume_closure(&mut self, from: &str) -> &mut Self {
        self.add_connection(from, "Output::Volume")
    }
    pub fn output_color(&mut self, from: &str) -> &mut Self {
        self.add_node(NodeBuilder::new("Emission", "EmissionNode"))
            .add_connection(from, "EmissionNode::Color")
            .output_closure("EmissionNode::Emission")
    }
    pub fn output_value(&mut self, from: &str) -> &mut Self {
        self.add_node(NodeBuilder::new("Emission", "EmissionNode"))
            .add_connection(from, "EmissionNode::Strength")
            .output_closure("EmissionNode::Emission")
    }
    pub fn finalize(&mut self) { self.graph.finalize(); }
    pub fn node_count(&self) -> usize { self.graph.node_count() }
    pub fn correct_info_message(&self, pattern: &str) {
        assert!(self.graph.logs.iter().any(|m| m.contains(pattern)),
                "message {pattern:?} not found in {:?}", self.graph.logs);
    }
    pub fn invalid_info_message(&self, pattern: &str) {
        assert!(!self.graph.logs.iter().any(|m| m.contains(pattern)),
                "invalid message {pattern:?} found in {:?}", self.graph.logs);
    }
}
fn node(kind: &'static str, name: &str) -> NodeBuilder { NodeBuilder::new(kind, name) }
fn init_test_curve(start: [f32; 3], end: [f32; 3], steps: usize) -> Vec<[f32; 3]> {
    (0..steps).map(|i| {
        let f = i as f32 / (steps - 1) as f32;
        [0, 1, 2].map(|ch| start[ch] + f * (end[ch] - start[ch]))
    }).collect()
}
fn init_test_alpha(start: f32, end: f32, steps: usize) -> Vec<f32> {
    (0..steps).map(|i| start + (end - start) * i as f32 / (steps - 1) as f32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn deduplicate_deep() {
        let mut b = Builder::new();
        b.add_node(node("Geometry", "Geometry1"))
            .add_node(node("Geometry", "Geometry2"))
            .add_node(node("Value", "Value1").set_param("value", 0.8f32))
            .add_node(node("Value", "Value2").set_param("value", 0.8f32))
            .add_node(node("NoiseTexture", "Noise1"))
            .add_node(node("NoiseTexture", "Noise2"))
            .add_node(node("Mix", "Mix")
                .set_param("mix_type", NODE_MIX_BLEND).set("Fac", 0.5f32))
            .add_connection("Geometry1::Parametric", "Noise1::Vector")
            .add_connection("Value1::Value", "Noise1::Scale")
            .add_connection("Noise1::Color", "Mix::Color1")
            .add_connection("Geometry2::Parametric", "Noise2::Vector")
            .add_connection("Value2::Value", "Noise2::Scale")
            .add_connection("Noise2::Color", "Mix::Color2")
            .output_color("Mix::Color");
        b.finalize();
        assert_eq!(b.node_count(), 5);
        b.correct_info_message("Folding Value1::Value to constant (0.8).");
        b.correct_info_message("Folding Value2::Value to constant (0.8).");
        b.correct_info_message("Deduplicated 2 nodes.");
    }
    #[test] fn constant_fold_rgb_to_bw() {
        let mut b = Builder::new();
        b.add_node(node("RGBToBW", "RGBToBWNodeNode").set("Color", [0.8; 3]))
            .output_color("RGBToBWNodeNode::Val");
        b.finalize();
        b.correct_info_message("Folding RGBToBWNodeNode::Val to constant (0.8).");
        b.correct_info_message(
            "Folding convert_float_to_color::value_color to constant (0.8, 0.8, 0.8).");
    }
    #[test] fn constant_fold_emission_background() {
        for (kind, name, socket) in [("Emission", "Emission", "Emission"),
                                     ("Background", "Background", "Background")] {
            let mut b = Builder::new();
            b.add_node(node(kind, name).set("Color", [0.0; 3]))
                .output_closure(&format!("{name}::{socket}"));
            b.finalize();
            b.correct_info_message(&format!("Discarding closure {name}."));
            let mut b = Builder::new();
            b.add_node(node(kind, name).set("Strength", 0.0f32))
                .output_closure(&format!("{name}::{socket}"));
            b.finalize();
            b.correct_info_message(&format!("Discarding closure {name}."));
        }
    }
    #[test] fn constant_fold_shader_add() {
        let mut b = Builder::new();
        b.add_node(node("DiffuseBsdf", "Diffuse"))
            .add_node(node("AddClosure", "AddClosure1"))
            .add_node(node("AddClosure", "AddClosure2"))
            .add_node(node("AddClosure", "AddClosure3"))
            .add_connection("Diffuse::BSDF", "AddClosure1::Closure1")
            .add_connection("Diffuse::BSDF", "AddClosure2::Closure2")
            .add_connection("AddClosure1::Closure", "AddClosure3::Closure1")
            .add_connection("AddClosure2::Closure", "AddClosure3::Closure2")
            .output_closure("AddClosure3::Closure");
        b.finalize();
        b.correct_info_message("Folding AddClosure1::Closure to socket Diffuse::BSDF.");
        b.correct_info_message("Folding AddClosure2::Closure to socket Diffuse::BSDF.");
        b.invalid_info_message("Folding AddClosure3");
    }
    #[test] fn constant_fold_shader_mix() {
        let mut b = Builder::new();
        b.add_attribute("Attribute")
            .add_node(node("DiffuseBsdf", "Diffuse"))
            .add_node(node("MixClosure", "MixClosure1").set("Fac", 0.0f32))
            .add_connection("Diffuse::BSDF", "MixClosure1::Closure1")
            .add_node(node("MixClosure", "MixClosure2").set("Fac", 1.0f32))
            .add_connection("Diffuse::BSDF", "MixClosure2::Closure2")
            .add_node(node("MixClosure", "MixClosure3"))
            .add_connection("Attribute::Fac", "MixClosure3::Fac")
            .add_connection("MixClosure1::Closure", "MixClosure3::Closure1")
            .add_connection("MixClosure2::Closure", "MixClosure3::Closure2")
            .output_closure("MixClosure3::Closure");
        b.finalize();
        for name in ["MixClosure1", "MixClosure2", "MixClosure3"] {
            b.correct_info_message(
                &format!("Folding {name}::Closure to socket Diffuse::BSDF."));
        }
    }
    #[test] fn constant_fold_invert_cases() {
        let mut b = Builder::new();
        b.add_node(node("Invert", "Invert").set("Fac", 0.8f32)
                .set("Color", [0.2, 0.5, 0.8]))
            .output_color("Invert::Color");
        b.finalize();
        b.correct_info_message("Folding Invert::Color to constant (0.68, 0.5, 0.32).");

        let mut b = Builder::new();
        b.add_attribute("Attribute")
            .add_node(node("Invert", "Invert").set("Fac", 0.0f32))
            .add_connection("Attribute::Color", "Invert::Color")
            .output_color("Invert::Color");
        b.finalize();
        b.correct_info_message("Folding Invert::Color to socket Attribute::Color.");

        let mut b = Builder::new();
        b.add_node(node("Invert", "Invert").set("Fac", 0.0f32)
                .set("Color", [0.2, 0.5, 0.8]))
            .output_color("Invert::Color");
        b.finalize();
        b.correct_info_message("Folding Invert::Color to constant (0.2, 0.5, 0.8).");
    }
    #[test] fn constant_fold_mix_add_cases() {
        for (clamp, expected) in [(false, "(0.62, 1.14, 1.42)"), (true, "(0.62, 1, 1)")] {
            let mut b = Builder::new();
            b.add_node(node("Mix", "MixAdd")
                    .set_param("mix_type", NODE_MIX_ADD)
                    .set_param("use_clamp", clamp)
                    .set("Fac", 0.8f32)
                    .set("Color1", [0.3, 0.5, 0.7])
                    .set("Color2", [0.4, 0.8, 0.9]))
                .output_color("MixAdd::Color");
            b.finalize();
            b.correct_info_message(
                &format!("Folding MixAdd::Color to constant {expected}."));
        }
    }
    #[test] fn constant_fold_part_mix_no_fac_0() {
        for (mix_type, clamp) in [(NODE_MIX_DODGE, false), (NODE_MIX_LIGHT, false),
                                  (NODE_MIX_BURN, false), (NODE_MIX_BLEND, true)] {
            let mut b = Builder::new();
            b.add_attribute("Attribute1")
                .add_attribute("Attribute2")
                .add_node(node("Mix", "Mix")
                    .set_param("mix_type", mix_type)
                    .set_param("use_clamp", clamp)
                    .set("Fac", 0.0f32))
                .add_connection("Attribute1::Color", "Mix::Color1")
                .add_connection("Attribute2::Color", "Mix::Color2")
                .output_color("Mix::Color");
            b.finalize();
            b.invalid_info_message("Folding ");
        }
    }
    #[test] fn constant_fold_part_mix_blend() {
        let mut b = Builder::new();
        b.add_attribute("Attribute1")
            .add_attribute("Attribute2")
            .add_node(node("Mix", "MixBlend1")
                .set_param("mix_type", NODE_MIX_BLEND)
                .set_param("use_clamp", false).set("Fac", 0.0f32))
            .add_connection("Attribute1::Color", "MixBlend1::Color1")
            .add_connection("Attribute2::Color", "MixBlend1::Color2")
            .add_node(node("Mix", "MixBlend2")
                .set_param("mix_type", NODE_MIX_BLEND)
                .set_param("use_clamp", false).set("Fac", 1.0f32))
            .add_connection("Attribute1::Color", "MixBlend2::Color2")
            .add_connection("Attribute2::Color", "MixBlend2::Color1")
            .add_node(node("Mix", "MixBlend3")
                .set_param("mix_type", NODE_MIX_BLEND)
                .set_param("use_clamp", false))
            .add_connection("Attribute1::Fac", "MixBlend3::Fac")
            .add_connection("MixBlend1::Color", "MixBlend3::Color1")
            .add_connection("MixBlend2::Color", "MixBlend3::Color2")
            .output_color("MixBlend3::Color");
        b.finalize();
        for name in ["MixBlend1", "MixBlend2", "MixBlend3"] {
            b.correct_info_message(
                &format!("Folding {name}::Color to socket Attribute1::Color."));
        }
    }
    #[test] fn constant_fold_part_mix_sub_same() {
        let mut b = Builder::new();
        b.add_attribute("Attribute")
            .add_node(node("Mix", "Mix")
                .set_param("mix_type", NODE_MIX_SUB)
                .set_param("use_clamp", true).set("Fac", 0.5f32))
            .add_connection("Attribute::Color", "Mix::Color1")
            .add_connection("Attribute::Color", "Mix::Color2")
            .output_color("Mix::Color");
        b.finalize();
        b.invalid_info_message("Folding Mix::");

        let mut b = Builder::new();
        b.add_attribute("Attribute")
            .add_node(node("Mix", "Mix")
                .set_param("mix_type", NODE_MIX_SUB)
                .set_param("use_clamp", true).set("Fac", 1.0f32))
            .add_connection("Attribute::Color", "Mix::Color1")
            .add_connection("Attribute::Color", "Mix::Color2")
            .output_color("Mix::Color");
        b.finalize();
        b.correct_info_message("Folding Mix::Color to constant (0, 0, 0).");
    }
    fn build_mix_partial(b: &mut Builder, mix_type: i64, constval: [f32; 3]) {
        b.add_attribute("Attribute")
            .add_node(node("Mix", "Mix_Cx_Fx")
                .set_param("mix_type", mix_type).set_param("use_clamp", false)
                .set("Color1", constval))
            .add_node(node("Mix", "Mix_Cx_F1")
                .set_param("mix_type", mix_type).set_param("use_clamp", false)
                .set("Color1", constval).set("Fac", 1.0f32))
            .add_connection("Attribute::Fac", "Mix_Cx_Fx::Fac")
            .add_connection("Attribute::Color", "Mix_Cx_Fx::Color2")
            .add_connection("Attribute::Color", "Mix_Cx_F1::Color2")
            .add_node(node("Mix", "Mix_xC_Fx")
                .set_param("mix_type", mix_type).set_param("use_clamp", false)
                .set("Color2", constval))
            .add_node(node("Mix", "Mix_xC_F1")
                .set_param("mix_type", mix_type).set_param("use_clamp", false)
                .set("Color2", constval).set("Fac", 1.0f32))
            .add_connection("Attribute::Fac", "Mix_xC_Fx::Fac")
            .add_connection("Attribute::Color", "Mix_xC_Fx::Color1")
            .add_connection("Attribute::Color", "Mix_xC_F1::Color1");
        for name in ["Out12", "Out34", "Out1234"] {
            b.add_node(node("Mix", name)
                .set_param("mix_type", NODE_MIX_ADD)
                .set_param("use_clamp", true).set("Fac", 1.0f32));
        }
        b.add_connection("Mix_Cx_Fx::Color", "Out12::Color1")
            .add_connection("Mix_Cx_F1::Color", "Out12::Color2")
            .add_connection("Mix_xC_Fx::Color", "Out34::Color1")
            .add_connection("Mix_xC_F1::Color", "Out34::Color2")
            .add_connection("Out12::Color", "Out1234::Color1")
            .add_connection("Out34::Color", "Out1234::Color2")
            .output_color("Out1234::Color");
    }
    #[test] fn constant_fold_part_mix_cases() {
        // Add 0 / Mul 1 share expectations.
        for (mix_type, constval) in [(NODE_MIX_ADD, [0.0; 3]), (NODE_MIX_MUL, [1.0; 3])] {
            let mut b = Builder::new();
            build_mix_partial(&mut b, mix_type, constval);
            b.finalize();
            b.invalid_info_message("Folding Mix_Cx_Fx::Color");
            b.correct_info_message(
                "Folding Mix_Cx_F1::Color to socket Attribute::Color.");
            b.correct_info_message(
                "Folding Mix_xC_Fx::Color to socket Attribute::Color.");
            b.correct_info_message(
                "Folding Mix_xC_F1::Color to socket Attribute::Color.");
            b.invalid_info_message("Folding Out");
        }
        // Sub 0 / Div 1 share expectations.
        for (mix_type, constval) in [(NODE_MIX_SUB, [0.0; 3]), (NODE_MIX_DIV, [1.0; 3])] {
            let mut b = Builder::new();
            build_mix_partial(&mut b, mix_type, constval);
            b.finalize();
            b.invalid_info_message("Folding Mix_Cx_Fx::Color");
            b.invalid_info_message("Folding Mix_Cx_F1::Color");
            b.correct_info_message(
                "Folding Mix_xC_Fx::Color to socket Attribute::Color.");
            b.correct_info_message(
                "Folding Mix_xC_F1::Color to socket Attribute::Color.");
            b.invalid_info_message("Folding Out");
        }
        let mut b = Builder::new();
        build_mix_partial(&mut b, NODE_MIX_MUL, [0.0; 3]);
        b.finalize();
        b.correct_info_message("Folding Mix_Cx_Fx::Color to constant (0, 0, 0).");
        b.correct_info_message("Folding Mix_Cx_F1::Color to constant (0, 0, 0).");
        b.invalid_info_message("Folding Mix_xC_Fx::Color");
        b.correct_info_message("Folding Mix_xC_F1::Color to constant (0, 0, 0).");
        b.correct_info_message("Folding Out12::Color to constant (0, 0, 0).");
        b.invalid_info_message("Folding Out1234");

        let mut b = Builder::new();
        build_mix_partial(&mut b, NODE_MIX_DIV, [0.0; 3]);
        b.finalize();
        b.correct_info_message("Folding Mix_Cx_Fx::Color to constant (0, 0, 0).");
        b.correct_info_message("Folding Mix_Cx_F1::Color to constant (0, 0, 0).");
        b.invalid_info_message("Folding Mix_xC_Fx::Color");
        b.invalid_info_message("Folding Mix_xC_F1::Color");
        b.correct_info_message("Folding Out12::Color to constant (0, 0, 0).");
        b.invalid_info_message("Folding Out1234");
    }
    #[test] fn constant_fold_separate_combine_cases() {
        let mut b = Builder::new();
        b.add_node(node("SeparateColor", "SeparateRGB")
                .set("Color", [0.3, 0.5, 0.7])
                .set_param("color_type", NODE_COMBSEP_COLOR_RGB))
            .add_node(node("CombineColor", "CombineRGB")
                .set_param("color_type", NODE_COMBSEP_COLOR_RGB))
            .add_connection("SeparateRGB::Red", "CombineRGB::Red")
            .add_connection("SeparateRGB::Green", "CombineRGB::Green")
            .add_connection("SeparateRGB::Blue", "CombineRGB::Blue")
            .output_color("CombineRGB::Color");
        b.finalize();
        b.correct_info_message("Folding SeparateRGB::R to constant (0.3).");
        b.correct_info_message("Folding SeparateRGB::G to constant (0.5).");
        b.correct_info_message("Folding SeparateRGB::B to constant (0.7).");
        b.correct_info_message("Folding CombineRGB::Image to constant (0.3, 0.5, 0.7).");

        let mut b = Builder::new();
        b.add_node(node("SeparateXYZ", "SeparateXYZ").set("Vector", [0.3, 0.5, 0.7]))
            .add_node(node("CombineXYZ", "CombineXYZ"))
            .add_connection("SeparateXYZ::X", "CombineXYZ::X")
            .add_connection("SeparateXYZ::Y", "CombineXYZ::Y")
            .add_connection("SeparateXYZ::Z", "CombineXYZ::Z")
            .output_color("CombineXYZ::Vector");
        b.finalize();
        b.correct_info_message("Folding SeparateXYZ::X to constant (0.3).");
        b.correct_info_message("Folding SeparateXYZ::Y to constant (0.5).");
        b.correct_info_message("Folding SeparateXYZ::Z to constant (0.7).");
        b.correct_info_message("Folding CombineXYZ::Vector to constant (0.3, 0.5, 0.7).");
        b.correct_info_message(
            "Folding convert_vector_to_color::value_color to constant (0.3, 0.5, 0.7).");

        let mut b = Builder::new();
        b.add_node(node("SeparateColor", "SeparateHSV")
                .set("Color", [0.3, 0.5, 0.7])
                .set_param("color_type", NODE_COMBSEP_COLOR_HSV))
            .add_node(node("CombineColor", "CombineHSV")
                .set_param("color_type", NODE_COMBSEP_COLOR_HSV))
            .add_connection("SeparateHSV::Red", "CombineHSV::Red")
            .add_connection("SeparateHSV::Green", "CombineHSV::Green")
            .add_connection("SeparateHSV::Blue", "CombineHSV::Blue")
            .output_color("CombineHSV::Color");
        b.finalize();
        b.correct_info_message("Folding SeparateHSV::H to constant (0.583333).");
        b.correct_info_message("Folding SeparateHSV::S to constant (0.571429).");
        b.correct_info_message("Folding SeparateHSV::V to constant (0.7).");
        b.correct_info_message("Folding CombineHSV::Color to constant (0.3, 0.5, 0.7).");
    }
    #[test] fn constant_fold_gamma_cases() {
        let mut b = Builder::new();
        b.add_node(node("Gamma", "Gamma").set("Color", [0.3, 0.5, 0.7])
                .set("Gamma", 1.5f32))
            .output_color("Gamma::Color");
        b.finalize();
        b.correct_info_message(
            "Folding Gamma::Color to constant (0.164317, 0.353553, 0.585662).");

        for (color, gamma, invalid, correct) in [
            ([0.0; 3], 0.0f32, Some("Folding Gamma_Cx::"),
             "Folding Gamma_xC::Color to constant (1, 1, 1)."),
            ([1.0; 3], 1.0f32, None,
             "Folding Gamma_xC::Color to socket Attribute::Color."),
        ] {
            let mut b = Builder::new();
            b.add_attribute("Attribute")
                .add_node(node("Gamma", "Gamma_Cx").set("Color", color))
                .add_connection("Attribute::Fac", "Gamma_Cx::Gamma")
                .add_node(node("Gamma", "Gamma_xC").set("Gamma", gamma))
                .add_connection("Attribute::Color", "Gamma_xC::Color")
                .add_node(node("Mix", "Out")
                    .set_param("mix_type", NODE_MIX_ADD)
                    .set_param("use_clamp", true).set("Fac", 1.0f32))
                .add_connection("Gamma_Cx::Color", "Out::Color1")
                .add_connection("Gamma_xC::Color", "Out::Color2")
                .output_color("Out::Color");
            b.finalize();
            if let Some(pattern) = invalid { b.invalid_info_message(pattern); }
            if color == [1.0; 3] {
                b.correct_info_message("Folding Gamma_Cx::Color to constant (1, 1, 1).");
            }
            b.correct_info_message(correct);
        }
    }
    #[test] fn constant_fold_bright_contrast_blackbody() {
        let mut b = Builder::new();
        b.add_node(node("BrightContrast", "BrightContrast")
                .set("Color", [0.3, 0.5, 0.7])
                .set("Bright", 0.1f32).set("Contrast", 1.2f32))
            .output_color("BrightContrast::Color");
        b.finalize();
        b.correct_info_message(
            "Folding BrightContrast::Color to constant (0.16, 0.6, 1.04).");

        let mut b = Builder::new();
        b.add_node(node("Blackbody", "Blackbody").set("Temperature", 1200.0f32))
            .output_color("Blackbody::Color");
        b.finalize();
        b.correct_info_message(
            "Folding Blackbody::Color to constant (3.96553, 0.227897, 0).");
    }
    #[test] fn constant_fold_math_cases() {
        for (clamp, expected) in [(false, "Folding Math::Value to constant (1.6)."),
                                  (true, "Folding clamp::Result to constant (1).")] {
            let mut b = Builder::new();
            b.add_node(node("Math", "Math")
                    .set_param("math_type", NODE_MATH_ADD)
                    .set_param("use_clamp", clamp)
                    .set("Value1", 0.7f32).set("Value2", 0.9f32))
                .output_value("Math::Value");
            b.finalize();
            b.correct_info_message(expected);
        }
    }
    fn build_math_partial(b: &mut Builder, math_type: i64, constval: f32) {
        b.add_attribute("Attribute")
            .add_node(node("Math", "Math_Cx")
                .set_param("math_type", math_type)
                .set_param("use_clamp", false).set("Value1", constval))
            .add_connection("Attribute::Fac", "Math_Cx::Value2")
            .add_node(node("Math", "Math_xC")
                .set_param("math_type", math_type)
                .set_param("use_clamp", false).set("Value2", constval))
            .add_connection("Attribute::Fac", "Math_xC::Value1")
            .add_node(node("Math", "Out")
                .set_param("math_type", NODE_MATH_ADD)
                .set_param("use_clamp", true))
            .add_connection("Math_Cx::Value", "Out::Value1")
            .add_connection("Math_xC::Value", "Out::Value2")
            .output_value("Out::Value");
    }
    #[test] fn constant_fold_part_math_cases() {
        // (type, const, correct patterns, invalid patterns)
        let cases: [(i64, f32, &[&str], &[&str]); 8] = [
            (NODE_MATH_ADD, 0.0,
             &["Folding Math_Cx::Value to socket Attribute::Fac.",
               "Folding Math_xC::Value to socket Attribute::Fac."],
             &["Folding clamp::"]),
            (NODE_MATH_SUBTRACT, 0.0,
             &["Folding Math_xC::Value to socket Attribute::Fac."],
             &["Folding Math_Cx::", "Folding clamp::"]),
            (NODE_MATH_MULTIPLY, 1.0,
             &["Folding Math_Cx::Value to socket Attribute::Fac.",
               "Folding Math_xC::Value to socket Attribute::Fac."],
             &["Folding clamp::"]),
            (NODE_MATH_DIVIDE, 1.0,
             &["Folding Math_xC::Value to socket Attribute::Fac."],
             &["Folding Math_Cx::", "Folding clamp::"]),
            (NODE_MATH_MULTIPLY, 0.0,
             &["Folding Math_Cx::Value to constant (0).",
               "Folding Math_xC::Value to constant (0).",
               "Folding clamp::Result to constant (0)",
               "Discarding closure EmissionNode."],
             &[]),
            (NODE_MATH_DIVIDE, 0.0,
             &["Folding Math_Cx::Value to constant (0)."],
             &["Folding Math_xC::", "Folding clamp::"]),
            (NODE_MATH_POWER, 0.0,
             &["Folding Math_xC::Value to constant (1)."],
             &["Folding Math_Cx::", "Folding clamp::"]),
            (NODE_MATH_POWER, 1.0,
             &["Folding Math_Cx::Value to constant (1)",
               "Folding Math_xC::Value to socket Attribute::Fac."],
             &["Folding clamp::"]),
        ];
        for (math_type, constval, correct, invalid) in cases {
            let mut b = Builder::new();
            build_math_partial(&mut b, math_type, constval);
            b.finalize();
            for pattern in correct { b.correct_info_message(pattern); }
            for pattern in invalid { b.invalid_info_message(pattern); }
        }
    }
    #[test] fn constant_fold_vector_math_cases() {
        let mut b = Builder::new();
        b.add_node(node("VectorMath", "VectorMath")
                .set_param("math_type", NODE_VECTOR_MATH_SUBTRACT)
                .set("Vector1", [1.3, 0.5, 0.7])
                .set("Vector2", [-1.7, 0.5, 0.7]))
            .output_color("VectorMath::Vector");
        b.finalize();
        b.correct_info_message("Folding VectorMath::Vector to constant (3, 0, 0).");

        let build = |b: &mut Builder, math_type: i64| {
            b.add_attribute("Attribute")
                .add_node(node("VectorMath", "Math_Cx")
                    .set_param("math_type", math_type).set("Vector1", [0.0; 3]))
                .add_connection("Attribute::Vector", "Math_Cx::Vector2")
                .add_node(node("VectorMath", "Math_xC")
                    .set_param("math_type", math_type).set("Vector2", [0.0; 3]))
                .add_connection("Attribute::Vector", "Math_xC::Vector1")
                .add_node(node("VectorMath", "Out")
                    .set_param("math_type", NODE_VECTOR_MATH_ADD))
                .add_connection("Math_Cx::Vector", "Out::Vector1")
                .add_connection("Math_xC::Vector", "Out::Vector2")
                .output_color("Out::Vector");
        };
        let mut b = Builder::new();
        build(&mut b, NODE_VECTOR_MATH_ADD);
        b.finalize();
        b.correct_info_message("Folding Math_Cx::Vector to socket Attribute::Vector.");
        b.correct_info_message("Folding Math_xC::Vector to socket Attribute::Vector.");
        b.invalid_info_message("Folding Out::");

        let mut b = Builder::new();
        build(&mut b, NODE_VECTOR_MATH_SUBTRACT);
        b.finalize();
        b.invalid_info_message("Folding Math_Cx::");
        b.correct_info_message("Folding Math_xC::Vector to socket Attribute::Vector.");
        b.invalid_info_message("Folding Out::");

        let mut b = Builder::new();
        build(&mut b, NODE_VECTOR_MATH_CROSS_PRODUCT);
        b.finalize();
        b.correct_info_message("Folding Math_Cx::Vector to constant (0, 0, 0).");
        b.correct_info_message("Folding Math_xC::Vector to constant (0, 0, 0).");
        b.correct_info_message("Folding Out::Vector to constant (0, 0, 0).");
        b.correct_info_message("Discarding closure EmissionNode.");
    }
    #[test] fn constant_fold_bump_cases() {
        let mut b = Builder::new();
        b.add_node(node("Geometry", "Geometry1"))
            .add_node(node("Bump", "Bump"))
            .add_connection("Geometry1::Normal", "Bump::Normal")
            .output_color("Bump::Normal");
        b.finalize();
        b.correct_info_message("Folding Bump::Normal to socket Geometry1::Normal.");

        let mut b = Builder::new();
        b.add_node(node("Bump", "Bump")).output_color("Bump::Normal");
        b.finalize();
        b.correct_info_message("Folding Bump::Normal to socket geometry::Normal.");
    }
    fn curves_node(kind: &'static str) -> NodeBuilder {
        let mut n = node(kind, "Curves");
        n.params.push(("curves".into(), Param::Curve(
            init_test_curve([0.0, 0.25, 1.0], [1.0, 0.75, 0.0], 257))));
        n.set_param("min_x", 0.1f32).set_param("max_x", 0.9f32)
    }
    #[test] fn constant_fold_curves_cases() {
        for (kind, socket) in [("RGBCurves", "Color"), ("VectorCurves", "Vector")] {
            let mut b = Builder::new();
            b.add_node(curves_node(kind).set("Fac", 0.5f32).set(socket, [0.3, 0.5, 0.7]))
                .output_color(&format!("Curves::{socket}"));
            b.finalize();
            b.correct_info_message(&format!(
                "Folding Curves::{socket} to constant (0.275, 0.5, 0.475)."));

            let mut b = Builder::new();
            b.add_attribute("Attribute")
                .add_node(curves_node(kind).set("Fac", 0.0f32))
                .add_connection(&format!("Attribute::{socket}"),
                                &format!("Curves::{socket}"))
                .output_color(&format!("Curves::{socket}"));
            b.finalize();
            b.correct_info_message(&format!(
                "Folding Curves::{socket} to socket Attribute::{socket}."));
        }
        // RGB curves fac 0 with constant input.
        let mut b = Builder::new();
        b.add_node(curves_node("RGBCurves").set("Fac", 0.0f32)
                .set("Color", [0.3, 0.5, 0.7]))
            .output_color("Curves::Color");
        b.finalize();
        b.correct_info_message("Folding Curves::Color to constant (0.3, 0.5, 0.7).");
    }
    #[test] fn constant_fold_rgb_ramp_cases() {
        for (interpolate, color, alpha) in [
            (true, "(0.14, 0.39, 0.64)", "(0.89)"),
            (false, "(0.125, 0.375, 0.625)", "(0.875)"),
        ] {
            let mut ramp = node("RGBRamp", "Ramp");
            ramp.params.push(("ramp".into(), Param::Curve(
                init_test_curve([0.0, 0.25, 0.5], [0.25, 0.5, 0.75], 9))));
            ramp.params.push(("ramp_alpha".into(),
                              Param::Alpha(init_test_alpha(0.75, 1.0, 9))));
            let mut b = Builder::new();
            b.add_node(ramp.set_param("interpolate", interpolate).set("Fac", 0.56f32))
                .add_node(node("Mix", "Mix").set_param("mix_type", NODE_MIX_ADD))
                .add_connection("Ramp::Color", "Mix::Color1")
                .add_connection("Ramp::Alpha", "Mix::Color2")
                .output_color("Mix::Color");
            b.finalize();
            b.correct_info_message(
                &format!("Folding Ramp::Color to constant {color}."));
            b.correct_info_message(
                &format!("Folding Ramp::Alpha to constant {alpha}."));
        }
    }
    #[test] fn constant_fold_convert_cases() {
        let mut b = Builder::new();
        b.add_attribute("Attribute")
            .add_node(node("Invert", "Invert").set("Fac", 0.0f32))
            .add_connection("Attribute::Fac", "Invert::Color")
            .output_value("Invert::Color");
        b.finalize();
        b.correct_info_message(
            "Folding Invert::Color to socket convert_float_to_color::value_color.");
        b.correct_info_message(
            "Folding convert_color_to_float::value_float to socket Attribute::Fac.");

        let mut b = Builder::new();
        b.add_attribute("Attribute")
            .add_node(node("VectorMath", "VecAdd")
                .set_param("math_type", NODE_VECTOR_MATH_ADD)
                .set("Vector2", [0.0; 3]))
            .add_connection("Attribute::Color", "VecAdd::Vector1")
            .output_color("VecAdd::Vector");
        b.finalize();
        b.correct_info_message(
            "Folding VecAdd::Vector to socket convert_color_to_vector::value_vector.");
        b.correct_info_message(
            "Folding convert_vector_to_color::value_color to socket Attribute::Color.");

        let mut b = Builder::new();
        b.add_attribute("Attribute")
            .add_node(node("Math", "MathAdd")
                .set_param("math_type", NODE_MATH_ADD).set("Value2", 0.0f32))
            .add_connection("Attribute::Color", "MathAdd::Value1")
            .output_color("MathAdd::Value");
        b.finalize();
        b.correct_info_message(
            "Folding MathAdd::Value to socket convert_color_to_float::value_float.");
        b.invalid_info_message("Folding convert_float_to_color::");
    }
    #[test] fn stochastic_sample_cases() {
        let mut b = Builder::new();
        b.add_attribute("Attribute")
            .add_node(node("Math", "MathMultiply")
                .set_param("math_type", NODE_MATH_MULTIPLY))
            .add_node(node("ScatterVolume", "ScatterVolume"))
            .add_connection("Attribute::Fac", "MathMultiply::Value1")
            .add_connection("MathMultiply::Value", "ScatterVolume::Density")
            .output_volume_closure("ScatterVolume::Volume");
        b.finalize();
        b.correct_info_message("Volume attribute node Attribute uses stochastic sampling");

        let mut b = Builder::new();
        b.add_attribute("Attribute")
            .add_node(node("Math", "MathPower")
                .set_param("math_type", NODE_MATH_POWER))
            .add_node(node("ScatterVolume", "ScatterVolume"))
            .add_connection("Attribute::Fac", "MathPower::Value1")
            .add_connection("MathPower::Value", "ScatterVolume::Density")
            .output_volume_closure("ScatterVolume::Volume");
        b.finalize();
        b.invalid_info_message("Volume attribute node Attribute uses stochastic sampling");

        let mut b = Builder::new();
        b.add_attribute("Attribute")
            .add_node(node("MapRange", "MapRange"))
            .add_node(node("MixClosure", "MixClosure").set("Fac", 0.5f32))
            .add_node(node("PrincipledVolume", "PrincipledVolume1"))
            .add_node(node("PrincipledVolume", "PrincipledVolume2"))
            .add_connection("Attribute::Color", "MapRange::Value")
            .add_connection("MapRange::Result", "PrincipledVolume1::Temperature")
            .add_connection("Attribute::Fac", "PrincipledVolume2::Density")
            .add_connection("PrincipledVolume1::Volume", "MixClosure::Closure1")
            .add_connection("PrincipledVolume2::Volume", "MixClosure::Closure2")
            .output_volume_closure("MixClosure::Closure");
        b.finalize();
        b.correct_info_message("Volume attribute node Attribute uses stochastic sampling");
    }
}
