//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/fcurve_driver.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Channel drivers: variable types (single property, rotation /
//! location difference, transform channel, context property),
//! variable naming/validation, simple-expression compilation and
//! evaluation, and driver evaluation (average/sum/min/max/scripted).
//! Omissions: RNA/depsgraph target resolution is caller-supplied
//! values and matrices on each target; full Python expressions are
//! not executed — only the simple-expression subset (arithmetic,
//! comparisons are rejected, common math functions, `frame`), which
//! is also what upstream tries first. Pose-space conversion is the
//! caller's job; matrices here are already in the target space.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/fcurve_driver.cc";
pub const ORIGINAL_LINES: u32 = 1441;
pub const STATUS: &str = "written-partial";

pub const DVAR_TYPE_SINGLE_PROP: i32 = 0;
pub const DVAR_TYPE_ROT_DIFF: i32 = 1;
pub const DVAR_TYPE_LOC_DIFF: i32 = 2;
pub const DVAR_TYPE_TRANSFORM_CHAN: i32 = 3;
pub const DVAR_TYPE_CONTEXT_PROP: i32 = 4;
pub const MAX_DVAR_TYPES: i32 = 5;

pub const DRIVER_TYPE_AVERAGE: i32 = 0;
pub const DRIVER_TYPE_PYTHON: i32 = 1;
pub const DRIVER_TYPE_SUM: i32 = 2;
pub const DRIVER_TYPE_MIN: i32 = 3;
pub const DRIVER_TYPE_MAX: i32 = 4;

pub const DRIVER_FLAG_INVALID: i32 = 1 << 0;

pub const DVAR_FLAG_ERROR: i32 = 1 << 0;
pub const DVAR_FLAG_INVALID_NAME: i32 = 1 << 1;
pub const DVAR_FLAG_INVALID_START_NUM: i32 = 1 << 2;
pub const DVAR_FLAG_INVALID_START_CHAR: i32 = 1 << 3;
pub const DVAR_FLAG_INVALID_HAS_SPACE: i32 = 1 << 4;
pub const DVAR_FLAG_INVALID_HAS_DOT: i32 = 1 << 5;
pub const DVAR_FLAG_INVALID_HAS_SPECIAL: i32 = 1 << 6;
pub const DVAR_FLAG_INVALID_PY_KEYWORD: i32 = 1 << 7;
pub const DVAR_FLAG_INVALID_EMPTY: i32 = 1 << 8;
pub const DVAR_ALL_INVALID_FLAGS: i32 = DVAR_FLAG_INVALID_NAME
    | DVAR_FLAG_INVALID_START_NUM
    | DVAR_FLAG_INVALID_START_CHAR
    | DVAR_FLAG_INVALID_HAS_SPACE
    | DVAR_FLAG_INVALID_HAS_DOT
    | DVAR_FLAG_INVALID_HAS_SPECIAL
    | DVAR_FLAG_INVALID_PY_KEYWORD
    | DVAR_FLAG_INVALID_EMPTY;

pub const DTAR_FLAG_LOCALSPACE: i32 = 1 << 2;
pub const DTAR_FLAG_INVALID: i32 = 1 << 4;
pub const DTAR_FLAG_FALLBACK_USED: i32 = 1 << 5;

/// Transform channels (`DTAR_TRANSFORM_CHAN_*` order).
pub const TRANSFORM_CHAN_LOC_X: i32 = 0;
pub const TRANSFORM_CHAN_LOC_Y: i32 = 1;
pub const TRANSFORM_CHAN_LOC_Z: i32 = 2;
pub const TRANSFORM_CHAN_ROT_X: i32 = 3;
pub const TRANSFORM_CHAN_ROT_Y: i32 = 4;
pub const TRANSFORM_CHAN_ROT_Z: i32 = 5;
pub const TRANSFORM_CHAN_SCALE_X: i32 = 6;
pub const TRANSFORM_CHAN_SCALE_Y: i32 = 7;
pub const TRANSFORM_CHAN_SCALE_Z: i32 = 8;

pub type Mat4 = [[f32; 4]; 4];

pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// One driver target with caller-resolved data.
#[derive(Clone, Debug, PartialEq)]
pub struct DriverTarget {
    pub id_name: Option<String>,
    pub pchan_name: String,
    pub rna_path: String,
    pub transchan: i32,
    pub rotation_mode: i32,
    pub flag: i32,
    /// Resolved single-property value; `None` = resolution failed.
    pub prop_value: Option<f32>,
    /// Fallback value used when resolution fails (upstream fallback
    /// for missing IDs/paths when enabled).
    pub fallback_value: Option<f32>,
    /// Resolved transform matrix (world or local per flag).
    pub matrix: Mat4,
    pub has_matrix: bool,
}

impl Default for DriverTarget {
    fn default() -> Self {
        Self {
            id_name: None,
            pchan_name: String::new(),
            rna_path: String::new(),
            transchan: TRANSFORM_CHAN_LOC_X,
            rotation_mode: 0,
            flag: 0,
            prop_value: None,
            fallback_value: None,
            matrix: MAT4_IDENTITY,
            has_matrix: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DriverVar {
    pub name: String,
    pub type_: i32,
    pub flag: i32,
    pub targets: Vec<DriverTarget>,
    pub curval: f32,
}

impl Default for DriverVar {
    fn default() -> Self {
        Self {
            name: String::new(),
            type_: DVAR_TYPE_SINGLE_PROP,
            flag: 0,
            targets: vec![DriverTarget::default()],
            curval: 0.0,
        }
    }
}

/// Number of targets each variable type uses (`DriverVarTypeInfo`).
pub fn dvar_num_targets(type_: i32) -> usize {
    match type_ {
        DVAR_TYPE_ROT_DIFF | DVAR_TYPE_LOC_DIFF => 2,
        DVAR_TYPE_SINGLE_PROP | DVAR_TYPE_TRANSFORM_CHAN | DVAR_TYPE_CONTEXT_PROP => 1,
        _ => 0,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChannelDriver {
    pub type_: i32,
    pub flag: i32,
    pub expression: String,
    pub variables: Vec<DriverVar>,
    pub curval: f32,
    /// Compiled simple expression cache; cleared on invalidation.
    compiled: Option<Expr>,
    pub use_simple_expression: bool,
}

/* ------------------------------------------------------------------ */
/* Variable management                                                 */

pub fn driver_change_variable_type(dvar: &mut DriverVar, type_: i32) {
    dvar.type_ = type_;
    let needed = dvar_num_targets(type_);
    dvar.targets.resize_with(needed, DriverTarget::default);
    dvar.flag &= !DVAR_FLAG_ERROR;
}

const PY_KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class",
    "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global",
    "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return",
    "try", "while", "with", "yield",
];

/// Validate a variable name, setting the `DVAR_FLAG_INVALID_*` bits.
pub fn driver_variable_name_validate(dvar: &mut DriverVar) {
    const BLACKLIST: &[char] = &[
        '~', '`', '!', '@', '#', '$', '%', '^', '&', '*', '+', '=', '-', '/', '\\', '?', ':',
        ';', '<', '>', '{', '}', '[', ']', '|', ' ', '.', '\t', '\n', '\r',
    ];
    dvar.flag &= !DVAR_ALL_INVALID_FLAGS;
    let name = dvar.name.clone();
    if name.is_empty() {
        dvar.flag |= DVAR_FLAG_INVALID_EMPTY;
    }
    if let Some(first) = name.chars().next() {
        if first.is_ascii_digit() {
            dvar.flag |= DVAR_FLAG_INVALID_START_NUM;
        } else if first == '_' {
            dvar.flag |= DVAR_FLAG_INVALID_START_CHAR;
        }
    }
    if name.contains(' ') {
        dvar.flag |= DVAR_FLAG_INVALID_HAS_SPACE;
    }
    if name.contains('.') {
        dvar.flag |= DVAR_FLAG_INVALID_HAS_DOT;
    }
    for &special in BLACKLIST {
        if let Some(pos) = name.find(special) {
            if pos == 0 {
                dvar.flag |= DVAR_FLAG_INVALID_START_CHAR;
            } else {
                dvar.flag |= DVAR_FLAG_INVALID_HAS_SPECIAL;
            }
        }
    }
    if PY_KEYWORDS.contains(&name.as_str()) {
        dvar.flag |= DVAR_FLAG_INVALID_PY_KEYWORD;
    }
    if dvar.flag & DVAR_ALL_INVALID_FLAGS != 0 {
        dvar.flag |= DVAR_FLAG_INVALID_NAME;
    }
}

/// Make `variables[index].name` unique with `_001`-style suffixes.
pub fn driver_variable_unique_name(variables: &mut [DriverVar], index: usize) {
    let base = variables[index].name.clone();
    let mut candidate = base.clone();
    let mut suffix = 0;
    while variables
        .iter()
        .enumerate()
        .any(|(i, v)| i != index && v.name == candidate)
    {
        suffix += 1;
        candidate = format!("{base}_{suffix:03}");
    }
    variables[index].name = candidate;
}

/// Add a variable named `var` (uniquified), single-property type.
pub fn driver_add_new_variable(driver: &mut ChannelDriver) -> usize {
    let mut dvar = DriverVar {
        name: "var".to_string(),
        ..Default::default()
    };
    driver_change_variable_type(&mut dvar, DVAR_TYPE_SINGLE_PROP);
    driver.variables.push(dvar);
    let index = driver.variables.len() - 1;
    driver_variable_unique_name(&mut driver.variables, index);
    bke_driver_invalidate_expression(driver, false, true);
    index
}

pub fn driver_free_variable(driver: &mut ChannelDriver, index: usize) {
    if index < driver.variables.len() {
        driver.variables.remove(index);
    }
}

pub fn driver_free_variable_ex(driver: &mut ChannelDriver, index: usize) {
    driver_free_variable(driver, index);
    bke_driver_invalidate_expression(driver, false, true);
}

pub fn driver_variables_copy(src: &[DriverVar]) -> Vec<DriverVar> {
    src.to_vec()
}

pub fn fcurve_copy_driver(driver: &ChannelDriver) -> ChannelDriver {
    let mut copy = driver.clone();
    copy.compiled = None;
    copy
}

/* ------------------------------------------------------------------ */
/* Target / variable values                                            */

/// Property value with fallback: unresolved targets use the fallback
/// when present and flag it, else 0 with the invalid flag.
pub fn dtar_get_prop_val(dtar: &mut DriverTarget) -> f32 {
    match dtar.prop_value {
        Some(value) => value,
        None => match dtar.fallback_value {
            Some(fallback) => {
                dtar.flag |= DTAR_FLAG_FALLBACK_USED;
                fallback
            }
            None => {
                dtar.flag |= DTAR_FLAG_INVALID;
                0.0
            }
        },
    }
}

fn mat_translation(mat: &Mat4) -> [f32; 3] {
    [mat[3][0], mat[3][1], mat[3][2]]
}

fn mat_to_quat(mat: &Mat4) -> [f32; 4] {
    // Rotation part, columns normalized to remove scale.
    let mut m = [[0.0f32; 3]; 3];
    for col in 0..3 {
        let len = (mat[col][0].powi(2) + mat[col][1].powi(2) + mat[col][2].powi(2)).sqrt();
        let inv = if len > 0.0 { 1.0 / len } else { 0.0 };
        for row in 0..3 {
            m[row][col] = mat[col][row] * inv;
        }
    }
    let trace = m[0][0] + m[1][1] + m[2][2];
    let (w, x, y, z) = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        (
            s / 4.0,
            (m[2][1] - m[1][2]) / s,
            (m[0][2] - m[2][0]) / s,
            (m[1][0] - m[0][1]) / s,
        )
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        (
            (m[2][1] - m[1][2]) / s,
            s / 4.0,
            (m[0][1] + m[1][0]) / s,
            (m[0][2] + m[2][0]) / s,
        )
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        (
            (m[0][2] - m[2][0]) / s,
            (m[0][1] + m[1][0]) / s,
            s / 4.0,
            (m[1][2] + m[2][1]) / s,
        )
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        (
            (m[1][0] - m[0][1]) / s,
            (m[0][2] + m[2][0]) / s,
            (m[1][2] + m[2][1]) / s,
            s / 4.0,
        )
    };
    let len = (w * w + x * x + y * y + z * z).sqrt();
    if len > 0.0 {
        [w / len, x / len, y / len, z / len]
    } else {
        [1.0, 0.0, 0.0, 0.0]
    }
}

/// Rotation channels (XYZ Euler) from a matrix
/// (`BKE_driver_target_matrix_to_rot_channels`, XYZ order).
pub fn bke_driver_target_matrix_to_rot_channels(mat: &Mat4) -> [f32; 3] {
    let q = mat_to_quat(mat);
    quaternion_to_euler_xyz(q)
}

fn quaternion_to_euler_xyz(q: [f32; 4]) -> [f32; 3] {
    let (w, x, y, z) = (q[0], q[1], q[2], q[3]);
    let sinr_cosp = 2.0 * (w * x + y * z);
    let cosr_cosp = 1.0 - 2.0 * (x * x + y * y);
    let roll = sinr_cosp.atan2(cosr_cosp);
    let sinp = 2.0 * (w * y - z * x);
    let pitch = if sinp.abs() >= 1.0 {
        std::f32::consts::FRAC_PI_2.copysign(sinp)
    } else {
        sinp.asin()
    };
    let siny_cosp = 2.0 * (w * z + x * y);
    let cosy_cosp = 1.0 - 2.0 * (y * y + z * z);
    let yaw = siny_cosp.atan2(cosy_cosp);
    [roll, pitch, yaw]
}

fn dvar_eval_single_prop(dvar: &mut DriverVar) -> f32 {
    dvar.targets.first_mut().map_or(0.0, dtar_get_prop_val)
}

fn dvar_eval_rot_diff(dvar: &DriverVar) -> f32 {
    if dvar.targets.len() < 2
        || !dvar.targets[0].has_matrix
        || !dvar.targets[1].has_matrix
    {
        return 0.0;
    }
    let q1 = mat_to_quat(&dvar.targets[0].matrix);
    let q2 = mat_to_quat(&dvar.targets[1].matrix);
    // Angle of q1^-1 * q2.
    let dot = (q1[0] * q2[0] + q1[1] * q2[1] + q1[2] * q2[2] + q1[3] * q2[3])
        .abs()
        .clamp(0.0, 1.0);
    2.0 * dot.acos()
}

fn dvar_eval_loc_diff(dvar: &DriverVar) -> f32 {
    if dvar.targets.len() < 2
        || !dvar.targets[0].has_matrix
        || !dvar.targets[1].has_matrix
    {
        return 0.0;
    }
    let a = mat_translation(&dvar.targets[0].matrix);
    let b = mat_translation(&dvar.targets[1].matrix);
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn dvar_eval_trans_chan(dvar: &DriverVar) -> f32 {
    let Some(dtar) = dvar.targets.first() else {
        return 0.0;
    };
    if !dtar.has_matrix {
        return 0.0;
    }
    let mat = &dtar.matrix;
    match dtar.transchan {
        TRANSFORM_CHAN_LOC_X => mat[3][0],
        TRANSFORM_CHAN_LOC_Y => mat[3][1],
        TRANSFORM_CHAN_LOC_Z => mat[3][2],
        TRANSFORM_CHAN_ROT_X => bke_driver_target_matrix_to_rot_channels(mat)[0],
        TRANSFORM_CHAN_ROT_Y => bke_driver_target_matrix_to_rot_channels(mat)[1],
        TRANSFORM_CHAN_ROT_Z => bke_driver_target_matrix_to_rot_channels(mat)[2],
        TRANSFORM_CHAN_SCALE_X => {
            (mat[0][0].powi(2) + mat[0][1].powi(2) + mat[0][2].powi(2)).sqrt()
        }
        TRANSFORM_CHAN_SCALE_Y => {
            (mat[1][0].powi(2) + mat[1][1].powi(2) + mat[1][2].powi(2)).sqrt()
        }
        TRANSFORM_CHAN_SCALE_Z => {
            (mat[2][0].powi(2) + mat[2][1].powi(2) + mat[2][2].powi(2)).sqrt()
        }
        _ => 0.0,
    }
}

/// Whether all targets resolve (property present or fallback, or a
/// matrix for transform-based types).
pub fn driver_check_valid_targets(dvar: &DriverVar) -> bool {
    match dvar.type_ {
        DVAR_TYPE_SINGLE_PROP | DVAR_TYPE_CONTEXT_PROP => dvar
            .targets
            .first()
            .map_or(false, |t| t.prop_value.is_some() || t.fallback_value.is_some()),
        _ => dvar.targets.iter().all(|t| t.has_matrix),
    }
}

/// Evaluate one variable, caching into `curval`.
pub fn driver_get_variable_value(dvar: &mut DriverVar) -> f32 {
    dvar.curval = match dvar.type_ {
        DVAR_TYPE_SINGLE_PROP | DVAR_TYPE_CONTEXT_PROP => dvar_eval_single_prop(dvar),
        DVAR_TYPE_ROT_DIFF => dvar_eval_rot_diff(dvar),
        DVAR_TYPE_LOC_DIFF => dvar_eval_loc_diff(dvar),
        DVAR_TYPE_TRANSFORM_CHAN => dvar_eval_trans_chan(dvar),
        _ => 0.0,
    };
    dvar.curval
}

/* ------------------------------------------------------------------ */
/* Simple expressions                                                  */

#[derive(Clone, Debug, PartialEq)]
enum Expr {
    Number(f32),
    Variable(String),
    Neg(Box<Expr>),
    Binary(char, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

impl Expr {
    fn depends_on_time(&self) -> bool {
        match self {
            Expr::Number(_) => false,
            Expr::Variable(name) => name == "frame",
            Expr::Neg(inner) => inner.depends_on_time(),
            Expr::Binary(_, a, b) => a.depends_on_time() || b.depends_on_time(),
            Expr::Call(_, args) => args.iter().any(Expr::depends_on_time),
        }
    }
    fn eval(&self, vars: &HashMap<String, f32>, frame: f32) -> Option<f32> {
        match self {
            Expr::Number(value) => Some(*value),
            Expr::Variable(name) => {
                if name == "frame" {
                    Some(frame)
                } else if name == "pi" {
                    Some(std::f32::consts::PI)
                } else {
                    vars.get(name).copied()
                }
            }
            Expr::Neg(inner) => Some(-inner.eval(vars, frame)?),
            Expr::Binary(op, a, b) => {
                let (a, b) = (a.eval(vars, frame)?, b.eval(vars, frame)?);
                Some(match op {
                    '+' => a + b,
                    '-' => a - b,
                    '*' => a * b,
                    '/' => {
                        if b == 0.0 {
                            return None;
                        }
                        a / b
                    }
                    '%' => {
                        if b == 0.0 {
                            return None;
                        }
                        a % b
                    }
                    '^' => a.powf(b),
                    _ => return None,
                })
            }
            Expr::Call(name, args) => {
                let values: Option<Vec<f32>> =
                    args.iter().map(|arg| arg.eval(vars, frame)).collect();
                let values = values?;
                let one = |f: &dyn Fn(f32) -> f32| values.first().map(|v| f(*v));
                match name.as_str() {
                    "sin" => one(&f32::sin),
                    "cos" => one(&f32::cos),
                    "tan" => one(&f32::tan),
                    "asin" => one(&f32::asin),
                    "acos" => one(&f32::acos),
                    "atan" => one(&f32::atan),
                    "sqrt" => one(&|v| v.max(0.0).sqrt()),
                    "abs" => one(&f32::abs),
                    "floor" => one(&f32::floor),
                    "ceil" => one(&f32::ceil),
                    "round" => one(&f32::round),
                    "exp" => one(&f32::exp),
                    "log" => one(&|v| if v > 0.0 { v.ln() } else { 0.0 }),
                    "radians" => one(&f32::to_radians),
                    "degrees" => one(&f32::to_degrees),
                    "atan2" if values.len() == 2 => Some(values[0].atan2(values[1])),
                    "pow" if values.len() == 2 => Some(values[0].powf(values[1])),
                    "min" if !values.is_empty() => {
                        Some(values.iter().copied().fold(f32::INFINITY, f32::min))
                    }
                    "max" if !values.is_empty() => {
                        Some(values.iter().copied().fold(f32::NEG_INFINITY, f32::max))
                    }
                    "clamp" if values.len() == 3 => {
                        Some(values[0].clamp(values[1], values[2]))
                    }
                    _ => None,
                }
            }
        }
    }
}

struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn skip_ws(&mut self) {
        while self.peek().map_or(false, char::is_whitespace) {
            self.pos += 1;
        }
    }
    fn parse_expr(&mut self) -> Option<Expr> {
        let mut lhs = self.parse_term()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some(op @ ('+' | '-')) => {
                    self.pos += 1;
                    let rhs = self.parse_term()?;
                    lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
                }
                _ => return Some(lhs),
            }
        }
    }
    fn parse_term(&mut self) -> Option<Expr> {
        let mut lhs = self.parse_factor()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some(op @ ('*' | '/' | '%')) => {
                    // Reject `**` here; power is handled in factor.
                    if op == '*' && self.chars.get(self.pos + 1) == Some(&'*') {
                        return Some(lhs);
                    }
                    self.pos += 1;
                    let rhs = self.parse_factor()?;
                    lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
                }
                _ => return Some(lhs),
            }
        }
    }
    fn parse_factor(&mut self) -> Option<Expr> {
        let base = self.parse_unary()?;
        self.skip_ws();
        if self.peek() == Some('*') && self.chars.get(self.pos + 1) == Some(&'*') {
            self.pos += 2;
            let exponent = self.parse_factor()?;
            return Some(Expr::Binary('^', Box::new(base), Box::new(exponent)));
        }
        Some(base)
    }
    fn parse_unary(&mut self) -> Option<Expr> {
        self.skip_ws();
        match self.peek() {
            Some('-') => {
                self.pos += 1;
                Some(Expr::Neg(Box::new(self.parse_unary()?)))
            }
            Some('+') => {
                self.pos += 1;
                self.parse_unary()
            }
            _ => self.parse_atom(),
        }
    }
    fn parse_atom(&mut self) -> Option<Expr> {
        self.skip_ws();
        match self.peek()? {
            '(' => {
                self.pos += 1;
                let expr = self.parse_expr()?;
                self.skip_ws();
                if self.peek() != Some(')') {
                    return None;
                }
                self.pos += 1;
                Some(expr)
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = self.pos;
                while self
                    .peek()
                    .map_or(false, |c| c.is_ascii_digit() || c == '.' || c == 'e' || c == 'E')
                {
                    self.pos += 1;
                    // Exponent sign.
                    if matches!(self.chars.get(self.pos - 1), Some('e' | 'E'))
                        && matches!(self.peek(), Some('+' | '-'))
                    {
                        self.pos += 1;
                    }
                }
                let text: String = self.chars[start..self.pos].iter().collect();
                text.parse::<f32>().ok().map(Expr::Number)
            }
            c if c.is_alphabetic() || c == '_' => {
                let start = self.pos;
                while self.peek().map_or(false, |c| c.is_alphanumeric() || c == '_') {
                    self.pos += 1;
                }
                let name: String = self.chars[start..self.pos].iter().collect();
                self.skip_ws();
                if self.peek() == Some('(') {
                    self.pos += 1;
                    let mut args = Vec::new();
                    self.skip_ws();
                    if self.peek() != Some(')') {
                        loop {
                            args.push(self.parse_expr()?);
                            self.skip_ws();
                            if self.peek() == Some(',') {
                                self.pos += 1;
                            } else {
                                break;
                            }
                        }
                    }
                    if self.peek() != Some(')') {
                        return None;
                    }
                    self.pos += 1;
                    Some(Expr::Call(name, args))
                } else {
                    Some(Expr::Variable(name))
                }
            }
            _ => None,
        }
    }
}

fn compile_simple_expr(expression: &str) -> Option<Expr> {
    let mut parser = Parser {
        chars: expression.chars().collect(),
        pos: 0,
        _marker: std::marker::PhantomData,
    };
    let expr = parser.parse_expr()?;
    parser.skip_ws();
    if parser.pos != parser.chars.len() {
        return None;
    }
    Some(expr)
}

/// Whether the expression parses as a simple expression.
pub fn bke_driver_has_simple_expression(driver: &mut ChannelDriver) -> bool {
    if driver.compiled.is_none() {
        driver.compiled = compile_simple_expr(&driver.expression);
        driver.use_simple_expression = driver.compiled.is_some();
    }
    driver.use_simple_expression
}

/// Whether evaluation depends on the current frame.
pub fn bke_driver_expression_depends_on_time(driver: &mut ChannelDriver) -> bool {
    if bke_driver_has_simple_expression(driver) {
        return driver.compiled.as_ref().map_or(false, Expr::depends_on_time);
    }
    // Non-simple (Python) expressions: conservative word scan.
    driver
        .expression
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .any(|word| word == "frame")
}

/// Drop the compiled-expression cache. `force` also clears the
/// invalid flag so the driver re-evaluates.
pub fn bke_driver_invalidate_expression(driver: &mut ChannelDriver, force: bool, _variables: bool) {
    driver.compiled = None;
    driver.use_simple_expression = false;
    if force {
        driver.flag &= !DRIVER_FLAG_INVALID;
    }
}

fn evaluate_simple_expr(driver: &mut ChannelDriver, eval_time: f32) -> Option<f32> {
    if !bke_driver_has_simple_expression(driver) {
        return None;
    }
    let mut vars = HashMap::new();
    for dvar in &mut driver.variables {
        let value = driver_get_variable_value(dvar);
        vars.insert(dvar.name.clone(), value);
    }
    driver.compiled.as_ref()?.eval(&vars, eval_time)
}

/* ------------------------------------------------------------------ */
/* Driver evaluation                                                   */

fn evaluate_driver_sum(driver: &mut ChannelDriver) {
    if driver.variables.len() == 1 {
        driver.curval = driver_get_variable_value(&mut driver.variables[0]);
        return;
    }
    let mut value = 0.0;
    let mut tot = 0;
    for dvar in &mut driver.variables {
        value += driver_get_variable_value(dvar);
        tot += 1;
    }
    driver.curval = if driver.type_ == DRIVER_TYPE_AVERAGE {
        if tot > 0 {
            value / tot as f32
        } else {
            0.0
        }
    } else {
        value
    };
}

fn evaluate_driver_min_max(driver: &mut ChannelDriver) {
    let mut value = 0.0;
    for (i, dvar) in driver.variables.iter_mut().enumerate() {
        let tmp = driver_get_variable_value(dvar);
        if i == 0 {
            value = tmp;
        } else if driver.type_ == DRIVER_TYPE_MAX {
            value = value.max(tmp);
        } else {
            value = value.min(tmp);
        }
    }
    driver.curval = value;
}

fn evaluate_driver_python(driver: &mut ChannelDriver, eval_time: f32) {
    if driver.expression.is_empty() || driver.flag & DRIVER_FLAG_INVALID != 0 {
        driver.curval = 0.0;
        return;
    }
    // Only the simple-expression subset is executed in this port;
    // anything else evaluates to 0 and flags the driver invalid,
    // mirroring a failed Python evaluation.
    match evaluate_simple_expr(driver, eval_time) {
        Some(value) => driver.curval = value,
        None => {
            driver.curval = 0.0;
            driver.flag |= DRIVER_FLAG_INVALID;
        }
    }
}

/// Evaluate the driver at `eval_time`; invalid drivers return 0.
pub fn evaluate_driver(driver: &mut ChannelDriver, eval_time: f32) -> f32 {
    if driver.flag & DRIVER_FLAG_INVALID != 0 {
        return 0.0;
    }
    match driver.type_ {
        DRIVER_TYPE_AVERAGE | DRIVER_TYPE_SUM => evaluate_driver_sum(driver),
        DRIVER_TYPE_MIN | DRIVER_TYPE_MAX => evaluate_driver_min_max(driver),
        DRIVER_TYPE_PYTHON => evaluate_driver_python(driver, eval_time),
        _ => {}
    }
    driver.curval
}

#[cfg(test)]
mod tests {
    use super::*;

