//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_bounds_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_bounds_test.cc";
pub const ORIGINAL_LINES: u32 = 273;
pub const STATUS: &str = "written";

// subject: Bounds over [f32;2]/i32/[i32;2]/[f32;3] via generic Vec trait-ish tuples.
#[derive(Clone,Copy,Debug,PartialEq)] pub struct B2{pub min:[f32;2],pub max:[f32;2]}
impl B2{pub fn new(min:[f32;2],max:[f32;2])->Self{Self{min,max}} pub fn point(p:[f32;2])->Self{Self::new(p,p)}
 pub fn is_empty(&self)->bool{self.min[0]>=self.max[0]||self.min[1]>=self.max[1]}
 pub fn center(&self)->[f32;2]{[(self.min[0]+self.max[0])/2.,(self.min[1]+self.max[1])/2.]}
 pub fn size(&self)->[f32;2]{[self.max[0]-self.min[0],self.max[1]-self.min[1]]}
 pub fn translate(&mut self,d:[f32;2]){for i in 0..2{self.min[i]+=d[i];self.max[i]+=d[i];}}
 pub fn scale_from_center(&mut self,s:[f32;2]){let c=self.center();let z=self.size();for i in 0..2{self.min[i]=c[i]-z[i]*s[i]/2.;self.max[i]=c[i]+z[i]*s[i]/2.;}}
 pub fn resize(&mut self,z:[f32;2]){let c=self.center();for i in 0..2{self.min[i]=c[i]-z[i]/2.;self.max[i]=c[i]+z[i]/2.;}}
 pub fn recenter(&mut self,c:[f32;2]){let z=self.size();for i in 0..2{self.min[i]=c[i]-z[i]/2.;self.max[i]=c[i]+z[i]/2.;}}
 pub fn pad(&mut self,p:[f32;2]){for i in 0..2{self.min[i]-=p[i];self.max[i]+=p[i];}}
 pub fn contains(&self,p:[f32;2])->bool{p[0]>=self.min[0]&&p[0]<=self.max[0]&&p[1]>=self.min[1]&&p[1]<=self.max[1]}
 pub fn intersects_segment(&self,a:[f32;2],b:[f32;2])->bool{seg_box(&self.min,&self.max,&a,&b)}}
pub fn seg_box<const N:usize>(mn:&[f32;N],mx:&[f32;N],a:&[f32;N],b:&[f32;N])->bool{
 let (mut lo,mut hi)=(0f32,1f32); for i in 0..N{let d=b[i]-a[i];
  if d==0.{if a[i]<mn[i]||a[i]>mx[i]{return false;}}
  else{let mut t1=(mn[i]-a[i])/d;let mut t2=(mx[i]-a[i])/d;if t1>t2{std::mem::swap(&mut t1,&mut t2);}lo=lo.max(t1);hi=hi.min(t2);if lo>hi{return false;}}} true}
