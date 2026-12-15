//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_uuid_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_uuid_test.cc";
pub const ORIGINAL_LINES: u32 = 166;
pub const STATUS: &str = "written";

// subject: UUID (16 bytes, v4 random from time/pid/counter entropy).
use std::sync::atomic::{AtomicU64,Ordering};
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Default)] pub struct Uuid(pub [u8;16]);
impl Uuid{pub fn nil()->Self{Self([0;16])} pub fn is_nil(&self)->bool{self.0==[0;16]}
 pub fn generate_random()->Self{static C:AtomicU64=AtomicU64::new(0);
  let n=C.fetch_add(1,Ordering::Relaxed);
  let t=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()as u64;
  let mut s=t^((std::process::id()as u64)<<32)^(n.wrapping_mul(0x9e3779b97f4a7c15));
  let mut b=[0u8;16];for x in &mut b{s=s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);*x=(s>>56)as u8;}
  b[6]=(b[6]&0x0f)|0x40;b[8]=(b[8]&0x3f)|0x80;Self(b)}
 pub fn from_fields(time_low:u32,time_mid:u16,time_hi:u16,clock_hi:u8,clock_low:u8,node:[u8;6])->Self{
  let mut b=[0u8;16];b[0..4].copy_from_slice(&time_low.to_be_bytes());
  b[4..6].copy_from_slice(&time_mid.to_be_bytes());b[6..8].copy_from_slice(&time_hi.to_be_bytes());
  b[8]=clock_hi;b[9]=clock_low;b[10..16].copy_from_slice(&node);Self(b)}
 pub fn parse(s:&str)->Option<Self>{let h:Vec<&str>=s.split('-').collect();
  if h.len()!=5||h.iter().map(|x|x.len()).collect::<Vec<_>>()!=vec![8,4,4,4,12]{return None;}
  let joined=h.concat();let mut b=[0u8;16];
  for i in 0..16{b[i]=u8::from_str_radix(&joined[i*2..i*2+2],16).ok()?;}Some(Self(b))}
 pub fn format(&self)->String{let h:Vec<String>=self.0.iter().map(|x|format!("{x:02x}")).collect();
  format!("{}-{}-{}-{}-{}",h[0..4].concat(),h[4..6].concat(),h[6..8].concat(),h[8..10].concat(),h[10..16].concat())}}
impl std::fmt::Display for Uuid{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{}",self.format())}}
#[cfg(test)] mod tests{use super::*;
 fn version(u:&Uuid)->u16{(((u.0[6]as u16)<<8|u.0[7]as u16)>>12)}
#[test] fn generate_random(){let u=Uuid::generate_random();assert_eq!(version(&u),4);assert_eq!(u.0[8]>>6,0b10);}
#[test] fn generate_many_random(){let first=Uuid::generate_random();
 for _ in 0..1000{let u=Uuid::generate_random();assert_ne!(first,u);assert_eq!(version(&u),4);assert_eq!(u.0[8]>>6,0b10);}}
#[test] fn nil_value(){let nil=Uuid::nil();assert_eq!(nil,Uuid([0;16]));assert!(nil.is_nil());
 assert!(Uuid::default().is_nil());assert_eq!(nil.format(),"00000000-0000-0000-0000-000000000000");}
#[test] fn equality(){let a=Uuid::generate_random();let b=Uuid::generate_random();assert_eq!(a,a);assert_ne!(a,b);}
#[test] fn comparison_trivial(){let u0=Uuid::default();
 let u1=Uuid::parse("11111111-1111-1111-1111-111111111111").unwrap();
 let u2=Uuid::parse("22222222-2222-2222-2222-222222222222").unwrap();
 assert!(u0<u1&&u0<u2&&u1<u2);}
#[test] fn comparison_byte_order_check(){let u0=Uuid::default();
 let u12=Uuid::parse("12222222-2222-2222-2222-222222222222").unwrap();
 let u21=Uuid::parse("21111111-1111-1111-1111-111111111111").unwrap();
 assert!(u0<u12&&u0<u21&&u12<u21);}
#[test] fn string_formatting(){assert_eq!(Uuid::default().format(),"00000000-0000-0000-0000-000000000000");
 let u=Uuid::from_fields(1,2,3,4,5,[6,0,0,0,0,7]);
 assert_eq!(u.format(),"00000001-0002-0003-0405-060000000007");
 let u1=Uuid::from_fields(3540651616,5282,4588,139,153,[0xf7,0x73,0x69,0x44,0xdb,0x8b]);
 assert_eq!(u1.format(),"d30a0e60-14a2-11ec-8b99-f7736944db8b");
 let ns=Uuid::from_fields(0x6ba7b810,0x9dad,0x11d1,0x80,0xb4,[0x00,0xc0,0x4f,0xd4,0x30,0xc8]);
 assert_eq!(ns.format(),"6ba7b810-9dad-11d1-80b4-00c04fd430c8");}
#[test] fn string_parsing_ok(){let u=Uuid::parse("d30a0e60-14a2-11ec-8b99-f7736944db8b").unwrap();
 assert_eq!(u.format(),"d30a0e60-14a2-11ec-8b99-f7736944db8b");}
#[test] fn string_parsing_capitalisation(){let u=Uuid::parse("D30A0E60-14A2-11EC-8B99-F7736944DB8B").unwrap();
 assert_eq!(u.format(),"d30a0e60-14a2-11ec-8b99-f7736944db8b");}
#[test] fn string_parsing_fail(){assert!(Uuid::parse("d30a0e60!14a2-11ec-8b99-f7736944db8b").is_none());}
#[test] fn stream_operator(){let u=Uuid::from_fields(3540651616,5282,4588,139,153,[0xf7,0x73,0x69,0x44,0xdb,0x8b]);
 assert_eq!(u.to_string(),"d30a0e60-14a2-11ec-8b99-f7736944db8b");}
}
