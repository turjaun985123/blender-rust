//! GImpact memory helpers: copy/zero/constant arrays, swap, memcpy
//! Third-party origin: Bullet Physics / GImpact, zlib license (Bullet); GImpact portions LGPL/zlib dual as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_memory.h";
pub const ORIGINAL_LINES: u32 = 177;
pub const STATUS: &str = "written";
pub type Scalar = f32;

pub type GimAllocFunction=fn(usize)->Vec<u8>;
pub type GimAllocaFunction=fn(usize)->Vec<u8>;
pub type GimReallocFunction=fn(Vec<u8>,usize,usize)->Vec<u8>;
pub type GimFreeFunction=fn(Vec<u8>);
pub fn gim_copy_arrays<T:Copy>(dest:&mut [T],src:&[T]){let n=dest.len().min(src.len());dest[..n].copy_from_slice(&src[..n]);}
pub fn gim_copy_arrays_with<T,U,F:Fn(&T)->U>(dest:&mut [U],src:&[T],f:F){for(d,s)in dest.iter_mut().zip(src.iter()){*d=f(s);}}
pub fn gim_zero_array<T:Default+Copy>(a:&mut [T]){for v in a.iter_mut(){*v=T::default();}}
pub fn gim_constant_array<T:Copy>(a:&mut [T],c:T){for v in a.iter_mut(){*v=c;}}
/// SIMD memcpy analogue: chunked copy (16-byte blocks then tail).
pub fn gim_simd_memcpy(dst:&mut [u8],src:&[u8]){let n=dst.len().min(src.len());let mut i=0;
 while i+16<=n{let mut block=[0u8;16];block.copy_from_slice(&src[i..i+16]);dst[i..i+16].copy_from_slice(&block);i+=16;}
 if i<n{dst[i..n].copy_from_slice(&src[i..n]);}}
pub fn gim_swap_elements<T>(a:&mut [T],i:usize,j:usize){if i<a.len()&&j<a.len()&&i!=j{a.swap(i,j);}}
pub fn gim_swap_elements_memcpy<T:Copy>(a:&mut [T],i:usize,j:usize){if i<a.len()&&j<a.len(){let t=a[i];a[i]=a[j];a[j]=t;}}
/// Byte-slice element swap for fixed-size elements (gim_swap_elements_ptr).
pub fn gim_swap_elements_ptr(a:&mut [u8],elem_size:usize,i:usize,j:usize){
 if elem_size==0{return;}let (oi,oj)=(i*elem_size,j*elem_size);
 if oj+elem_size>a.len()||oi+elem_size>a.len()||i==j{return;}
 for k in 0..elem_size{a.swap(oi+k,oj+k);}}
pub fn gim_alloc(size:usize)->Vec<u8>{vec![0u8;size]}
pub fn gim_alloca(size:usize)->Vec<u8>{vec![0u8;size]}
pub fn gim_realloc(mut v:Vec<u8>,_old:usize,new_size:usize)->Vec<u8>{v.resize(new_size,0);v}
pub fn gim_free(v:Vec<u8>){drop(v);}
/// Prefetch hint analogue: touch cache lines (no-op semantically).
pub fn gim_prefetch(data:&[u8],index:usize)->u8{data.get(index).copied().unwrap_or(0)}
#[cfg(test)] mod tests{use super::*;#[test]fn ops(){let mut d=[0u8;20];gim_simd_memcpy(&mut d,&[7u8;20]);assert!(d.iter().all(|&x|x==7));
 let mut a=[1,2,3];gim_swap_elements(&mut a,0,2);assert_eq!(a,[3,2,1]);
 let mut b=[0u8;8];gim_constant_array(&mut b,9);gim_zero_array(&mut b);assert_eq!(b,[0;8]);}}
