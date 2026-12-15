//! Port of upstream Blender file `extern/gmock/include/gmock/internal/gmock-pp.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 279 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gmock/include/gmock/internal/gmock-pp.h";
pub const ORIGINAL_LINES: u32 = 279;
pub const STATUS: &str = "written-partial: C preprocessor sequence-expansion macros (GMOCK_PP_*) replaced by const-fn equivalents; macro token-pasting not ported";

//! Preprocessor sequence utilities, as const functions over slices.
pub const fn pp_count<T>(seq:&[T])->usize{seq.len()}
pub const fn pp_head<'a,T>(seq:&'a [T])->Option<&'a T>{if seq.is_empty(){None}else{Some(&seq[0])}}
pub const fn pp_tail_len<T>(seq:&[T])->usize{if seq.is_empty(){0}else{seq.len()-1}}
pub fn pp_for_each<T,F:FnMut(&T)>(seq:&[T],mut f:F){for x in seq{f(x)}}
pub fn pp_join(seq:&[&str],sep:&str)->String{seq.join(sep)}
pub fn pp_repeat<T:Clone>(value:&T,n:usize)->Vec<T>{vec![value.clone();n]}
pub fn pp_enumerate<T:Clone>(seq:&[T])->Vec<(usize,T)>{seq.iter().cloned().enumerate().collect()}
pub fn pp_zip<A:Clone,B:Clone>(a:&[A],b:&[B])->Vec<(A,B)>{a.iter().cloned().zip(b.iter().cloned()).collect()}
pub fn pp_reverse<T:Clone>(seq:&[T])->Vec<T>{seq.iter().rev().cloned().collect()}
pub const fn pp_is_empty<T>(seq:&[T])->bool{seq.is_empty()}
pub fn pp_cat(parts:&[&str])->String{parts.concat()}
/// GMOCK_PP_STRINGIZE equivalent.
pub fn pp_stringize(s:&str)->String{format!("{:?}",s)}
pub fn pp_comma_list(items:&[String])->String{items.join(", ")}
#[macro_export] macro_rules! gmock_pp_count { () => {0usize}; ($h:expr $(,$t:expr)*) => {1usize + $crate::gmock_pp_count!($($t),*)} }
#[cfg(test)] mod tests{use super::*;#[test]fn seq(){assert_eq!(pp_count(&[1,2,3]),3);assert_eq!(pp_join(&["a","b"],","),"a,b");assert_eq!(pp_repeat(&7,2),vec![7,7]);}}
