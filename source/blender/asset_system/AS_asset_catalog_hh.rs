//! Rust equivalent of upstream Blender file
//! `source/blender/asset_system/AS_asset_catalog.hh`, with the behavior of
//! `intern/asset_catalog.cc` folded in so this file is self-contained and
//! not module-wired to sibling conversions. The catalog path, collection,
//! definition-file and tree types it depends on are local stand-ins with
//! the same semantics (their own files convert separately); the catalog
//! definition file (CDF) on-disk format, load/merge/write, undo snapshots
//! and tree invalidation are implemented for real over `std::fs`.
//!
//! Manages the asset catalogs of a single asset library: catalogs defined
//! in a single directory hierarchy, persisted in `blender_assets.cats.txt`.

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/asset_system/AS_asset_catalog.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 410;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: AssetLibraryService dirty-tagging is a local flag, \
asset-library preference root lookup and experimental-catalog skipping are omitted, \
UUID generation uses a time/counter stand-in instead of the platform RNG, and \
AssetCatalogTree/Collection/DefinitionFile are local stand-ins";

/// One component of a catalog path.
pub type CatalogPathComponent = String;
/// Filesystem path of a catalog definition file / library root.
pub type CatalogFilePath = String;
/// Owning map from catalog ID to catalog.
pub type OwningAssetCatalogMap = HashMap<CatalogID, Box<AssetCatalog>>;

/// `MAX_NAME` from DNA: simple names must fit in this many bytes.
pub const MAX_NAME: usize = 64;

// ---------------------------------------------------------------------------
// CatalogID: stand-in for `blender::UUID`.
// ---------------------------------------------------------------------------

/// Catalog identifier (a UUID).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CatalogID(pub [u8; 16]);

impl CatalogID {
    pub fn nil() -> Self {
        Self([0; 16])
    }

    pub fn is_nil(&self) -> bool {
        self.0 == [0; 16]
    }

    /// Parse the canonical hyphenated form (braces optional).
    pub fn parse(text: &str) -> Option<Self> {
        let trimmed = text.trim().trim_start_matches('{').trim_end_matches('}');
        let hex: String = trimmed.chars().filter(|c| *c != '-').collect();
        if hex.len() != 32 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let mut bytes = [0u8; 16];
        for i in 0..16 {
            bytes[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
        }
        Some(Self(bytes))
    }

    /// Generate a fresh ID. Upstream uses a random UUID; this stand-in
    /// mixes the clock with a process counter (xorshift) and stamps the
    /// version/variant bits like a version-4 UUID.
    pub fn generate_random() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0x9e37_79b9_7f4a_7c15);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let mut state = nanos
            ^ COUNTER.fetch_add(0x2545_f491_4f6c_dd1d, AtomicOrdering::Relaxed);
        let mut bytes = [0u8; 16];
        for chunk in bytes.chunks_mut(8) {
            // xorshift64*
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            let value = state.wrapping_mul(0x2545_f491_4f6c_dd1d);
            chunk.copy_from_slice(&value.to_le_bytes()[..chunk.len()]);
        }
        bytes[6] = (bytes[6] & 0x0f) | 0x40;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        Self(bytes)
    }
}

impl fmt::Display for CatalogID {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let b = &self.0;
        write!(
            f,
            "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12],
            b[13], b[14], b[15]
        )
    }
}

// ---------------------------------------------------------------------------
// AssetCatalogPath: local stand-in (see AS_asset_catalog_path_hh.rs).
// ---------------------------------------------------------------------------

/// Slash-separated location of a catalog in the catalog tree.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssetCatalogPath {
    path: String,
}

impl AssetCatalogPath {
    pub const SEPARATOR: char = '/';

    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_str_ref(path: &str) -> Self {
        Self {
            path: path.to_string(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.path
    }

    pub fn is_empty(&self) -> bool {
        self.path.is_empty()
    }

    pub fn name(&self) -> &str {
        match self.path.rfind(Self::SEPARATOR) {
            None => &self.path,
            Some(index) => &self.path[index + 1..],
        }
    }

    pub fn join(&self, other: &AssetCatalogPath) -> AssetCatalogPath {
        if self.is_empty() {
            return other.clone();
        }
        if other.is_empty() {
            return self.clone();
        }
        AssetCatalogPath::from_str_ref(&format!("{}/{}", self.path, other.path))
    }

    /// Trim components, drop empty ones, replace `:` with `-`; backslashes
    /// also separate components.
    pub fn cleanup(&self) -> AssetCatalogPath {
        let mut clean = String::new();
        for component in self.path.split(['/', '\\']) {
            let component = component.trim().replace(':', "-");
            if component.is_empty() {
                continue;
            }
            if !clean.is_empty() {
                clean.push(Self::SEPARATOR);
            }
            clean.push_str(&component);
        }
        AssetCatalogPath { path: clean }
    }

    /// Weak subset: true when `other` is a parent of, or equal to, this
    /// path. The empty path contains everything.
    pub fn is_contained_in(&self, other: &AssetCatalogPath) -> bool {
        if other.is_empty() || self.path == other.path {
            return true;
        }
        self.path.len() >= other.path.len() + 2
            && self.path.starts_with(&other.path)
            && self.path.as_bytes()[other.path.len()] == b'/'
    }

    pub fn parent(&self) -> AssetCatalogPath {
        match self.path.rfind(Self::SEPARATOR) {
            None => AssetCatalogPath::new(),
            Some(index) => AssetCatalogPath::from_str_ref(&self.path[..index]),
        }
    }

    /// Replace the `from_path` prefix with `to_path`; empty when this path
    /// is not contained in `from_path`.
    pub fn rebase(&self, from_path: &AssetCatalogPath, to_path: &AssetCatalogPath) -> Self {
        if from_path.is_empty() {
            return if to_path.is_empty() {
                AssetCatalogPath::new()
            } else {
                to_path.join(self)
            };
        }
        if !self.is_contained_in(from_path) {
            return AssetCatalogPath::new();
        }
        if self == from_path {
            return to_path.clone();
        }
        to_path.join(&AssetCatalogPath::from_str_ref(
            &self.path[from_path.path.len() + 1..],
        ))
    }
}

impl From<&str> for AssetCatalogPath {
    fn from(path: &str) -> Self {
        Self::from_str_ref(path)
    }
}

impl fmt::Display for AssetCatalogPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.path)
    }
}

// ---------------------------------------------------------------------------
// AssetCatalog
// ---------------------------------------------------------------------------

/// Asset catalog definition: a symbolic ID plus a path pointing at a node
/// in the catalog hierarchy. Store the ID, not a reference: reloading may
/// replace catalogs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetCatalog {
    pub catalog_id: CatalogID,
    pub path: AssetCatalogPath,
    /// Human-readable name stored on assets alongside the ID, so catalog
    /// assignment is not completely lost if the CDF disappears. Must fit
    /// in `MAX_NAME` bytes.
    pub simple_name: String,
    pub flags: Flags,
}

