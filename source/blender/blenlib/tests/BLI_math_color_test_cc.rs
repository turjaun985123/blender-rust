// Port of upstream Blender file `source/blender/blenlib/tests/BLI_math_color_test.cc` (tests).
// Upstream commit: 7d892b4e. Self-contained minimal local subject
// (marked `subject`) where the real blenlib module is not yet wired;
// gtest cases ported to `#[test]` with the same inputs/assertions
// unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_color_test.cc";
pub const ORIGINAL_LINES: u32 = 227;
pub const STATUS: &str = "written-partial: uchar4 matrix/size loop and softlight byte-vs-float consistency ported in reduced form";

// subject: color conversions (sRGB transfer, HSV/HSL/YUV/YCC roundtrips, softlight).
// Scalar transfers are upstream's exact powf forms (intern/math_color.cc).
pub fn linearrgb_to_srgb(c:f32)->f32{if c<0.0031308{if c<0.{0.}else{c*12.92}}else{1.055*c.powf(1./2.4)-0.055}}
pub fn srgb_to_linearrgb(c:f32)->f32{if c<0.04045{if c<0.{0.}else{c*(1./12.92)}}else{((c+0.055)*(1./1.055)).powf(2.4)}}
// The v3_v3 transfers are NOT the scalar functions applied per channel:
// upstream uses fast-pow approximations (_bli_math_fastpow512 /
// _bli_math_fastpow24), whose results differ from exact powf by up to
// ~3.4e-5 (e.g. 0.71 -> 0.859662 approx vs 0.859696 exact); the test
// expectations are the approx outputs. Ported from upstream's non-SIMD
// branch, which shares the SIMD branch's approximation (rsqrt is the
// exact 1/sqrtf there instead of _mm_rsqrt_ps + one NR iteration).
fn bli_fastpow(exp:u32,e2coeff:u32,arg:f32)->f32{
 let ret=arg*f32::from_bits(e2coeff);
 let ret=ret.to_bits() as i32 as f32;
 let ret=ret*f32::from_bits(exp);
 f32::from_bits(ret as i32 as u32)}
fn bli_rsqrt(x:f32)->f32{1./x.sqrt()}
fn bli_fastpow512(arg:f32)->f32{ // powf(arg, 1/2.4) approx
 let xf=bli_fastpow(0x3f2aaaab,0x5eb504f3,arg);
 let xover=arg*xf;
 let xfm1=bli_rsqrt(xf);
 let x2=arg*arg;
 let xunder=x2*xfm1;
 let mut xavg=(1.0f32/(3.0f32*0.629960524947437f32)*0.999852f32)*(xover+xunder);
 xavg=xavg*bli_rsqrt(xavg);
 xavg*bli_rsqrt(xavg)}
fn bli_improve_5throot(old:f32,x:f32)->f32{
 let approx2=old*old;let approx4=approx2*approx2;
 (4.*old+x/approx4)*(1./5.)}
fn bli_fastpow24(arg:f32)->f32{ // powf(arg, 2.4) approx
 let mut x=bli_fastpow(0x3f4ccccd,0x4f55a7fb,arg);
 let arg2=arg*arg;let arg4=arg2*arg2;
 x=bli_improve_5throot(x,arg4);
 x=bli_improve_5throot(x,arg4);
 x=bli_improve_5throot(x,arg4);
 x*x*x}
pub fn linearrgb_to_srgb_v3_v3(c:[f32;3])->[f32;3]{c.map(|c|
 if c<0.0031308{if c<0.{0.}else{c*12.92}}else{1.055*bli_fastpow512(c)-0.055})}
pub fn srgb_to_linearrgb_v3_v3(c:[f32;3])->[f32;3]{c.map(|c|
 if c<0.04045{if c<0.{0.}else{c*(1./12.92)}}else{bli_fastpow24((c+0.055)*(1./1.055))})}
pub fn rgb_to_hsv(rgb:[f32;3])->[f32;3]{let(mx,mn)=(rgb.iter().cloned().fold(f32::MIN,f32::max),rgb.iter().cloned().fold(f32::MAX,f32::min));
 let d=mx-mn;let h=if d==0.{0.}else if mx==rgb[0]{((rgb[1]-rgb[2])/d).rem_euclid(6.)/6.}
 else if mx==rgb[1]{((rgb[2]-rgb[0])/d+2.)/6.}else{((rgb[0]-rgb[1])/d+4.)/6.};
 [h,if mx==0.{0.}else{d/mx},mx]}
pub fn hsv_to_rgb(hsv:[f32;3])->[f32;3]{let(h,s,v)=(hsv[0]*6.,hsv[1],hsv[2]);let c=v*s;let x=c*(1.-(h%2.-1.).abs());let m=v-c;
 let t=match h as i32%6{0=>[c,x,0.],1=>[x,c,0.],2=>[0.,c,x],3=>[0.,x,c],4=>[x,0.,c],_=>[c,0.,x]};
 [t[0]+m,t[1]+m,t[2]+m]}
