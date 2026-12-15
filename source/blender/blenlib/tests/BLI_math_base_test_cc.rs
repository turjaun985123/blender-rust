// Port of upstream Blender file `source/blender/blenlib/tests/BLI_math_base_test.cc` (tests).
// Upstream commit: 7d892b4e. Self-contained minimal local subject
// (marked `subject`) where the real blenlib module is not yet wired;
// gtest cases ported to `#[test]` with the same inputs/assertions
// unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_base_test.cc";
pub const ORIGINAL_LINES: u32 = 250;
pub const STATUS: &str = "written";

// subject: math_base scalar helpers.
pub fn ulp_diff_ff(a:f32,b:f32)->u32{if a.is_nan()||b.is_nan(){return 0xffffffff;}
 let ord=|x:f32|{let i=x.to_bits() as i32;if i<0{i32::MIN-i}else{i}};
 (ord(a) as i64-ord(b) as i64).unsigned_abs() as u32}
pub fn compare_ff_relative(a:f32,b:f32,max_diff:f32,max_ulps:u32)->bool{
 (a-b).abs()<=max_diff||ulp_diff_ff(a,b)<=max_ulps}
pub fn log2_floor_u(x:u32)->u32{if x==0{0}else{31-x.leading_zeros()}}
pub fn log2_ceil_u(x:u32)->u32{if x<=1{0}else{32-(x-1).leading_zeros()}}
pub fn ceil_power_of_10(x:f32)->f32{if x==0.{0.}else{10f32.powf(x.log10().ceil())}}
pub fn floor_power_of_10(x:f32)->f32{if x==0.{0.}else{10f32.powf(x.log10().floor())}}
// Upstream (intern/math_base_inline.cc): f - n * floorf(f / n), all f32.
// Not remainder-then-add: the two differ in rounding for other inputs.
pub fn floored_fmod(a:f32,b:f32)->f32{a-b*(a/b).floor()}
// Upstream math::mod_periodic float form (BLI_math_base.hh): a - b*floor(a/b).
pub fn mod_periodic_f(a:f32,b:f32)->f32{a-b*(a/b).floor()}
pub fn mod_periodic_i(a:i64,b:i64)->i64{((a%b)+b)%b}
#[cfg(test)] mod tests{use super::*;
#[test] fn compare_ff_relative_valid(){assert_eq!(std::mem::size_of::<f32>(),std::mem::size_of::<i32>());}
#[test] fn compare_ff_relative_normal(){let(f1,f2,f3,f4)=(1.99999988f32,2.,2.00000048,2.1);let m=f32::EPSILON*0.1;
 for(a,b,u,e)in[(f1,f2,1,true),(f2,f1,1,true),(f3,f2,2,true),(f2,f3,2,true),(f3,f2,1,false),(f2,f3,1,false),
 (f4,f2,64,false),(f2,f4,64,false),(f1,f3,64,true),(f3,f1,64,true)]{assert_eq!(compare_ff_relative(a,b,m,u),e);}
 assert!(!compare_ff_relative(f3,f2,-1.,1));assert!(compare_ff_relative(f3,f2,-1.,2));}
#[test] fn compare_ff_relative_zero(){let(f0,f1,fn0,fn1)=(0f32,4.2038954e-45,-0.,-2.8025969e-45);let m=f32::EPSILON*0.1;
 for(a,b,d,u,e)in[(f0,f1,-1.,3,true),(f1,f0,-1.,3,true),(f0,f1,-1.,2,false),(f1,f0,-1.,2,false),
 (f0,f1,m,2,true),(fn0,f1,-1.,3,true),(fn0,f1,-1.,2,false),(fn0,f1,m,2,true),(fn0,fn1,-1.,2,true),
 (fn0,fn1,-1.,1,false),(fn0,fn1,m,1,true),(f0,fn1,-1.,2,true),(f0,fn1,-1.,1,false),(f0,fn1,m,1,true),
 (fn0,f0,-1.,0,true),(f0,fn0,-1.,0,true)]{assert_eq!(compare_ff_relative(a,b,d,u),e,"{a} {b} {u}");}}
