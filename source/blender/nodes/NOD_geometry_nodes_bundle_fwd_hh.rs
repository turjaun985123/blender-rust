//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_bundle_fwd.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_bundle_fwd.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

use std::sync::Arc;
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct Bundle{pub items:std::collections::BTreeMap<String,String>}
pub type BundlePtr=Arc<Bundle>;
#[derive(Clone,Debug,PartialEq,Eq)] pub struct BundleItemValue{pub type_name:String,pub repr:String}
#[cfg(test)] mod tests{use super::*;#[test]fn ptr(){let b:BundlePtr=Arc::new(Bundle::default());assert!(b.items.is_empty());}}
