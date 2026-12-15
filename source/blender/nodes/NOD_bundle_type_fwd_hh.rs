//! Rust mirror of `source/blender/nodes/NOD_bundle_type_fwd.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_bundle_type_fwd.hh";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written";

use std::sync::Arc;
#[derive(Clone,Debug,PartialEq,Eq)] pub struct FlatBundleTypeFwd{pub name:String}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct NestedBundleTypeFwd{pub name:String}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum BundleTypeFwd{Flat(FlatBundleTypePtr),Nested(NestedBundleTypePtr)}
pub type FlatBundleTypePtr = Arc<FlatBundleTypeFwd>;
pub type NestedBundleTypePtr = Arc<NestedBundleTypeFwd>;
impl BundleTypeFwd{ pub fn name(&self)->&str{match self{Self::Flat(t)=>&t.name,Self::Nested(t)=>&t.name}} }
#[cfg(test)] mod tests{use super::*;#[test]fn ptr_share(){let p:FlatBundleTypePtr=Arc::new(FlatBundleTypeFwd{name:"A".into()});
 assert_eq!(BundleTypeFwd::Flat(p.clone()).name(),"A"); assert!(Arc::ptr_eq(&p,&p.clone()));}}