/// Per-catalog state flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    /// Treat as deleted; kept around so load-merge-save can actually
    /// delete it from disk instead of resurrecting it.
    pub is_deleted: bool,
    /// Sort first among catalogs sharing a path (the first one loaded
    /// from a file wins over auto-created missing catalogs).
    pub is_first_loaded: bool,
    /// Merging on-disk changes will not overwrite this catalog. Ignored
    /// when `is_deleted` (deleted catalogs are unsaved by definition).
    pub has_unsaved_changes: bool,
}

impl AssetCatalog {
    pub fn new(
        catalog_id: CatalogID,
        path: AssetCatalogPath,
        simple_name: String,
    ) -> Self {
        Self {
            catalog_id,
            path,
            simple_name,
            flags: Flags::default(),
        }
    }

    /// New catalog for `path` (cleaned up first) with a generated ID and
    /// a sensible auto-generated simple name.
    pub fn from_path(path: &AssetCatalogPath) -> Box<Self> {
        let clean_path = path.cleanup();
        let simple_name = Self::sensible_simple_name_for_path(&clean_path);
        Box::new(Self::new(
            CatalogID::generate_random(),
            clean_path,
            simple_name,
        ))
    }

    /// Regenerate the simple name from the current path.
    pub fn simple_name_refresh(&mut self) {
        self.simple_name = Self::sensible_simple_name_for_path(&self.path);
    }

    fn sensible_simple_name_for_path(path: &AssetCatalogPath) -> String {
        let name = path.as_str().replace(AssetCatalogPath::SEPARATOR, "-");
        if name.len() < MAX_NAME - 1 {
            return name;
        }
        // Trim the start (most generic, least informative part).
        let tail = &name.as_bytes()[name.len() - 60..];
        format!("...{}", String::from_utf8_lossy(tail))
    }
}

/// Comparator ordering catalogs by (path, first-loaded, UUID).
pub struct AssetCatalogLessThan;

impl AssetCatalogLessThan {
    pub fn less_than(lhs: &AssetCatalog, rhs: &AssetCatalog) -> bool {
        Self::compare(lhs, rhs) == Ordering::Less
    }

    pub fn compare(lhs: &AssetCatalog, rhs: &AssetCatalog) -> Ordering {
        if lhs.path != rhs.path {
            return lhs.path.cmp(&rhs.path);
        }
        if lhs.flags.is_first_loaded != rhs.flags.is_first_loaded {
            // First-loaded sorts before not-first-loaded.
            return rhs.flags.is_first_loaded.cmp(&lhs.flags.is_first_loaded);
        }
        lhs.catalog_id.cmp(&rhs.catalog_id)
    }
}

/// Catalogs ordered by (path, first-loaded, UUID) with duplicates (same
/// ordering key; simple name ignored) removed.
pub fn asset_catalog_ordered_set<'a>(
    catalogs: impl IntoIterator<Item = &'a AssetCatalog>,
) -> Vec<&'a AssetCatalog> {
    let mut ordered: Vec<&AssetCatalog> = catalogs.into_iter().collect();
    ordered.sort_by(|a, b| AssetCatalogLessThan::compare(a, b));
    ordered.dedup_by(|a, b| AssetCatalogLessThan::compare(a, b) == Ordering::Equal);
    ordered
}

/// Ordered-set type aliases (upstream `std::set` with the comparator).
pub type AssetCatalogOrderedSet<'a> = Vec<&'a AssetCatalog>;
pub type MutableAssetCatalogOrderedSet<'a> = Vec<&'a mut AssetCatalog>;

// ---------------------------------------------------------------------------
// AssetCatalogFilter
// ---------------------------------------------------------------------------

/// Determines whether an asset is visible, based on its catalog ID.
/// Created by [`AssetCatalogService::create_catalog_filter`].
#[derive(Clone, Debug)]
pub struct AssetCatalogFilter {
    matching_catalog_ids: HashSet<CatalogID>,
    known_catalog_ids: HashSet<CatalogID>,
}

impl AssetCatalogFilter {
    pub(crate) fn new(
        matching_catalog_ids: HashSet<CatalogID>,
        known_catalog_ids: HashSet<CatalogID>,
    ) -> Self {
        Self {
            matching_catalog_ids,
            known_catalog_ids,
        }
    }

    pub fn contains(&self, asset_catalog_id: CatalogID) -> bool {
        self.matching_catalog_ids.contains(&asset_catalog_id)
    }

    /// False for the nil ID and for unknown catalogs (shown as
    /// "Unassigned" by the UI).
    pub fn is_known(&self, asset_catalog_id: CatalogID) -> bool {
        if asset_catalog_id.is_nil() {
            return false;
        }
        self.known_catalog_ids.contains(&asset_catalog_id)
    }
}

// ---------------------------------------------------------------------------
// AssetCatalogDefinitionFile: local stand-in (CDF on-disk format).
// ---------------------------------------------------------------------------

/// Tracks which catalogs are defined in one file on disk, by ID. Only a
/// single CDF per library is supported, as upstream.
#[derive(Clone, Debug)]
pub struct AssetCatalogDefinitionFile {
    pub file_path: CatalogFilePath,
    catalog_ids: HashSet<CatalogID>,
}

impl AssetCatalogDefinitionFile {
    pub const SUPPORTED_VERSION: i32 = 1;
    pub const VERSION_MARKER: &'static str = "VERSION ";
    pub const HEADER: &'static str = "# This is an Asset Catalog Definition file for Blender.\n\
        #\n\
        # Empty lines and lines starting with `#` will be ignored.\n\
        # The first non-ignored line should be the version indicator.\n\
        # Other lines are of the format \"UUID:catalog/path/for/assets:simple catalog name\"\n";

    pub fn new(file_path: CatalogFilePath) -> Self {
        Self {
            file_path,
            catalog_ids: HashSet::new(),
        }
    }

    pub fn contains(&self, catalog_id: CatalogID) -> bool {
        self.catalog_ids.contains(&catalog_id)
    }

    /// Add a catalog; upstream asserts it was not already added.
    pub fn add_new(&mut self, catalog: &AssetCatalog) {
        debug_assert!(!self.contains(catalog.catalog_id));
        self.catalog_ids.insert(catalog.catalog_id);
    }

    pub fn add_overwrite(&mut self, catalog: &AssetCatalog) {
        self.catalog_ids.insert(catalog.catalog_id);
    }

    /// Remove the catalog from this file's set.
    pub fn forget(&mut self, catalog_id: CatalogID) {
        self.catalog_ids.remove(&catalog_id);
    }

