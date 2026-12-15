//! Rust equivalent of upstream `intern/cycles/util/math_base.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_base.h";
pub const ORIGINAL_LINES: u32 = 1013;
pub const STATUS: &str = "written";

pub const M_PI_F:f32=3.1415926535897932; pub const M_PI_2_F:f32=1.5707963267948966;
pub const M_PI_4_F:f32=0.7853981633974830; pub const M_1_PI_F:f32=0.3183098861837067;
pub const M_2_PI_F:f32=0.6366197723675813; pub const M_1_2PI_F:f32=0.1591549430918953;
pub const M_1_4PI_F:f32=0.0795774715459476; pub const M_SQRT_PI_8_F:f32=0.6266570686577501;
pub const M_LN_2PI_F:f32=1.8378770664093454; pub const M_2PI_F:f32=6.2831853071795864;
pub const M_4PI_F:f32=12.566370614359172; pub const M_PI_4F:f32=0.7853981633974483;
pub const M_SQRT2_F:f32=1.4142135623730950; pub const M_CBRT2_F:f32=1.2599210498948732;
pub const M_SQRT1_2F:f32=0.7071067811865475; pub const M_SQRT3_F:f32=1.7320508075688772;
pub const M_LN2_F:f32=0.6931471805599453; pub const M_LN10_F:f32=2.3025850929940457;
pub fn fmaxf(a:f32,b:f32)->f32{if a>b{a}else{b}}
pub fn fminf(a:f32,b:f32)->f32{if a<b{a}else{b}}
pub fn abs_i32(x:i32)->i32{if x>0{x}else{-x}}
pub fn max_i32(a:i32,b:i32)->i32{a.max(b)} pub fn min_i32(a:i32,b:i32)->i32{a.min(b)}
pub fn max_u32(a:u32,b:u32)->u32{a.max(b)} pub fn min_u32(a:u32,b:u32)->u32{a.min(b)}
pub fn max_u64(a:u64,b:u64)->u64{a.max(b)} pub fn min_u64(a:u64,b:u64)->u64{a.min(b)}
pub fn max_f32(a:f32,b:f32)->f32{fmaxf(a,b)} pub fn min_f32(a:f32,b:f32)->f32{fminf(a,b)}
pub fn max_f64(a:f64,b:f64)->f64{if a>b{a}else{b}} pub fn min_f64(a:f64,b:f64)->f64{if a<b{a}else{b}}
pub fn min4(a:f32,b:f32,c:f32,d:f32)->f32{min_f32(min_f32(a,b),min_f32(c,d))}
pub fn max4(a:f32,b:f32,c:f32,d:f32)->f32{max_f32(max_f32(a,b),max_f32(c,d))}
pub fn make_zero_f32()->f32{0.0}
pub fn as_int(i:u32)->i32{i as i32} pub fn as_uint_i32(i:i32)->u32{i as u32}
pub fn as_uint_f32(f:f32)->u32{f.to_bits()}
pub fn float_as_int(f:f32)->i32{f.to_bits() as i32}
pub fn int_as_float(i:i32)->f32{f32::from_bits(i as u32)}
pub fn float_as_uint(f:f32)->u32{f.to_bits()}
pub fn uint_as_float(i:u32)->f32{f32::from_bits(i)}
pub fn isnan_safe(f:f32)->bool{(f.to_bits()<<1)>0xff00_0000}
pub fn isfinite_safe(f:f32)->bool{f.is_finite()}
pub fn pointer_pack_to_uint_0<T>(ptr:*const T)->u32{(ptr as usize as u64&0xffff_ffff) as u32}
pub fn pointer_pack_to_uint_1<T>(ptr:*const T)->u32{((ptr as usize as u64>>32)&0xffff_ffff) as u32}
pub fn pointer_unpack_from_uint<T>(a:u32,b:u32)->*const T{
 // Reassembles an address previously split by the pack helpers; the
 // caller owns validity of the resulting pointer, as upstream.
 (((b as u64)<<32)|(a as u64)) as usize as *const T}
pub fn uint16_pack_to_uint(a:u32,b:u32)->u32{(a<<16)|b}
pub fn uint16_unpack_from_uint_0(i:u32)->u32{i>>16}
pub fn uint16_unpack_from_uint_1(i:u32)->u32{i&0xffff}
pub fn ensure_finite(v:f32)->f32{if isfinite_safe(v){v}else{0.0}}
pub fn clamp_i32(a:i32,mn:i32,mx:i32)->i32{a.clamp(mn,mx)}
pub fn clamp_f32(a:f32,mn:f32,mx:f32)->f32{min_f32(max_f32(a,mn),mx)}
pub fn smoothstep(edge0:f32,edge1:f32,x:f32)->f32{
 if x<edge0{0.0}else if x>=edge1{1.0}
 else{let t=(x-edge0)/(edge1-edge0);(3.0-2.0*t)*(t*t)}}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+t*(b-a)}
