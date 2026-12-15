// Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_ghash_utils.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_ghash_utils.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 271;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Hash/compare helpers for `GHash`/`GSet`, plus convenience constructors.
// Comparison functions return true when keys are *different* (upstream
// convention). A minimal open-addressing table is included so the
// constructors have something concrete to build; the full `GHash`
// implementation lives in `BLI_ghash.cc` (not in this batch).

/// Murmur2 one-shot, needed by the murmur variants below.
fn hash_mm2(data: &[u8], seed: u32) -> u32 {
    const M: u32 = 0x5bd1e995;
    fn mix(hash: &mut u32, mut k: u32) {
        k = k.wrapping_mul(M);
        k ^= k >> 24;
        k = k.wrapping_mul(M);
        *hash = hash.wrapping_mul(M) ^ k;
    }
    let mut hash = seed ^ data.len() as u32;
    let mut rest = data;
    while rest.len() >= 4 {
        mix(&mut hash, u32::from_ne_bytes(rest[..4].try_into().unwrap()));
        rest = &rest[4..];
    }
    if rest.len() == 3 { hash ^= (rest[2] as u32) << 16; }
    if rest.len() >= 2 { hash ^= (rest[1] as u32) << 8; }
    if !rest.is_empty() {
        hash ^= rest[0] as u32;
        hash = hash.wrapping_mul(M);
    }
    hash ^= hash >> 13;
    hash = hash.wrapping_mul(M);
    hash ^= hash >> 15;
    hash
}

/// Python-style pointer hash: rotate away the likely-zero low bits.
/// Upstream shifts by `sizeof(uint[8]) - 4 = 28` on the truncated value.
pub fn ghashutil_ptrhash(key: usize) -> u32 {
    ((key >> 4) as u32) | ((key as u32) << 28)
}
pub fn ghashutil_ptrcmp(a: usize, b: usize) -> bool { a != b }

pub fn ghashutil_uinthash_v4(key: &[u32; 4]) -> u32 {
    let mut hash = key[0];
    hash = hash.wrapping_mul(37).wrapping_add(key[1]);
    hash = hash.wrapping_mul(37).wrapping_add(key[2]);
    hash = hash.wrapping_mul(37).wrapping_add(key[3]);
    hash
}
pub fn ghashutil_uinthash_v4_murmur(key: &[u32; 4]) -> u32 {
    let mut bytes = [0u8; 16];
    for (i, v) in key.iter().enumerate() {
        bytes[i * 4..i * 4 + 4].copy_from_slice(&v.to_ne_bytes());
    }
    hash_mm2(&bytes, 0)
}
pub fn ghashutil_uinthash_v4_cmp(a: &[u32; 4], b: &[u32; 4]) -> bool { a != b }

pub fn ghashutil_uinthash(mut key: u32) -> u32 {
    key = key.wrapping_add(!(key << 16));
    key ^= key >> 5;
    key = key.wrapping_add(key << 3);
    key ^= key >> 13;
    key = key.wrapping_add(!(key << 9));
    key ^= key >> 17;
    key
}
/// Integer key stored in a pointer.
pub fn ghashutil_inthash_p(ptr: usize) -> u32 {
    let mut key = ptr;
    key = key.wrapping_add(!(key << 16));
    key ^= key >> 5;
    key = key.wrapping_add(key << 3);
    key ^= key >> 13;
    key = key.wrapping_add(!(key << 9));
    key ^= key >> 17;
    (key & 0xffff_ffff) as u32
}
pub fn ghashutil_inthash_p_murmur(ptr: usize) -> u32 {
    hash_mm2(&ptr.to_ne_bytes(), 0)
}
pub fn ghashutil_inthash_p_simple(ptr: usize) -> u32 { ptr as u32 }
pub fn ghashutil_intcmp(a: usize, b: usize) -> bool { a != b }

/// Boost-style hash combine.
pub fn ghashutil_combine_hash(hash_a: usize, hash_b: usize) -> usize {
    hash_a ^ hash_b
        .wrapping_add(0x9e3779b9)
        .wrapping_add(hash_a << 6)
        .wrapping_add(hash_a >> 2)
}

