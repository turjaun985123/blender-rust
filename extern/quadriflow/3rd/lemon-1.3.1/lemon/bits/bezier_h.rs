//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/bezier.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Linear/quadratic/cubic Bezier curves over dim2 points: evaluation,
//! de Casteljau split (`before`/`after`), sub-curve, reversal,
//! derivative and normal curves, cubic recursive split.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/bezier.h";
pub const ORIGINAL_LINES: u32 = 174;
pub const STATUS: &str = "written";
/// `dim2::Point<double>`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point { pub x: f64, pub y: f64 }
impl Point {
    pub fn new(x: f64, y: f64) -> Self { Self { x, y } }
    pub fn rot90(self) -> Self { Self::new(-self.y, self.x) }
    pub fn norm(self) -> f64 { (self.x * self.x + self.y * self.y).sqrt() }
}
impl std::ops::Add for Point {
    type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y) }
}
impl std::ops::Sub for Point {
    type Output = Self;
    fn sub(self, o: Self) -> Self { Self::new(self.x - o.x, self.y - o.y) }
}
impl std::ops::Mul<f64> for Point {
    type Output = Self;
    fn mul(self, s: f64) -> Self { Self::new(self.x * s, self.y * s) }
}
impl std::ops::Div<f64> for Point {
    type Output = Self;
    fn div(self, s: f64) -> Self { Self::new(self.x / s, self.y / s) }
}
/// `BezierBase::conv`: linear interpolation.
pub fn conv(x: Point, y: Point, t: f64) -> Point { x * (1.0 - t) + y * t }

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Bezier1 { pub p1: Point, pub p2: Point }
impl Bezier1 {
    pub fn new(p1: Point, p2: Point) -> Self { Self { p1, p2 } }
    pub fn eval(&self, t: f64) -> Point { conv(self.p1, self.p2, t) }
    pub fn before(&self, t: f64) -> Self { Self::new(self.p1, conv(self.p1, self.p2, t)) }
    pub fn after(&self, t: f64) -> Self { Self::new(conv(self.p1, self.p2, t), self.p2) }
    pub fn revert(&self) -> Self { Self::new(self.p2, self.p1) }
    pub fn sub(&self, a: f64, b: f64) -> Self { self.before(b).after(a / b) }
    pub fn grad(&self) -> Point { self.p2 - self.p1 }
    pub fn norm(&self) -> Point { (self.p2 - self.p1).rot90() }
    pub fn grad_at(&self, _t: f64) -> Point { self.grad() }
    pub fn norm_at(&self, t: f64) -> Point { self.grad_at(t).rot90() }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Bezier2 { pub p1: Point, pub p2: Point, pub p3: Point }
impl Bezier2 {
    pub fn new(p1: Point, p2: Point, p3: Point) -> Self { Self { p1, p2, p3 } }
    pub fn from_bezier1(b: &Bezier1) -> Self { Self::new(b.p1, conv(b.p1, b.p2, 0.5), b.p2) }
    pub fn eval(&self, t: f64) -> Point {
        let u = 1.0 - t;
        self.p1 * (u * u) + self.p2 * (2.0 * u * t) + self.p3 * (t * t)
    }
    pub fn before(&self, t: f64) -> Self {
        let q = conv(self.p1, self.p2, t);
        let r = conv(self.p2, self.p3, t);
        Self::new(self.p1, q, conv(q, r, t))
    }
    pub fn after(&self, t: f64) -> Self {
        let q = conv(self.p1, self.p2, t);
        let r = conv(self.p2, self.p3, t);
        Self::new(conv(q, r, t), r, self.p3)
    }
    pub fn revert(&self) -> Self { Self::new(self.p3, self.p2, self.p1) }
    pub fn sub(&self, a: f64, b: f64) -> Self { self.before(b).after(a / b) }
    pub fn grad(&self) -> Bezier1 {
        Bezier1::new((self.p2 - self.p1) * 2.0, (self.p3 - self.p2) * 2.0)
    }
    pub fn norm(&self) -> Bezier1 {
        Bezier1::new((self.p2 - self.p1).rot90() * 2.0, (self.p3 - self.p2).rot90() * 2.0)
    }
    pub fn grad_at(&self, t: f64) -> Point { self.grad().eval(t) }
    pub fn norm_at(&self, t: f64) -> Point { self.grad_at(t).rot90() }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Bezier3 { pub p1: Point, pub p2: Point, pub p3: Point, pub p4: Point }
impl Bezier3 {
    pub fn new(p1: Point, p2: Point, p3: Point, p4: Point) -> Self {
        Self { p1, p2, p3, p4 }
    }
    pub fn from_bezier1(b: &Bezier1) -> Self {
        Self::new(b.p1, conv(b.p1, b.p2, 1.0 / 3.0), conv(b.p1, b.p2, 2.0 / 3.0), b.p2)
    }
    pub fn from_bezier2(b: &Bezier2) -> Self {
        Self::new(b.p1, conv(b.p1, b.p2, 2.0 / 3.0), conv(b.p2, b.p3, 1.0 / 3.0), b.p3)
    }
    pub fn eval(&self, t: f64) -> Point {
        let u = 1.0 - t;
        self.p1 * (u * u * u) + self.p2 * (3.0 * t * u * u)
            + self.p3 * (3.0 * t * t * u) + self.p4 * (t * t * t)
    }
    pub fn before(&self, t: f64) -> Self {
        let p = conv(self.p1, self.p2, t);
        let q = conv(self.p2, self.p3, t);
        let r = conv(self.p3, self.p4, t);
        let a = conv(p, q, t);
        let b = conv(q, r, t);
        Self::new(self.p1, p, a, conv(a, b, t))
    }
    pub fn after(&self, t: f64) -> Self {
        let p = conv(self.p1, self.p2, t);
        let q = conv(self.p2, self.p3, t);
        let r = conv(self.p3, self.p4, t);
        let a = conv(p, q, t);
        let b = conv(q, r, t);
        Self::new(conv(a, b, t), b, r, self.p4)
    }
    pub fn revert(&self) -> Self { Self::new(self.p4, self.p3, self.p2, self.p1) }
    pub fn sub(&self, a: f64, b: f64) -> Self { self.before(b).after(a / b) }
    pub fn grad(&self) -> Bezier2 {
        Bezier2::new((self.p2 - self.p1) * 3.0, (self.p3 - self.p2) * 3.0,
                     (self.p4 - self.p3) * 3.0)
    }
    pub fn norm(&self) -> Bezier2 {
        Bezier2::new((self.p2 - self.p1).rot90() * 3.0, (self.p3 - self.p2).rot90() * 3.0,
                     (self.p4 - self.p3).rot90() * 3.0)
    }
    pub fn grad_at(&self, t: f64) -> Point { self.grad().eval(t) }
    pub fn norm_at(&self, t: f64) -> Point { self.grad_at(t).rot90() }
    /// `recSplit`: apply `f` to the two midpoint halves (control
    /// points exactly as the original computes them), combine with `s`.
    pub fn rec_split<R, D>(&self, f: &mut dyn FnMut(Bezier3, &D) -> R,
                           s: &dyn Fn(R, R) -> R, d: &D) -> R {
        let a = (self.p1 + self.p2) / 2.0;
        let b = (self.p2 + self.p3) / 2.0;
        let c = (self.p3 + self.p4) / 2.0;
        let dd = (a + b) / 2.0;
        let e = (b + c) / 2.0;
        let f1 = f(Bezier3::new(self.p1, a, dd, e), d);
        let f2 = f(Bezier3::new(e, dd, c, self.p4), d);
        s(f1, f2)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: Point, b: Point) { assert!((a - b).norm() < 1e-12, "{a:?} vs {b:?}"); }
    #[test]
    fn curves() {
        let b1 = Bezier1::new(Point::new(0.0, 0.0), Point::new(2.0, 0.0));
        close(b1.eval(0.5), Point::new(1.0, 0.0));
        close(b1.sub(0.25, 0.75).eval(0.5), b1.eval(0.5));
        let b2 = Bezier2::new(Point::new(0.0, 0.0), Point::new(1.0, 1.0), Point::new(2.0, 0.0));
        close(b2.eval(0.5), Point::new(1.0, 0.5));
        close(b2.before(0.5).eval(1.0), b2.eval(0.5));
        close(b2.after(0.5).eval(0.0), b2.eval(0.5));
        close(b2.revert().eval(0.25), b2.eval(0.75));
        close(Bezier2::from_bezier1(&b1).eval(0.3), b1.eval(0.3));
        let b3 = Bezier3::new(Point::new(0.0, 0.0), Point::new(0.0, 1.0),
                              Point::new(1.0, 1.0), Point::new(1.0, 0.0));
        close(b3.eval(0.0), b3.p1);
        close(b3.eval(1.0), b3.p4);
        close(b3.before(0.4).eval(1.0), b3.eval(0.4));
        close(b3.after(0.4).eval(0.0), b3.eval(0.4));
        close(Bezier3::from_bezier2(&b2).eval(0.6), b2.eval(0.6));
        close(b3.grad_at(0.0), Point::new(0.0, 3.0));
        let first = b3.rec_split(&mut |c, _: &()| c.p1, &|a, _b| a, &());
        close(first, b3.p1);
    }
}
