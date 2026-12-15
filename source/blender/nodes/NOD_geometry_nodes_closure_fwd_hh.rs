//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_closure_fwd.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_closure_fwd.hh";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

use std::sync::Arc;
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct Closure{pub signature_name:String}
pub type ClosurePtr=Arc<Closure>;
#[cfg(test)] mod tests{use super::*;#[test]fn ptr(){let c:ClosurePtr=Arc::new(Closure::default());assert!(c.signature_name.is_empty());}}