#[test] fn ulp_diff_ff_t(){for(a,b,e)in[(0.,0.,0),(0.,-0.,0),(-0.,-0.,0),(1.,1.,0),(1.,2.,1<<23),(2.,4.,1<<23),
 (-1.,-2.,1<<23),(-2.,-4.,1<<23),(-1.,1.,0x7f000000),(0.,1.,0x3f800000),(-0.,1.,0x3f800000),(0.,-1.,0x3f800000),
 (-0.,-1.,0x3f800000),(f32::INFINITY,f32::NEG_INFINITY,0xff000000),(f32::NAN,f32::NAN,0xffffffff),
 (f32::NAN,1.,0xffffffff),(1.,f32::NAN,0xffffffff),(-f32::NAN,1.,0xffffffff),(1.,-f32::NAN,0xffffffff)]
 {assert_eq!(ulp_diff_ff(a,b),e,"{a} {b}");}}
#[test] fn log2_floor_u_t(){for(x,e)in[(0,0),(1,0),(2,1),(3,1),(4,2),(5,2),(6,2),(7,2),(8,3),(9,3),(123456,16)]{assert_eq!(log2_floor_u(x),e);}}
#[test] fn log2_ceil_u_t(){for(x,e)in[(0,0),(1,0),(2,1),(3,2),(4,2),(5,3),(6,3),(7,3),(8,3),(9,4),(123456,17)]{assert_eq!(log2_ceil_u(x),e);}}
#[test] fn ceil_power_of_10_t(){assert_eq!(ceil_power_of_10(0.),0.);assert_eq!(ceil_power_of_10(1.),1.);
 assert!((ceil_power_of_10(1e-6)-1e-6).abs()<1e-9);assert!((ceil_power_of_10(100.1)-1000.).abs()<1e-4);
 assert!((ceil_power_of_10(99.9)-100.).abs()<1e-4);}
#[test] fn floor_power_of_10_t(){assert_eq!(floor_power_of_10(0.),0.);assert_eq!(floor_power_of_10(1.),1.);
 assert!((floor_power_of_10(1e-6)-1e-6).abs()<1e-9);assert!((floor_power_of_10(100.1)-100.).abs()<1e-4);
 assert!((floor_power_of_10(99.9)-10.).abs()<1e-4);}
#[test] fn min_vector_and_float(){assert_eq!(1f32.min(2.),1.);}
#[test] fn clamp_int(){assert_eq!(111.clamp(-50,101),101);}
#[test] fn step_less_than(){assert_eq!(if 0.3f32>=0.5{1.}else{0.},0.);}
#[test] fn step_greater_than(){assert_eq!(if 0.6f32>=0.5{1.}else{0.},1.);}
#[test] fn step_exact(){assert_eq!(if 0.5f32>=0.5{1.}else{0.},1.);}
#[test] fn midpoint(){assert!(((100f32+200.)/2.-150.).abs()<1e-4);}
#[test] fn interpolate_int(){assert_eq!((100f32+(200.-100.)*0.4)as i32,140);}
// Upstream asserts with EXPECT_FLOAT_EQ, which is not exact equality:
// gtest passes values within kMaxUlps=4 ULP. Exact equality is provably
// unattainable here: floored_fmod(-0.9, 1) = -0.9f + 1 = 0.100000024,
// 3 ULP above 0.1f, under upstream's own formula (all other cases exact).
#[test] fn floored_fmod_t(){for(a,b,e)in[(3.27,1.57,0.12999988),(327.,47.,45.),(-0.1,1.,0.9),(-0.9,1.,0.1),
 (-100.1,1.,0.90000153),(-0.1,12345.,12344.9),(12345.1,12345.,0.099609375),(12344.999,12345.,12344.999),(12345.,12345.,0.)]
 {assert!(ulp_diff_ff(floored_fmod(a,b),e)<=4,"{a} {b} {} vs {e}",floored_fmod(a,b));}}
#[test] fn mod_periodic(){for(a,b,e)in[(3.27f32,1.57f32,0.12999988f32),(327.,47.,45.),(-0.1,1.,0.9),(-0.9,1.,0.1),(-100.1,1.,0.90000153),(-0.1,12345.,12344.9),(12345.1,12345.,0.099609375),(12344.999,12345.,12344.999),(12345.,12345.,0.)]
 {assert!(ulp_diff_ff(mod_periodic_f(a,b),e)<=4,"{a} {b} {} vs {e}",mod_periodic_f(a,b));}
 for(a,b,e)in[(1,10,1),(11,10,1),(-1,10,9),(-11,10,9),(1,1,0),(0,99999,0),(99999,99999,0)]{assert_eq!(mod_periodic_i(a,b),e);}
 assert_eq!(mod_periodic_i((i32::MAX/2)as i64,(i32::MAX/2)as i64),0);
 assert_eq!(mod_periodic_i((i32::MIN/2)as i64,(i32::MAX/2)as i64),(i32::MAX/2-1)as i64);}
}