    pub fn exists_on_disk(&self) -> bool {
        Path::new(&self.file_path).exists()
    }

    /// Parse CDF text. Returns the catalogs in file order; an invalid
    /// version line ignores the whole file, invalid catalog lines are
    /// skipped. Format per line: `UUID:catalog/path:simple name` (the
    /// simple name, and its delimiter, may be absent).
    pub fn parse_catalog_text(text: &str) -> Vec<AssetCatalog> {
        let mut catalogs = Vec::new();
        let mut seen_version_number = false;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if !seen_version_number {
                if !Self::parse_version_line(trimmed) {
                    return Vec::new();
                }
                seen_version_number = true;
                continue;
            }
            if let Some(catalog) = Self::parse_catalog_line(trimmed) {
                catalogs.push(catalog);
            }
        }
        catalogs
    }

    fn parse_version_line(line: &str) -> bool {
        match line.strip_prefix(Self::VERSION_MARKER) {
            // Upstream uses atoi: leading integer, trailing junk ignored.
            Some(rest) => {
                let digits: String = rest
                    .trim_start()
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '-')
                    .collect();
                digits.parse::<i32>().unwrap_or(0) == Self::SUPPORTED_VERSION
            }
            None => false,
        }
    }

    fn parse_catalog_line(line: &str) -> Option<AssetCatalog> {
        let (id_text, rest) = line.split_once(':')?;
        let catalog_id = CatalogID::parse(id_text.trim())?;
        let (path_in_file, simple_name) = match rest.split_once(':') {
            // Delimiter first means no path: ignore the line.
            Some(("", _)) => return None,
            Some((path, name)) => (path, name.trim().to_string()),
            None => (rest, String::new()),
        };
        let path = AssetCatalogPath::from_str_ref(path_in_file).cleanup();
        Some(AssetCatalog::new(catalog_id, path, simple_name))
    }

    /// Serialize the catalogs this file owns (deleted ones skipped),
    /// ordered by (path, first-loaded, UUID).
    pub fn serialize(&self, catalogs: &OwningAssetCatalogMap) -> String {
        let mut out = String::new();
        out.push_str(Self::HEADER);
        out.push('\n');
        out.push_str(&format!(
            "{}{}\n\n",
            Self::VERSION_MARKER,
            Self::SUPPORTED_VERSION
        ));
        let owned: Vec<&AssetCatalog> = self
            .catalog_ids
            .iter()
            .filter_map(|id| catalogs.get(id).map(|c| c.as_ref()))
            .filter(|catalog| !catalog.flags.is_deleted)
            .collect();
        for catalog in asset_catalog_ordered_set(owned) {
            out.push_str(&format!(
                "{}:{}:{}\n",
                catalog.catalog_id, catalog.path, catalog.simple_name
            ));
        }
        out
    }

    /// Write to `file_path` via a `.writing` temp file, backing any
    /// existing file up to `file_path~`. Returns success.
    pub fn write_to_disk(&self, catalogs: &OwningAssetCatalogMap) -> bool {
        self.write_to_disk_to(&self.file_path.clone(), catalogs)
    }

    pub fn write_to_disk_to(
        &self,
        dest_file_path: &str,
        catalogs: &OwningAssetCatalogMap,
    ) -> bool {
        let writable_path = format!("{dest_file_path}.writing");
        let backup_path = format!("{dest_file_path}~");
        if !self.write_to_disk_unsafe(&writable_path, catalogs) {
            return false;
        }
        if Path::new(dest_file_path).exists()
            && std::fs::rename(dest_file_path, &backup_path).is_err()
        {
            return false;
        }
        std::fs::rename(&writable_path, dest_file_path).is_ok()
    }

    fn write_to_disk_unsafe(&self, dest_file_path: &str, catalogs: &OwningAssetCatalogMap) -> bool {
        if let Some(parent) = Path::new(dest_file_path).parent() {
            if !parent.as_os_str().is_empty() && !Self::ensure_directory_exists(parent) {
                return false;
            }
        }
        std::fs::write(dest_file_path, self.serialize(catalogs)).is_ok()
    }

    fn ensure_directory_exists(directory_path: &Path) -> bool {
        if directory_path.exists() {
            return directory_path.is_dir();
        }
        std::fs::create_dir_all(directory_path).is_ok()
    }

    /// Copy referencing only catalogs present in the given maps (used by
    /// collection deep-copy / undo snapshots).
    pub fn copy_and_remap(
        &self,
        catalogs: &OwningAssetCatalogMap,
        deleted_catalogs: &OwningAssetCatalogMap,
    ) -> Self {
        let mut copy = Self::new(self.file_path.clone());
        for catalog_id in &self.catalog_ids {
            if catalogs.contains_key(catalog_id) || deleted_catalogs.contains_key(catalog_id) {
                copy.catalog_ids.insert(*catalog_id);
            }
        }
        copy
    }
}

// ---------------------------------------------------------------------------
// AssetCatalogCollection: local stand-in.
// ---------------------------------------------------------------------------

/// All catalogs owned by a single asset library. The undo system keeps
/// historical copies of this struct.
#[derive(Clone, Debug, Default)]
pub struct AssetCatalogCollection {
    /// All known catalogs, except known-but-deleted ones.
    pub catalogs: OwningAssetCatalogMap,
    /// Deleted catalogs, kept so load-merge-save deletes them on disk.
    pub deleted_catalogs: OwningAssetCatalogMap,
    /// Single supported CDF, for now.
    pub catalog_definition_file: Option<AssetCatalogDefinitionFile>,
    pub has_unsaved_changes: bool,
}

impl AssetCatalogCollection {
    pub fn new() -> Self {
        Self::default()
    }

    /// Contains any catalogs or deleted catalogs (CDF presence unchecked).
    pub fn is_empty(&self) -> bool {
        self.catalogs.is_empty() && self.deleted_catalogs.is_empty()
    }

    pub fn deep_copy(&self) -> Box<Self> {
        let mut copy = Box::new(Self {
            catalogs: Self::copy_catalog_map(&self.catalogs),
            deleted_catalogs: Self::copy_catalog_map(&self.deleted_catalogs),
            catalog_definition_file: None,
            has_unsaved_changes: self.has_unsaved_changes,
        });
        if let Some(cdf) = &self.catalog_definition_file {
            copy.catalog_definition_file =
                Some(cdf.copy_and_remap(&copy.catalogs, &copy.deleted_catalogs));
        }
        copy
    }

