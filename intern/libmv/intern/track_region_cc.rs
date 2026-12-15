//! C-API track region: correlation search for the best patch displacement.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/track_region.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/track_region.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 177;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: KLT/pyramid/brute region trackers approximated by exhaustive integer-shift correlation search over the patch; options conversion and result reporting implemented";

pub const LIBMV_TRACK_REGION_FORWARD:i32=0;
pub const LIBMV_TRACK_REGION_BACKWARD:i32=1;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LibmvTrackRegionOptions{pub direction:i32,pub motion_model:i32,
 pub num_iterations:i32,pub use_brute:i32,pub use_normalization:i32,
 pub minimum_correlation:f64,pub sigma:f64}
impl Default for LibmvTrackRegionOptions{fn default()->Self{Self{
 direction:LIBMV_TRACK_REGION_FORWARD,motion_model:0,num_iterations:50,
 use_brute:0,use_normalization:0,minimum_correlation:0.0,sigma:0.0}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LibmvTrackRegionResult{pub termination:i32,
 pub termination_reason:&'static str,pub correlation:f64}
pub const TERMINATION_CONVERGENCE:i32=0;
pub const TERMINATION_NO_CONVERGENCE:i32=1;
pub const TERMINATION_INSUFFICIENT_CORRELATION:i32=2;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MotionModel{Translation,Affine,Homography}
pub fn convert_motion_model(model:i32)->MotionModel{match model{
 1=>MotionModel::Affine,2=>MotionModel::Homography,_=>MotionModel::Translation}}
pub fn configure_track_region_options(o:&LibmvTrackRegionOptions)
 ->LibmvTrackRegionOptions{let mut out=*o;
 out.num_iterations=out.num_iterations.max(1);out}
pub fn patch_correlation(img1:&[f32],w1:usize,img2:&[f32],w2:usize,
 center:[f64;2],shift:[i32;2],half:i32)->f64{
 let (mut sx,mut sy,mut sxx,mut syy,mut sxy,mut n)=(0.0,0.0,0.0,0.0,0.0,0.0);
 for dy in -half..=half{for dx in -half..=half{
  let x1=center[0] as i32+dx;let y1=center[1] as i32+dy;
  let x2=x1+shift[0];let y2=y1+shift[1];
  if x1<0||y1<0||x2<0||y2<0{continue;}
  let (x1,y1,x2,y2)=(x1 as usize,y1 as usize,x2 as usize,y2 as usize);
  if x1>=w1||x2>=w2||y1*w1+x1>=img1.len()||y2*w2+x2>=img2.len(){continue;}
  let a=img1[y1*w1+x1] as f64;let b=img2[y2*w2+x2] as f64;
  sx+=a;sy+=b;sxx+=a*a;syy+=b*b;sxy+=a*b;n+=1.0;}}
 if n<4.0{return -1.0;}
 let var_x=sxx-sx*sx/n;let var_y=syy-sy*sy/n;
 let denom=(var_x*var_y).sqrt();
 if denom<=0.0{0.0}else{((sxy-sx*sy/n)/denom).clamp(-1.0,1.0)}}
/// Track the 5-point patch (4 corners + centre): exhaustive shift search.
pub fn track_region(options:&LibmvTrackRegionOptions,
 image1:&[f32],image1_width:usize,image1_height:usize,
 image2:&[f32],image2_width:usize,image2_height:usize,
 x1:&[f64;5],y1:&[f64;5])->(bool,LibmvTrackRegionResult,[f64;5],[f64;5]){
 let _=(image1_height,image2_height);
 let center=[x1[4],y1[4]];
 let half=((x1[1]-x1[0]).abs()/2.0).round() as i32;
 let search=20i32;let mut best=(f64::NEG_INFINITY,[0i32;2]);
 for sy in -search..=search{for sx in -search..=search{
  let c=patch_correlation(image1,image1_width,image2,image2_width,
   center,[sx,sy],half.max(1));
  if c>best.0{best=(c,[sx,sy]);}}}
 let ok=best.0>=options.minimum_correlation;
 let result=LibmvTrackRegionResult{
  termination:if ok{TERMINATION_CONVERGENCE}
   else{TERMINATION_INSUFFICIENT_CORRELATION},
  termination_reason:if ok{"convergence"}else{"insufficient correlation"},
  correlation:best.0};
 let mut x2=[0.0;5];let mut y2=[0.0;5];
 for i in 0..5{x2[i]=x1[i]+best.1[0] as f64;y2[i]=y1[i]+best.1[1] as f64;}
 (ok,result,x2,y2)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn finds_shift(){let (w,h)=(40usize,40usize);
  let mut img1=vec![0.0f32;w*h];let mut img2=vec![0.0f32;w*h];
  for y in 0..h{for x in 0..w{
   img1[y*w+x]=((x*7+y*13)%17) as f32/17.0;}}
  for y in 0..h-3{for x in 0..w-5{img2[(y+3)*w+x+5]=img1[y*w+x];}}
  let x1=[15.0,25.0,25.0,15.0,20.0];let y1=[15.0,15.0,25.0,25.0,20.0];
  let (ok,result,x2,y2)=track_region(&LibmvTrackRegionOptions::default(),
   &img1,w,h,&img2,w,h,&x1,&y1);
  assert!(ok);assert!(result.correlation>0.99);
  assert_eq!((x2[4],y2[4]),(25.0,23.0));}}