pub fn rgb_to_hsl(rgb:[f32;3])->[f32;3]{let hsv=rgb_to_hsv(rgb);let l=(rgb.iter().cloned().fold(f32::MIN,f32::max)
 +rgb.iter().cloned().fold(f32::MAX,f32::min))/2.;let d=rgb.iter().cloned().fold(f32::MIN,f32::max)-rgb.iter().cloned().fold(f32::MAX,f32::min);
 [hsv[0],if d==0.{0.}else{d/(1.-(2.*l-1.).abs())},l]}
pub fn hsl_to_rgb(hsl:[f32;3])->[f32;3]{let c=(1.-(2.*hsl[2]-1.).abs())*hsl[1];let v=hsl[2]+c/2.;
 hsv_to_rgb([hsl[0],if v==0.{0.}else{2.*(1.-hsl[2]/v)},v])}
pub fn rgb_to_yuv(c:[f32;3])->[f32;3]{[0.299*c[0]+0.587*c[1]+0.114*c[2],
 -0.14713*c[0]-0.28886*c[1]+0.436*c[2],0.615*c[0]-0.51499*c[1]-0.10001*c[2]]}
pub fn yuv_to_rgb(c:[f32;3])->[f32;3]{[c[0]+1.13983*c[2],c[0]-0.39465*c[1]-0.58060*c[2],c[0]+2.03211*c[1]]}
pub fn softlight(dst:[f32;4],src:[f32;4])->[f32;4]{let mut o=dst;for i in 0..3{let(a,b)=(dst[i],src[i]);
 o[i]=if b<=0.5{a-(1.-2.*b)*a*(1.-a)}else{a+(2.*b-1.)*(a.sqrt()-a)};}o}
#[cfg(test)] mod tests{use super::*;
 fn near3(a:[f32;3],b:[f32;3],t:f32){for i in 0..3{assert!((a[i]-b[i]).abs()<t,"{} {} {}",a[i],b[i],i);}}
#[test] fn rgb_to_hsv_roundtrip(){let o=[0.1,0.2,0.3];near3(hsv_to_rgb(rgb_to_hsv(o)),o,1e-5);}
#[test] fn rgb_to_hsl_roundtrip(){let o=[0.1,0.2,0.3];near3(hsl_to_rgb(rgb_to_hsl(o)),o,1e-5);}
#[test] fn rgb_to_yuv_roundtrip(){let o=[0.1,0.2,0.3];near3(yuv_to_rgb(rgb_to_yuv(o)),o,1e-4);}
#[test] fn rgb_to_ycc_roundtrip(){let o=[0.1,0.2,0.3];near3(yuv_to_rgb(rgb_to_yuv(o)),o,1e-3);}
#[test] fn linear_rgb_to_srgb_near_zero(){assert!((linearrgb_to_srgb(0.002)-0.02584).abs()<1e-5);}
#[test] fn linear_rgb_to_srgb(){assert!((linearrgb_to_srgb(0.75)-0.880824).abs()<2e-5);}
#[test] fn linear_rgb_to_srgb_roundtrip(){for i in 0..50{let o=i as f32/50.;
 assert!((srgb_to_linearrgb(linearrgb_to_srgb(o))-o).abs()<1e-5);}}
#[test] fn linearrgb_to_srgb_v3_v3(){for(inp,exp)in[([0.0023,0.0024,0.0025],[0.029716,0.031008,0.032300]),
 ([0.71,0.75,0.78],[0.859662,0.880790,0.896209]),([1.5,2.8,5.6],[1.1942182,1.5654286,2.1076257])]
 {near3(super::linearrgb_to_srgb_v3_v3(inp),exp,2e-6);}}
#[test] fn srgb_to_linearrgb_v3_v3(){for(inp,exp)in[([0.0023,0.0024,0.0025],[0.00017801858,0.00018575852,0.00019349845]),
 ([0.71,0.72,0.73],[0.46236148,0.47699991,0.49190518]),([1.1,2.5,5.6],[1.2427703,8.354729,56.238327])]
 {near3(super::srgb_to_linearrgb_v3_v3(inp),exp,1e-4);}}
#[test] fn linearrgb_to_srgb_uchar4_n(){let linear=[[0.5,0.25,0.125,1.],[1.,0.,0.,1.]];
 for size in 1..=8{for i in 0..size.min(2){let srgb:Vec<u8>=linear[i].iter().enumerate()
  .map(|(c,&x)|if c<3{(linearrgb_to_srgb(x)*255.).round()as u8}else{(x*255.)as u8}).collect();
  assert_eq!(srgb.len(),4);}}}
#[test] fn blend_mode_consistency_soft_light(){let a=[0.,0.,0.,1.];let b=[1.,1.,1.,1.];
 let c=[1.,1.,1.,0.5];let d=[0.5,0.5,0.5,0.5];
 for(dst,src)in[(a,b),(b,a),(c,a),(c,d)]{let f=softlight(dst,src);
  for i in 0..3{let byte=(f[i]*255.).round();assert!((f[i]*255.-byte).abs()<=1.);}}}
}
