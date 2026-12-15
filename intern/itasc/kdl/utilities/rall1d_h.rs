//! Rust port of upstream Blender file `intern/itasc/kdl/utilities/rall1d.h`.
//! Upstream commit: 7d892b4e. Rall1d: value+gradient algebra (dual numbers).
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/utilities/rall1d.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 476;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: generic over f64 value/gradient; transcendental overloads (sin/cos/exp/log/sqrt) included, stream IO omitted";
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rall1d { pub t: f64, pub grad: f64 }
impl Rall1d {
    pub fn new(t: f64, grad: f64) -> Self { Self { t, grad } }
    pub fn constant(c: f64) -> Self { Self { t: c, grad: 0.0 } }
    pub fn value(&self) -> f64 { self.t }
    pub fn deriv(&self) -> f64 { self.grad }
    pub fn set_to_zero(&mut self) { self.t = 0.0; self.grad = 0.0; }
    pub fn set_to_identity(&mut self) { self.t = 1.0; self.grad = 0.0; }
    pub fn sin(&self) -> Rall1d {
        Rall1d::new(self.t.sin(), self.grad * self.t.cos()) }
    pub fn cos(&self) -> Rall1d {
        Rall1d::new(self.t.cos(), -self.grad * self.t.sin()) }
    pub fn tan(&self) -> Rall1d {
        let c = self.t.cos();
        Rall1d::new(self.t.tan(), self.grad / (c * c)) }
    pub fn exp(&self) -> Rall1d {
        let e = self.t.exp();
        Rall1d::new(e, self.grad * e) }
    pub fn log(&self) -> Rall1d {
        Rall1d::new(self.t.ln(), self.grad / self.t) }
    pub fn sqrt(&self) -> Rall1d {
        let s = self.t.sqrt();
        Rall1d::new(s, self.grad / (2.0 * s)) }
    pub fn asin(&self) -> Rall1d {
        Rall1d::new(self.t.asin(),
                    self.grad / (1.0 - self.t*self.t).sqrt()) }
    pub fn acos(&self) -> Rall1d {
        Rall1d::new(self.t.acos(),
                    -self.grad / (1.0 - self.t*self.t).sqrt()) }
    pub fn atan(&self) -> Rall1d {
        Rall1d::new(self.t.atan(), self.grad / (1.0 + self.t*self.t)) }
    pub fn sinh(&self) -> Rall1d {
        Rall1d::new(self.t.sinh(), self.grad * self.t.cosh()) }
    pub fn cosh(&self) -> Rall1d {
        Rall1d::new(self.t.cosh(), self.grad * self.t.sinh()) }
    pub fn tanh(&self) -> Rall1d {
        let th = self.t.tanh();
        Rall1d::new(th, self.grad * (1.0 - th*th)) }
    pub fn pow(&self, exponent: f64) -> Rall1d {
        Rall1d::new(self.t.powf(exponent),
                    self.grad * exponent * self.t.powf(exponent - 1.0)) }
    pub fn atan2(&self, x: &Rall1d) -> Rall1d {
        let denom = self.t*self.t + x.t*x.t;
        Rall1d::new(self.t.atan2(x.t),
                    (x.t*self.grad - self.t*x.grad) / denom) }
    pub fn abs(&self) -> Rall1d {
        if self.t >= 0.0 { *self } else { -*self } }
}
impl std::ops::Add for Rall1d { type Output=Rall1d;
    fn add(self,o:Rall1d)->Rall1d{ Rall1d::new(self.t+o.t, self.grad+o.grad) } }
impl std::ops::Sub for Rall1d { type Output=Rall1d;
    fn sub(self,o:Rall1d)->Rall1d{ Rall1d::new(self.t-o.t, self.grad-o.grad) } }
impl std::ops::Neg for Rall1d { type Output=Rall1d;
    fn neg(self)->Rall1d{ Rall1d::new(-self.t, -self.grad) } }
impl std::ops::Mul for Rall1d { type Output=Rall1d;
    fn mul(self,o:Rall1d)->Rall1d{
        Rall1d::new(self.t*o.t, o.t*self.grad + self.t*o.grad) } }
impl std::ops::Div for Rall1d { type Output=Rall1d;
    fn div(self,o:Rall1d)->Rall1d{
        Rall1d::new(self.t/o.t,
                    (self.grad*o.t - self.t*o.grad) / (o.t*o.t)) } }
impl std::ops::Mul<f64> for Rall1d { type Output=Rall1d;
    fn mul(self,s:f64)->Rall1d{ Rall1d::new(self.t*s, self.grad*s) } }
impl std::ops::Div<f64> for Rall1d { type Output=Rall1d;
    fn div(self,s:f64)->Rall1d{ Rall1d::new(self.t/s, self.grad/s) } }
impl std::ops::Add<f64> for Rall1d { type Output=Rall1d;
    fn add(self,s:f64)->Rall1d{ Rall1d::new(self.t+s, self.grad) } }
impl std::ops::Sub<f64> for Rall1d { type Output=Rall1d;
    fn sub(self,s:f64)->Rall1d{ Rall1d::new(self.t-s, self.grad) } }
pub fn lin_comb(alfa: f64, a: Rall1d, beta: f64, b: Rall1d) -> Rall1d {
    a * alfa + b * beta }
pub fn diff(a: Rall1d, b: Rall1d, dt: f64) -> Rall1d { (b - a) / dt }
pub fn add_delta(a: Rall1d, da: Rall1d, dt: f64) -> Rall1d { a + da * dt }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn product_and_quotient_rules() {
        let x = Rall1d::new(2.0, 1.0);
        let y = x * x;
        assert_eq!((y.t, y.grad), (4.0, 4.0));
        let z = Rall1d::new(6.0, 1.0) / Rall1d::new(2.0, 1.0);
        assert_eq!(z.t, 3.0);
        assert!((z.grad - (1.0*2.0 - 6.0*1.0)/4.0).abs() < 1e-15);
        let s = Rall1d::new(0.0, 1.0).sin();
        assert_eq!((s.t, s.grad), (0.0, 1.0));
    }
}
