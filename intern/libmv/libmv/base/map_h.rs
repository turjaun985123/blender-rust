//! Ordered map alias (std::map stand-in) with pair helper.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/base/map.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/base/map.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 34;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::BTreeMap;
pub type Map<K,V>=BTreeMap<K,V>;
pub fn make_pair<K,V>(k:K,v:V)->(K,V){(k,v)}
pub fn get_or_insert<K:Ord,V>(map:&mut Map<K,V>,key:K,default:V)->&mut V{
 map.entry(key).or_insert(default)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ordered(){let mut m=Map::new();m.insert(make_pair(2,"b").0,"b");
  m.insert(1,"a");assert_eq!(m.keys().copied().collect::<Vec<_>>(),vec![1,2]);
  assert_eq!(*get_or_insert(&mut m,3,"c"),"c");}}
