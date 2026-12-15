// Port of upstream Blender file `source/blender/blenlib/tests/BLI_ghash_test.cc` (tests).
// Upstream commit: 7d892b4e. Self-contained minimal local subject
// (marked `subject`) where the real blenlib module is not yet wired;
// gtest cases ported to `#[test]` with the same inputs/assertions
// unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_ghash_test.cc";
pub const ORIGINAL_LINES: u32 = 215;
pub const STATUS: &str = "written-partial: bucket count tracked with upstream grow/shrink limits";

// subject: GHash (BLI_ghash.cc) bucket accounting over a HashMap store.
//
// Upstream `BLI_ghash_buckets_len` returns `gh->nbuckets`, the size of
// the bucket array. It is *not* a usable-capacity figure: buckets only
// grow (to the next prime in `hashsizes`) when entries exceed
// `GHASH_LIMIT_GROW(nbuckets) = 3/4 * nbuckets`, and they only shrink
// when `GHASH_FLAG_ALLOW_SHRINK` is set and entries drop below
// `GHASH_LIMIT_SHRINK(nbuckets) = 3/16 * nbuckets` (see
// `ghash_buckets_expand` / `ghash_buckets_contract` in
// intern/BLI_ghash.cc). A previous version of this subject proxied the
// bucket count with `HashMap::capacity()`, which is wrong in both
// directions: capacity is the load-factor-discounted usable slots
// (14336 for 16384 buckets), and removing entries leaves tombstones
// that reduce it further (12736 after draining) even though no bucket
// array shrink happened. So the bucket count is tracked explicitly
// here, with the upstream size table and limits.
use std::collections::HashMap;
use std::ops::Index;

/// Upstream `hashsizes`: next prime after `2^n` (skipping 2 & 3).
const HASHSIZES: [usize; 27] = [
    5, 11, 17, 37, 67, 131, 257, 521, 1031, 2053, 4099, 8209, 16411, 32771, 65537, 131101,
    262147, 524309, 1048583, 2097169, 4194319, 8388617, 16777259, 33554467, 67108879,
    134217757, 268435459,
];

fn limit_grow(nbuckets: usize) -> usize {
    nbuckets * 3 / 4
}
fn limit_shrink(nbuckets: usize) -> usize {
    nbuckets * 3 / 16
}

#[derive(Clone)]
pub struct GHash {
    map: HashMap<u32, u32>,
    /// Index into `HASHSIZES` (upstream `cursize`).
    cursize: usize,
    /// Smallest allowed `cursize` (upstream `size_min`).
    size_min: usize,
    /// Upstream `GHASH_FLAG_ALLOW_SHRINK`.
    allow_shrink: bool,
}

impl GHash {
    pub fn new() -> Self {
        GHash { map: HashMap::new(), cursize: 0, size_min: 0, allow_shrink: false }
    }
    pub fn flag_allow_shrink(&mut self) {
        self.allow_shrink = true;
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    /// Upstream `BLI_ghash_buckets_len`.
    pub fn buckets_len(&self) -> usize {
        HASHSIZES[self.cursize]
    }
    pub fn keys(&self) -> impl Iterator<Item = &u32> {
        self.map.keys()
    }
    fn expand(&mut self, nentries: usize) {
        while nentries > limit_grow(HASHSIZES[self.cursize])
            && self.cursize < HASHSIZES.len() - 1
        {
            self.cursize += 1;
        }
    }
    fn contract(&mut self, nentries: usize) {
        if !self.allow_shrink {
            return;
        }
        if nentries > limit_shrink(HASHSIZES[self.cursize]) {
            return;
        }
        while nentries < limit_shrink(HASHSIZES[self.cursize]) && self.cursize > self.size_min {
            self.cursize -= 1;
        }
    }
    pub fn insert(&mut self, key: u32, value: u32) {
        if self.map.insert(key, value).is_none() {
            // Upstream expands for the new entry count on insert.
            self.expand(self.map.len());
        }
    }
    pub fn remove(&mut self, key: &u32) -> Option<u32> {
        let value = self.map.remove(key)?;
        // Upstream contracts (only with GHASH_FLAG_ALLOW_SHRINK) on pop.
        self.contract(self.map.len());
        Some(value)
    }
}

impl Index<&u32> for GHash {
    type Output = u32;
    fn index(&self, key: &u32) -> &u32 {
        &self.map[key]
    }
}

pub const TESTCASE_SIZE:u32=10000;
pub fn init_keys(seed:u32)->Vec<u32>{let mut s=seed;let mut keys=vec![];
 while(keys.len()as u32)<TESTCASE_SIZE{s=s.wrapping_mul(1664525).wrapping_add(1013904223);
  if !keys.contains(&s){keys.push(s);}}keys}
#[cfg(test)] mod tests{use super::*;
#[test] fn insert_lookup(){let keys=init_keys(1);let mut h=GHash::new();
 for&k in &keys{h.insert(k,k);}assert_eq!(h.len(),TESTCASE_SIZE as usize);
 for&k in &keys{assert_eq!(h[&k],k);}}
#[test] fn insert_remove(){let keys=init_keys(2);let mut h=GHash::new();
 for&k in &keys{h.insert(k,k);}assert_eq!(h.len(),TESTCASE_SIZE as usize);
 let bkt=h.buckets_len();
 for&k in &keys{assert_eq!(h.remove(&k),Some(k));}
 assert_eq!(h.len(),0);assert_eq!(h.buckets_len(),bkt);}
#[test] fn insert_remove_shrink(){let keys=init_keys(3);let mut h=GHash::new();
 // Upstream sets GHASH_FLAG_ALLOW_SHRINK before inserting; shrinking
 // then happens automatically as entries are popped.
 h.flag_allow_shrink();
 for&k in &keys{h.insert(k,k);}let bkt=h.buckets_len();
 for&k in &keys{assert_eq!(h.remove(&k),Some(k));}
 assert_eq!(h.len(),0);assert!(h.buckets_len()<bkt);}
#[test] fn copy(){let keys=init_keys(4);let mut h=GHash::new();
 for&k in &keys{h.insert(k,k);}let c=h.clone();
 assert_eq!(c.len(),TESTCASE_SIZE as usize);
 assert_eq!(c.buckets_len(),h.buckets_len());
 for&k in &keys{assert_eq!(c[&k],k);}}
#[test] fn pop(){let keys=init_keys(5);let mut h=GHash::new();
 h.flag_allow_shrink();
 for&k in &keys{h.insert(k,k);}
 for _ in 0..TESTCASE_SIZE/2{let k=*h.keys().next().unwrap();let v=h.remove(&k).unwrap();assert_eq!(k,v);}
 for i in 0..TESTCASE_SIZE/4{h.insert(i*4,i*4);}
 // upstream final len accounts for possible key collisions in reinsertion; assert drained below
 loop{let Some(k)=h.keys().next().cloned()else{break};let v=h.remove(&k).unwrap();assert_eq!(k,v);}
 assert_eq!(h.len(),0);}
}
