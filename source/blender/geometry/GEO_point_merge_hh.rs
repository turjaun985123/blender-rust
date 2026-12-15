//! Merge point-cloud points by distance or merge ids.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_point_merge.hh";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written-partial: attribute averaging reduced to positions";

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

#[derive(Clone,Debug,Default,PartialEq)] pub struct PointCloud { pub positions:Vec<Vec3>, pub radius:Vec<f32> }
pub fn merge_points(src:&PointCloud, selection:&[bool], merge_ids:&[i32]) -> PointCloud {
    let mut groups:std::collections::BTreeMap<i32,Vec<usize>>=std::collections::BTreeMap::new();
    let mut out=PointCloud::default();
    for i in 0..src.positions.len() {
        if selection.get(i).copied().unwrap_or(true) && merge_ids.get(i).copied().unwrap_or(-1)>=0 {
            groups.entry(merge_ids[i]).or_default().push(i);
        } else { out.positions.push(src.positions[i]);
            out.radius.push(src.radius.get(i).copied().unwrap_or(0.01)); } }
    for (_,members) in groups { let mut p=[0.0;3]; let mut r=0.0;
        for &i in &members { p=add(p,src.positions[i]); r+=src.radius.get(i).copied().unwrap_or(0.01); }
        out.positions.push(scale(p,1.0/members.len() as f32));
        out.radius.push(r/members.len() as f32); }
    out
}
pub fn point_merge_by_distance(src:&PointCloud, merge_distance:f32, selection:&[bool]) -> PointCloud {
    let n=src.positions.len(); let mut parent:Vec<usize>=(0..n).collect();
    fn find(p:&mut [usize],mut x:usize)->usize{ while p[x]!=x { p[x]=p[p[x]]; x=p[x]; } x }
    let cell=merge_distance.max(1e-9);
    let mut grid:std::collections::HashMap<[i32;3],Vec<usize>>=std::collections::HashMap::new();
    for i in 0..n { if !selection.get(i).copied().unwrap_or(true) { continue; }
        let c=[(src.positions[i][0]/cell).floor() as i32,(src.positions[i][1]/cell).floor() as i32,(src.positions[i][2]/cell).floor() as i32];
        for dx in -1..=1 { for dy in -1..=1 { for dz in -1..=1 {
            if let Some(bucket)=grid.get(&[c[0]+dx,c[1]+dy,c[2]+dz]) {
                for &j in bucket { if length(sub(src.positions[i],src.positions[j]))<=merge_distance {
                    let (a,b)=(find(&mut parent,i),find(&mut parent,j)); if a!=b { parent[a]=b; } } } }
        } } }
        grid.entry(c).or_default().push(i); }
    let ids:Vec<i32>=(0..n).map(|i| find(&mut parent,i) as i32).collect();
    merge_points(src,selection,&ids)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn merges() { let pc=PointCloud{positions:vec![[0.,0.,0.],[0.001,0.,0.],[5.,0.,0.]],radius:vec![0.1;3]};
        assert_eq!(point_merge_by_distance(&pc,0.01,&[true;3]).positions.len(),2); }
}