    fn driver_with_vars(type_: i32, values: &[f32]) -> ChannelDriver {
        let mut driver = ChannelDriver {
            type_,
            ..Default::default()
        };
        for &value in values {
            let index = driver_add_new_variable(&mut driver);
            driver.variables[index].targets[0].prop_value = Some(value);
        }
        driver
    }

    #[test]
    fn sum_average_min_max() {
        assert_eq!(evaluate_driver(&mut driver_with_vars(DRIVER_TYPE_SUM, &[1.0, 2.0, 3.0]), 0.0), 6.0);
        assert_eq!(evaluate_driver(&mut driver_with_vars(DRIVER_TYPE_AVERAGE, &[1.0, 2.0, 3.0]), 0.0), 2.0);
        assert_eq!(evaluate_driver(&mut driver_with_vars(DRIVER_TYPE_MIN, &[3.0, 1.0, 2.0]), 0.0), 1.0);
        assert_eq!(evaluate_driver(&mut driver_with_vars(DRIVER_TYPE_MAX, &[3.0, 1.0, 2.0]), 0.0), 3.0);
        assert_eq!(evaluate_driver(&mut driver_with_vars(DRIVER_TYPE_AVERAGE, &[]), 0.0), 0.0);
    }

    #[test]
    fn variable_names_uniquified_and_validated() {
        let mut driver = ChannelDriver::default();
        driver_add_new_variable(&mut driver);
        driver_add_new_variable(&mut driver);
        assert_eq!(driver.variables[0].name, "var");
        assert_eq!(driver.variables[1].name, "var_001");

        let mut dvar = DriverVar { name: "1bad name".to_string(), ..Default::default() };
        driver_variable_name_validate(&mut dvar);
        assert!(dvar.flag & DVAR_FLAG_INVALID_START_NUM != 0);
        assert!(dvar.flag & DVAR_FLAG_INVALID_HAS_SPACE != 0);
        assert!(dvar.flag & DVAR_FLAG_INVALID_NAME != 0);

        let mut dvar = DriverVar { name: "class".to_string(), ..Default::default() };
        driver_variable_name_validate(&mut dvar);
        assert!(dvar.flag & DVAR_FLAG_INVALID_PY_KEYWORD != 0);

        let mut dvar = DriverVar { name: "good_name1".to_string(), ..Default::default() };
        driver_variable_name_validate(&mut dvar);
        assert_eq!(dvar.flag & DVAR_ALL_INVALID_FLAGS, 0);
    }

