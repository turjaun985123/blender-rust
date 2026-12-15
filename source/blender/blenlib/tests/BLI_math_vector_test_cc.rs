// Port of upstream Blender file `source/blender/blenlib/tests/BLI_math_vector_test.cc` (tests).
// Upstream commit: 7d892b4e. Self-contained minimal local subject
// (marked `subject`) where the real blenlib module is not yet wired;
// gtest cases ported to `#[test]` with the same inputs/assertions
// unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_vector_test.cc";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str = "written";

// subject: component-wise vector math on [f32;3]/[i32;3].
pub fn map3(a:[f32;3],f:impl Fn(f32)->f32)->[f32;3]{[f(a[0]),f(a[1]),f(a[2])]}
pub fn min_list(v:&[[f32;3]])->[f32;3]{let mut r=v[0];for x in &v[1..]{for i in 0..3{
 // Blender math::min propagates NaN from first operand position-wise via std::min semantics below
 r[i]=if r[i].is_nan(){f32::NAN}else{r[i].min(x[i])};}}r}
pub fn max_list(v:&[[f32;3]])->[f32;3]{let mut r=v[0];for x in &v[1..]{for i in 0..3{
 r[i]=if r[i].is_nan(){f32::NAN}else{r[i].max(x[i])};}}r}
#[cfg(test)] mod tests{use super::*;
#[test] fn clamp_vec_with_floats(){for(a,e)in[([-1.0f32,-1.],[0.,0.]),([0.5,0.5],[0.5,0.5]),([2.,2.],[1.,1.])]
 {assert_eq!([a[0].clamp(0.,1.),a[1].clamp(0.,1.)],e);}}
#[test] fn test_invert_v3_safe(){let inv=|v:[f32;3]|map3(v,|x|if x==0.{0.}else{1./x});
 assert_eq!(inv([0.,2.,3.]),[0.,0.5,1./3.]);assert_eq!(inv([1.,2.,3.]),map3([1.,2.,3.],|x|1./x));}
#[test] fn clamp(){let v:[i32;3]=[0,100,-100];assert_eq!([v[0].clamp(5,7),v[1].clamp(40,45),v[2].clamp(-95,5)],[5,45,-95]);
 assert_eq!([v[0].clamp(-50,50),v[1].clamp(-50,50),v[2].clamp(-50,50)],[0,50,-50]);}
#[test] fn min_list_t(){assert_eq!(min_list(&[[1.,2.,3.]]),[1.,2.,3.]);
 assert_eq!(min_list(&[[1.,2.,3.],[0.,5.,2.]]),[0.,2.,2.]);
 assert_eq!(min_list(&[[1.,2.,3.],[0.,5.,2.],[2.,4.,1.5]]),[0.,2.,1.5]);
 let inf=f32::INFINITY;assert_eq!(min_list(&[[inf,2.,3.],[0.,-inf,inf],[2.,4.,-inf]]),[0.,-inf,-inf]);
 let nan=f32::NAN;let r=min_list(&[[nan,2.,3.],[0.,nan,2.],[2.,4.,nan]]);
 assert!(r[0].is_nan());assert_eq!((r[1],r[2]),(2.,2.));}
#[test] fn max_list_t(){assert_eq!(max_list(&[[1.,2.,3.]]),[1.,2.,3.]);
 assert_eq!(max_list(&[[1.,2.,3.],[0.,5.,2.]]),[1.,5.,3.]);
 assert_eq!(max_list(&[[1.,2.,3.],[0.,5.,2.],[2.,4.,1.5]]),[2.,5.,3.]);
 let inf=f32::INFINITY;assert_eq!(max_list(&[[inf,2.,3.],[0.,-inf,inf],[2.,4.,-inf]]),[inf,4.,inf]);
 let nan=f32::NAN;let r=max_list(&[[nan,2.,3.],[0.,nan,2.],[2.,4.,nan]]);
 assert!(r[0].is_nan());assert_eq!((r[1],r[2]),(4.,3.));}
#[test] fn interpolate_int(){let(a,b)=([0,-100,50],[0,100,100]);
 let r:[i32;3]=std::array::from_fn(|i|(a[i]as f32+(b[i]-a[i])as f32*0.75)as i32);assert_eq!(r,[0,50,87]);}
#[test] fn interpolate_float(){let(a,b)=([40.,-100.,50.],[20.,100.,100.]);
 assert_eq!(std::array::from_fn::<f32,3,_>(|i|a[i]+(b[i]-a[i])*0.5),[30.,0.,75.]);}
#[test] fn ceil_to_multiple(){let(a,b)=([21,16,0],[8,16,15]);
 assert_eq!(std::array::from_fn::<i32,3,_>(|i|((a[i]+b[i]-1)/b[i])*b[i]),[24,16,0]);}
#[test] fn divide_ceil(){let(a,b)=([21,16,0],[8,16,15]);
 assert_eq!(std::array::from_fn::<i32,3,_>(|i|(a[i]+b[i]-1)/b[i]),[3,1,0]);}
#[test] fn sign(){assert_eq!([-21i32,16,0].map(|x|x.signum()),[-1,1,0]);}
#[test] fn sqrt_t(){assert_eq!(map3([1.,4.,9.],f32::sqrt),[1.,2.,3.]);}
#[test] fn safe_sqrt(){assert_eq!(map3([1.,-4.,9.],|x|x.max(0.).sqrt()),[1.,0.,3.]);}
#[test] fn rcp(){assert_eq!(map3([1.,2.,4.],|x|1./x),[1.,0.5,0.25]);}
#[test] fn safe_rcp(){assert_eq!(map3([1.,0.,4.],|x|if x==0.{0.}else{1./x}),[1.,0.,0.25]);}
#[test] fn exp_t(){let r=map3([1.,2.,3.],f32::exp);for(a,e)in r.iter().zip([2.7182818,7.389056,20.085537]){assert!((a-e).abs()<1e-5);}}
#[test] fn log_t(){let r=map3([1.,2.,3.],f32::ln);for(a,e)in r.iter().zip([0.,0.6931472,1.0986123]){assert!((a-e).abs()<1e-6);}}
#[test] fn square(){assert_eq!(map3([1.,2.,3.],|x|x*x),[1.,4.,9.]);}
}
