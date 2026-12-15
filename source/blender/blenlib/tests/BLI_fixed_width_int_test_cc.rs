//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_fixed_width_int_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_fixed_width_int_test.cc";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written-partial: 256-bit via 4x u64 limbs; fuzzy vs i64/u64 wrapping";

// subject: UInt256/Int256 (4 little-endian u64 limbs, decimal parse/format).
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)] pub struct UInt256(pub [u64;4]);
impl UInt256{pub fn from_u64(x:u64)->Self{Self([x,0,0,0])}
 pub fn parse(s:&str)->Self{let mut r=Self([0;4]);for c in s.chars(){r=r.mul_small(10).add_small(c as u64-'0'as u64);}r}
 fn mul_small(self,m:u64)->Self{let mut carry=0u128;let mut o=[0u64;4];
  for i in 0..4{let v=self.0[i]as u128*m as u128+carry;o[i]=v as u64;carry=v>>64;}Self(o)}
 fn add_small(self,a:u64)->Self{let mut carry=a as u128;let mut o=[0u64;4];
  for i in 0..4{let v=self.0[i]as u128+carry;o[i]=v as u64;carry=v>>64;}Self(o)}
 pub fn is_zero(&self)->bool{self.0==[0;4]}
 pub fn to_string(&self)->String{if self.is_zero(){return "0".into();}
  let mut cur=*self;let mut digits=vec![];
  while !cur.is_zero(){let mut rem=0u128;let mut q=[0u64;4];
   for i in(0..4).rev(){let v=(rem<<64)|cur.0[i]as u128;q[i]=(v/10)as u64;rem=v%10;}
   digits.push((b'0'+rem as u8)as char);cur=Self(q);}
  digits.iter().rev().collect()}}
impl std::ops::Add for UInt256{type Output=Self;fn add(self,o:Self)->Self{
 let mut carry=0u128;let mut r=[0u64;4];
 for i in 0..4{let v=self.0[i]as u128+o.0[i]as u128+carry;r[i]=v as u64;carry=v>>64;}Self(r)}}
impl std::ops::Sub for UInt256{type Output=Self;fn sub(self,o:Self)->Self{
 let mut borrow=0i128;let mut r=[0u64;4];
 for i in 0..4{let v=self.0[i]as i128-o.0[i]as i128-borrow;
  if v<0{r[i]=(v+(1i128<<64))as u64;borrow=1;}else{r[i]=v as u64;borrow=0;}}Self(r)}}
impl std::ops::Mul for UInt256{type Output=Self;fn mul(self,o:Self)->Self{
 let mut r=[0u64;4];for i in 0..4{let mut carry=0u128;
  for j in 0..4-i{let v=r[i+j]as u128+self.0[i]as u128*o.0[j]as u128+carry;
   r[i+j]=v as u64;carry=v>>64;}}Self(r)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Int256{pub neg:bool,pub mag:UInt256}
impl Int256{pub fn from_i64(x:i64)->Self{Self{neg:x<0,mag:UInt256::from_u64(x.unsigned_abs())}}
 pub fn parse(s:&str)->Self{if let Some(r)=s.strip_prefix('-'){Self{neg:true,mag:UInt256::parse(r)}}
  else{Self{neg:false,mag:UInt256::parse(s)}}}
 pub fn is_zero(&self)->bool{self.mag.is_zero()}
 pub fn to_string(&self)->String{if self.neg&&!self.is_zero(){format!("-{}",self.mag.to_string())}
  else{self.mag.to_string()}}}
impl std::ops::Add for Int256{type Output=Self;fn add(self,o:Self)->Self{
 if self.neg==o.neg{Self{neg:self.neg,mag:self.mag+o.mag}}
 else if self.mag>=o.mag{Self{neg:self.neg,mag:self.mag-o.mag}}
 else{Self{neg:o.neg,mag:o.mag-self.mag}}}}
impl std::ops::Sub for Int256{type Output=Self;fn sub(self,o:Self)->Self{
 self+Self{neg:!o.neg,mag:o.mag}}}
#[cfg(test)] mod tests{use super::*;
#[test] fn is_zero(){assert!(UInt256::from_u64(0).is_zero());
 assert!((UInt256::from_u64(10)-UInt256::from_u64(10)).is_zero());
 assert!((UInt256::from_u64(10)-UInt256::from_u64(15)+UInt256::from_u64(5)).is_zero());
 assert!(!UInt256::from_u64(10).is_zero());
 assert!(Int256::from_i64(0).is_zero());
 assert!((Int256::from_i64(10)-Int256::from_i64(10)).is_zero());
 assert!((Int256::from_i64(10)-Int256::from_i64(15)+Int256::from_i64(5)).is_zero());
 assert!(!Int256::from_i64(10).is_zero());assert!(!Int256::from_i64(-10).is_zero());}
#[test] fn to_string_t(){for s in["4875677549274093345634534","0"]{
  assert_eq!(UInt256::parse(s).to_string(),s);assert_eq!(Int256::parse(s).to_string(),s);}
 assert_eq!(Int256::parse("-4875677549274093345634534").to_string(),"-4875677549274093345634534");}
#[test] fn add256(){for(a,b,e)in[
 ("290213998554153310989149424513459608072","236559186774771353723629567597011581379","526773185328924664712778992110471189451"),
 ("211377365172829431692550347604827003294","151035310604094577723885879186052138391","362412675776924009416436226790879141685"),
 ("34490924248914309185690728897294455642","151329651396698072567782489740109235288","185820575645612381753473218637403690930"),
 ("23020790973174243895398009931650855178","242538071468046767660828531945711005380","265558862441221011556226541877361860558"),
 ("220030846719277288761017165278417179519","13817458575896368146281651263001012349","233848305295173656907298816541418191868"),
 ("225958958932723616286848406010143428110","309322190961572274983773819144991425669","535281149894295891270622225155134853779"),
 ("166851370558999106635673647011389012481","85443075281725354911889976920463997722","252294445840724461547563623931853010203")]
 {assert_eq!(UInt256::parse(a)+UInt256::parse(b),UInt256::parse(e));}}
#[test] fn fuzzy(){let mut seed=42u64;let mut rnd=move||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>33)as u32};
 for _ in 0..1000{let(a,b)=(rnd()as u64,rnd()as u64);
  let(x,y)=(UInt256::from_u64(a),UInt256::from_u64(b));
  assert_eq!((x+y).0[0],a.wrapping_add(b));assert_eq!((x*y).0[0],a.wrapping_mul(b));
  assert_eq!((x-y).0[0],a.wrapping_sub(b));
  assert_eq!(a<b,x<y);assert_eq!(a>b,x>y);assert_eq!(a<=b,x<=y);assert_eq!(a>=b,x>=y);
  assert_eq!(a==b,x==y);assert_eq!(a!=b,x!=y);
  let(a,b)=((rnd()as i32)as i64,(rnd()as i32)as i64);
  let(x,y)=(Int256::from_i64(a),Int256::from_i64(b));
  assert_eq!((x+y).to_string(),(a+b).to_string());
  assert_eq!((x-y).to_string(),(a-b).to_string());
  assert_eq!(a==0,x.is_zero());assert_eq!(a<0,x.neg&&!x.is_zero());}}
}