    /// Copy catalogs from `other` into this collection (no other data).
    /// Duplicates by ID are skipped and reported via the callback.
    pub fn add_catalogs_from_existing<F: FnMut(&AssetCatalog, &AssetCatalog)>(
        &mut self,
        other: &AssetCatalogCollection,
        mut on_duplicate_items: F,
    ) {
        for orig in other.catalogs.values() {
            if let Some(existing) = self.catalogs.get(&orig.catalog_id) {
                on_duplicate_items(existing, orig);
                continue;
            }
            self.catalogs
                .insert(orig.catalog_id, Box::new((**orig).clone()));
        }
    }

    fn copy_catalog_map(orig: &OwningAssetCatalogMap) -> OwningAssetCatalogMap {
        orig.values()
            .map(|catalog| (catalog.catalog_id, Box::new((**catalog).clone())))
            .collect()
    }
}

// ---------------------------------------------------------------------------
// AssetCatalogTree: local stand-in (sorted path -> catalog ID view).
// ---------------------------------------------------------------------------

/// One node of the catalog tree view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetCatalogTreeItem {
    pub path: AssetCatalogPath,
    pub catalog_id: CatalogID,
}

/// Tree of catalog paths; every item maps to an actual catalog because
/// missing parents are created before the tree is built.
#[derive(Clone, Debug, Default)]
pub struct AssetCatalogTree {
    items: Vec<AssetCatalogTreeItem>,
}

impl AssetCatalogTree {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_item(&mut self, catalog: &AssetCatalog) {
        // One item per path: the best-ordered catalog for that path.
        match self.items.iter_mut().find(|item| item.path == catalog.path) {
            Some(item) => {
                let current = AssetCatalog::new(item.catalog_id, item.path.clone(), String::new());
                if AssetCatalogLessThan::less_than(catalog, &current) {
                    item.catalog_id = catalog.catalog_id;
                }
            }
            None => {
                self.items.push(AssetCatalogTreeItem {
                    path: catalog.path.clone(),
                    catalog_id: catalog.catalog_id,
                });
                self.items.sort_by(|a, b| a.path.cmp(&b.path));
            }
        }
    }

    pub fn items(&self) -> &[AssetCatalogTreeItem] {
        &self.items
    }

    pub fn catalog_id_for_path(&self, path: &AssetCatalogPath) -> Option<CatalogID> {
        self.items
            .iter()
            .find(|item| &item.path == path)
            .map(|item| item.catalog_id)
    }

    pub fn paths(&self) -> BTreeSet<AssetCatalogPath> {
        self.items.iter().map(|item| item.path.clone()).collect()
    }
}

// ---------------------------------------------------------------------------
// AssetCatalogService
// ---------------------------------------------------------------------------

/// Manages the asset catalogs of a single asset library (catalogs defined
/// in a single directory hierarchy).
pub struct AssetCatalogService {
    catalog_collection: Box<AssetCatalogCollection>,
    /// Cached catalog tree, lazy-created by [`Self::catalog_tree`].
    catalog_tree: Mutex<Option<Arc<AssetCatalogTree>>>,
    undo_snapshots: Vec<Box<AssetCatalogCollection>>,
    redo_snapshots: Vec<Box<AssetCatalogCollection>>,
    asset_library_root: CatalogFilePath,
    is_read_only: bool,
    /// Stand-in for `AssetLibraryService::tag_all_library_catalogs_dirty`.
    library_catalogs_dirty: bool,
}

/// Tag type marking a service read-only (upstream `read_only_tag`).
#[derive(Clone, Copy, Debug)]
pub struct ReadOnlyTag;

impl AssetCatalogService {
    pub const DEFAULT_CATALOG_FILENAME: &'static str = "blender_assets.cats.txt";

    pub fn new(
        asset_library_root: CatalogFilePath,
        read_only_tag: Option<ReadOnlyTag>,
    ) -> Self {
        Self {
            catalog_collection: Box::new(AssetCatalogCollection::new()),
            catalog_tree: Mutex::new(None),
            undo_snapshots: Vec::new(),
            redo_snapshots: Vec::new(),
            asset_library_root,
            is_read_only: read_only_tag.is_some(),
            library_catalogs_dirty: false,
        }
    }

    pub fn read_only() -> Self {
        Self::new(String::new(), Some(ReadOnlyTag))
    }

    pub fn asset_library_root(&self) -> &str {
        &self.asset_library_root
    }

    pub fn library_catalogs_dirty(&self) -> bool {
        self.library_catalogs_dirty
    }

    fn tag_all_library_catalogs_dirty(&mut self) {
        self.library_catalogs_dirty = true;
    }

    /// Tag that some catalog modifications are unsaved. Not set by
    /// internal catalog code (except where upstream does); the service
    /// user is responsible. Cleared by [`Self::write_to_disk`]. Tracked
    /// per catalog so on-disk changes never overwrite unsaved edits.
    pub fn tag_has_unsaved_changes(&mut self, edited_catalog: Option<CatalogID>) {
        debug_assert!(!self.is_read_only);
        if let Some(catalog_id) = edited_catalog {
            if let Some(catalog) = self.catalog_collection.catalogs.get_mut(&catalog_id) {
                catalog.flags.has_unsaved_changes = true;
            }
        }
        self.catalog_collection.has_unsaved_changes = true;
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.catalog_collection.has_unsaved_changes
    }

    /// Read-only services must not be edited; enforcement is the caller's
    /// job (e.g. the UI disallows edits).
    pub fn is_read_only(&self) -> bool {
        self.is_read_only
    }

    fn tag_all_catalogs_as_unsaved_changes(&mut self) {
        for catalog in self.catalog_collection.catalogs.values_mut() {
            catalog.flags.has_unsaved_changes = true;
        }
        self.catalog_collection.has_unsaved_changes = true;
    }

    fn untag_has_unsaved_changes(&mut self) {
        self.catalog_collection.has_unsaved_changes = false;
        // Forget deleted catalogs, in the CDF and in memory.
        let deleted_ids: Vec<CatalogID> =
            self.catalog_collection.deleted_catalogs.keys().copied().collect();
        if let Some(cdf) = &mut self.catalog_collection.catalog_definition_file {
            for catalog_id in deleted_ids {
                cdf.forget(catalog_id);
            }
        }
        self.catalog_collection.deleted_catalogs.clear();
        for catalog in self.catalog_collection.catalogs.values_mut() {
            catalog.flags.has_unsaved_changes = false;
        }
    }

    /// True only if there are no catalogs known.
    pub fn is_empty(&self) -> bool {
        self.catalog_collection.catalogs.is_empty()
    }

    pub fn get_catalogs(&self) -> &OwningAssetCatalogMap {
        &self.catalog_collection.catalogs
    }

    pub fn get_deleted_catalogs(&self) -> &OwningAssetCatalogMap {
        &self.catalog_collection.deleted_catalogs
    }

    pub fn get_catalog_definition_file(&self) -> Option<&AssetCatalogDefinitionFile> {
        self.catalog_collection.catalog_definition_file.as_ref()
    }