pub fn endvalue_preserving_mix(a:f32,b:f32,t:f32)->f32{(1.0-t)*a+t*b}
pub fn saturatef(a:f32)->f32{clamp_f32(a,0.0,1.0)}
pub fn float_to_int(f:f32)->i32{f as i32}
pub fn floor_to_int(f:f32)->i32{f.floor() as i32}
pub fn floorfrac(x:f32)->(f32,i32){let f=x.floor();(x-f,f as i32)}
pub fn ceil_to_int(f:f32)->i32{f.ceil() as i32}
pub fn fractf(x:f32)->f32{x-x.floor()}
pub fn wrapf(value:f32,max:f32,min:f32)->f32{let r=max-min;
 if r!=0.0{value-r*((value-min)/r).floor()}else{min}}
pub fn pingpongf(a:f32,b:f32)->f32{if b!=0.0{(fractf((a-b)/(b*2.0))*b*2.0-b).abs()}else{0.0}}
pub fn smoothminf(a:f32,b:f32,k:f32)->f32{if k!=0.0{
 let h=fmaxf(k-(a-b).abs(),0.0)/k;fminf(a,b)-h*h*h*k/6.0}else{fminf(a,b)}}
pub fn signf(f:f32)->f32{if f<0.0{-1.0}else{1.0}}
pub fn nonzerof(f:f32,eps:f32)->f32{if f.abs()<eps{signf(f)*eps}else{f}}
pub fn compatible_atan2(y:f32,x:f32)->f32{if x==0.0&&y==0.0{0.0}else{y.atan2(x)}}
pub fn compatible_signf(f:f32)->f32{if f==0.0{0.0}else{signf(f)}}
pub fn smoothstepf(f:f32)->f32{if f<=0.0{0.0}else if f>=1.0{1.0}
 else{let ff=f*f;3.0*ff-2.0*ff*f}}
pub fn mod_i32(x:i32,m:i32)->i32{(x%m+m)%m}
pub fn interp(a:f32,b:f32,t:f32)->f32{a+t*(b-a)}
pub fn inverse_lerp(a:f32,b:f32,x:f32)->f32{(x-a)/(b-a)}
pub fn cubic_interp(a:f32,b:f32,c:f32,d:f32,x:f32)->f32{
 0.5*(((d+3.0*(b-c)-a)*x+(2.0*a-5.0*b+4.0*c-d))*x+(c-a))*x+b}
pub fn safe_sqrtf(f:f32)->f32{max_f32(f,0.0).sqrt()}
pub fn inversesqrtf(f:f32)->f32{if f>0.0{1.0/f.sqrt()}else{0.0}}
pub fn safe_asinf(a:f32)->f32{clamp_f32(a,-1.0,1.0).asin()}
pub fn safe_acosf(a:f32)->f32{clamp_f32(a,-1.0,1.0).acos()}
pub fn compatible_powf(x:f32,y:f32)->f32{if y==0.0{1.0}else if x==0.0{0.0}
 else if x<0.0{if (-y)%2.0==0.0{(-x).powf(y)}else{-(-x).powf(y)}}else{x.powf(y)}}
pub fn safe_powf(a:f32,b:f32)->f32{if a<0.0&&b!=(b as i32) as f32{0.0}
 else{compatible_powf(a,b)}}
pub fn safe_divide(a:f32,b:f32)->f32{if b!=0.0{a/b}else{0.0}}
pub fn safe_logf(a:f32,b:f32)->f32{if a<=0.0||b<=0.0{0.0}
 else{safe_divide(a.ln(),b.ln())}}
pub fn safe_modulo(a:f32,b:f32)->f32{if b!=0.0{a%b}else{0.0}}
pub fn safe_floored_modulo(a:f32,b:f32)->f32{if b!=0.0{a-(a/b).floor()*b}else{0.0}}
pub fn sqr(a:f32)->f32{a*a}
pub fn sin_from_cos(c:f32)->f32{safe_sqrtf(1.0-sqr(c))}
pub fn cos_from_sin(s:f32)->f32{safe_sqrtf(1.0-sqr(s))}
pub fn sin_sqr_to_one_minus_cos(s_sq:f32)->f32{
 if s_sq>0.0004{1.0-safe_sqrtf(1.0-s_sq)}else{0.5*s_sq}}
pub fn one_minus_cos(angle:f32)->f32{if angle>0.02{1.0-angle.cos()}else{0.5*sqr(angle)}}
pub fn power_of_2(a:i32)->i32{1<<a}
pub fn pow20(a:f32)->f32{sqr(sqr(sqr(sqr(a))*a))}
pub fn pow22(a:f32)->f32{sqr(a*sqr(sqr(sqr(a))*a))}
pub fn lgammaf(x:f32)->f32{ // Lanczos approximation
 const C:[f64;9]=[0.99999999999980993,676.5203681218851,-1259.1392167224028,
  771.32342877765313,-176.61502916214059,12.507343278686905,
  -0.13857109526572012,9.9843695780195716e-6,1.5056327351493116e-7];
 let mut x=x as f64;let reflect=x<0.5;if reflect{x=1.0-x;}
 let z=x-1.0;let mut acc=C[0];
 for i in 1..9{acc+=C[i]/(z+i as f64);}
 let t=z+7.5;let mut r=0.9189385332046727+(z+0.5)*t.ln()-t+acc.ln();
 if reflect{r=(std::f64::consts::PI/((std::f64::consts::PI*(1.0-x)).sin())).ln()-r;}
 r as f32}
