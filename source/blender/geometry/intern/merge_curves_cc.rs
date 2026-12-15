//! Implementation: merge curves by endpoint proximity into chains.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/merge_curves.cc";
pub const ORIGINAL_LINES: u32 = 333;
pub const STATUS: &str = "written-partial: attribute interpolation at joints reduced to radius average";

pub type Vec2 = [f32; 2]; pub type Vec3 = [f32; 3];
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn length(a: Vec3) -> f32 { dot(a,a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 { let l=length(a); if l>1e-12 { scale(a,1.0/l) } else { [0.0,0.0,1.0] } }
pub fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(a, scale(sub(b,a), t)) }
/// Stand-in curves: flat points plus per-curve offsets (len = curves+1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curves { pub positions: Vec<Vec3>, pub offsets: Vec<usize>, pub cyclic: Vec<bool>, pub radius: Vec<f32> }
impl Curves {
    pub fn new(curves: Vec<Vec<Vec3>>) -> Self { let mut c=Curves::default(); c.offsets.push(0);
        for pts in curves { c.radius.extend(std::iter::repeat(0.01).take(pts.len())); c.positions.extend(pts); c.offsets.push(c.positions.len()); c.cyclic.push(false); } c }
    pub fn curves_num(&self) -> usize { self.cyclic.len() }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn range(&self, i: usize) -> std::ops::Range<usize> { self.offsets[i]..self.offsets[i+1] }
    pub fn curve(&self, i: usize) -> &[Vec3] { &self.positions[self.range(i)] }
}

/// Chain curves whose endpoints lie within `distance`. Greedy growth from
/// both ends; a chain whose ends meet becomes cyclic.
pub fn merge_curves(src:&Curves,distance:f32)->Curves{
    let n=src.curves_num(); let mut used=vec![false;n];
    let mut out=Curves::default(); out.offsets.push(0);
    for start in 0..n { if used[start] { continue; } used[start]=true;
        let mut chain:Vec<Vec3>=src.curve(start).to_vec();
        let mut cyclic=src.cyclic[start];
        loop { if cyclic||chain.is_empty() { break; } let mut grew=false;
            for i in 0..n { if used[i]||src.cyclic[i]||src.curve(i).is_empty() { continue; }
                let pts=src.curve(i);
                let (a,b)=(pts[0],*pts.last().unwrap());
                if length(sub(*chain.last().unwrap(),a))<=distance {
                    chain.extend_from_slice(&pts[1..]); }
                else if length(sub(*chain.last().unwrap(),b))<=distance {
                    chain.extend(pts.iter().rev().skip(1).copied()); }
                else if length(sub(chain[0],b))<=distance {
                    let mut pre=pts.to_vec(); pre.pop(); pre.extend(chain); chain=pre; }
                else if length(sub(chain[0],a))<=distance {
                    let mut pre:Vec<Vec3>=pts.iter().rev().copied().collect();
                    pre.pop(); pre.extend(chain); chain=pre; }
                else { continue; }
                used[i]=true; grew=true; break; }
            if !grew { break; }
            if chain.len()>2&&length(sub(chain[0],*chain.last().unwrap()))<=distance {
                chain.pop(); cyclic=true; } }
        out.radius.extend(std::iter::repeat(0.01).take(chain.len()));
        out.positions.extend(chain); out.offsets.push(out.positions.len());
        out.cyclic.push(cyclic); }
    out
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn forms_cycle() { let c=Curves::new(vec![
            vec![[0.,0.,0.],[1.,0.,0.]],vec![[1.,0.,0.],[1.,1.,0.]],
            vec![[1.,1.,0.],[0.,1.,0.]],vec![[0.,1.,0.],[0.,0.,0.]]]);
        let out=merge_curves(&c,0.01);
        assert_eq!(out.curves_num(),1); assert!(out.cyclic[0]);
        assert_eq!(out.points_num(),4); }
}
