//! Rust port of upstream Blender file `intern/itasc/kdl/utilities/rall2d.h`.
//! Upstream commit: 7d892b4e. Rall2d: value+first+second derivative algebra.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/utilities/rall2d.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 536;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: generic over f64; transcendental overloads included, stream IO omitted";
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rall2d { pub t: f64, pub d: f64, pub dd: f64 }
impl Rall2d {
    pub fn new(t: f64, d: f64, dd: f64) -> Self { Self { t, d, dd } }
    pub fn constant(c: f64) -> Self { Self { t: c, d: 0.0, dd: 0.0 } }
    pub fn value(&self) -> f64 { self.t }
    pub fn deriv(&self) -> f64 { self.d }
    pub fn dderiv(&self) -> f64 { self.dd }
    pub fn set_to_zero(&mut self) { *self = Self::default(); }
    pub fn set_to_identity(&mut self) { *self = Self::constant(1.0); }
    fn chain(&self, f: f64, fp: f64, fpp: f64) -> Rall2d {
        Rall2d::new(f, fp * self.d, fpp * self.d * self.d + fp * self.dd) }
    pub fn sin(&self) -> Rall2d {
        self.chain(self.t.sin(), self.t.cos(), -self.t.sin()) }
    pub fn cos(&self) -> Rall2d {
        self.chain(self.t.cos(), -self.t.sin(), -self.t.cos()) }
    pub fn exp(&self) -> Rall2d {
        let e = self.t.exp();
        self.chain(e, e, e) }
    pub fn log(&self) -> Rall2d {
        self.chain(self.t.ln(), 1.0/self.t, -1.0/(self.t*self.t)) }
    pub fn sqrt(&self) -> Rall2d {
        let s = self.t.sqrt();
        self.chain(s, 0.5/s, -0.25/(self.t*s)) }
    pub fn tan(&self) -> Rall2d {
        let c = self.t.cos();
        let fp = 1.0/(c*c);
        self.chain(self.t.tan(), fp, 2.0*fp*self.t.tan()) }
    pub fn asin(&self) -> Rall2d {
        let denom = (1.0 - self.t*self.t).sqrt();
        self.chain(self.t.asin(), 1.0/denom,
                   self.t / ((1.0 - self.t*self.t) * denom)) }
    pub fn acos(&self) -> Rall2d {
        let denom = (1.0 - self.t*self.t).sqrt();
        self.chain(self.t.acos(), -1.0/denom,
                   -self.t / ((1.0 - self.t*self.t) * denom)) }
    pub fn atan(&self) -> Rall2d {
        let denom = 1.0 + self.t*self.t;
        self.chain(self.t.atan(), 1.0/denom, -2.0*self.t/(denom*denom)) }
    pub fn sinh(&self) -> Rall2d {
        self.chain(self.t.sinh(), self.t.cosh(), self.t.sinh()) }
    pub fn cosh(&self) -> Rall2d {
        self.chain(self.t.cosh(), self.t.sinh(), self.t.cosh()) }
    pub fn tanh(&self) -> Rall2d {
        let th = self.t.tanh();
        let fp = 1.0 - th*th;
        self.chain(th, fp, -2.0*th*fp) }
    pub fn pow(&self, exponent: f64) -> Rall2d {
        self.chain(self.t.powf(exponent),
                   exponent * self.t.powf(exponent - 1.0),
                   exponent * (exponent - 1.0)
                       * self.t.powf(exponent - 2.0)) }
    pub fn abs(&self) -> Rall2d {
        if self.t >= 0.0 { *self } else { -*self } }
}
impl std::ops::Add for Rall2d { type Output=Rall2d;
    fn add(self,o:Rall2d)->Rall2d{
        Rall2d::new(self.t+o.t, self.d+o.d, self.dd+o.dd) } }
impl std::ops::Sub for Rall2d { type Output=Rall2d;
    fn sub(self,o:Rall2d)->Rall2d{
        Rall2d::new(self.t-o.t, self.d-o.d, self.dd-o.dd) } }
impl std::ops::Neg for Rall2d { type Output=Rall2d;
    fn neg(self)->Rall2d{ Rall2d::new(-self.t, -self.d, -self.dd) } }
impl std::ops::Mul for Rall2d { type Output=Rall2d;
    fn mul(self,o:Rall2d)->Rall2d{
        Rall2d::new(self.t*o.t,
                    self.t*o.d + self.d*o.t,
                    self.t*o.dd + 2.0*self.d*o.d + self.dd*o.t) } }
impl std::ops::Div for Rall2d { type Output=Rall2d;
    fn div(self,o:Rall2d)->Rall2d{
        let t = self.t / o.t;
        let d = (self.d - t*o.d) / o.t;
        let dd = (self.dd - 2.0*d*o.d - t*o.dd) / o.t;
        Rall2d::new(t, d, dd) } }
impl std::ops::Mul<f64> for Rall2d { type Output=Rall2d;
    fn mul(self,s:f64)->Rall2d{
        Rall2d::new(self.t*s, self.d*s, self.dd*s) } }
impl std::ops::Div<f64> for Rall2d { type Output=Rall2d;
    fn div(self,s:f64)->Rall2d{
        Rall2d::new(self.t/s, self.d/s, self.dd/s) } }
impl std::ops::Add<f64> for Rall2d { type Output=Rall2d;
    fn add(self,s:f64)->Rall2d{ Rall2d::new(self.t+s, self.d, self.dd) } }
impl std::ops::Sub<f64> for Rall2d { type Output=Rall2d;
    fn sub(self,s:f64)->Rall2d{ Rall2d::new(self.t-s, self.d, self.dd) } }
pub fn lin_comb(alfa: f64, a: Rall2d, beta: f64, b: Rall2d) -> Rall2d {
    a * alfa + b * beta }
pub fn diff(a: Rall2d, b: Rall2d, dt: f64) -> Rall2d { (b - a) / dt }
pub fn add_delta(a: Rall2d, da: Rall2d, dt: f64) -> Rall2d { a + da * dt }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn second_derivative_rules() {
        let x = Rall2d::new(2.0, 1.0, 0.0);
        let y = x * x;
        assert_eq!((y.t, y.d, y.dd), (4.0, 4.0, 2.0));
        let z = Rall2d::new(6.0, 1.0, 0.0) / Rall2d::new(2.0, 1.0, 0.0);
        assert_eq!(z.t, 3.0);
        assert!((z.d + 1.0).abs() < 1e-15);
        let s = Rall2d::new(0.0, 1.0, 0.0).sin();
        assert_eq!((s.t, s.d, s.dd), (0.0, 1.0, 0.0));
    }
}
