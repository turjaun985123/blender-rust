//! Rust conversion of upstream Blender file `source/blender/asset_system/intern/utils.cc`.
//!
//! Self-contained equivalent: local stand-in catalog/library types, no
//! copied upstream code. Write-only conversion (not built or tested yet).

pub const ORIGINAL_PATH: &str = "source/blender/asset_system/intern/utils.cc";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written-partial: BKE path templates, BLI native-slash conversion";

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Stand-in for Blender's UUID (catalog ids are UUIDs).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Uuid(pub [u8; 16]);
impl Uuid {
    pub const NIL: Self = Self([0; 16]);
    pub fn from_u128(v: u128) -> Self { Self(v.to_be_bytes()) }
    pub fn as_u128(&self) -> u128 { u128::from_be_bytes(self.0) }
    pub fn is_nil(&self) -> bool { self.0 == [0; 16] }
    pub fn parse(s: &str) -> Option<Self> {
        let hex: String = s.chars().filter(|c| *c != '-').collect();
        if hex.len() != 32 || !hex.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
        let mut b = [0u8; 16];
        for i in 0..16 { b[i] = u8::from_str_radix(&hex[i*2..i*2+2], 16).ok()?; }
        Some(Self(b))
    }
}
impl fmt::Display for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let h: Vec<String> = self.0.iter().map(|b| format!("{b:02x}")).collect();
        write!(f, "{}-{}-{}-{}-{}", h[0..4].join(""), h[4..6].join(""), h[6..8].join(""), h[8..10].join(""), h[10..16].join(""))
    }
}
pub type CatalogId = Uuid;

/// Values verified against DNA_asset_types.h (eAssetLibraryType).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(i16)]
pub enum AssetLibraryType { Local = 1, All = 2, Essentials = 3, OnlineEssentials = 4, Custom = 100 }
impl AssetLibraryType {
    pub fn from_raw(v: i16) -> Option<Self> {
        Some(match v { 1 => Self::Local, 2 => Self::All, 3 => Self::Essentials, 4 => Self::OnlineEssentials, 100 => Self::Custom, _ => return None })
    }
    pub fn is_remote_capable(&self) -> bool { matches!(self, Self::OnlineEssentials | Self::Custom) }
}
/// Values verified against DNA_asset_types.h (eAssetImportMethod).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(i32)]
pub enum AssetImportMethod { Link = 0, Append = 1, AppendReuse = 2, Pack = 3 }
impl AssetImportMethod {
    pub fn from_raw(v: i32) -> Option<Self> {
        Some(match v { 0 => Self::Link, 1 => Self::Append, 2 => Self::AppendReuse, 3 => Self::Pack, _ => return None })
    }
}
/// Library definition flags (DNA_asset_types.h eAssetLibrary_Flag bits).
pub mod library_flags {
    pub const RELATIVE_PATH: u32 = 1 << 0;
    pub const DISABLED: u32 = 1 << 1;
    pub const USE_REMOTE_URL: u32 = 1 << 2;
    pub const USE_AUTH_TOKEN: u32 = 1 << 3;
    pub const PROJECT_DEFINED: u32 = 1 << 4;
}
/// Values verified against AS_asset_file_status.hh.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
#[repr(i32)]
pub enum RemoteAssetFileStatus { #[default] Unset = 0, NotOnDisk = 1, Match = 2, NoMatch = 3 }

/// Slash-separated catalog path, e.g. "Nature/Trees".
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct AssetCatalogPath { pub components: Vec<String> }
impl AssetCatalogPath {
    pub fn new() -> Self { Self::default() }
    pub fn parse(s: &str) -> Self {
        Self { components: s.split('/').filter(|c| !c.is_empty()).map(|c| c.to_string()).collect() }
    }
    pub fn from_components<I: IntoIterator<Item = String>>(it: I) -> Self { Self { components: it.into_iter().collect() } }
    pub fn is_empty(&self) -> bool { self.components.is_empty() }
    pub fn len(&self) -> usize { self.components.len() }
    pub fn name(&self) -> Option<&str> { self.components.last().map(|s| s.as_str()) }
    pub fn parent(&self) -> Option<Self> {
        if self.components.is_empty() { None } else { Some(Self { components: self.components[..self.components.len()-1].to_vec() }) }
    }
    pub fn join(&self, child: &str) -> Self { let mut c = self.components.clone(); c.push(child.to_string()); Self { components: c } }
    pub fn is_prefix_of(&self, other: &Self) -> bool {
        self.components.len() <= other.components.len() && self.components.iter().zip(&other.components).all(|(a, b)| a == b)
    }
    pub fn strip_prefix(&self, prefix: &Self) -> Option<Self> {
        if prefix.is_prefix_of(self) { Some(Self { components: self.components[prefix.components.len()..].to_vec() }) } else { None }
    }
    pub fn ancestors(&self) -> Vec<Self> {
        (0..=self.components.len()).map(|n| Self { components: self.components[..n].to_vec() }).collect()
    }
}
impl fmt::Display for AssetCatalogPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.components.join("/")) }
}
impl From<&str> for AssetCatalogPath { fn from(s: &str) -> Self { Self::parse(s) } }

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AssetCatalog {
    pub catalog_id: CatalogId,
    pub path: AssetCatalogPath,
    pub simple_name: String,
    pub has_unsaved_changes: bool,
    pub is_first_loaded: bool,
}
impl AssetCatalog {
    pub fn new(catalog_id: CatalogId, path: AssetCatalogPath, simple_name: impl Into<String>) -> Self {
        Self { catalog_id, path, simple_name: simple_name.into(), has_unsaved_changes: false, is_first_loaded: false }
    }
    pub fn mark_dirty(&mut self) { self.has_unsaved_changes = true; }
    pub fn mark_saved(&mut self) { self.has_unsaved_changes = false; }
}
/// Ordering key: (path, first-loaded first, id).
pub fn catalog_sort_key(c: &AssetCatalog) -> (String, bool, Uuid) {
    (c.path.to_string(), !c.is_first_loaded, c.catalog_id)
}