/// djb2 over at most `n` bytes, stopping at NUL. Bytes are signed char.
pub fn ghashutil_strhash_n(key: &[u8], n: usize) -> u32 {
    let mut h: u32 = 5381;
    for &c in key.iter().take(n) {
        if c == 0 { break; }
        h = (h << 5).wrapping_add(h).wrapping_add(c as i8 as i32 as u32);
    }
    h
}
pub fn ghashutil_strhash_p(key: &[u8]) -> u32 {
    ghashutil_strhash_n(key, usize::MAX)
}
pub fn ghashutil_strhash_p_murmur(key: &[u8]) -> u32 {
    // Upstream hashes strlen + 1 bytes (including the NUL).
    let len = key.iter().position(|&c| c == 0).unwrap_or(key.len());
    let mut with_nul = key[..len].to_vec();
    with_nul.push(0);
    hash_mm2(&with_nul, 0)
}
pub fn ghashutil_strcmp(a: &[u8], b: &[u8]) -> bool {
    fn cstr(s: &[u8]) -> &[u8] {
        &s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())]
    }
    cstr(a) != cstr(b)
}

/// Pair of pointers used as a combined key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GHashPair {
    pub first: usize,
    pub second: usize,
}
pub fn ghashutil_pairalloc(first: usize, second: usize) -> Box<GHashPair> {
    Box::new(GHashPair { first, second })
}
pub fn ghashutil_pairhash(pair: &GHashPair) -> u32 {
    ghashutil_ptrhash(pair.first) ^ ghashutil_ptrhash(pair.second)
}
pub fn ghashutil_paircmp(a: &GHashPair, b: &GHashPair) -> bool {
    a.first != b.first || a.second != b.second
}
pub fn ghashutil_pairfree(pair: Box<GHashPair>) { drop(pair); }

/// Minimal hash table driven by upstream-style hash/compare functions.
/// `cmp` returns true when keys differ.
pub struct GHash<K, V> {
    hash_fn: fn(&K) -> u32,
    cmp_fn: fn(&K, &K) -> bool,
    entries: Vec<Option<(K, V)>>,
    len: usize,
    pub info: &'static str,
}
impl<K, V> GHash<K, V> {
    pub fn new_ex(
        hash_fn: fn(&K) -> u32, cmp_fn: fn(&K, &K) -> bool,
        info: &'static str, nentries_reserve: u32,
    ) -> Self {
        let capacity = (nentries_reserve as usize).max(8).next_power_of_two();
        Self {
            hash_fn,
            cmp_fn,
            entries: (0..capacity).map(|_| None).collect(),
            len: 0,
            info,
        }
    }
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    fn slot(&self, key: &K) -> usize {
        let mask = self.entries.len() - 1;
        let mut i = (self.hash_fn)(key) as usize & mask;
        loop {
            match &self.entries[i] {
                None => return i,
                Some((existing, _)) if !(self.cmp_fn)(existing, key) => return i,
                _ => i = (i + 1) & mask,
            }
        }
    }
    fn grow_if_needed(&mut self) {
        if self.len * 2 < self.entries.len() { return; }
        let new_capacity = self.entries.len() * 2;
        let old = std::mem::replace(
            &mut self.entries,
            (0..new_capacity).map(|_| None).collect());
        self.len = 0;
        for entry in old.into_iter().flatten() {
            self.insert(entry.0, entry.1);
        }
    }
    /// Insert; returns the previous value for the key, if any.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.grow_if_needed();
        let i = self.slot(&key);
        match &mut self.entries[i] {
            Some((_, old)) => Some(std::mem::replace(old, value)),
            slot @ None => {
                *slot = Some((key, value));
                self.len += 1;
                None
            }
        }
    }
    pub fn lookup(&self, key: &K) -> Option<&V> {
        self.entries[self.slot(key)].as_ref().map(|(_, v)| v)
    }
    pub fn contains(&self, key: &K) -> bool { self.lookup(key).is_some() }
    /// Remove without tombstones: rehash the following cluster.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let i = self.slot(key);
        let removed = self.entries[i].take()?;
        self.len -= 1;
        // Reinsert the rest of the probe cluster.
        let mask = self.entries.len() - 1;
        let mut j = (i + 1) & mask;
        while let Some(entry) = self.entries[j].take() {
            self.len -= 1;
            self.insert(entry.0, entry.1);
            j = (j + 1) & mask;
        }
        Some(removed.1)
    }
}

/// Set variant: keys only.
pub struct GSet<K> {
    inner: GHash<K, ()>,
}
impl<K> GSet<K> {
    pub fn new_ex(
        hash_fn: fn(&K) -> u32, cmp_fn: fn(&K, &K) -> bool,
        info: &'static str, nentries_reserve: u32,
    ) -> Self {
        Self { inner: GHash::new_ex(hash_fn, cmp_fn, info, nentries_reserve) }
    }
    pub fn insert(&mut self, key: K) -> bool { self.inner.insert(key, ()).is_none() }
    pub fn contains(&self, key: &K) -> bool { self.inner.contains(key) }
    pub fn remove(&mut self, key: &K) -> bool { self.inner.remove(key).is_some() }
    pub fn len(&self) -> usize { self.inner.len() }
}