    #[test]
    fn simple_expression() {
        let mut driver = driver_with_vars(DRIVER_TYPE_PYTHON, &[3.0]);
        driver.expression = "var * 2 + sin(0) + frame".to_string();
        assert!(bke_driver_has_simple_expression(&mut driver));
        assert!(bke_driver_expression_depends_on_time(&mut driver));
        assert_eq!(evaluate_driver(&mut driver, 10.0), 16.0);

        let mut driver = driver_with_vars(DRIVER_TYPE_PYTHON, &[2.0]);
        driver.expression = "var ** 3 + max(var, 5)".to_string();
        assert_eq!(evaluate_driver(&mut driver, 0.0), 13.0);

        let mut driver = driver_with_vars(DRIVER_TYPE_PYTHON, &[2.0]);
        driver.expression = "import os".to_string();
        assert_eq!(evaluate_driver(&mut driver, 0.0), 0.0);
        assert!(driver.flag & DRIVER_FLAG_INVALID != 0);
    }

    #[test]
    fn loc_and_rot_diff() {
        let mut dvar = DriverVar::default();
        driver_change_variable_type(&mut dvar, DVAR_TYPE_LOC_DIFF);
        assert_eq!(dvar.targets.len(), 2);
        dvar.targets[0].has_matrix = true;
        dvar.targets[1].has_matrix = true;
        dvar.targets[1].matrix[3] = [3.0, 4.0, 0.0, 1.0];
        assert_eq!(driver_get_variable_value(&mut dvar), 5.0);

        driver_change_variable_type(&mut dvar, DVAR_TYPE_ROT_DIFF);
        // 90 degrees about Z in the second target.
        dvar.targets[1].matrix = [
            [0.0, 1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        let angle = driver_get_variable_value(&mut dvar);
        assert!((angle - std::f32::consts::FRAC_PI_2).abs() < 1e-5, "{angle}");
    }

    #[test]
    fn fallback_value() {
        let mut dvar = DriverVar::default();
        dvar.targets[0].fallback_value = Some(7.0);
        assert_eq!(driver_get_variable_value(&mut dvar), 7.0);
        assert!(dvar.targets[0].flag & DTAR_FLAG_FALLBACK_USED != 0);
    }
}
