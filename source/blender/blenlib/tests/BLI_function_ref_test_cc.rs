//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_function_ref_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_function_ref_test.cc";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written-partial: overload selection via distinct fn types; null as Option";

// subject: FunctionRef as &dyn Fn / Option<&dyn Fn>.
pub type FunctionRef<'a,A,R>=Option<&'a dyn Fn(A)->R>;
pub fn perform_binary_operation(a:i32,b:i32,op:&dyn Fn(i32,i32)->i32)->i32{op(a,b)}
#[cfg(test)] mod tests{use super::*;
#[test] fn stateless_lambda(){assert_eq!(perform_binary_operation(4,6,&|a,b|a-b),-2);}
#[test] fn statefull_lambda(){let factor=10;
 assert_eq!(perform_binary_operation(2,3,&|a,b|factor*(a+b)),50);}
#[test] fn standalone_function(){fn add(a:i32,b:i32)->i32{a+b}
 assert_eq!(perform_binary_operation(10,5,&add),15);}
#[test] fn constant_function(){let f=||42;let r:&dyn Fn()->i32=&f;assert_eq!(r(),42);}
#[test] fn mutable_statefull_lambda(){let counter=std::cell::Cell::new(0);
 let f=||{let v=counter.get();counter.set(v+1);v};let r:&dyn Fn()->i32=&f;
 assert_eq!(r(),0);assert_eq!(r(),1);assert_eq!(r(),2);}
#[test] fn null(){let r:FunctionRef<(),i32>=None;assert!(r.is_none());
 let f=||1;let r:FunctionRef<(),i32>=Some(&f);assert!(r.is_some());
 let r:FunctionRef<(),i32>=None;assert!(r.is_none());}
#[test] fn copy_does_not_reference_function_ref(){let f=||1;let x:&dyn Fn()->i32=&f;let y=x;assert_eq!(y(),1);}
#[test] fn copy_does_not_reference_function_ref2(){let f=||1;let y:&dyn Fn()->i32=&f;let x=y;assert_eq!(x(),1);}
#[test] fn reference_another_function_ref(){let c=std::cell::Cell::new(0);
 let f=move||{let v=c.get()+1;c.set(v);v};let y:&dyn Fn()->i32=&f;
 assert_eq!(y(),1);assert_eq!(y(),2);}
#[test] fn initialize_with_null(){let f:Option<&dyn Fn(i32,i32)->i32>=None;assert!(f.is_none());}
#[test] fn overload_selection(){fn overload_str(_:&dyn Fn(&str))->i32{1}
 fn overload_int(_:&dyn Fn(i32))->i32{2}
 assert_eq!(overload_str(&|_|{}),1);assert_eq!(overload_int(&|_|{}),2);}
#[test] fn falsy_std_function(){let f1:Option<&dyn Fn()>=None;let g=||{};let f2:Option<&dyn Fn()>=Some(&g);
 assert!(f1.is_none());assert!(f2.is_some());}
#[test] fn falsy_function_pointer(){let f1:Option<fn()>=None;fn g(){} let f2:Option<fn()>=Some(g);
 assert!(f1.is_none());assert!(f2.is_some());}
}