    /// Catalog with the given ID, if known (deleted counts as unknown).
    pub fn find_catalog(&self, catalog_id: CatalogID) -> Option<&AssetCatalog> {
        self.catalog_collection
            .catalogs
            .get(&catalog_id)
            .map(|catalog| catalog.as_ref())
    }

    pub fn find_catalog_mut(&mut self, catalog_id: CatalogID) -> Option<&mut AssetCatalog> {
        self.catalog_collection
            .catalogs
            .get_mut(&catalog_id)
            .map(|catalog| catalog.as_mut())
    }

    /// First catalog with the given path: the first-loaded one, else the
    /// lowest UUID. Linear search, as upstream.
    pub fn find_catalog_by_path(&self, path: &AssetCatalogPath) -> Option<&AssetCatalog> {
        self.catalog_collection
            .catalogs
            .values()
            .map(|catalog| catalog.as_ref())
            .filter(|catalog| &catalog.path == path)
            .min_by(|a, b| AssetCatalogLessThan::compare(a, b))
    }

    /// True only if known; deleted catalogs are "unknown".
    pub fn is_catalog_known(&self, catalog_id: CatalogID) -> bool {
        self.catalog_collection.catalogs.contains_key(&catalog_id)
    }

    fn is_catalog_known_with_unsaved_changes(&self, catalog_id: CatalogID) -> bool {
        if self
            .catalog_collection
            .deleted_catalogs
            .contains_key(&catalog_id)
        {
            // Deleted catalogs are always considered modified.
            return true;
        }
        match self.find_catalog(catalog_id) {
            Some(catalog) => catalog.flags.has_unsaved_changes,
            None => false,
        }
    }

    /// Filter matching the given catalog and its whole sub-tree.
    pub fn create_catalog_filter(&self, active_catalog_id: CatalogID) -> AssetCatalogFilter {
        let mut matching: HashSet<CatalogID> = HashSet::new();
        let mut known: HashSet<CatalogID> = HashSet::new();
        matching.insert(active_catalog_id);
        let active_catalog = self.find_catalog(active_catalog_id);
        for catalog in self.catalog_collection.catalogs.values() {
            if let Some(active) = active_catalog {
                if catalog.path.is_contained_in(&active.path) {
                    matching.insert(catalog.catalog_id);
                }
            }
            known.insert(catalog.catalog_id);
        }
        AssetCatalogFilter::new(matching, known)
    }

    /// Create a catalog with a generated ID, saved to the default CDF.
    /// Does not tag the service as changed; the caller must. Returns the
    /// new catalog's ID (upstream returns a pointer).
    pub fn create_catalog(&mut self, catalog_path: &AssetCatalogPath) -> CatalogID {
        let mut catalog = AssetCatalog::from_path(catalog_path);
        catalog.flags.has_unsaved_changes = true;
        let catalog_id = catalog.catalog_id;
        debug_assert!(!self.catalog_collection.catalogs.contains_key(&catalog_id));
        self.catalog_collection
            .catalogs
            .insert(catalog_id, catalog);
        if let Some(cdf) = &mut self.catalog_collection.catalog_definition_file {
            // Ensure the new catalog gets written to disk at some point.
            cdf.catalog_ids.insert(catalog_id);
        }
        self.invalidate_catalog_tree();
        self.tag_all_library_catalogs_dirty();
        catalog_id
    }

    /// Soft-delete a catalog: moved to the deleted map, kept in memory,
    /// removed from the CDF when saved. Children and tree untouched.
    fn delete_catalog_by_id_soft(&mut self, catalog_id: CatalogID) {
        if let Some(mut catalog) = self.catalog_collection.catalogs.remove(&catalog_id) {
            catalog.flags.is_deleted = true;
            self.catalog_collection
                .deleted_catalogs
                .insert(catalog_id, catalog);
        }
    }

    /// Hard-delete: gone entirely; reloading the CDF brings it back.
    fn delete_catalog_by_id_hard(&mut self, catalog_id: CatalogID) {
        self.catalog_collection.catalogs.remove(&catalog_id);
        self.catalog_collection.deleted_catalogs.remove(&catalog_id);
        if let Some(cdf) = &mut self.catalog_collection.catalog_definition_file {
            cdf.forget(catalog_id);
        }
    }

    /// Delete all catalogs with the given path, and their children.
    pub fn prune_catalogs_by_path(&mut self, path: &AssetCatalogPath) {
        let to_delete: Vec<CatalogID> = self
            .catalog_collection
            .catalogs
            .values()
            .filter(|catalog| catalog.path.is_contained_in(path))
            .map(|catalog| catalog.catalog_id)
            .collect();
        for catalog_id in to_delete {
            self.delete_catalog_by_id_soft(catalog_id);
        }
        self.invalidate_catalog_tree();
        self.tag_all_library_catalogs_dirty();
    }

    /// Delete all catalogs sharing the identified catalog's path, plus
    /// their children.
    pub fn prune_catalogs_by_id(&mut self, catalog_id: CatalogID) {
        match self.find_catalog(catalog_id) {
            Some(catalog) => {
                let path = catalog.path.clone();
                self.prune_catalogs_by_path(&path);
            }
            None => debug_assert!(false, "pruning catalogs of a non-existent catalog"),
        }
    }

    /// Update a catalog's path, and every sub-catalog's path with it.
    pub fn update_catalog_path(
        &mut self,
        catalog_id: CatalogID,
        new_catalog_path: &AssetCatalogPath,
    ) {
        let old_path = match self.find_catalog(catalog_id) {
            Some(catalog) => catalog.path.clone(),
            None => return,
        };
        let mut any_changed = false;
        for catalog in self.catalog_collection.catalogs.values_mut() {
            let new_path = catalog.path.rebase(&old_path, new_catalog_path);
            if new_path.is_empty() {
                continue;
            }
            catalog.path = new_path;
            catalog.simple_name_refresh();
            catalog.flags.has_unsaved_changes = true;
            any_changed = true;
        }
        if any_changed {
            self.catalog_collection.has_unsaved_changes = true;
        }
        self.create_missing_catalogs();
        self.invalidate_catalog_tree();
        self.tag_all_library_catalogs_dirty();
    }

    /// Duplicate catalogs from `other_service`; existing IDs are skipped
    /// and reported. The tree is not rebuilt (caller's job).
    pub fn add_from_existing<F: FnMut(&AssetCatalog, &AssetCatalog)>(
        &mut self,
        other_service: &AssetCatalogService,
        on_duplicate_items: F,
    ) {
        self.catalog_collection
            .add_catalogs_from_existing(&other_service.catalog_collection, on_duplicate_items);
    }