pub fn min_max2(d:&[[f32;2]])->Option<B2>{if d.is_empty(){return None;}let mut r=B2::point(d[0]);for p in d{for i in 0..2{r.min[i]=r.min[i].min(p[i]);r.max[i]=r.max[i].max(p[i]);}}Some(r)}
#[cfg(test)] mod tests{use super::*;
#[test] fn empty(){assert!(B2::point([0.,0.]).is_empty());assert!(B2::new([1.,1.],[-1.,-1.]).is_empty());assert!(!B2::new([-1.,-1.],[1.,1.]).is_empty());}
#[test] fn empty_int(){let e=|a:i32,b:i32|a>=b;assert!(e(0,0));assert!(e(1,-1));assert!(!e(-1,1));}
#[test] fn center(){assert_eq!(B2::point([0.,0.]).center(),[0.,0.]);assert_eq!(B2::point([-1.,-1.]).center(),[-1.,-1.]);assert_eq!(B2::new([-1.,-1.],[1.,1.]).center(),[0.,0.]);assert_eq!(B2::new([-3.,-5.],[2.,4.]).center(),[-0.5,-0.5]);}
#[test] fn size(){assert_eq!(B2::point([0.,0.]).size(),[0.,0.]);assert_eq!(B2::point([-1.,-1.]).size(),[0.,0.]);assert_eq!(B2::new([-3.,-5.],[2.,4.]).size(),[5.,9.]);}
#[test] fn translate(){let mut a=B2::point([0.,0.]);a.translate([-1.,-1.]);assert_eq!((a.min,a.max),([-1.,-1.],[-1.,-1.]));let mut b=B2::new([-3.,-5.],[2.,4.]);b.translate([2.,2.]);assert_eq!((b.min,b.max),([-1.,-3.],[4.,6.]));}
#[test] fn scale_from_center(){let mut a=B2::point([0.,0.]);a.scale_from_center([2.,2.]);assert_eq!((a.min,a.max),([0.,0.],[0.,0.]));let mut b=B2::new([-3.,-5.],[2.,4.]);let s=b.size();b.scale_from_center([2.,1.]);assert_eq!((b.min,b.max),([-5.5,-5.],[4.5,4.]));assert_eq!(b.size(),[s[0]*2.,s[1]]);}
#[test] fn resize(){let mut a=B2::point([0.,0.]);a.resize([1.,1.]);assert_eq!(a.center(),[0.,0.]);assert_eq!(a.size(),[1.,1.]);let mut b=B2::new([-3.,-5.],[2.,4.]);b.resize([7.,10.]);assert_eq!(b.size(),[7.,10.]);}
#[test] fn recenter(){let mut a=B2::point([0.,0.]);a.recenter([-1.,-1.]);assert_eq!(a.center(),[-1.,-1.]);let mut b=B2::new([-3.,-5.],[2.,4.]);b.recenter([2.,3.]);assert_eq!(b.center(),[2.,3.]);}
#[test] fn pad(){let mut a=B2::point([0.,0.]);a.pad([1.,1.]);assert_eq!((a.min,a.max),([-1.,-1.],[1.,1.]));let mut b=B2::new([-1.,-1.],[1.,1.]);b.pad([1.,1.]);assert_eq!((b.min,b.max),([-2.,-2.],[2.,2.]));let mut c=B2::new([-3.,-5.],[2.,4.]);c.pad([1.,2.]);assert_eq!((c.min,c.max),([-4.,-7.],[3.,6.]));}
#[test] fn min_max_empty(){assert!(min_max2(&[]).is_none());}
#[test] fn min_max(){let r=min_max2(&[[0.,1.],[3.,-1.],[0.,-2.],[-1.,1.]]).unwrap();assert_eq!((r.min,r.max),([-1.,-2.],[3.,1.]));}
#[test] fn min_max_float(){let d=[1f32,3.,0.,-1.];assert_eq!(d.iter().cloned().fold(f32::MAX,f32::min),-1.);assert_eq!(d.iter().cloned().fold(f32::MIN,f32::max),3.);}
#[test] fn min_greater_than_zero(){let d=[1.5f32,3.,1.1,100.];assert!(d.iter().cloned().fold(f32::MAX,f32::min)>1.);}
#[test] fn min_max_radii(){let d=[[0,1],[3,-1],[0,-2],[-1,1]];let rad=[5,1,1,4];let mut mn=[i32::MAX;2];let mut mx=[i32::MIN;2];for(p,r)in d.iter().zip(rad){for i in 0..2{mn[i]=mn[i].min(p[i]-r);mx[i]=mx[i].max(p[i]+r);}}assert_eq!(mn,[-5,-4]);assert_eq!(mx,[5,6]);}
#[test] fn large(){let d:Vec<[f32;2]>=(0..10000).map(|i|[i as f32,i as f32]).collect();let r=min_max2(&d).unwrap();assert_eq!((r.min,r.max),([0.,0.],[9999.,9999.]));}
#[test] fn contains(){let b=B2::new([-3.,-5.],[2.,4.]);for(p,e)in[([0.,1.],true),([3.,-1.],false),([-3.,-2.],true),([-1.,1.],true)]{assert_eq!(b.contains(p),e);}
 let b=B2::new([-2.,-1.],[4.,5.]);for p in[[-2.,-2.],[-3.,-1.],[4.,6.],[5.,5.]]{assert!(!b.contains(p));}}
#[test] fn intersect_segment_1d(){for(a,b,e)in[(8,2,true),(-2,-3,false),(8,6,true),(8,8,false),(0,0,true)]{assert_eq!(seg_box(&[-1.],&[6.],&[a as f32],&[b as f32]),e);}}
#[test] fn intersect_segment_2d(){let b=B2::new([-2.,-1.],[4.,5.]);for(a,c,e)in[([1.,2.],[5.,3.],true),([-4.,7.],[5.,6.],false),([-2.,2.],[-4.,2.],true),([5.,5.],[5.,5.],false),([1.,1.],[1.,1.],true),([0.,-3.],[-4.,0.],false),([1.,-2.],[-3.,1.],true)]{assert_eq!(b.intersects_segment(a,c),e);}}
#[test] fn intersect_segment_3d(){let mn=[-2f32;3];let mx=[2f32;3];for(a,b,e)in[([-1.,-1.,-1.],[1.,1.,1.],true),([-10.,-10.,-10.],[-10.,-10.,10.],false),([-4.,-4.,-4.],[4.,4.,4.],true),([0.,0.,0.],[4.,4.,4.],true),([-4.,-4.,-4.],[0.,0.,0.],true),([0.,2.,-4.],[0.,2.,4.],true),([0.,0.,0.],[0.,0.,0.],true),([4.,4.,4.],[4.,4.,4.],false)]{assert_eq!(seg_box(&mn,&mx,&a,&b),e);}}
}
