//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/pss/pss/pss_common.h";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written";

// Intel PSS common helpers; BSD-3-Clause, (c) 2014 Intel Corporation.
pub fn serial_destroy<T>(v:&mut Vec<T>){while v.pop().is_some(){}}
pub fn serial_move_merge<T:Clone,F:Fn(&T,&T)->bool>(xs:&[T],ys:&[T],comp:F)->Vec<T>{let(mut i,mut j)=(0,0);let mut out=Vec::with_capacity(xs.len()+ys.len());while i<xs.len()&&j<ys.len(){if comp(&ys[j],&xs[i]){out.push(ys[j].clone());j+=1}else{out.push(xs[i].clone());i+=1}}out.extend_from_slice(&xs[i..]);out.extend_from_slice(&ys[j..]);out}
/// inplace: 2 = sort only; 1 = sort + default temp; 0 = sort + move copy to temp.
pub fn stable_sort_base_case<T:Clone+Default,F:Fn(&T,&T)->std::cmp::Ordering>(xs:&mut [T],zs:&mut Vec<T>,inplace:i32,comp:F){xs.sort_by(|a,b|comp(a,b));if inplace!=2{zs.clear();if inplace!=0{zs.resize_with(xs.len(),T::default)}else{zs.extend_from_slice(xs)}}}
pub struct RawBuffer{buf:Option<Vec<u8>>}
impl RawBuffer{pub fn new(bytes:usize)->Self{Self{buf:Some(vec![0;bytes])}}pub fn is_ok(&self)->bool{self.buf.is_some()}pub fn get(&self)->Option<&[u8]>{self.buf.as_deref()}pub fn get_mut(&mut self)->Option<&mut [u8]>{self.buf.as_deref_mut()}}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let mut a=vec![1,3];let b=vec![2];assert_eq!(serial_move_merge(&a,&b,|x,y|x<y),vec![1,2,3]);let mut z=vec![];stable_sort_base_case(&mut a,&mut z,0,|x,y|x.cmp(y));assert_eq!(z,a);assert!(RawBuffer::new(4).is_ok());serial_destroy(&mut a);assert!(a.is_empty());}}