pub const PATH_MAX_LEN: usize = 4096;
/// Normalize separators and resolve "." / ".." lexically (no filesystem).
pub fn normalize_path(path: &str) -> String {
    let unified = path.replace('\\', "/");
    let absolute = unified.starts_with('/');
    let mut out: Vec<&str> = Vec::new();
    for comp in unified.split('/') {
        match comp {
            "" | "." => {}
            ".." => { if out.last().map_or(false, |c| *c != "..") { out.pop(); } else if !absolute { out.push(".."); } }
            c => out.push(c),
        }
    }
    let joined = out.join("/");
    if absolute { format!("/{joined}") } else if joined.is_empty() { ".".to_string() } else { joined }
}
pub fn resolve_directory_path(directory: &str) -> String {
    if directory.is_empty() { return String::new(); }
    let mut p = normalize_path(&directory[..directory.len().min(PATH_MAX_LEN)]);
    if !p.ends_with('/') { p.push('/'); }
    p
}
/// Only the first `max_len` bytes are normalized; the tail is kept verbatim
/// (protects ID-name parts of linked library paths).
pub fn resolve_path(path: &str, max_len: Option<usize>) -> String {
    let len = max_len.map_or(path.len(), |m| m.min(path.len()));
    if len >= PATH_MAX_LEN { return path.to_string(); }
    let (head, tail) = path.split_at(len);
    format!("{}{}", normalize_path(head), tail)
}
pub fn join_path(root: &str, rel: &str) -> String {
    if rel.starts_with('/') { normalize_path(rel) }
    else { normalize_path(&format!("{}/{}", root.trim_end_matches('/'), rel)) }
}
pub fn is_subpath(path: &str, root: &str) -> bool {
    let p = normalize_path(path); let r = normalize_path(root);
    p == r || p.starts_with(&format!("{r}/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn normalize_and_resolve() {
        assert_eq!(normalize_path("/a/b/../c//d"), "/a/c/d");
        assert_eq!(normalize_path("a/./b"), "a/b");
        assert_eq!(resolve_directory_path("/a/b"), "/a/b/");
        assert_eq!(resolve_directory_path(""), "");
        assert_eq!(resolve_path("a/../b", None), "b");
        // Tail beyond max_len untouched.
        assert_eq!(resolve_path("a/b\\c", Some(3)), "a/b\\c");
        assert!(is_subpath("/lib/x/y", "/lib"));
        assert!(!is_subpath("/library", "/lib"));
    }
}