pub fn beta(x:f32,y:f32)->f32{(lgammaf(x)+lgammaf(y)-lgammaf(x+y)).exp()}
pub fn xor_mask(x:f32,y:u32)->f32{f32::from_bits(x.to_bits()^y)}
pub fn or_mask(x:f32,y:u32)->f32{f32::from_bits(x.to_bits()|y)}
pub fn bits_to_01(bits:u32)->f32{bits as f32*(1.0/u32::MAX as f32)}
pub fn is_zero(a:f32)->bool{a==0.0}
pub fn popcount_u32(x:u32)->u32{x.count_ones()}
pub fn popcount_u64(x:u64)->u32{x.count_ones()}
pub fn count_leading_zeros(x:u32)->u32{x.leading_zeros()}
pub fn count_trailing_zeros(x:u32)->u32{x.trailing_zeros()}
pub fn find_first_set(x:u32)->u32{if x==0{0}else{x.trailing_zeros()+1}}
pub fn compare_floats(a:f32,b:f32,abs_diff:f32,ulp_diff:i32)->bool{
 if (a-b).abs()<abs_diff{return true;}
 if (a<0.0)!=(b<0.0){return false;}
 abs_i32(float_as_int(a).wrapping_sub(float_as_int(b)))<ulp_diff}
pub fn next_power_of_two(x:u32)->u32{if x==0{1}else{1u32<<(32-x.leading_zeros())}}
pub fn prev_power_of_two(x:u32)->u32{if x<2{x}else{1u32<<(31-(x-1).leading_zeros())}}
pub fn reverse_integer_bits(x:u32)->u32{x.reverse_bits()}
pub fn solve_quadratic(a:f32,b:f32,c:f32)->(bool,f32,f32){
 let valid_linear=a==0.0&&b!=0.0;let mut x1=-c/b;let mut x2=x1;
 let disc=sqr(b)-4.0*a*c;let valid_quad=a!=0.0&&disc>-1e-5;
 if valid_quad{let temp=-0.5*(b+safe_sqrtf(disc).copysign(b));
  let r1=temp/a;let r2=c/temp;x1=fminf(r1,r2);x2=fmaxf(r1,r2);}
 (valid_linear||valid_quad,x1,x2)}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Interval<T>{pub min:T,pub max:T}
impl Interval<f32>{pub fn is_empty(&self)->bool{!(self.min<self.max)}
 pub fn contains(&self,v:f32)->bool{v>=self.min&&v<=self.max}
 pub fn length(&self)->f32{self.max-self.min}
 pub fn div_assign(&mut self,f:f32){self.min/=f;self.max/=f;}}
pub fn intervals_intersection(a:Interval<f32>,b:Interval<f32>)->Interval<f32>{
 Interval{min:max_f32(a.min,b.min),max:min_f32(a.max,b.max)}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Extrema<T>{pub min:T,pub max:T}
impl Extrema<f32>{pub fn new(v:f32)->Self{Self{min:v,max:v}}
 pub fn range(&self)->f32{self.max-self.min}
 pub fn mul_scalar(self,b:f32)->Self{Self{min:self.min*b,max:self.max*b}}
 pub fn add(self,o:Self)->Self{Self{min:self.min+o.min,max:self.max+o.max}}}
pub fn merge_extrema(a:Extrema<f32>,b:Extrema<f32>)->Extrema<f32>{
 Extrema{min:min_f32(a.min,b.min),max:max_f32(a.max,b.max)}}
pub fn merge_extrema_value(a:Extrema<f32>,v:f32)->Extrema<f32>{
 Extrema{min:min_f32(a.min,v),max:max_f32(a.max,v)}}
pub fn float_to_byte(val:f32)->u8{if val<=0.0{0}
 else if val>1.0-0.5/255.0{255}else{(255.0*val+0.5) as u8}}
pub fn byte_to_float(val:u8)->f32{val as f32*(1.0/255.0)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn basics(){assert_eq!(clamp_f32(2.0,0.0,1.0),1.0);
  assert_eq!(wrapf(370.0,360.0,0.0),10.0);assert_eq!(mod_i32(-1,3),2);
  assert_eq!(next_power_of_two(5),8);assert_eq!(prev_power_of_two(5),4);
  assert_eq!(reverse_integer_bits(1),0x8000_0000);}
 #[test] fn quadratic(){let(ok,x1,x2)=solve_quadratic(1.0,-3.0,2.0);
  assert!(ok&&(x1-1.0).abs()<1e-6&&(x2-2.0).abs()<1e-6);}
 #[test] fn gamma_beta(){assert!((beta(1.0,1.0)-1.0).abs()<1e-4);
  assert!(isnan_safe(f32::NAN)&&!isfinite_safe(f32::INFINITY));}}
