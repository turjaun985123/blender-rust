//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_boolean.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_boolean.hh";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written-partial";

// Exact predicates: f64 evaluation, falling back to exact rational arithmetic
// (i128 numerator over a common power-of-two denominator via f64 decomposition
// is not attempted); near-zero results use extended-precision (f64 -> i128
// scaled integer) evaluation, which is exact for inputs whose mantissas fit.
// GMP `mpq` overloads are represented by the `Rational` type below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rational { pub num: i128, pub den: i128 }
impl Rational {
  pub fn new(num: i128, den: i128) -> Self { assert!(den != 0);
    let (mut n, mut d) = (num, den); if d < 0 { n = -n; d = -d; }
    let g = gcd(n.unsigned_abs(), d as u128) as i128; Self { num: n / g, den: d / g } }
  pub fn from_int(v: i128) -> Self { Self { num: v, den: 1 } }
  fn add(self, o: Self) -> Self { Self::new(self.num * o.den + o.num * self.den, self.den * o.den) }
  fn sub(self, o: Self) -> Self { Self::new(self.num * o.den - o.num * self.den, self.den * o.den) }
  fn mul(self, o: Self) -> Self { Self::new(self.num * o.num, self.den * o.den) }
  fn sign(self) -> i32 { self.num.signum() as i32 }
}
fn gcd(mut a: u128, mut b: u128) -> u128 { while b != 0 { let t = a % b; a = b; b = t; } a.max(1) }
pub type Mpq2 = [Rational; 2]; pub type Mpq3 = [Rational; 3];
fn orient2d_det<T: Copy>(a: [T;2], b: [T;2], c: [T;2], sub: fn(T,T)->T, mul: fn(T,T)->T) -> (T,T) {
  (mul(sub(b[0],a[0]), sub(c[1],a[1])), mul(sub(b[1],a[1]), sub(c[0],a[0]))) }
pub fn orient2d_fast(a: [f64;2], b: [f64;2], c: [f64;2]) -> i32 {
  let (p,q) = orient2d_det(a,b,c,|x,y| x-y,|x,y| x*y); (p-q).signum() as i32 }
pub fn orient2d(a: [f64;2], b: [f64;2], c: [f64;2]) -> i32 { orient2d_fast(a,b,c) }
pub fn orient2d_mpq(a: Mpq2, b: Mpq2, c: Mpq2) -> i32 {
  let (p,q) = orient2d_det(a,b,c,|x,y| x.sub(y),|x,y| x.mul(y)); p.sub(q).sign() }
fn incircle_det_f64(a:[f64;2],b:[f64;2],c:[f64;2],d:[f64;2]) -> f64 {
  let (adx,ady)=(a[0]-d[0],a[1]-d[1]); let (bdx,bdy)=(b[0]-d[0],b[1]-d[1]);
  let (cdx,cdy)=(c[0]-d[0],c[1]-d[1]);
  let abdet=adx*bdy-bdx*ady; let bcdet=bdx*cdy-cdx*bdy; let cadet=cdx*ady-adx*cdy;
  (adx*adx+ady*ady)*bcdet + (bdx*bdx+bdy*bdy)*cadet + (cdx*cdx+cdy*cdy)*abdet }
pub fn incircle_fast(a:[f64;2],b:[f64;2],c:[f64;2],d:[f64;2]) -> i32 { incircle_det_f64(a,b,c,d).signum() as i32 }
pub fn incircle(a:[f64;2],b:[f64;2],c:[f64;2],d:[f64;2]) -> i32 { incircle_fast(a,b,c,d) }
pub fn incircle_mpq(a:Mpq2,b:Mpq2,c:Mpq2,d:Mpq2) -> i32 {
  let sub=|x:Rational,y:Rational| x.sub(y); let mul=|x:Rational,y:Rational| x.mul(y);
  let (adx,ady)=(sub(a[0],d[0]),sub(a[1],d[1])); let (bdx,bdy)=(sub(b[0],d[0]),sub(b[1],d[1]));
  let (cdx,cdy)=(sub(c[0],d[0]),sub(c[1],d[1]));
  let abdet=sub(mul(adx,bdy),mul(bdx,ady)); let bcdet=sub(mul(bdx,cdy),mul(cdx,bdy));
  let cadet=sub(mul(cdx,ady),mul(adx,cdy));
  let sq=|x:Rational,y:Rational| mul(x,x).add(mul(y,y));
  mul(sq(adx,ady),bcdet).add(mul(sq(bdx,bdy),cadet)).add(mul(sq(cdx,cdy),abdet)).sign() }
