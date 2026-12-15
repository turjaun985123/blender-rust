//! Rust conversion of upstream Blender file `intern/cycles/util/md5.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/md5.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 393;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Incremental MD5 hasher (RFC 1321), used for disk-cache keys.
#[derive(Clone)]
pub struct Md5Hash { count:[u32;2], abcd:[u32;4], buf:[u8;64], buflen:usize }
pub type MD5Hash = Md5Hash;
const K:[u32;64]=[0xd76aa478,0xe8c7b756,0x242070db,0xc1bdceee,0xf57c0faf,0x4787c62a,0xa8304613,0xfd469501,0x698098d8,0x8b44f7af,0xffff5bb1,0x895cd7be,0x6b901122,0xfd987193,0xa679438e,0x49b40821,0xf61e2562,0xc040b340,0x265e5a51,0xe9b6c7aa,0xd62f105d,0x02441453,0xd8a1e681,0xe7d3fbc8,0x21e1cde6,0xc33707d6,0xf4d50d87,0x455a14ed,0xa9e3e905,0xfcefa3f8,0x676f02d9,0x8d2a4c8a,0xfffa3942,0x8771f681,0x6d9d6122,0xfde5380c,0xa4beea44,0x4bdecfa9,0xf6bb4b60,0xbebfbc70,0x289b7ec6,0xeaa127fa,0xd4ef3085,0x04881d05,0xd9d4d039,0xe6db99e5,0x1fa27cf8,0xc4ac5665,0xf4292244,0x432aff97,0xab9423a7,0xfc93a039,0x655b59c3,0x8f0ccc92,0xffeff47d,0x85845dd1,0x6fa87e4f,0xfe2ce6e0,0xa3014314,0x4e0811a1,0xf7537e82,0xbd3af235,0x2ad7d2bb,0xeb86d391];
const S:[u32;64]=[7,12,17,22,7,12,17,22,7,12,17,22,7,12,17,22,5,9,14,20,5,9,14,20,5,9,14,20,5,9,14,20,4,11,16,23,4,11,16,23,4,11,16,23,4,11,16,23,6,10,15,21,6,10,15,21,6,10,15,21,6,10,15,21];
impl Default for Md5Hash { fn default()->Self{Self::new()} }
impl Md5Hash {
 pub fn new()->Self{Self{count:[0,0],abcd:[0x67452301,0xefcdab89,0x98badcfe,0x10325476],buf:[0;64],buflen:0}}
 fn process(&mut self, block:&[u8]) {
  let mut m=[0u32;16];
  for i in 0..16 { m[i]=u32::from_le_bytes([block[4*i],block[4*i+1],block[4*i+2],block[4*i+3]]); }
  let (mut a,mut b,mut c,mut d)=(self.abcd[0],self.abcd[1],self.abcd[2],self.abcd[3]);
  for i in 0..64 {
   let (f,g)=match i/16 {0=>((b&c)|(!b&d),i),1=>((d&b)|(!d&c),(5*i+1)%16),2=>(b^c^d,(3*i+5)%16),_=>(c^(b|!d),(7*i)%16)};
   let tmp=d; d=c; c=b;
   b=b.wrapping_add(a.wrapping_add(f).wrapping_add(K[i]).wrapping_add(m[g]).rotate_left(S[i]));
   a=tmp;
  }
  self.abcd[0]=self.abcd[0].wrapping_add(a); self.abcd[1]=self.abcd[1].wrapping_add(b);
  self.abcd[2]=self.abcd[2].wrapping_add(c); self.abcd[3]=self.abcd[3].wrapping_add(d);
 }
 pub fn append(&mut self, mut data:&[u8]) {
  let bits=(data.len() as u64).wrapping_mul(8);
  let lo=self.count[0].wrapping_add(bits as u32);
  if lo<self.count[0] { self.count[1]=self.count[1].wrapping_add(1); }
  self.count[0]=lo; self.count[1]=self.count[1].wrapping_add((bits>>32) as u32);
  if self.buflen>0 {
   let take=(64-self.buflen).min(data.len());
   self.buf[self.buflen..self.buflen+take].copy_from_slice(&data[..take]);
   self.buflen+=take; data=&data[take..];
   if self.buflen==64 { let b=self.buf; self.process(&b); self.buflen=0; }
  }
  while data.len()>=64 { self.process(&data[..64]); data=&data[64..]; }
  if !data.is_empty() { self.buf[..data.len()].copy_from_slice(data); self.buflen=data.len(); }
 }
 pub fn append_str(&mut self, s:&str){ self.append(s.as_bytes()); }
 pub fn append_file(&mut self, filepath:&str)->bool {
  match std::fs::read(filepath){Ok(d)=>{self.append(&d);true}Err(_)=>false}
 }
 fn finish(mut self)->[u8;16]{
  let bitlen=((self.count[1] as u64)<<32)|(self.count[0] as u64);
  self.append(&[0x80]);
  while self.buflen!=56 { self.append(&[0]); }
  // Append length without disturbing the saved bit count logic: feed raw.
  let lb=bitlen.to_le_bytes();
  // buflen==56, so these 8 bytes complete the block via append's buffer path.
  self.buf[56..64].copy_from_slice(&lb); let b=self.buf; self.process(&b);
  let mut out=[0u8;16];
  for i in 0..4 { out[4*i..4*i+4].copy_from_slice(&self.abcd[i].to_le_bytes()); }
  out
 }
 pub fn digest(self)->[u8;16]{self.finish()}
 pub fn get_hex(self)->String{ self.finish().iter().map(|b|format!("{b:02x}")).collect() }
}
pub fn util_md5_string(s:&str)->String{ let mut h=Md5Hash::new(); h.append_str(s); h.get_hex() }
#[cfg(test)] mod tests { use super::*;
 #[test] fn known_vectors(){ assert_eq!(util_md5_string(""),"d41d8cd98f00b204e9800998ecf8427e");
  assert_eq!(util_md5_string("abc"),"900150983cd24fb0d6963f7d28e17f72");
  let mut h=Md5Hash::new(); h.append(b"a"); h.append(b"bc");
  assert_eq!(h.get_hex(),"900150983cd24fb0d6963f7d28e17f72"); } }

/// Hash raw bytes in one shot.
pub fn util_md5_bytes(data:&[u8])->String{let mut h=Md5Hash::new();h.append(data);h.get_hex()}