    // -- Loading ---------------------------------------------------------

    /// Load catalog definitions from the asset library root.
    pub fn load_from_disk(&mut self) {
        let root = self.asset_library_root.clone();
        self.load_from_disk_path(&root);
    }

    /// Load catalog definitions from the given file or directory. A
    /// missing path simply means there are no catalogs.
    pub fn load_from_disk_path(&mut self, file_or_directory_path: &str) {
        let path = Path::new(file_or_directory_path);
        if path.is_file() {
            self.load_single_file(file_or_directory_path);
        } else if path.is_dir() {
            self.load_directory_recursive(file_or_directory_path);
        } else {
            return;
        }
        self.create_missing_catalogs();
        self.invalidate_catalog_tree();
    }

    fn load_directory_recursive(&mut self, directory_path: &str) {
        // Proper multi-file support is future work upstream too: only the
        // default file in the directory is loaded.
        let file_path = Self::default_file_path_from_dir(directory_path);
        if !Path::new(&file_path).exists() {
            return;
        }
        self.load_single_file(&file_path);
    }

    fn load_single_file(&mut self, catalog_definition_file_path: &str) {
        let cdf = self.parse_catalog_file(catalog_definition_file_path);
        debug_assert!(
            self.catalog_collection.catalog_definition_file.is_none(),
            "only a single catalog definition file is supported"
        );
        self.catalog_collection.catalog_definition_file = Some(cdf);
    }

    /// Parse a CDF, inserting its catalogs; the first catalog seen for a
    /// path is marked first-loaded, duplicate IDs are ignored.
    fn parse_catalog_file(
        &mut self,
        catalog_definition_file_path: &str,
    ) -> AssetCatalogDefinitionFile {
        let mut cdf = AssetCatalogDefinitionFile::new(catalog_definition_file_path.to_string());
        let text = std::fs::read_to_string(catalog_definition_file_path).unwrap_or_default();
        let mut seen_paths: HashSet<AssetCatalogPath> = HashSet::new();
        for mut catalog in AssetCatalogDefinitionFile::parse_catalog_text(&text) {
            if self.catalog_collection.catalogs.contains_key(&catalog.catalog_id) {
                continue;
            }
            catalog.flags.is_first_loaded = seen_paths.insert(catalog.path.clone());
            cdf.add_overwrite(&catalog);
            self.catalog_collection
                .catalogs
                .insert(catalog.catalog_id, Box::new(catalog));
        }
        cdf
    }

    /// Merge on-disk changes into memory: new catalogs load, known ones
    /// are ignored (in-memory data wins, including deletions), catalogs
    /// removed from disk are purged unless they have unsaved changes.
    pub fn reload_catalogs(&mut self) {
        let file_path = match &self.catalog_collection.catalog_definition_file {
            Some(cdf) if !cdf.file_path.is_empty() && Path::new(&cdf.file_path).is_file() => {
                cdf.file_path.clone()
            }
            _ => return,
        };
        let text = std::fs::read_to_string(&file_path).unwrap_or_default();
        let mut cats_in_file: HashSet<CatalogID> = HashSet::new();
        for catalog in AssetCatalogDefinitionFile::parse_catalog_text(&text) {
            let catalog_id = catalog.catalog_id;
            cats_in_file.insert(catalog_id);
            if self.is_catalog_known_with_unsaved_changes(catalog_id) {
                continue;
            }
            if let Some(cdf) = &mut self.catalog_collection.catalog_definition_file {
                cdf.add_overwrite(&catalog);
            }
            self.catalog_collection
                .catalogs
                .insert(catalog_id, Box::new(catalog));
        }
        self.purge_catalogs_not_listed(&cats_in_file);
        self.create_missing_catalogs();
        self.invalidate_catalog_tree();
    }

    /// Hard-delete catalogs neither listed nor carrying unsaved changes.
    fn purge_catalogs_not_listed(&mut self, catalogs_to_keep: &HashSet<CatalogID>) {
        let to_remove: Vec<CatalogID> = self
            .catalog_collection
            .catalogs
            .keys()
            .copied()
            .filter(|id| !catalogs_to_keep.contains(id))
            .filter(|id| !self.is_catalog_known_with_unsaved_changes(*id))
            .collect();
        for catalog_id in to_remove {
            self.delete_catalog_by_id_hard(catalog_id);
        }
    }

    // -- Writing ---------------------------------------------------------

    /// Write catalog definitions to disk. Location rules, first match
    /// wins: the CDF already loaded from; an existing CDF next to the
    /// blend file (or in an ancestor library root); otherwise a new CDF
    /// next to the blend file. True on success (including "nothing to
    /// save").
    pub fn write_to_disk(&mut self, blend_file_path: &str) -> bool {
        debug_assert!(!self.is_read_only);
        if self.is_read_only {
            return false;
        }
        if !self.write_to_disk_ex(blend_file_path) {
            return false;
        }
        self.untag_has_unsaved_changes();
        self.invalidate_catalog_tree();
        true
    }

    fn write_to_disk_ex(&mut self, blend_file_path: &str) -> bool {
        if self.catalog_collection.catalog_definition_file.is_some() {
            // Always sync with what's on disk first.
            self.reload_catalogs();
            let cdf = self
                .catalog_collection
                .catalog_definition_file
                .as_ref()
                .expect("CDF checked above");
            if !self.has_unsaved_changes() && cdf.exists_on_disk() {
                // Don't touch the file when nothing changed.
                return true;
            }
            return cdf.write_to_disk(&self.catalog_collection.catalogs);
        }
        if self.catalog_collection.is_empty() {
            return true;
        }
        let cdf_path = Self::find_suitable_cdf_path_for_writing(blend_file_path);
        self.catalog_collection.catalog_definition_file =
            Some(self.construct_cdf_in_memory(&cdf_path));
        self.reload_catalogs();
        match &self.catalog_collection.catalog_definition_file {
            Some(cdf) => cdf.write_to_disk(&self.catalog_collection.catalogs),
            None => false,
        }
    }

    /// Ensure the next write picks a fresh CDF location for the blend
    /// file's new home ("Save as..."), merging with what is there.
    pub fn prepare_to_merge_on_write(&mut self) {
        if self.catalog_collection.catalog_definition_file.is_none() {
            return;
        }
        self.catalog_collection.catalog_definition_file = None;
        // Force catalogs to survive the next load-merge-write cycle.
        self.tag_all_catalogs_as_unsaved_changes();
    }

    fn construct_cdf_in_memory(&self, file_path: &str) -> AssetCatalogDefinitionFile {
        let mut cdf = AssetCatalogDefinitionFile::new(file_path.to_string());
        for catalog in self.catalog_collection.catalogs.values() {
            cdf.add_new(catalog);
        }
        cdf
    }