// Convenience constructors, mirroring upstream names.
pub fn ghash_ptr_new_ex(info: &'static str, reserve: u32) -> GHash<usize, usize> {
    GHash::new_ex(|k| ghashutil_ptrhash(*k), |a, b| ghashutil_ptrcmp(*a, *b), info, reserve)
}
pub fn ghash_ptr_new(info: &'static str) -> GHash<usize, usize> { ghash_ptr_new_ex(info, 0) }
pub fn ghash_str_new_ex(info: &'static str, reserve: u32) -> GHash<String, usize> {
    GHash::new_ex(
        |k| ghashutil_strhash_p(k.as_bytes()),
        |a, b| ghashutil_strcmp(a.as_bytes(), b.as_bytes()),
        info, reserve)
}
pub fn ghash_str_new(info: &'static str) -> GHash<String, usize> { ghash_str_new_ex(info, 0) }
pub fn ghash_int_new_ex(info: &'static str, reserve: u32) -> GHash<usize, usize> {
    GHash::new_ex(|k| ghashutil_inthash_p(*k), |a, b| ghashutil_intcmp(*a, *b), info, reserve)
}
pub fn ghash_int_new(info: &'static str) -> GHash<usize, usize> { ghash_int_new_ex(info, 0) }
pub fn ghash_pair_new_ex(info: &'static str, reserve: u32) -> GHash<GHashPair, usize> {
    GHash::new_ex(ghashutil_pairhash, ghashutil_paircmp, info, reserve)
}
pub fn ghash_pair_new(info: &'static str) -> GHash<GHashPair, usize> { ghash_pair_new_ex(info, 0) }

pub fn gset_ptr_new_ex(info: &'static str, reserve: u32) -> GSet<usize> {
    GSet::new_ex(|k| ghashutil_ptrhash(*k), |a, b| ghashutil_ptrcmp(*a, *b), info, reserve)
}
pub fn gset_ptr_new(info: &'static str) -> GSet<usize> { gset_ptr_new_ex(info, 0) }
pub fn gset_str_new_ex(info: &'static str, reserve: u32) -> GSet<String> {
    GSet::new_ex(
        |k| ghashutil_strhash_p(k.as_bytes()),
        |a, b| ghashutil_strcmp(a.as_bytes(), b.as_bytes()),
        info, reserve)
}
pub fn gset_str_new(info: &'static str) -> GSet<String> { gset_str_new_ex(info, 0) }
pub fn gset_pair_new_ex(info: &'static str, reserve: u32) -> GSet<GHashPair> {
    GSet::new_ex(ghashutil_pairhash, ghashutil_paircmp, info, reserve)
}
pub fn gset_pair_new(info: &'static str) -> GSet<GHashPair> { gset_pair_new_ex(info, 0) }
pub fn gset_int_new_ex(info: &'static str, reserve: u32) -> GSet<usize> {
    GSet::new_ex(|k| ghashutil_inthash_p(*k), |a, b| ghashutil_intcmp(*a, *b), info, reserve)
}
pub fn gset_int_new(info: &'static str) -> GSet<usize> { gset_int_new_ex(info, 0) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_helpers() {
        assert_eq!(ghashutil_strhash_p(b""), 5381);
        assert_eq!(ghashutil_strhash_n(b"abc\0def", 100), ghashutil_strhash_p(b"abc"));
        assert!(!ghashutil_strcmp(b"a\0x", b"a\0y"));
        assert_eq!(ghashutil_uinthash_v4(&[1, 2, 3, 4]),
                   ((1 * 37 + 2) * 37 + 3) * 37 + 4);
        assert_ne!(ghashutil_uinthash(1), ghashutil_uinthash(2));
        let pair = ghashutil_pairalloc(0x1000, 0x2000);
        assert_eq!(ghashutil_pairhash(&pair),
                   ghashutil_ptrhash(0x1000) ^ ghashutil_ptrhash(0x2000));
        ghashutil_pairfree(pair);
    }
    #[test]
    fn tables_work() {
        let mut hash = ghash_str_new("test");
        for i in 0..100 {
            hash.insert(format!("key{i}"), i);
        }
        assert_eq!(hash.len(), 100);
        assert_eq!(hash.lookup(&String::from("key42")), Some(&42));
        assert_eq!(hash.remove(&String::from("key42")), Some(42));
        assert!(!hash.contains(&String::from("key42")));
        let mut set = gset_int_new("test");
        assert!(set.insert(7));
        assert!(!set.insert(7));
        assert!(set.contains(&7));
    }
}
