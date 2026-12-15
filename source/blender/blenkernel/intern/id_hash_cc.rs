//! Deep hashing of linked data-blocks: a linked ID's hash covers its
//! source file's bytes, its name, and recursively the deep hashes of
//! everything it references, so a change anywhere in the dependency
//! closure changes the root hash. Missing/changed source files are
//! reported by category instead of producing a hash.
//!
//! Self-contained: the ID graph is an explicit node list, file bytes
//! come through a small trait (real files by default), and the
//! 128-bit hash is a local streaming construction (see STATUS).

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/id_hash.cc";
pub const ORIGINAL_LINES: usize = 276;
pub const STATUS: &str = "written-partial: XXH3-128 replaced by a local 128-bit streaming hash (values differ from upstream); memory-mapped file read replaced by buffered read; Main/ID/library-walk replaced by an explicit node graph with the same link-flag semantics";

/// ID-walk flags relevant to hashing (BKE_lib_query.hh).
pub const IDWALK_CB_EMBEDDED: i32 = 1 << 4;
pub const IDWALK_CB_EMBEDDED_NOT_OWNING: i32 = 1 << 5;
pub const IDWALK_CB_LOOPBACK: i32 = 1 << 6;
pub const IDWALK_CB_HASH_IGNORE: i32 = 1 << 20;

/// Sentinels mixed in for a null link and for a circular reference,
/// so both differ from "no link at all" and from each other. Values
/// match upstream.
pub const NULL_LINK_SENTINEL: i32 = 452_942_579;
pub const CIRCULAR_LINK_SENTINEL: i32 = 234_632_342;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IdHash {
    pub data: [u8; 16],
}
impl IdHash {
    pub fn is_null(&self) -> bool {
        self.data == [0; 16]
    }
}

