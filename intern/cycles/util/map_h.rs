//! Rust equivalent of upstream `intern/cycles/util/map.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/map.h";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";

use std::collections::{BTreeMap,HashMap};
pub type Map<K,V>=BTreeMap<K,V>;
pub type UnorderedMap<K,V>=HashMap<K,V>;
pub type UnorderedMultimap<K,V>=HashMap<K,Vec<V>>;
pub fn map_free_memory<K,V>(data:&mut BTreeMap<K,V>){*data=BTreeMap::new();}
pub fn unordered_map_free_memory<K,V>(data:&mut HashMap<K,V>){*data=HashMap::new();}
#[cfg(test)] mod tests{use super::*;
 #[test] fn free_clears(){let mut m:Map<i32,i32>=[(1,2)].into_iter().collect();
  map_free_memory(&mut m);assert!(m.is_empty());}}
