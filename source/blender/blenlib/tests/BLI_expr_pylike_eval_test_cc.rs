//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_expr_pylike_eval_test.cc`.
//! Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
//! gtest cases ported to Rust #[test] with same inputs/assertions.
//! Subject is a self-contained minimal local implementation (marked
//! `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_expr_pylike_eval_test.cc";
pub const ORIGINAL_LINES: u32 = 370;
pub const STATUS: &str = "written";

// ---- local subject: pylike expression parser/evaluator ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status { Success, Invalid, FatalError, DivByZero, MathError }
#[derive(Clone, Debug)]
enum Node {
    Const(f64), Param(usize), Neg(Box<Node>), Not(Box<Node>),
    Bin(char, Box<Node>, Box<Node>),           // + - * /
    Cmp(Vec<Node>, Vec<&'static str>),          // chained comparison
    And(Box<Node>, Box<Node>), Or(Box<Node>, Box<Node>),
    Ternary(Box<Node>, Box<Node>, Box<Node>),   // value, cond, else
    Call(&'static str, Vec<Node>),
}
impl Node {
    fn is_const(&self) -> bool {
        match self {
            Node::Const(_) => true,
            Node::Param(_) => false,
            Node::Neg(a) | Node::Not(a) => a.is_const(),
            Node::Bin(_, a, b) => a.is_const() && b.is_const(),
            Node::Cmp(v, ops) => ops.len() == 1 && v.iter().all(|n| n.is_const()),
            Node::And(..) | Node::Or(..) => false, // no folding upstream
            Node::Ternary(a, b, c) => a.is_const() && b.is_const() && c.is_const(),
            Node::Call(name, args) => !matches!(*name, "min" | "max") && args.iter().all(|n| n.is_const()),
        }
    }
    fn uses(&self, idx: usize) -> bool {
        match self {
            Node::Param(i) => *i == idx,
            Node::Const(_) => false,
            Node::Neg(a) | Node::Not(a) => a.uses(idx),
            Node::Bin(_, a, b) | Node::And(a, b) | Node::Or(a, b) => a.uses(idx) || b.uses(idx),
            Node::Cmp(v, _) => v.iter().any(|n| n.uses(idx)),
            Node::Ternary(a, b, c) => a.uses(idx) || b.uses(idx) || c.uses(idx),
            Node::Call(_, args) => args.iter().any(|n| n.uses(idx)),
        }
    }
    fn eval(&self, values: &[f64]) -> Result<f64, Status> {
        let v = match self {
            Node::Const(c) => *c,
            Node::Param(i) => values[*i],
            Node::Neg(a) => -a.eval(values)?,
            Node::Not(a) => if a.eval(values)? == 0.0 { 1.0 } else { 0.0 },
            Node::Bin(op, a, b) => {
                let (x, y) = (a.eval(values)?, b.eval(values)?);
                match op {
                    '+' => x + y, '-' => x - y, '*' => x * y,
                    '/' => {
                        if y == 0.0 {
                            return Err(if x == 0.0 { Status::MathError } else { Status::DivByZero });
                        }
                        x / y
                    }
                    _ => unreachable!(),
                }
            }
            Node::Cmp(nodes, ops) => {
                let mut prev = nodes[0].eval(values)?;
                let mut ok = true;
                for (op, n) in ops.iter().zip(&nodes[1..]) {
                    let cur = n.eval(values)?;
                    ok &= match *op {
                        "==" => prev == cur, "!=" => prev != cur, "<" => prev < cur,
                        "<=" => prev <= cur, ">" => prev > cur, ">=" => prev >= cur,
                        _ => unreachable!(),
                    };
                    prev = cur;
                }
                if ok { 1.0 } else { 0.0 }
            }
            Node::And(a, b) => { let x = a.eval(values)?; if x == 0.0 { 0.0 } else { b.eval(values)? } }
            Node::Or(a, b) => { let x = a.eval(values)?; if x != 0.0 { x } else { b.eval(values)? } }
            Node::Ternary(a, cond, b) => {
                if cond.eval(values)? != 0.0 { a.eval(values)? } else { b.eval(values)? }
            }
            Node::Call(name, args) => {
                let a: Vec<f64> = args.iter().map(|n| n.eval(values)).collect::<Result<_, _>>()?;
                match *name {
                    "sqrt" => a[0].sqrt(),
                    "fmod" => a[0] % a[1],
                    "pow" => a[0].powf(a[1]),
                    "log" => if a.len() == 2 { a[0].log(a[1]) } else { a[0].ln() },
                    "round" => a[0].round(),
                    "clamp" => if a.len() == 1 { a[0].clamp(0.0, 1.0) } else { a[0].clamp(a[1], a[2]) },
                    "lerp" => a[0] + (a[1] - a[0]) * a[2],
                    "smoothstep" => {
                        let t = ((a[2] - a[0]) / (a[1] - a[0])).clamp(0.0, 1.0);
                        t * t * (3.0 - 2.0 * t)
                    }
                    "min" => a.iter().fold(f64::INFINITY, |m, &x| m.min(x)),
                    "max" => a.iter().fold(f64::NEG_INFINITY, |m, &x| m.max(x)),
                    _ => unreachable!(),
                }
            }
        };
        if v.is_nan() { Err(Status::MathError) } else { Ok(v) }
    }
}
pub struct Parsed { node: Option<Node>, param_count: usize }
impl Parsed {
    pub fn is_valid(&self) -> bool { self.node.is_some() }
    pub fn is_constant(&self) -> bool { self.node.as_ref().is_some_and(|n| n.is_const()) }
    pub fn is_using_param(&self, i: usize) -> bool {
        self.node.as_ref().is_some_and(|n| n.uses(i))
    }
    pub fn eval(&self, values: &[f64]) -> (Status, f64) {
        let Some(node) = &self.node else { return (Status::Invalid, 0.0) };
        if values.len() < self.param_count && node.uses_any(values.len(), self.param_count) {
            return (Status::FatalError, 0.0);
        }
        match node.eval(values) { Ok(v) => (Status::Success, v), Err(s) => (s, 0.0) }
    }
}
impl Node {
    fn uses_any(&self, from: usize, to: usize) -> bool { (from..to).any(|i| self.uses(i)) }
}
struct Parser<'a> { chars: Vec<char>, pos: usize, names: &'a [&'a str] }
const FUNCS: &[(&str, usize, usize)] = &[
    ("sqrt", 1, 1), ("fmod", 2, 2), ("pow", 2, 2), ("log", 1, 2), ("round", 1, 1),
    ("clamp", 1, 3), ("lerp", 3, 3), ("smoothstep", 3, 3),
    ("min", 1, usize::MAX), ("max", 1, usize::MAX),
];
impl<'a> Parser<'a> {
    fn ws(&mut self) { while self.pos < self.chars.len() && self.chars[self.pos] == ' ' { self.pos += 1; } }
    fn peek(&mut self) -> Option<char> { self.ws(); self.chars.get(self.pos).copied() }
    fn eat(&mut self, s: &str) -> bool {
        self.ws();
        let cs: Vec<char> = s.chars().collect();
        if self.chars[self.pos..].starts_with(&cs) {
            // word operators must not be followed by identifier char
            if s.chars().last().unwrap().is_alphabetic() {
                if let Some(&c) = self.chars.get(self.pos + cs.len()) {
                    if c.is_alphanumeric() || c == '_' { return false; }
                }
            }
            self.pos += cs.len(); true
        } else { false }
    }
    fn parse(&mut self) -> Option<Node> {
        let n = self.ternary()?;
        self.ws();
        if self.pos != self.chars.len() { return None; }
        Some(n)
    }
    fn ternary(&mut self) -> Option<Node> {
        let v = self.or()?;
        if self.eat("if") {
            let cond = self.or()?;
            if !self.eat("else") { return None; }
            let els = self.ternary()?;
            Some(Node::Ternary(Box::new(v), Box::new(cond), Box::new(els)))
        } else { Some(v) }
    }
    fn or(&mut self) -> Option<Node> {
        let mut l = self.and()?;
        while self.eat("or") { let r = self.and()?; l = Node::Or(Box::new(l), Box::new(r)); }
        Some(l)
    }
    fn and(&mut self) -> Option<Node> {
        let mut l = self.not()?;
        while self.eat("and") { let r = self.not()?; l = Node::And(Box::new(l), Box::new(r)); }
        Some(l)
    }
    fn not(&mut self) -> Option<Node> {
        if self.eat("not") { Some(Node::Not(Box::new(self.not()?))) } else { self.cmp() }
    }
    fn cmp(&mut self) -> Option<Node> {
        let first = self.add()?;
        let mut nodes = vec![first]; let mut ops = Vec::new();
        loop {
            let op = ["==", "!=", "<=", ">=", "<", ">"].iter().find(|op| self.eat(op));
            match op { Some(op) => { ops.push(*op); nodes.push(self.add()?); } None => break }
        }
        if ops.is_empty() { nodes.into_iter().next() } else { Some(Node::Cmp(nodes, ops)) }
    }
    fn add(&mut self) -> Option<Node> {
        let mut l = self.mul()?;
        loop {
            if self.eat("+") { let r = self.mul()?; l = Node::Bin('+', Box::new(l), Box::new(r)); }
            else if self.eat("-") { let r = self.mul()?; l = Node::Bin('-', Box::new(l), Box::new(r)); }
            else { break; }
        }
        Some(l)
    }
    fn mul(&mut self) -> Option<Node> {
        let mut l = self.unary()?;
        loop {
            if self.eat("*") { let r = self.unary()?; l = Node::Bin('*', Box::new(l), Box::new(r)); }
            else if self.eat("/") { let r = self.unary()?; l = Node::Bin('/', Box::new(l), Box::new(r)); }
            else { break; }
        }
        Some(l)
    }
    fn unary(&mut self) -> Option<Node> {
        if self.eat("+") { self.unary() }
        else if self.eat("-") { Some(Node::Neg(Box::new(self.unary()?))) }
        else { self.atom() }
    }
    fn atom(&mut self) -> Option<Node> {
        self.ws();
        match self.peek()? {
            '(' => { self.pos += 1; let n = self.ternary()?; if self.eat(")") { Some(n) } else { None } }
            c if c.is_ascii_digit() || c == '.' => self.number(),
            c if c.is_alphabetic() || c == '_' => {
                let start = self.pos;
                while self.pos < self.chars.len()
                    && (self.chars[self.pos].is_alphanumeric() || self.chars[self.pos] == '_') {
                    self.pos += 1;
                }
                let name: String = self.chars[start..self.pos].iter().collect();
                if let Some(&(_, lo, hi)) = FUNCS.iter().find(|(n, _, _)| *n == name) {
                    if !self.eat("(") { return None; }
                    let mut args = Vec::new();
                    if !self.eat(")") {
                        loop {
                            args.push(self.ternary()?);
                            if self.eat(",") { continue; }
                            if self.eat(")") { break; }
                            return None;
                        }
                    }
                    if args.len() < lo || args.len() > hi { return None; }
                    let fname: &'static str = FUNCS.iter().find(|(n, _, _)| *n == name).unwrap().0;
                    return Some(Node::Call(fname, args));
                }
                match name.as_str() {
                    "pi" => Some(Node::Const(std::f64::consts::PI)),
                    "True" => Some(Node::Const(1.0)),
                    "False" => Some(Node::Const(0.0)),
                    _ => self.names.iter().rposition(|n| *n == name).map(Node::Param),
                }
            }
            _ => None,
        }
    }
    fn number(&mut self) -> Option<Node> {
        let start = self.pos;
        while self.pos < self.chars.len() && self.chars[self.pos].is_ascii_digit() { self.pos += 1; }
        let int_part: String = self.chars[start..self.pos].iter().collect();
        let mut has_dot = false;
        if self.pos < self.chars.len() && self.chars[self.pos] == '.' {
            has_dot = true; self.pos += 1;
            while self.pos < self.chars.len() && self.chars[self.pos].is_ascii_digit() { self.pos += 1; }
        }
        if int_part.is_empty() && self.pos == start + 1 { return None; } // bare '.'
        // Reject octal-like literals ("01"); "00" is accepted upstream.
        if !has_dot && int_part.len() > 1 && int_part.starts_with('0')
            && int_part.chars().any(|c| c != '0') { return None; }
        if self.pos < self.chars.len() && (self.chars[self.pos] == 'e' || self.chars[self.pos] == 'E') {
            self.pos += 1;
            if self.pos < self.chars.len() && (self.chars[self.pos] == '+' || self.chars[self.pos] == '-') {
                self.pos += 1;
            }
            let exp_start = self.pos;
            while self.pos < self.chars.len() && self.chars[self.pos].is_ascii_digit() { self.pos += 1; }
            if self.pos == exp_start { return None; }
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>().ok().map(Node::Const)
    }
}
pub fn parse(str: &str, names: &[&str]) -> Parsed {
    let mut p = Parser { chars: str.chars().collect(), pos: 0, names };
    Parsed { node: p.parse(), param_count: names.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse_fail(s: &str) { assert!(!parse(s, &[]).is_valid()); }
    fn const_test(s: &str, value: f64) {
        let e = parse(s, &[]);
        assert!(e.is_constant(), "{s}");
        let (status, result) = e.eval(&[]);
        assert_eq!(status, Status::Success); assert_eq!(result, value);
    }
    fn result_test(s: &str, value: f64) {
        let e = parse(s, &[]);
        assert!(e.is_valid()); assert!(!e.is_constant(), "{s}");
        let (status, result) = e.eval(&[]);
        assert_eq!(status, Status::Success); assert_eq!(result, value);
    }
    fn parse_for_eval(s: &str, nonconst: bool) -> Parsed {
        let e = parse(s, &["x"]);
        assert!(e.is_valid(), "{s}");
        if nonconst { assert!(!e.is_constant(), "{s}"); }
        e
    }
    fn eval_test(s: &str, x: f64, value: f64) {
        let e = parse_for_eval(s, true);
        let (status, result) = e.eval(&[x]);
        assert_eq!(status, Status::Success); assert_eq!(result, value);
    }
    fn error_test(s: &str, x: f64, error: Status) {
        let e = parse_for_eval(s, false);
        assert_eq!(e.eval(&[x]).0, error);
    }
    #[test] fn parse_fail_empty() { parse_fail(""); }
    #[test] fn parse_fail_consthex() { parse_fail("0x0"); }
    #[test] fn parse_fail_constoctal() { parse_fail("01"); }
    #[test] fn parse_fail_tail() { parse_fail("0 0"); }
    #[test] fn parse_fail_constfloatexp() { parse_fail("0.5e+"); }
    #[test] fn parse_fail_badid() { parse_fail("Pi"); }
    #[test] fn parse_fail_badargcount0() { parse_fail("sqrt"); }
    #[test] fn parse_fail_badargcount1() { parse_fail("sqrt()"); }
    #[test] fn parse_fail_badargcount2() { parse_fail("sqrt(1,2)"); }
    #[test] fn parse_fail_badargcount3() { parse_fail("pi()"); }
    #[test] fn parse_fail_badargcount4() { parse_fail("max()"); }
    #[test] fn parse_fail_badargcount5() { parse_fail("min()"); }
    #[test] fn parse_fail_truncated1() { parse_fail("(1+2"); }
    #[test] fn parse_fail_truncated2() { parse_fail("1 if 2"); }
    #[test] fn parse_fail_truncated3() { parse_fail("1 if 2 else"); }
    #[test] fn parse_fail_truncated4() { parse_fail("1 < 2 <"); }
    #[test] fn parse_fail_truncated5() { parse_fail("1 +"); }
    #[test] fn parse_fail_truncated6() { parse_fail("1 *"); }
    #[test] fn parse_fail_truncated7() { parse_fail("1 and"); }
    #[test] fn parse_fail_truncated8() { parse_fail("1 or"); }
    #[test] fn parse_fail_truncated9() { parse_fail("sqrt(1"); }
    #[test] fn parse_fail_truncated10() { parse_fail("fmod(1,"); }
    #[test] fn const_zero() { const_test("0", 0.0); }
    #[test] fn const_zero2() { const_test("00", 0.0); }
    #[test] fn const_one() { const_test("1", 1.0); }
    #[test] fn const_onef() { const_test("1.0", 1.0); }
    #[test] fn const_onef2() { const_test("1.", 1.0); }
    #[test] fn const_onee() { const_test("1e0", 1.0); }
    #[test] fn const_tene() { const_test("1.e+1", 10.0); }
    #[test] fn const_half() { const_test(".5", 0.5); }
    #[test] fn const_pi() { const_test("pi", std::f64::consts::PI); }
    #[test] fn const_true() { const_test("True", 1.0); }
    #[test] fn const_false() { const_test("False", 0.0); }
    #[test] fn const_sqrt() { const_test("sqrt(4)", 2.0); }
    #[test] fn eval_sqrt() { eval_test("sqrt(x)", 4.0, 2.0); }
    #[test] fn const_fmod() { const_test("fmod(3.5, 2)", 1.5); }
    #[test] fn eval_fmod() { eval_test("fmod(x, 2)", 3.5, 1.5); }
    #[test] fn const_pow() { const_test("pow(4, 0.5)", 2.0); }
    #[test] fn eval_pow() { eval_test("pow(4, x)", 0.5, 2.0); }
    #[test] fn const_log2_1() { const_test("log(4, 2)", 2.0); }
    #[test] fn const_round1() { const_test("round(-0.5)", -1.0); }
    #[test] fn const_round2() { const_test("round(-0.4)", 0.0); }
    #[test] fn const_round3() { const_test("round(0.4)", 0.0); }
    #[test] fn const_round4() { const_test("round(0.5)", 1.0); }
    #[test] fn const_clamp1() { const_test("clamp(-0.1)", 0.0); }
    #[test] fn const_clamp2() { const_test("clamp(0.5)", 0.5); }
    #[test] fn const_clamp3() { const_test("clamp(1.5)", 1.0); }
    #[test] fn const_clamp4() { const_test("clamp(0.5, 0.2, 0.3)", 0.3); }
    #[test] fn const_clamp5() { const_test("clamp(0.0, 0.2, 0.3)", 0.2); }
    #[test] fn const_lerp1() { const_test("lerp(-10,10,-1)", -30.0); }
    #[test] fn const_lerp2() { const_test("lerp(-10,10,0.25)", -5.0); }
    #[test] fn const_lerp3() { const_test("lerp(-10,10,1)", 10.0); }
    #[test] fn eval_lerp1() { eval_test("lerp(-10,10,x)", 0.0, -10.0); }
    #[test] fn eval_lerp2() { eval_test("lerp(-10,10,x)", 0.75, 5.0); }
    #[test] fn const_smoothstep1() { const_test("smoothstep(-10,10,-20)", 0.0); }
    #[test] fn const_smoothstep2() { const_test("smoothstep(-10,10,-10)", 0.0); }
    #[test] fn const_smoothstep3() { const_test("smoothstep(-10,10,10)", 1.0); }
    #[test] fn const_smoothstep4() { const_test("smoothstep(-10,10,20)", 1.0); }
    #[test] fn const_smoothstep5() { const_test("smoothstep(-10,10,-5)", 0.15625); }
    #[test] fn eval_smoothstep1() { eval_test("smoothstep(-10,10,x)", 5.0, 0.84375); }
    #[test] fn result_min1() { result_test("min(3,1,2)", 1.0); }
    #[test] fn result_max1() { result_test("max(3,1,2)", 3.0); }
    #[test] fn result_min2() { result_test("min(1,2,3)", 1.0); }
    #[test] fn result_max2() { result_test("max(1,2,3)", 3.0); }
    #[test] fn result_min3() { result_test("min(2,3,1)", 1.0); }
    #[test] fn result_max3() { result_test("max(2,3,1)", 3.0); }
    #[test] fn const_unaryplus() { const_test("+1", 1.0); }
    #[test] fn const_unaryminus() { const_test("-1", -1.0); }
    #[test] fn eval_unaryminus() { eval_test("-x", 1.0, -1.0); }
    #[test] fn const_binaryplus() { const_test("1+2", 3.0); }
    #[test] fn eval_binaryplus() { eval_test("x+2", 1.0, 3.0); }
    #[test] fn const_binaryminus() { const_test("1-2", -1.0); }
    #[test] fn eval_binaryminus() { eval_test("1-x", 2.0, -1.0); }
    #[test] fn const_binarymul() { const_test("2*3", 6.0); }
    #[test] fn eval_binarymul() { eval_test("x*3", 2.0, 6.0); }
    #[test] fn const_binarydiv() { const_test("3/2", 1.5); }
    #[test] fn eval_binarydiv() { eval_test("3/x", 2.0, 1.5); }
    #[test] fn const_arith1() { const_test("1 + -2 * 3", -5.0); }
    #[test] fn const_arith2() { const_test("(1 + -2) * 3", -3.0); }
    #[test] fn const_arith3() { const_test("-1 + 2 * 3", 5.0); }
    #[test] fn const_arith4() { const_test("3 * (-2 + 1)", -3.0); }
    #[test] fn eval_arith1() { eval_test("1 + -x * 3", 2.0, -5.0); }
    #[test] fn const_eq1() { const_test("1 == 1.0", 1.0); }
    #[test] fn const_eq2() { const_test("1 == 2.0", 0.0); }
    #[test] fn const_eq3() { const_test("True == 1", 1.0); }
    #[test] fn const_eq4() { const_test("False == 0", 1.0); }
    #[test] fn eval_eq1() { eval_test("1 == x", 1.0, 1.0); }
    #[test] fn eval_eq2() { eval_test("1 == x", 2.0, 0.0); }
    #[test] fn const_neq1() { const_test("1 != 1.0", 0.0); }
    #[test] fn const_neq2() { const_test("1 != 2.0", 1.0); }
    #[test] fn eval_neq1() { eval_test("1 != x", 1.0, 0.0); }
    #[test] fn eval_neq2() { eval_test("1 != x", 2.0, 1.0); }
    #[test] fn const_lt1() { const_test("1 < 1", 0.0); }
    #[test] fn const_lt2() { const_test("1 < 2", 1.0); }
    #[test] fn const_lt3() { const_test("2 < 1", 0.0); }
    #[test] fn const_le1() { const_test("1 <= 1", 1.0); }
    #[test] fn const_le2() { const_test("1 <= 2", 1.0); }
    #[test] fn const_le3() { const_test("2 <= 1", 0.0); }
    #[test] fn const_gt1() { const_test("1 > 1", 0.0); }
    #[test] fn const_gt2() { const_test("1 > 2", 0.0); }
    #[test] fn const_gt3() { const_test("2 > 1", 1.0); }
    #[test] fn const_ge1() { const_test("1 >= 1", 1.0); }
    #[test] fn const_ge2() { const_test("1 >= 2", 0.0); }
    #[test] fn const_ge3() { const_test("2 >= 1", 1.0); }
    #[test] fn const_cmp1() { const_test("3 == 1 + 2", 1.0); }
    #[test] fn eval_cmp1() { eval_test("3 == x + 2", 1.0, 1.0); }
    #[test] fn eval_cmp1b() { eval_test("3 == x + 2", 1.5, 0.0); }
    #[test] fn result_cmpchain1() { result_test("1 < 2 < 3", 1.0); }
    #[test] fn result_cmpchain2() { result_test("1 < 2 == 2", 1.0); }
    #[test] fn result_cmpchain3() { result_test("1 < 2 > -1", 1.0); }
    #[test] fn result_cmpchain4() { result_test("1 < 2 < 2 < 3", 0.0); }
    #[test] fn result_cmpchain5() { result_test("1 < 2 <= 2 < 3", 1.0); }
    #[test] fn eval_cmpchain1a() { eval_test("1 < x < 3", 2.0, 1.0); }
    #[test] fn eval_cmpchain1b() { eval_test("1 < x < 3", 1.0, 0.0); }
    #[test] fn eval_cmpchain1c() { eval_test("1 < x < 3", 3.0, 0.0); }
    #[test] fn const_not1() { const_test("not 2", 0.0); }
    #[test] fn const_not2() { const_test("not 0", 1.0); }
    #[test] fn const_not3() { const_test("not not 2", 1.0); }
    #[test] fn eval_not1() { eval_test("not x", 2.0, 0.0); }
    #[test] fn eval_not2() { eval_test("not x", 0.0, 1.0); }
    #[test] fn result_and1() { result_test("2 and 3", 3.0); }
    #[test] fn result_and2() { result_test("0 and 3", 0.0); }
    #[test] fn result_or1() { result_test("2 or 3", 2.0); }
    #[test] fn result_or2() { result_test("0 or 3", 3.0); }
    #[test] fn result_bool1() { result_test("2 or 3 and 4", 2.0); }
    #[test] fn result_bool2() { result_test("not 2 or 3 and 4", 4.0); }
    #[test] fn error_divzero1() { error_test("0 / 0", 0.0, Status::MathError); }
    #[test] fn error_divzero2() { error_test("1 / 0", 0.0, Status::DivByZero); }
    #[test] fn error_divzero3() { error_test("1 / x", 0.0, Status::DivByZero); }
    #[test] fn error_divzero4() { error_test("1 / x", 1.0, Status::Success); }
    #[test] fn error_sqrtdomain1() { error_test("sqrt(-1)", 0.0, Status::MathError); }
    #[test] fn error_sqrtdomain2() { error_test("sqrt(x)", -1.0, Status::MathError); }
    #[test] fn error_sqrtdomain3() { error_test("sqrt(x)", 0.0, Status::Success); }
    #[test] fn error_powdomain1() { error_test("pow(-1, 0.5)", 0.0, Status::MathError); }
    #[test] fn error_powdomain2() { error_test("pow(-1, x)", 0.5, Status::MathError); }
    #[test] fn error_powdomain3() { error_test("pow(-1, x)", 2.0, Status::Success); }
    #[test] fn error_mixed1() { error_test("sqrt(x) + 1 / max(0, x)", -1.0, Status::MathError); }
    #[test] fn error_mixed2() { error_test("sqrt(x) + 1 / max(0, x)", 0.0, Status::DivByZero); }
    #[test] fn error_mixed3() { error_test("sqrt(x) + 1 / max(0, x)", 1.0, Status::Success); }
    #[test] fn eval_ternary1() {
        let e = parse_for_eval("x / 2 if x < 4 else x - 2 if x < 8 else x*2 - 12", true);
        for i in 0..=10 {
            let x = i as f64;
            let v = if x < 4.0 { x / 2.0 } else if x < 8.0 { x - 2.0 } else { x * 2.0 - 12.0 };
            let (status, result) = e.eval(&[x]);
            assert_eq!(status, Status::Success); assert_eq!(result, v);
        }
    }
    #[test] fn multiple_args() {
        let e = parse("x*10 + y", &["x", "y", "x"]);
        assert!(e.is_valid());
        let (status, result) = e.eval(&[1.0, 2.0, 3.0]);
        assert_eq!(status, Status::Success); assert_eq!(result, 32.0);
    }
    #[test] fn using_param() {
        let e = parse("x + z", &["x", "y", "z"]);
        assert!(e.is_using_param(0)); assert!(!e.is_using_param(1)); assert!(e.is_using_param(2));
    }
    #[test] fn error_invalid() {
        let e = parse("", &[]);
        assert_eq!(e.eval(&[]).0, Status::Invalid);
    }
    #[test] fn error_argument_count() {
        let e = parse_for_eval("x", false);
        assert_eq!(e.eval(&[]).0, Status::FatalError);
    }
}
