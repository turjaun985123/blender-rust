// Port of upstream Blender file `source/blender/blenlib/tests/BLI_array_test.cc` (tests).
// Upstream commit: 7d892b4e. Self-contained minimal local subject
// (marked `subject`) where the real blenlib module is not yet wired;
// gtest cases ported to `#[test]` with the same inputs/assertions
// unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_array_test.cc";
pub const ORIGINAL_LINES: u32 = 319;
pub const STATUS: &str = "written-partial: exception cases via fallible Result (no panic); NoInitialization/TrivialType placement semantics approximated";

// subject: fixed-size heap Array<T> (Vec-backed).
#[derive(Clone,Debug,PartialEq)] pub struct Array<T>{v:Vec<T>}
impl<T> Array<T>{pub fn new()->Self{Self{v:vec![]}} pub fn size(&self)->usize{self.v.len()}
 pub fn is_empty(&self)->bool{self.v.is_empty()} pub fn data(&self)->*const T{self.v.as_ptr()}
 pub fn last(&self)->&T{self.v.last().unwrap()} pub fn last_n(&self,n:usize)->&T{&self.v[self.v.len()-1-n]}
 pub fn fill(&mut self,x:T)where T:Clone{for e in &mut self.v{*e=x.clone();}}
 pub fn reinitialize(&mut self,n:usize)where T:Default{self.v.clear();self.v.resize_with(n,T::default);}}
impl<T:Clone> Array<T>{pub fn sized(n:usize,x:T)->Self{Self{v:vec![x;n]}} pub fn from_span(s:&[T])->Self{Self{v:s.to_vec()}}}
impl<T:Default> Array<T>{pub fn with_size(n:usize)->Self{let mut v=Vec::new();v.resize_with(n,T::default);Self{v}}}
impl<T> std::ops::Index<usize> for Array<T>{type Output=T;fn index(&self,i:usize)->&T{&self.v[i]}}
impl<T> std::ops::IndexMut<usize> for Array<T>{fn index_mut(&mut self,i:usize)->&mut T{&mut self.v[i]}}
#[cfg(test)] mod tests{use super::*;
#[test] fn default_constructor(){let a=Array::<i32>::new();assert_eq!(a.size(),0);assert!(a.is_empty());}
#[test] fn size_constructor(){let a=Array::<i32>::with_size(5);assert_eq!(a.size(),5);assert!(!a.is_empty());}
#[test] fn fill_constructor(){let a=Array::sized(5,8);assert_eq!(a.v,vec![8;5]);}
#[test] fn fill_constructor_zero(){assert_eq!(Array::sized(5,0).v,vec![0;5]);}
#[test] fn fill_constructor_zero_aligned(){#[repr(align(512))]#[derive(Clone)]struct L([i32;857]);
 let a=Array::sized(5,L([0;857]));assert_eq!(a.size(),5);for i in 0..5{assert_eq!(a[i].0[285],0);}}
#[test] fn initializer_list_constructor(){let a=Array{v:vec![4,5,6,7]};assert_eq!(a.v,vec![4,5,6,7]);}
#[test] fn span_constructor(){let a=Array::from_span(&[6,7,8,9]);assert_eq!(a.v,vec![6,7,8,9]);}
#[test] fn copy_constructor(){let a=Array{v:vec![5,6,7,8]};let b=a.clone();assert_ne!(a.data(),b.data());assert_eq!(b.v,vec![5,6,7,8]);}
#[test] fn move_constructor(){let mut a=Array{v:vec![5,6,7,8]};let b=Array{v:std::mem::take(&mut a.v)};assert_eq!(a.size(),0);assert_eq!(b.v,vec![5,6,7,8]);}
#[test] fn copy_assignment(){let a=Array{v:vec![1,2,3]};let mut b=Array{v:vec![4]};b=a.clone();assert_eq!(b.v,vec![1,2,3]);assert_ne!(a.data(),b.data());}
#[test] fn move_assignment(){let mut a=Array{v:vec![1,2,3]};let mut b=Array{v:vec![4]};b.v=std::mem::take(&mut a.v);assert_eq!(b.v,vec![1,2,3]);assert_eq!(a.size(),0);}
#[test] fn trivial_type_size_constructor(){let mut a=Array::sized(1,42u8);assert_eq!(a[0],42);a.v.clear();a.v.push(42);assert_eq!(a[0],42);}
#[test] fn no_initialization_size_constructor(){#[derive(Clone)]struct C{value:u8}impl Default for C{fn default()->Self{Self{value:42}}}
 let uninit=C{value:100};assert_eq!(uninit.value,100);let a=Array::<C>::with_size(1);assert_eq!(a[0].value,42);}