    /// Suitable CDF path for writing: an existing CDF in the blend file's
    /// directory or an ancestor (asset-library root stand-in; upstream
    /// consults the user's library preferences), else next to the blend.
    fn find_suitable_cdf_path_for_writing(blend_file_path: &str) -> CatalogFilePath {
        debug_assert!(!blend_file_path.is_empty());
        let blend_dir = Path::new(blend_file_path)
            .parent()
            .map(|dir| dir.to_path_buf())
            .unwrap_or_default();
        let mut dir: Option<&Path> = Some(blend_dir.as_path());
        while let Some(current) = dir {
            let candidate = current.join(Self::DEFAULT_CATALOG_FILENAME);
            if candidate.is_file() {
                return candidate.to_string_lossy().into_owned();
            }
            dir = current.parent();
        }
        Self::default_file_path_from_dir(&blend_dir.to_string_lossy())
    }

    fn default_file_path_from_dir(directory: &str) -> CatalogFilePath {
        let mut path = PathBuf::from(directory);
        path.push(Self::DEFAULT_CATALOG_FILENAME);
        path.to_string_lossy().into_owned()
    }

    // -- Tree ------------------------------------------------------------

    fn read_into_tree(&self) -> AssetCatalogTree {
        let mut tree = AssetCatalogTree::new();
        for catalog in self.catalog_collection.catalogs.values() {
            tree.insert_item(catalog);
        }
        tree
    }

    /// Ensure the next [`Self::catalog_tree`] rebuilds. Thread-safe.
    fn invalidate_catalog_tree(&self) {
        if let Ok(mut tree) = self.catalog_tree.lock() {
            *tree = None;
        }
    }

    /// The catalog tree, built lazily and cached. May be called from
    /// multiple threads.
    pub fn catalog_tree(&mut self) -> Arc<AssetCatalogTree> {
        if let Ok(tree) = self.catalog_tree.lock() {
            if let Some(tree) = &*tree {
                return Arc::clone(tree);
            }
        }
        // Every tree item must map to an actual catalog.
        self.create_missing_catalogs();
        let tree = Arc::new(self.read_into_tree());
        if let Ok(mut cached) = self.catalog_tree.lock() {
            *cached = Some(Arc::clone(&tree));
        }
        tree
    }

    /// For every catalog, ensure its parent path also has a catalog.
    fn create_missing_catalogs(&mut self) {
        // Ordered so parents are checked before children.
        let mut paths_to_check: BTreeSet<AssetCatalogPath> = self
            .catalog_collection
            .catalogs
            .values()
            .map(|catalog| catalog.path.clone())
            .collect();
        let mut seen_paths: BTreeSet<AssetCatalogPath> = BTreeSet::new();
        // The empty parent is never created.
        seen_paths.insert(AssetCatalogPath::new());
        while let Some(path) = paths_to_check.iter().next().cloned() {
            paths_to_check.remove(&path);
            if !seen_paths.insert(path.clone()) {
                continue;
            }
            let parent_path = path.parent();
            if seen_paths.contains(&parent_path) {
                continue;
            }
            let parent_id = self.create_catalog(&parent_path);
            if let Some(parent) = self.find_catalog_mut(parent_id) {
                parent.flags.has_unsaved_changes = true;
            }
            paths_to_check.insert(parent_path);
        }
    }

    // -- Undo / redo -----------------------------------------------------

    /// Snapshot the current catalogs onto the undo stack.
    pub fn undo_push(&mut self) {
        debug_assert!(!self.is_read_only);
        let snapshot = self.catalog_collection.deep_copy();
        self.undo_snapshots.push(snapshot);
        self.redo_snapshots.clear();
    }

    /// Restore the last undo snapshot, pushing current state to redo.
    /// Caller checks [`Self::is_undo_possbile`] first.
    pub fn undo(&mut self) {
        debug_assert!(self.is_undo_possbile());
        if let Some(snapshot) = self.undo_snapshots.pop() {
            let current = std::mem::replace(&mut self.catalog_collection, snapshot);
            self.redo_snapshots.push(current);
            self.create_missing_catalogs();
            self.invalidate_catalog_tree();
            self.tag_all_library_catalogs_dirty();
        }
    }

    /// Upstream spelling kept.
    pub fn is_undo_possbile(&self) -> bool {
        !self.undo_snapshots.is_empty()
    }

    pub fn is_undo_possible(&self) -> bool {
        self.is_undo_possbile()
    }

    /// Restore the last redo snapshot, pushing current state to undo.
    pub fn redo(&mut self) {
        debug_assert!(!self.is_read_only);
        debug_assert!(self.is_redo_possbile());
        if let Some(snapshot) = self.redo_snapshots.pop() {
            let current = std::mem::replace(&mut self.catalog_collection, snapshot);
            self.undo_snapshots.push(current);
            self.create_missing_catalogs();
            self.invalidate_catalog_tree();
            self.tag_all_library_catalogs_dirty();
        }
    }

    /// Upstream spelling kept.
    pub fn is_redo_possbile(&self) -> bool {
        !self.redo_snapshots.is_empty()
    }

