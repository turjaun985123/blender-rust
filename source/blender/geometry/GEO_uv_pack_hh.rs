//! Pack UV islands into the unit square.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_uv_pack.hh";
pub const ORIGINAL_LINES: u32 = 180;
pub const STATUS: &str = "written-partial: occupancy/overlap-merger packing replaced by skyline AABB packer; convex/concave shapes approximated by AABB";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum MarginMethod { Scaled=0, Add=1, Fraction=2 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum RotationMethod {
    None=0, AxisAligned=1, AxisAlignedX=2, AxisAlignedY=3, Cardinal=4, Any=5 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum ShapeMethod { Aabb=0, Convex=1, Concave=2 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum PinMethod {
    None=0, Ignore=1, LockRotation=2, LockRotationScale=3, LockScale=4, LockAll=5 }
#[derive(Clone,Debug)]
pub struct UVPackIslandParams { pub rotate_method:RotationMethod, pub scale_to_fit:bool,
    pub only_selected_uvs:bool, pub only_selected_faces:bool, pub use_seams:bool,
    pub correct_aspect:bool, pub pin_method:PinMethod, pub pin_unselected:bool,
    pub merge_overlap:bool, pub margin:f32, pub margin_method:MarginMethod,
    pub udim_base_offset:Vec2, pub target_extent:f32, pub target_aspect_y:f32,
    pub shape_method:ShapeMethod }
impl Default for UVPackIslandParams { fn default()->Self{ Self{
    rotate_method:RotationMethod::Cardinal,scale_to_fit:true,only_selected_uvs:false,
    only_selected_faces:false,use_seams:true,correct_aspect:true,pin_method:PinMethod::None,
    pin_unselected:false,merge_overlap:false,margin:0.0,margin_method:MarginMethod::Scaled,
    udim_base_offset:[0.,0.],target_extent:1.0,target_aspect_y:1.0,shape_method:ShapeMethod::Aabb} } }
#[derive(Clone,Debug,Default)]
pub struct PackIsland { pub aspect_y:f32, pub pinned:bool, pub pre_translate:Vec2,
    pub angle:f32, pub caller_index:i32, pub triangle_vertices:Vec<Vec2>,
    pub pivot:Vec2, pub half_diagonal:Vec2 }
impl PackIsland {
    pub fn new(caller_index:i32)->Self{ Self{aspect_y:1.0,caller_index,..Default::default()} }
    pub fn add_triangle(&mut self,a:Vec2,b:Vec2,c:Vec2){
        self.triangle_vertices.extend([a,b,c]); self.calculate_pivot(); }
    pub fn add_polygon(&mut self,uvs:&[Vec2]){
        for i in 1..uvs.len().saturating_sub(1) { self.add_triangle(uvs[0],uvs[i],uvs[i+1]); } }
    fn calculate_pivot(&mut self){
        let (mut lo,mut hi)=([f32::MAX;2],[f32::MIN;2]);
        for v in &self.triangle_vertices { for k in 0..2 { lo[k]=lo[k].min(v[k]); hi[k]=hi[k].max(v[k]); } }
        if self.triangle_vertices.is_empty() { return; }
        self.pivot=[(lo[0]+hi[0])/2.0,(lo[1]+hi[1])/2.0];
        self.half_diagonal=[(hi[0]-lo[0])/2.0,(hi[1]-lo[1])/2.0]; }
    pub fn bounds(&self)->(Vec2,Vec2){
        ([self.pivot[0]-self.half_diagonal[0],self.pivot[1]-self.half_diagonal[1]],
         [self.pivot[0]+self.half_diagonal[0],self.pivot[1]+self.half_diagonal[1]]) }
    pub fn can_rotate(&self,params:&UVPackIslandParams)->bool{
        params.rotate_method!=RotationMethod::None
        && !(self.pinned&&matches!(params.pin_method,PinMethod::LockRotation|PinMethod::LockRotationScale|PinMethod::LockAll)) }
    pub fn can_scale(&self,params:&UVPackIslandParams)->bool{
        !(self.pinned&&matches!(params.pin_method,PinMethod::LockScale|PinMethod::LockRotationScale|PinMethod::LockAll)) }
    pub fn can_translate(&self,params:&UVPackIslandParams)->bool{
        !(self.pinned&&params.pin_method==PinMethod::LockAll) }
    /// 2x2 matrix (row-major) rotating by angle and scaling, aspect-corrected.
    pub fn build_transformation(&self,scale:f32,angle:f64)->[[f32;2];2]{
        let (s,c)=(angle.sin() as f32,angle.cos() as f32);
        [[scale*c,-scale*s/self.aspect_y.max(1e-9)],[scale*s*self.aspect_y,scale*c]] }
}
pub fn mul_v2_m2_add_v2v2(mat:&[[f32;2];2],a:Vec2,b:Vec2)->Vec2{
    [mat[0][0]*a[0]+mat[0][1]*a[1]+b[0],mat[1][0]*a[0]+mat[1][1]*a[1]+b[1]] }
/// Skyline packer: sort by height desc, place into lowest skyline segment,
/// binary-search the uniform scale that fits target extent. Returns scale.
pub fn pack_islands(islands:&mut [PackIsland], params:&UVPackIslandParams) -> f32 {
    // Pre-rotation for axis alignment.
    for isl in islands.iter_mut() { if isl.can_rotate(params) {
        let (w,h)=(isl.half_diagonal[0]*2.0,isl.half_diagonal[1]*2.0);
        isl.angle=match params.rotate_method {
            RotationMethod::AxisAlignedX if h>w=>std::f32::consts::FRAC_PI_2,
            RotationMethod::AxisAlignedY if w>h=>std::f32::consts::FRAC_PI_2,
            _=>0.0 }; } }
    let margin=match params.margin_method { MarginMethod::Fraction=>params.margin,
        _=>params.margin };
    let size=|isl:&PackIsland,scale:f32| -> Vec2 {
        let (w,h)=(isl.half_diagonal[0]*2.0*scale,isl.half_diagonal[1]*2.0*scale);
        let (w,h)=if (isl.angle.abs()-std::f32::consts::FRAC_PI_2).abs()<0.01 {(h,w)} else {(w,h)};
        [w+2.0*margin,h+2.0*margin] };
    let try_pack=|scale:f32,islands:&[PackIsland]| -> Option<Vec<Vec2>> {
        let mut order:Vec<usize>=(0..islands.len()).collect();
        order.sort_by(|a,b| size(&islands[*b],scale)[1]
            .partial_cmp(&size(&islands[*a],scale)[1]).unwrap_or(std::cmp::Ordering::Equal));
        let mut skyline:Vec<(f32,f32)>=vec![(0.0,0.0)]; // (x_start, y)
        let mut placed=vec![[0.0;2];islands.len()];
        for idx in order { let s=size(&islands[idx],scale);
            if s[0]>params.target_extent||s[1]>params.target_extent { return None; }
            // Find skyline position minimizing resulting height.
            let mut best:Option<(f32,f32)>=None;
            for &(x,_) in &skyline { if x+s[0]>params.target_extent+1e-6 { continue; }
                let y=skyline.iter().filter(|(sx,_)| *sx<x+s[0])
                    .map(|(_,sy)| *sy).fold(0.0f32,f32::max);
                if y+s[1]<=params.target_extent+1e-6
                    && best.map(|(_,by)| y<by).unwrap_or(true) { best=Some((x,y)); } }
            let (x,y)=best?;
            placed[idx]=[x+margin,y+margin];
            skyline.push((x,y+s[1])); skyline.push((x+s[0],y));
            skyline.sort_by(|a,b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        }
        Some(placed)
    };
    let mut scale=1.0;
    if params.scale_to_fit {
        let (mut lo,mut hi)=(0.0f32,1.0f32);
        while try_pack(hi,islands).is_some() && hi<1e6 { lo=hi; hi*=2.0; }
        for _ in 0..40 { let mid=(lo+hi)/2.0;
            if try_pack(mid,islands).is_some() { lo=mid; } else { hi=mid; } }
        scale=lo;
    }
    if let Some(placed)=try_pack(scale,islands) {
        for (isl,pos) in islands.iter_mut().zip(placed) {
            if isl.can_translate(params) { isl.pre_translate=
                [pos[0]+params.udim_base_offset[0],pos[1]+params.udim_base_offset[1]]; } }
    }
    scale
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn packs_two() { let mut a=PackIsland::new(0);
        a.add_polygon(&[[0.,0.],[0.4,0.],[0.4,0.4],[0.,0.4]]);
        let mut b=PackIsland::new(1);
        b.add_polygon(&[[0.,0.],[0.4,0.],[0.4,0.4],[0.,0.4]]);
        let mut islands=vec![a,b];
        let scale=pack_islands(&mut islands,&UVPackIslandParams::default());
        assert!(scale>0.0); }
}