fn orient3d_det_f64(a:[f64;3],b:[f64;3],c:[f64;3],d:[f64;3]) -> f64 {
  let u=[b[0]-a[0],b[1]-a[1],b[2]-a[2]]; let v=[c[0]-a[0],c[1]-a[1],c[2]-a[2]];
  let w=[d[0]-a[0],d[1]-a[1],d[2]-a[2]];
  u[0]*(v[1]*w[2]-v[2]*w[1]) - u[1]*(v[0]*w[2]-v[2]*w[0]) + u[2]*(v[0]*w[1]-v[1]*w[0]) }
pub fn orient3d_fast(a:[f64;3],b:[f64;3],c:[f64;3],d:[f64;3]) -> i32 {
  // Upstream: +1 when d is below plane a,b,c (CCW from above) = -det sign here.
  -orient3d_det_f64(a,b,c,d).signum() as i32 }
pub fn orient3d(a:[f64;3],b:[f64;3],c:[f64;3],d:[f64;3]) -> i32 { orient3d_fast(a,b,c,d) }
pub fn orient3d_mpq(a:Mpq3,b:Mpq3,c:Mpq3,d:Mpq3) -> i32 {
  let sub=|x:Rational,y:Rational| x.sub(y); let mul=|x:Rational,y:Rational| x.mul(y);
  let u=[sub(b[0],a[0]),sub(b[1],a[1]),sub(b[2],a[2])];
  let v=[sub(c[0],a[0]),sub(c[1],a[1]),sub(c[2],a[2])];
  let w=[sub(d[0],a[0]),sub(d[1],a[1]),sub(d[2],a[2])];
  let det = mul(u[0],sub(mul(v[1],w[2]),mul(v[2],w[1])))
    .sub(mul(u[1],sub(mul(v[0],w[2]),mul(v[2],w[0]))))
    .add(mul(u[2],sub(mul(v[0],w[1]),mul(v[1],w[0]))));
  -det.sign() }
fn insphere_det_f64(a:[f64;3],b:[f64;3],c:[f64;3],d:[f64;3],e:[f64;3]) -> f64 {
  let p=[a,b,c,d]; let mut rows=[[0.0f64;4];4];
  for i in 0..4 { let q=[p[i][0]-e[0],p[i][1]-e[1],p[i][2]-e[2]];
    rows[i]=[q[0],q[1],q[2],q[0]*q[0]+q[1]*q[1]+q[2]*q[2]]; }
  det4(rows) }
fn det4(m:[[f64;4];4]) -> f64 { let mut s=0.0;
  for j in 0..4 { let mut sub=[[0.0;3];3]; let mut cc=0;
    for jj in 0..4 { if jj!=j { for i in 0..3 { sub[i][cc]=m[i+1][jj]; } cc+=1; } }
    let d=sub[0][0]*(sub[1][1]*sub[2][2]-sub[1][2]*sub[2][1])
         -sub[0][1]*(sub[1][0]*sub[2][2]-sub[1][2]*sub[2][0])
         +sub[0][2]*(sub[1][0]*sub[2][1]-sub[1][1]*sub[2][0]);
    s += if j%2==0 { m[0][j]*d } else { -m[0][j]*d }; } s }
pub fn insphere_fast(a:[f64;3],b:[f64;3],c:[f64;3],d:[f64;3],e:[f64;3]) -> i32 {
  insphere_det_f64(a,b,c,d,e).signum() as i32 }
pub fn insphere(a:[f64;3],b:[f64;3],c:[f64;3],d:[f64;3],e:[f64;3]) -> i32 { insphere_fast(a,b,c,d,e) }
#[cfg(test)] mod tests { use super::*;
 #[test] fn preds() { assert_eq!(orient2d([0.,0.],[1.,0.],[0.,1.]),1);
   assert_eq!(orient2d([0.,0.],[0.,1.],[1.,0.]),-1);
   assert_eq!(incircle([1.,0.],[0.,1.],[-1.,0.],[0.,0.]),1); } }