    pub fn is_redo_possible(&self) -> bool {
        self.is_redo_possbile()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(path: &str) -> AssetCatalogPath {
        AssetCatalogPath::from_str_ref(path)
    }

    fn service_with(paths: &[&str]) -> (AssetCatalogService, Vec<CatalogID>) {
        let mut service = AssetCatalogService::new(String::new(), None);
        let ids = paths.iter().map(|path| service.create_catalog(&p(path))).collect();
        (service, ids)
    }

    #[test]
    fn catalog_id_parse_and_display() {
        let id = CatalogID::parse("123e4567-e89b-12d3-a456-426614174000").unwrap();
        assert_eq!(id.to_string(), "123e4567-e89b-12d3-a456-426614174000");
        assert!(CatalogID::parse("not-a-uuid").is_none());
        assert!(CatalogID::nil().is_nil());
        assert_ne!(CatalogID::generate_random(), CatalogID::generate_random());
    }

    #[test]
    fn simple_name_rules() {
        let catalog = AssetCatalog::from_path(&p("Characters/Ellie/Poses"));
        assert_eq!(catalog.simple_name, "Characters-Ellie-Poses");
        let long_path = p(&"a/".repeat(40));
        let catalog = AssetCatalog::from_path(&long_path);
        assert!(catalog.simple_name.starts_with("..."));
        assert_eq!(catalog.simple_name.len(), 63);
        // from_path cleans the path up.
        let catalog = AssetCatalog::from_path(&p(" a:b // c "));
        assert_eq!(catalog.path, p("a-b/c"));
    }

    #[test]
    fn ordering_path_first_loaded_uuid() {
        let mut a = AssetCatalog::new(CatalogID([2; 16]), p("x/y"), String::new());
        let mut b = AssetCatalog::new(CatalogID([1; 16]), p("x/y"), String::new());
        // Lower UUID first when neither is first-loaded.
        assert!(AssetCatalogLessThan::less_than(&b, &a));
        a.flags.is_first_loaded = true;
        assert!(AssetCatalogLessThan::less_than(&a, &b));
        b.path = p("x/a");
        assert!(AssetCatalogLessThan::less_than(&b, &a));
    }

    #[test]
    fn create_find_and_filter() {
        let (mut service, ids) = service_with(&["Characters", "Characters/Ellie", "Props"]);
        assert!(service.is_catalog_known(ids[0]));
        assert_eq!(service.find_catalog_by_path(&p("Props")).unwrap().catalog_id, ids[2]);
        assert!(service.find_catalog_by_path(&p("Nope")).is_none());
        let filter = service.create_catalog_filter(ids[0]);
        assert!(filter.contains(ids[0]));
        assert!(filter.contains(ids[1])); // sub-tree included
        assert!(!filter.contains(ids[2]));
        assert!(filter.is_known(ids[2]));
        assert!(!filter.is_known(CatalogID::nil()));
        assert!(!service.is_empty());
        let _ = &mut service;
    }

    #[test]
    fn missing_parents_created_for_tree() {
        let (mut service, _ids) = service_with(&["a/b/c"]);
        let tree = service.catalog_tree();
        assert!(tree.catalog_id_for_path(&p("a")).is_some());
        assert!(tree.catalog_id_for_path(&p("a/b")).is_some());
        assert!(tree.catalog_id_for_path(&p("a/b/c")).is_some());
        assert_eq!(tree.items().len(), 3);
        // Cached: same allocation until invalidated.
        let again = service.catalog_tree();
        assert!(Arc::ptr_eq(&tree, &again));
    }

    #[test]
    fn prune_and_rename() {
        let (mut service, ids) = service_with(&["a", "a/b", "a/b/c", "other"]);
        service.update_catalog_path(ids[0], &p("renamed"));
        assert!(service.find_catalog_by_path(&p("renamed/b/c")).is_some());
        assert_eq!(
            service.find_catalog(ids[2]).unwrap().simple_name,
            "renamed-b-c"
        );
        assert!(service.has_unsaved_changes());
        service.prune_catalogs_by_path(&p("renamed/b"));
        assert!(!service.is_catalog_known(ids[1]));
        assert!(!service.is_catalog_known(ids[2]));
        assert!(service.is_catalog_known(ids[0]));
        assert_eq!(service.get_deleted_catalogs().len(), 2);
        service.prune_catalogs_by_id(ids[3]);
        assert!(!service.is_catalog_known(ids[3]));
    }

    #[test]
    fn undo_redo_snapshots() {
        let (mut service, ids) = service_with(&["a"]);
        assert!(!service.is_undo_possbile());
        service.undo_push();
        service.create_catalog(&p("b"));
        assert_eq!(service.get_catalogs().len(), 2);
        service.undo();
        assert_eq!(service.get_catalogs().len(), 1);
        assert!(service.is_redo_possbile());
        service.redo();
        assert_eq!(service.get_catalogs().len(), 2);
        assert!(service.is_catalog_known(ids[0]));
    }

    #[test]
    fn add_from_existing_reports_duplicates() {
        let (mut service, ids) = service_with(&["a"]);
        let mut other = AssetCatalogService::new(String::new(), None);
        other.catalog_collection.catalogs.insert(
            ids[0],
            Box::new(AssetCatalog::new(ids[0], p("a-copy"), String::new())),
        );
        other.create_catalog(&p("b"));
        let mut duplicates = 0;
        service.add_from_existing(&other, |_existing, _ignored| duplicates += 1);
        assert_eq!(duplicates, 1);
        assert_eq!(service.get_catalogs().len(), 2);
        assert_eq!(service.find_catalog(ids[0]).unwrap().path, p("a"));
    }

    #[test]
    fn cdf_parse_and_serialize_round_trip() {
        let text = "# comment\n\nVERSION 1\n\n\
            123e4567-e89b-12d3-a456-426614174000:Characters/Ellie:Characters-Ellie\n\
            123e4567-e89b-12d3-a456-426614174001:Props\n\
            garbage line\n\
            123e4567-e89b-12d3-a456-426614174002::empty-path-ignored\n";
        let catalogs = AssetCatalogDefinitionFile::parse_catalog_text(text);
        assert_eq!(catalogs.len(), 2);
        assert_eq!(catalogs[0].simple_name, "Characters-Ellie");
        assert_eq!(catalogs[1].simple_name, "");
        // Wrong version ignores the file.
        assert!(AssetCatalogDefinitionFile::parse_catalog_text("VERSION 2\n").is_empty());
        assert!(AssetCatalogDefinitionFile::parse_catalog_text("no version\n").is_empty());

        let mut cdf = AssetCatalogDefinitionFile::new("x.cats.txt".to_string());
        let mut map = OwningAssetCatalogMap::new();
        for catalog in catalogs {
            cdf.add_new(&catalog);
            map.insert(catalog.catalog_id, Box::new(catalog));
        }
        let serialized = cdf.serialize(&map);
        assert!(serialized.contains("VERSION 1"));
        // Ordered by path: Characters/Ellie before Props.
        assert!(
            serialized.find("Characters/Ellie").unwrap() < serialized.find(":Props:").unwrap()
        );
        assert_eq!(
            AssetCatalogDefinitionFile::parse_catalog_text(&serialized).len(),
            2
        );
    }

    #[test]
    fn write_and_load_from_disk() {
        let dir = std::env::temp_dir().join(format!(
            "blender-rust-ast2-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let blend = dir.join("scene.blend");
        let (mut service, ids) = service_with(&["Characters/Ellie", "Props"]);
        service.tag_has_unsaved_changes(None);
        assert!(service.write_to_disk(blend.to_str().unwrap()));
        assert!(!service.has_unsaved_changes());
        let cdf_path = dir.join(AssetCatalogService::DEFAULT_CATALOG_FILENAME);
        assert!(cdf_path.is_file());

        let mut loaded = AssetCatalogService::new(dir.to_string_lossy().into_owned(), None);
        loaded.load_from_disk();
        assert!(loaded.is_catalog_known(ids[0]));
        assert!(loaded.is_catalog_known(ids[1]));
        // Missing parent auto-created on load.
        assert!(loaded.find_catalog_by_path(&p("Characters")).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_only_service_refuses_write() {
        let mut service = AssetCatalogService::read_only();
        assert!(service.is_read_only());
        assert!(!service.write_to_disk("/tmp/scene.blend"));
        assert!(service.is_empty());
    }
}
