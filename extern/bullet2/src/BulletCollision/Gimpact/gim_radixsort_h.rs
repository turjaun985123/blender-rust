//! GImpact radix sort (LSD, 8-bit passes) and comparators
//! Third-party origin: Bullet Physics / GImpact, zlib license (Bullet); GImpact portions LGPL/zlib dual as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_radixsort.h";
pub const ORIGINAL_LINES: u32 = 386;
pub const STATUS: &str = "written";
pub type Scalar = f32;

use std::cmp::Ordering;
pub trait LessComparator<T>{fn less(&self,a:&T,b:&T)->bool;}
#[derive(Clone,Copy,Default)] pub struct LessComparatorImpl;
impl<T:PartialOrd> LessComparator<T> for LessComparatorImpl{fn less(&self,a:&T,b:&T)->bool{a<b}}
pub trait IntegerComparator<T,Z>{fn compare(&self,a:&T,b:&T)->Z;}
#[derive(Clone,Copy,Default)] pub struct IntegerComparatorImpl;
impl<T:Ord> IntegerComparator<T,i32> for IntegerComparatorImpl{fn compare(&self,a:&T,b:&T)->i32{match a.cmp(b){Ordering::Less=>-1,Ordering::Equal=>0,Ordering::Greater=>1}}}
pub trait UintKeyFunc<T>{fn key(&self,v:&T)->u32;}
#[derive(Clone,Copy,Default)] pub struct UintKeyFuncImpl;
impl UintKeyFunc<u32> for UintKeyFuncImpl{fn key(&self,v:&u32)->u32{*v}}
impl UintKeyFunc<i32> for UintKeyFuncImpl{fn key(&self,v:&i32)->u32{(*v as u32)^0x8000_0000}}
impl UintKeyFunc<f32> for UintKeyFuncImpl{fn key(&self,v:&f32)->u32{let b=v.to_bits();if b>>31!=0{!b}else{b|0x8000_0000}}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct GimRsortToken{pub key:u32,pub value:u32}
impl GimRsortToken{pub fn new(key:u32,value:u32)->Self{Self{key,value}}}
#[derive(Clone,Copy,Default)] pub struct GimRsortTokenComparator;
impl LessComparator<GimRsortToken> for GimRsortTokenComparator{fn less(&self,a:&GimRsortToken,b:&GimRsortToken)->bool{a.key<b.key}}
/// Stable LSD radix sort by 32-bit key, 4 passes of 8 bits.
pub fn gim_radix_sort_by_key<T:Copy,F:Fn(&T)->u32>(data:&mut [T],key:F){
 if data.len()<2{return;}
 let mut buf=data.to_vec();let mut counts=[0usize;256];
 for pass in 0..4{
   counts=[0;256];
   for v in data.iter(){counts[((key(v)>>(pass*8))&0xff)as usize]+=1;}
   let mut sum=0usize;for c in counts.iter_mut(){let t=*c;*c=sum;sum+=t;}
   for v in data.iter(){let k=((key(v)>>(pass*8))&0xff)as usize;buf[counts[k]]=*v;counts[k]+=1;}
   data.copy_from_slice(&buf);
 }
}
pub fn gim_radix_sort_tokens(tokens:&mut [GimRsortToken]){gim_radix_sort_by_key(tokens,|t|t.key);}
pub fn gim_radix_sort_u32(data:&mut [u32]){gim_radix_sort_by_key(data,|v|*v);}
pub fn gim_radix_sort_i32(data:&mut [i32]){gim_radix_sort_by_key(data,|v|(*v as u32)^0x8000_0000);}
pub fn gim_radix_sort_f32(data:&mut [f32]){gim_radix_sort_by_key(data,|v|UintKeyFuncImpl.key(v));}
/// Tokenise values with keys, sort, return sorted indices (stable).
pub fn gim_radix_sort_indices<F:Fn(usize)->u32>(n:usize,key:F)->Vec<u32>{
 let mut toks:Vec<GimRsortToken>=(0..n).map(|i|GimRsortToken::new(key(i),i as u32)).collect();
 gim_radix_sort_tokens(&mut toks);toks.iter().map(|t|t.value).collect()}
pub fn copy_elements<T:Copy>(dst:&mut [T],src:&[T]){let n=dst.len().min(src.len());dst[..n].copy_from_slice(&src[..n]);}
pub fn memcopy_elements(dst:&mut [u8],src:&[u8]){copy_elements(dst,src);}
#[cfg(test)] mod tests{use super::*;#[test]fn sorts(){let mut a=[5u32,1,300,2,1];gim_radix_sort_u32(&mut a);assert_eq!(a,[1,1,2,5,300]);
 let mut b=[3i32,-1,0,-100];gim_radix_sort_i32(&mut b);assert_eq!(b,[-100,-1,0,3]);
 let idx=gim_radix_sort_indices(3,|i|[9,1,5][i]);assert_eq!(idx,vec![1,2,0]);}}
