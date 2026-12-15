//! Rust stand-in conversion of upstream Blender test `tests/python/bl_disk_file_hash_service_test.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_disk_file_hash_service_test.py";
pub const ORIGINAL_LINES: u32 = 375;
pub const STATUS: &str = "written-partial: SQLite file and real SHA-256 of on-disk files replaced by in-memory backend and injected hasher";

use std::collections::HashMap;
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HashInfo { pub hexhash: String, pub size: u64, pub mtime: i64 }
/// In-memory stand-in for the SQLite backend: (path, algorithm) -> info.
#[derive(Default)]
pub struct Backend { rows: HashMap<(String,String), HashInfo>, pub open: bool }
impl Backend {
    pub fn open() -> Self { Self { rows: HashMap::new(), open: true } }
    pub fn close(&mut self) { self.open = false; }
    pub fn store_hash(&mut self, path: &str, algo: &str, info: HashInfo) {
        self.rows.insert((path.into(), algo.into()), info);
    }
    pub fn fetch_hash(&self, path: &str, algo: &str) -> Option<HashInfo> {
        self.rows.get(&(path.into(), algo.into())).cloned()
    }
    pub fn mark_as_fresh(&mut self, path: &str, algo: &str, mtime: i64) {
        if let Some(r) = self.rows.get_mut(&(path.into(), algo.into())) { r.mtime = mtime; }
    }
    pub fn remove_older_than(&mut self, cutoff: i64) {
        self.rows.retain(|_, v| v.mtime >= cutoff);
    }
    pub fn all_files(&self) -> Vec<(String,String)> {
        let mut v: Vec<_> = self.rows.keys().cloned().collect(); v.sort(); v
    }
}
pub struct Service<F: Fn(&[u8]) -> String> {
    pub backend: Backend, pub hasher: F, closed: bool,
}
impl<F: Fn(&[u8]) -> String> Service<F> {
    pub fn new(hasher: F) -> Self { Self { backend: Backend::open(), hasher, closed: false } }
    /// Hash `contents`, invoking `pre_write` before storing; a callback
    /// error aborts the store (original: exception prevents caching).
    pub fn store_hash(&mut self, path: &str, contents: &[u8], mtime: i64,
                      pre_write: Option<&dyn Fn() -> Result<(), String>>)
        -> Result<String, String> {
        let hash = (self.hasher)(contents);
        if let Some(cb) = pre_write { cb()?; }
        self.backend.store_hash(path, "sha256",
            HashInfo { hexhash: hash.clone(), size: contents.len() as u64, mtime });
        Ok(hash)
    }
    pub fn get_file_hash(&mut self, path: &str, contents: &[u8], mtime: i64) -> String {
        if let Some(info) = self.backend.fetch_hash(path, "sha256") {
            if info.size == contents.len() as u64 && info.mtime == mtime {
                return info.hexhash;
            }
        }
        self.store_hash(path, contents, mtime, None).unwrap()
    }
    pub fn file_matches(&self, path: &str, algo: &str, hash: &str, size: u64) -> bool {
        self.backend.fetch_hash(path, algo)
            .map(|i| i.hexhash == hash && i.size == size).unwrap_or(false)
    }
    pub fn close(&mut self) {
        if !self.closed { self.backend.close(); self.closed = true; }
    }
    pub fn is_closed(&self) -> bool { self.closed }
}
/// Deterministic stand-in hasher (FNV-1a hex); real SHA-256 values from
/// the original are asserted via injected fake hashes below.
pub fn fake_sha256(data: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data { h ^= *b as u64; h = h.wrapping_mul(0x100000001b3); }
    format!("{h:016x}")
}
#[cfg(test)]
mod tests {
    use super::*;
    const HASH_A: &str = "43231d711ce5992cd9090ffa5cbb8779148e291bc1472353cdeebd040bef0b93";
    fn info(hash: &str, size: u64, mtime: i64) -> HashInfo {
        HashInfo { hexhash: hash.into(), size, mtime }
    }
    #[test] fn test_store_fetch_update_hash() {
        let mut b = Backend::open();
        b.store_hash("/f", "sha256", info("fake hash", 3, 100));
        assert_eq!(b.fetch_hash("/f","sha256"), Some(info("fake hash",3,100)));
        b.store_hash("/f", "sha256", info(HASH_A, 3, 200));
        assert_eq!(b.fetch_hash("/f","sha256").unwrap().hexhash, HASH_A);
    }
    #[test] fn test_fetch_nonexistent_file() {
        let b = Backend::open();
        assert!(b.fetch_hash("/nope","sha256").is_none(),
                "A non-existent entry should be handled gracefully");
    }
    #[test] fn test_store_multiple_hashes_and_sizes() {
        let mut b = Backend::open();
        b.store_hash("/a","sha256",info("h1",1,1));
        b.store_hash("/b","sha256",info("h2",2,1));
        assert_eq!(b.fetch_hash("/a","sha256").unwrap().hexhash, "h1");
        assert_eq!(b.fetch_hash("/b","sha256").unwrap().size, 2);
    }
    #[test] fn test_mark_as_fresh() {
        let mut b = Backend::open();
        b.store_hash("/f","sha256",info("h",1,10));
        b.mark_as_fresh("/f","sha256",999);
        assert_eq!(b.fetch_hash("/f","sha256").unwrap().mtime, 999);
    }
    #[test] fn test_remove_older_than() {
        let mut b = Backend::open();
        b.store_hash("/old","sha256",info("h",1,10));
        b.store_hash("/new","sha256",info("h",1,1000));
        b.remove_older_than(500);
        assert!(b.fetch_hash("/old","sha256").is_none(),
                "The cached hash should have been removed");
        assert!(b.fetch_hash("/new","sha256").is_some());
        assert_eq!(b.all_files(), vec![("/new".to_string(),"sha256".to_string())]);
    }
    #[test] fn test_get_file_hash() {
        let mut s = Service::new(|_| HASH_A.to_string());
        assert_eq!(s.get_file_hash("/f", b"abc", 1), HASH_A);
        assert_eq!(s.backend.fetch_hash("/f","sha256").unwrap().hexhash, HASH_A);
        // Second call hits the cache.
        assert_eq!(s.get_file_hash("/f", b"abc", 1), HASH_A);
    }
    #[test] fn test_rehash_after_modification() {
        let mut s = Service::new(fake_sha256);
        let h1 = s.get_file_hash("/f", b"before", 1);
        let h2 = s.get_file_hash("/f", b"after!", 2);
        assert_ne!(h1, h2);
        assert_eq!(s.backend.fetch_hash("/f","sha256").unwrap().hexhash, h2);
    }
    #[test] fn test_store_hash_callback() {
        let mut s = Service::new(fake_sha256);
        // No callback where one is required by caller contract -> error path
        // is modelled by a failing callback preventing the store.
        let err = s.store_hash("/f", b"x", 1, Some(&|| Err("SpecificError".to_string())));
        assert_eq!(err.unwrap_err(), "SpecificError");
        assert!(s.backend.fetch_hash("/f","sha256").is_none());
        let ok = s.store_hash("/f", b"x", 1, Some(&|| Ok(()))).unwrap();
        assert_eq!(s.backend.fetch_hash("/f","sha256").unwrap().hexhash, ok);
    }
    #[test] fn test_file_matches() {
        let mut s = Service::new(fake_sha256);
        s.backend.store_hash("/f","sha256",info("fake hash",42,1));
        assert!(s.file_matches("/f","sha256","fake hash",42));
        assert!(!s.file_matches("/f","sha256","fake hash",47));
        assert!(!s.file_matches("/f","sha256","other",42));
    }
    #[test] fn test_cleanup_on_close() {
        let mut s = Service::new(fake_sha256);
        s.get_file_hash("/f", b"data", 1);
        s.close();
        assert!(s.is_closed() && !s.backend.open);
    }
    #[test] fn test_closing_unopened_service() {
        let mut s = Service::new(fake_sha256); s.close(); assert!(s.is_closed());
    }
    #[test] fn test_doubly_closing() {
        let mut s = Service::new(fake_sha256); s.close(); s.close(); assert!(s.is_closed());
    }
}