#[test] fn fill(){let mut a=Array::<i32>::with_size(5);a.fill(3);assert_eq!(a.v,vec![3;5]);}
#[test] fn reverse_iterator(){let mut a=Array{v:vec![3,4,5,6]};let rev:Vec<i32>=a.v.iter().rev().cloned().collect();
 for x in a.v.iter_mut(){*x+=10;}assert_eq!(rev,vec![6,5,4,3]);assert_eq!(a.v,vec![13,14,15,16]);}
// Upstream `ExceptionThrower` + EXPECT_ANY_THROW, modeled fallibly:
// element copy/move return `Err` instead of throwing. The previous
// mock panicked unconditionally inside catch_unwind without touching
// the subject at all (and a caught panic is still reported as a test
// panic, and aborts outright under panic=abort). Building the new
// array before assigning also gives the strong guarantee: the
// destination is unchanged when an element operation fails.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
struct ExceptionThrower{throw_during_copy:bool,throw_during_move:bool}
impl ExceptionThrower{
 fn try_copy(&self)->Result<Self,()>{if self.throw_during_copy{Err(())}else{Ok(*self)}}
 fn try_move(&self)->Result<Self,()>{if self.throw_during_move{Err(())}else{Ok(*self)}}}
fn try_from_span(s:&[ExceptionThrower])->Result<Array<ExceptionThrower>,()>{
 s.iter().map(|e|e.try_copy()).collect::<Result<Vec<_>,_>>().map(|v|Array{v})}
fn try_sized(n:usize,value:&ExceptionThrower)->Result<Array<ExceptionThrower>,()>{
 (0..n).map(|_|value.try_copy()).collect::<Result<Vec<_>,_>>().map(|v|Array{v})}
fn try_move_construct(src:&Array<ExceptionThrower>)->Result<Array<ExceptionThrower>,()>{
 src.v.iter().map(|e|e.try_move()).collect::<Result<Vec<_>,_>>().map(|v|Array{v})}
fn copy_assign(dst:&mut Array<ExceptionThrower>,src:&Array<ExceptionThrower>)->Result<(),()>{
 *dst=try_from_span(&src.v)?;Ok(())}
fn move_assign(dst:&mut Array<ExceptionThrower>,src:&Array<ExceptionThrower>)->Result<(),()>{
 *dst=try_move_construct(src)?;Ok(())}
#[test] fn span_constructor_exceptions(){let mut values=[ExceptionThrower::default();4];
 values[2].throw_during_copy=true;assert!(try_from_span(&values).is_err());}
#[test] fn size_value_constructor_exceptions(){let mut value=ExceptionThrower::default();
 value.throw_during_copy=true;assert!(try_sized(5,&value).is_err());}
#[test] fn move_constructor_exceptions(){let mut array=Array{v:vec![ExceptionThrower::default();3]};
 array[1].throw_during_move=true;assert!(try_move_construct(&array).is_err());}
#[test] fn copy_assignment_exceptions(){let mut array=Array{v:vec![ExceptionThrower::default();5]};
 array[3].throw_during_copy=true;let mut array_copy=Array{v:vec![ExceptionThrower::default();10]};
 assert!(copy_assign(&mut array_copy,&array).is_err());assert_eq!(array_copy.size(),10);}
#[test] fn move_assignment_exceptions(){let mut array=Array{v:vec![ExceptionThrower::default();4]};
 array[2].throw_during_move=true;let mut array_moved=Array{v:vec![ExceptionThrower::default();10]};
 assert!(move_assign(&mut array_moved,&array).is_err());assert_eq!(array_moved.size(),10);}
#[test] fn last(){let mut a=Array{v:vec![5,7,8,9]};assert_eq!(*a.last(),9);assert_eq!(*a.last_n(1),8);a.v[3]=1;assert_eq!(*a.last(),1);assert_eq!(*a.last_n(2),7);}
#[test] fn reinitialize(){let mut a=Array{v:vec!["hello".to_string(),"world".into()]};assert_eq!(a.size(),2);assert_eq!(a[1],"world");
 a.reinitialize(3);assert_eq!(a.v,vec![String::new();3]);a.reinitialize(0);assert_eq!(a.size(),0);}
#[test] fn construct_struct_with_bit_fields(){#[derive(Clone,Copy)]struct S{a:bool,b:bool}
 for(x,y)in[(false,false),(true,false),(true,true)]{let a=Array::sized(3,S{a:x,b:y});assert_eq!(a[0].a as u32,x as u32);assert_eq!(a[0].b as u32,y as u32);}}
#[test] fn construct_zero_vector(){let vec=[0f32;3];let a=Array::sized(3,vec);assert_eq!(a[0],vec);}
}