pub fn id_hash_to_hex(hash: &IdHash) -> String {
    let mut out = String::with_capacity(32);
    for byte in hash.data {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Streaming 128-bit hash: two 64-bit lanes with different seeds,
/// FNV-style byte absorption plus a splitmix finaliser per lane.
/// Deterministic across runs and platforms (little-endian output).
#[derive(Clone, Debug)]
pub struct Hash128 {
    lanes: [u64; 2],
    len: u64,
}
impl Default for Hash128 {
    fn default() -> Self {
        Self::new()
    }
}
impl Hash128 {
    pub fn new() -> Self {
        Self {
            lanes: [0xcbf2_9ce4_8422_2325, 0x8422_2325_cbf2_9ce4],
            len: 0,
        }
    }
    pub fn update(&mut self, bytes: &[u8]) {
        const PRIME: u64 = 0x0000_0100_0000_01b3;
        for &b in bytes {
            self.lanes[0] = (self.lanes[0] ^ b as u64).wrapping_mul(PRIME);
            self.lanes[1] = (self.lanes[1] ^ (b as u64).rotate_left(23))
                .wrapping_mul(PRIME.rotate_left(17));
            self.lanes[1] ^= self.lanes[0] >> 29;
        }
        self.len = self.len.wrapping_add(bytes.len() as u64);
    }
    pub fn update_i32(&mut self, value: i32) {
        self.update(&value.to_le_bytes());
    }
    pub fn digest(&self) -> IdHash {
        fn splitmix(mut x: u64) -> u64 {
            x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
            x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            x ^ (x >> 31)
        }
        let a = splitmix(self.lanes[0] ^ self.len);
        let b = splitmix(self.lanes[1] ^ self.len.rotate_left(31) ^ a);
        let mut data = [0u8; 16];
        data[..8].copy_from_slice(&a.to_le_bytes());
        data[8..].copy_from_slice(&b.to_le_bytes());
        IdHash { data }
    }
}

pub fn hash_bytes(bytes: &[u8]) -> IdHash {
    let mut h = Hash128::new();
    h.update(bytes);
    h.digest()
}

/// Source of file bytes + modification times. The default reads the
/// real filesystem; tests substitute an in-memory map.
pub trait FileSource {
    fn read(&self, path: &str) -> Option<Vec<u8>>;
    fn modified_time(&self, path: &str) -> Option<i64>;
}

pub struct FsFileSource;
impl FileSource for FsFileSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        std::fs::read(Path::new(path)).ok()
    }
    fn modified_time(&self, path: &str) -> Option<i64> {
        let meta = std::fs::metadata(Path::new(path)).ok()?;
        let mtime = meta.modified().ok()?;
        match mtime.duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => Some(d.as_secs() as i64),
            Err(e) => Some(-(e.duration().as_secs() as i64)),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MemoryFileSource {
    pub files: HashMap<String, (Vec<u8>, i64)>,
}
impl FileSource for MemoryFileSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.files.get(path).map(|(bytes, _)| bytes.clone())
    }
    fn modified_time(&self, path: &str) -> Option<i64> {
        self.files.get(path).map(|(_, mtime)| *mtime)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeepHashErrors {
    /// Source files that could not be stat'ed/read.
    pub missing_files: Vec<String>,
    /// Files present but the ID was tagged missing from them.
    pub missing_from_files: Vec<String>,
    /// Files modified since the linked ID was loaded.
    pub updated_files: Vec<String>,
}
impl DeepHashErrors {
    pub fn is_empty(&self) -> bool {
        self.missing_files.is_empty()
            && self.missing_from_files.is_empty()
            && self.updated_files.is_empty()
    }
    fn add_unique(list: &mut Vec<String>, path: &str) {
        if !list.iter().any(|p| p == path) {
            list.push(path.to_string());
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ValidDeepHashes {
    pub hashes: HashMap<usize, IdHash>,
}

pub type IdHashResult = Result<ValidDeepHashes, DeepHashErrors>;

#[derive(Clone, Copy, Debug)]
pub struct IdLink {
    pub target: Option<usize>,
    pub cb_flag: i32,
}
impl IdLink {
    pub fn new(target: Option<usize>) -> Self {
        Self { target, cb_flag: 0 }
    }
    pub fn with_flag(target: Option<usize>, cb_flag: i32) -> Self {
        Self { target, cb_flag }
    }
}

/// One linked data-block in the explicit graph.
#[derive(Clone, Debug)]
pub struct IdNode {
    /// Full ID name including its two-letter type prefix.
    pub name: String,
    /// Absolute path of the library file it was linked from.
    pub library_path: String,
    /// `ID_TAG_MISSING`: not found in its library file.
    pub tag_missing: bool,
    /// Modification time recorded at load; 0 = unknown (skip check).
    pub src_blend_modification_time: i64,
    /// Cached deep hash from a previous computation, if any.
    pub deep_hash: IdHash,
    pub links: Vec<IdLink>,
}
impl IdNode {
    pub fn new(name: &str, library_path: &str) -> Self {
        Self {
            name: name.to_string(),
            library_path: library_path.to_string(),
            tag_missing: false,
            src_blend_modification_time: 0,
            deep_hash: IdHash::default(),
            links: Vec::new(),
        }
    }
}

#[derive(Clone, Copy)]
struct CachedFileHash {
    last_modified: i64,
    hash: IdHash,
}

/// File-hash cache keyed by path, invalidated by modification time —
/// the process-wide cache upstream keeps behind a mutex.
#[derive(Default)]
pub struct FileHashCache {
    entries: Mutex<HashMap<String, CachedFileHash>>,
}
impl FileHashCache {
    pub fn new() -> Self {
        Self::default()
    }
    fn lookup(&self, path: &str, mtime: i64) -> Option<IdHash> {
        let entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.get(path).filter(|c| c.last_modified == mtime).map(|c| c.hash)
    }
    fn store(&self, path: &str, mtime: i64, hash: IdHash) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.insert(path.to_string(), CachedFileHash { last_modified: mtime, hash });
    }
}

fn source_file_hash(
    node: &IdNode,
    files: &dyn FileSource,
    cache: &FileHashCache,
    errors: &mut DeepHashErrors,
) -> Option<IdHash> {
    let path = &node.library_path;
    let Some(mtime) = files.modified_time(path) else {
        DeepHashErrors::add_unique(&mut errors.missing_files, path);
        return None;
    };
    if node.tag_missing {
        DeepHashErrors::add_unique(&mut errors.missing_from_files, path);
        return None;
    }
    if let Some(hash) = cache.lookup(path, mtime) {
        return Some(hash);
    }
    if node.src_blend_modification_time != 0 && mtime != node.src_blend_modification_time {
        DeepHashErrors::add_unique(&mut errors.updated_files, path);
        return None;
    }
    let Some(bytes) = files.read(path) else {
        DeepHashErrors::add_unique(&mut errors.missing_files, path);
        return None;
    };
    let hash = hash_bytes(&bytes);
    cache.store(path, mtime, hash);
    Some(hash)
}

fn shallow_hash(
    node: &IdNode,
    files: &dyn FileSource,
    cache: &FileHashCache,
    errors: &mut DeepHashErrors,
) -> Option<IdHash> {
    let file_hash = source_file_hash(node, files, cache, errors)?;
    let mut h = Hash128::new();
    h.update(node.name.as_bytes());
    h.update(&file_hash.data);
    Some(h.digest())
}

fn deep_hash_recursive(
    nodes: &[IdNode],
    index: usize,
    stack: &mut HashSet<usize>,
    hashes: &mut HashMap<usize, IdHash>,
    files: &dyn FileSource,
    cache: &FileHashCache,
    errors: &mut DeepHashErrors,
) {
    if hashes.contains_key(&index) {
        return;
    }
    let node = &nodes[index];
    if !node.deep_hash.is_null() {
        hashes.insert(index, node.deep_hash);
        return;
    }
    stack.insert(index);
    let result = (|| {
        let shallow = shallow_hash(node, files, cache, errors)?;
        let mut h = Hash128::new();
        h.update(&shallow.data);
        for link in &node.links {
            // Loop-back, embedded and hash-ignored pointers are not
            // dependencies for hashing purposes.
            if link.cb_flag & IDWALK_CB_LOOPBACK != 0
                || link.cb_flag & (IDWALK_CB_EMBEDDED | IDWALK_CB_EMBEDDED_NOT_OWNING) != 0
                || link.cb_flag & IDWALK_CB_HASH_IGNORE != 0
            {
                continue;
            }
            let Some(target) = link.target else {
                h.update_i32(NULL_LINK_SENTINEL);
                continue;
            };
            if stack.contains(&target) {
                h.update_i32(CIRCULAR_LINK_SENTINEL);
                continue;
            }
            deep_hash_recursive(nodes, target, stack, hashes, files, cache, errors);
            let referenced = hashes.get(&target)?;
            h.update(&referenced.data);
        }
        Some(h.digest())
    })();
    stack.remove(&index);
    if let Some(hash) = result {
        hashes.insert(index, hash);
    }
}

/// Deep hashes for `roots` and their dependency closure. Any
/// missing/updated source file turns the whole result into the
/// collected errors, as upstream.
pub fn compute_linked_id_deep_hashes(
    nodes: &[IdNode],
    roots: &[usize],
    files: &dyn FileSource,
    cache: &FileHashCache,
) -> IdHashResult {
    if roots.is_empty() {
        return Ok(ValidDeepHashes::default());
    }
    let mut hashes = HashMap::new();
    let mut stack = HashSet::new();
    let mut errors = DeepHashErrors::default();
    for &root in roots {
        deep_hash_recursive(nodes, root, &mut stack, &mut hashes, files, cache, &mut errors);
    }
    if errors.is_empty() {
        Ok(ValidDeepHashes { hashes })
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> MemoryFileSource {
        let mut files = HashMap::new();
        files.insert("a.blend".to_string(), (b"file-a".to_vec(), 100));
        files.insert("b.blend".to_string(), (b"file-b".to_vec(), 200));
        MemoryFileSource { files }
    }

    #[test]
    fn hex_and_null() {
        let hash = IdHash { data: [0xab; 16] };
        assert_eq!(id_hash_to_hex(&hash), "ab".repeat(16));
        assert!(IdHash::default().is_null());
        assert_ne!(hash_bytes(b"x"), hash_bytes(b"y"));
        assert_eq!(hash_bytes(b"same"), hash_bytes(b"same"));
    }

    #[test]
    fn deep_hash_covers_dependencies() {
        let mut nodes = vec![IdNode::new("OBRoot", "a.blend"), IdNode::new("MELeaf", "b.blend")];
        nodes[0].links = vec![IdLink::new(Some(1))];
        let cache = FileHashCache::new();
        let result = compute_linked_id_deep_hashes(&nodes, &[0], &source(), &cache).unwrap();
        assert_eq!(result.hashes.len(), 2);

        // Changing the leaf's file changes the root hash.
        let mut changed = source();
        changed.files.insert("b.blend".to_string(), (b"file-b2".to_vec(), 201));
        let cache2 = FileHashCache::new();
        let result2 = compute_linked_id_deep_hashes(&nodes, &[0], &changed, &cache2).unwrap();
        assert_ne!(result.hashes[&0], result2.hashes[&0]);
        assert_ne!(result.hashes[&1], result2.hashes[&1]);
    }

    #[test]
    fn ignored_and_null_and_circular_links() {
        let mut a = IdNode::new("OBA", "a.blend");
        a.links = vec![
            IdLink::with_flag(Some(1), IDWALK_CB_LOOPBACK),
            IdLink::with_flag(Some(1), IDWALK_CB_HASH_IGNORE),
            IdLink::new(None),
            IdLink::new(Some(0)), // self-cycle
        ];
        let nodes = vec![a, IdNode::new("MEB", "b.blend")];
        let result =
            compute_linked_id_deep_hashes(&nodes, &[0], &source(), &FileHashCache::new())
                .unwrap();
        // Only the root was hashed; ignored links pull nothing in.
        assert_eq!(result.hashes.len(), 1);
    }

    #[test]
    fn error_categories() {
        let mut missing = IdNode::new("OBA", "nope.blend");
        let nodes = vec![missing.clone()];
        let err = compute_linked_id_deep_hashes(&nodes, &[0], &source(), &FileHashCache::new())
            .unwrap_err();
        assert_eq!(err.missing_files, vec!["nope.blend".to_string()]);

        missing.library_path = "a.blend".into();
        missing.tag_missing = true;
        let err = compute_linked_id_deep_hashes(&[missing], &[0], &source(), &FileHashCache::new())
            .unwrap_err();
        assert_eq!(err.missing_from_files.len(), 1);

        let mut updated = IdNode::new("OBA", "a.blend");
        updated.src_blend_modification_time = 999;
        let err = compute_linked_id_deep_hashes(&[updated], &[0], &source(), &FileHashCache::new())
            .unwrap_err();
        assert_eq!(err.updated_files.len(), 1);
    }

    #[test]
    fn cached_deep_hash_and_empty_roots() {
        let mut node = IdNode::new("OBA", "missing.blend");
        node.deep_hash = hash_bytes(b"precomputed");
        let result =
            compute_linked_id_deep_hashes(&[node], &[0], &source(), &FileHashCache::new())
                .unwrap();
        assert_eq!(result.hashes[&0], hash_bytes(b"precomputed"));
        let empty = compute_linked_id_deep_hashes(&[], &[], &source(), &FileHashCache::new())
            .unwrap();
        assert!(empty.hashes.is_empty());
    }
}
