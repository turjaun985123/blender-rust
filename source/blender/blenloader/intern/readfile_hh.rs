//! Rust port of upstream `source/blender/blenloader/intern/readfile.hh`.
//!
//! Private interface of the blend-file reader: the [`FileData`]
//! state carried through one read, its flag word, and the
//! declarations shared between `readfile.cc` and the versioning
//! files. Pointer-identity maps upstream (`OldNewMap`, ID maps)
//! become maps keyed by the old address value (`u64`); Mains are
//! indices into a caller-owned arena instead of raw pointers.
//! Function bodies live in the `readfile_cc` port; here they are
//! the trait [`ReadFileApi`] plus the versioning entry-point table.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/readfile.hh";
pub const ORIGINAL_LINES: u32 = 419;
pub const STATUS: &str = "written";

/// `FILE_MAX` path buffer size for `relabase`.
pub const FILE_MAX: usize = 1024;

/// `eFileDataFlag`: critical facts about the file being read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FileDataFlag(pub u32);

impl FileDataFlag {
    pub const SWITCH_ENDIAN: Self = Self(1 << 0);
    pub const FILE_POINTSIZE_IS_4: Self = Self(1 << 1);
    pub const POINTSIZE_DIFFERS: Self = Self(1 << 2);
    pub const FILE_OK: Self = Self(1 << 3);
    pub const IS_MEMFILE: Self = Self(1 << 4);
    /// Not compatible with this build, but likely a blend file
    /// "from the future" — improves the report to the user.
    pub const FILE_FUTURE: Self = Self(1 << 5);
    /// Some ID has no NUL in its first 66 name bytes (5.0+ long
    /// names, or corruption).
    pub const HAS_INVALID_ID_NAMES: Self = Self(1 << 6);

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
    pub fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }
    pub fn remove(&mut self, other: Self) {
        self.0 &= !other.0;
    }
}

/// `eBLOReadSkip`: data-blocks the caller asked to skip.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BloReadSkip(pub u32);

impl BloReadSkip {
    pub const NONE: Self = Self(0);
    pub const USERDEF: Self = Self(1 << 0);
    pub const DATA: Self = Self(1 << 1);
    pub const UNDO_OLD_MAIN: Self = Self(1 << 2);
    pub const ALL: Self = Self(Self::USERDEF.0 | Self::DATA.0);
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

/// Parsed 12-byte blend header (`BlenderHeader`): pointer size,
/// endianness and version digits from `BLENDER-v###` / `BLENDER-###`
/// style magics. `version` is e.g. 405 for 4.5.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlenderHeader {
    pub pointer_size: u8,
    pub little_endian: bool,
    pub version: i32,
}

/// One block header plus its payload (`BHeadN`: BHead in a list).
/// `code` is the 4-byte block code (`DATA`, `OB\0\0`, `DNA1`,
/// `ENDB`, ...), `old` the address the data had when written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BHeadN {
    pub code: [u8; 4],
    pub len: u32,
    pub old: u64,
    pub sdna_nr: i32,
    pub nr: i32,
    pub data: Vec<u8>,
}

impl BHeadN {
    pub fn code_str(&self) -> String {
        self.code.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
    }
    pub fn is_endb(&self) -> bool {
        &self.code == b"ENDB"
    }
}

/// Sorted-by-old-address block index (`BHeadSort`) for binary
/// search during library linking.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BHeadSort {
    pub old: u64,
    pub bhead_index: usize,
}

/// Old-address -> new-address mapping (`OldNewMap`). Entries carry
/// a user count: lib-linking increments it to know which linked
/// IDs are actually referenced and must be kept.
#[derive(Debug, Clone, Default)]
pub struct OldNewMap {
    pub entries: HashMap<u64, NewAddress>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NewAddress {
    /// New location, as an opaque handle/index in this port.
    pub new_addr: u64,
    pub users: i32,
    /// Allocation length, when known (array remapping).
    pub alloc_len: i64,
}

impl OldNewMap {
    pub fn new() -> Self {
        Self::default()
    }
    /// Null and the all-ones sentinel are never valid keys
    /// (`oldnewmap_key_is_valid`).
    pub fn key_is_valid(old: u64) -> bool {
        old != 0 && old != u64::MAX
    }
    pub fn insert(&mut self, old: u64, new_addr: u64) {
        if Self::key_is_valid(old) {
            self.entries.insert(old, NewAddress { new_addr, users: 0, alloc_len: 0 });
        }
    }
    pub fn lookup(&self, old: u64) -> Option<u64> {
        self.entries.get(&old).map(|e| e.new_addr)
    }
    pub fn lookup_and_inc(&mut self, old: u64) -> Option<u64> {
        let entry = self.entries.get_mut(&old)?;
        entry.users += 1;
        Some(entry.new_addr)
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Cache of already-read library data (`BLOCacheStorage`), keyed by
/// library filepath + ID name so repeated links reuse one read.
#[derive(Debug, Clone, Default)]
pub struct BloCacheStorage {
    pub values: HashMap<(String, String), u64>,
}

/// DNA reconstruction plan for one struct whose file layout differs
/// from the in-memory layout (`DNA_ReconstructInfo` stand-in).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DnaReconstructInfo {
    pub struct_name: String,
    /// (file offset, memory offset, byte count) copy runs.
    pub copy_runs: Vec<(usize, usize, usize)>,
}

/// ID lookup by (name, library) / session UID (`IDNameLib_Map`).
#[derive(Debug, Clone, Default)]
pub struct IdNameLibMap {
    pub by_name_lib: HashMap<(String, Option<String>), u64>,
    pub by_session_uid: HashMap<u32, u64>,
}

/// Parameters for a read (`BlendFileReadParams`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlendFileReadParams {
    pub skip_flags: BloReadSkip,
    pub undo_direction: i32,
}

/// Report sink for a read (`BlendFileReadReport`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlendFileReadReport {
    pub messages: Vec<String>,
    pub invalid: bool,
}

impl BlendFileReadReport {
    pub fn error(&mut self, message: impl Into<String>) {
        self.messages.push(message.into());
    }
}

/// Result of a successful read (`BlendFileData`): arena index of
/// the new Main, current scene/screen names, userdef presence.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlendFileData {
    pub main_index: usize,
    pub curscene: Option<String>,
    pub curscreen: Option<String>,
    pub userdef_present: bool,
    pub filepath: String,
}

/// Link/append context (`BlendfileLinkAppendContext` stand-in).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlendfileLinkAppendContext {
    pub filepath: String,
    pub id_tag_extra: u32,
    pub allow_local_id_references: bool,
}

/// General data used during one blend-file read. Not thread-safe
/// upstream and never accessed concurrently; `&mut` here says so.
#[derive(Debug, Default)]
pub struct FileData {
    pub bhead_list: Vec<BHeadN>,
    pub flags: FileDataFlag,
    pub is_eof: bool,
    pub blender_header: BlenderHeader,
    /// Source bytes (file, memory buffer or memfile flattened).
    pub source: Vec<u8>,
    pub source_offset: usize,
    /// < 0 undoing, > 0 redoing: picks the unchanged-flag sense.
    pub undo_direction: i32,
    /// Base path for relative paths (usually the file's own path;
    /// for autosave recovery, the path of the generating file).
    pub relabase: String,
    /// File SDNA struct names; memory SDNA is the build's own.
    pub filesdna_structs: Vec<String>,
    /// Per-struct compare flags vs memory DNA.
    pub compflags: Vec<i8>,
    pub reconstruct_info: Vec<DnaReconstructInfo>,
    pub fileversion: i32,
    /// From the DNA1 block, unlike `fileversion` (header).
    pub filesubversion: i32,
    /// Byte offsets into an ID block, from file DNA; -1 if the
    /// file is too old to have the member (asset data).
    pub id_name_offset: i32,
    pub id_asset_data_offset: i32,
    pub id_flag_offset: i32,
    pub id_deep_hash_offset: i32,
    pub library_filepath_offset: i32,
    pub library_flag_offset: i32,
    /// For do_versions patching.
    pub globalf: i32,
    pub fileflags: i32,
    pub skip_flags: BloReadSkip,
    /// Tag applied to every loaded ID.
    pub id_tag_extra: u32,
    /// Sub-data old->new map; cleared/reused per ID read.
    pub datamap: OldNewMap,
    /// Global-data old->new map; lives as long as the FileData.
    pub globmap: OldNewMap,
    /// Already-loaded packed IDs by deep hash, to avoid re-reads.
    pub id_by_deep_hash: HashMap<u64, u64>,
    /// ID old->new map used by library linking.
    pub libmap: OldNewMap,
    pub cache_storage: Option<BloCacheStorage>,
    pub bheadmap: Vec<BHeadSort>,
    /// ID name -> block index, built lazily for library reads.
    pub bhead_idname_map: Option<HashMap<String, usize>>,
    /// Arena indices: root Main (owns Library IDs), existing Main
    /// for undo, and the Main populated from this file (same as
    /// root when opening, different when reading a library).
    pub bmain: Option<usize>,
    pub old_bmain: Option<usize>,
    pub fd_bmain: Option<usize>,
    pub old_idmap_uid: Option<IdNameLibMap>,
    pub new_idmap_uid: Option<IdNameLibMap>,
    pub reports: BlendFileReadReport,
    pub need_preview_render_restart: bool,
    /// Accept linked->local references (copy-paste path). Warning:
    /// can produce an invalid global Main; use with caution.
    pub allow_linked_to_local_references: bool,
}

impl FileData {
    pub fn new() -> Self {
        Self { id_asset_data_offset: -1, ..Default::default() }
    }

    pub fn file_ok(&self) -> bool {
        self.flags.contains(FileDataFlag::FILE_OK)
    }

    /// `MAIN_VERSION_FILE_ATLEAST` against this file's version.
    pub fn version_at_least(&self, version: i32, subversion: i32) -> bool {
        (self.fileversion, self.filesubversion) >= (version, subversion)
    }
}

/// The readfile entry points declared in this header. Bodies are
/// in the `readfile_cc` port; the trait is the declaration list,
/// with upstream nullability turned into `Option`.
pub trait ReadFileApi {
    /// Split one Main into per-library Mains (first = local IDs;
    /// packed linked IDs stay local unless `do_split_packed_ids`).
    fn blo_split_main(&mut self, bmain: usize, do_split_packed_ids: bool);
    fn blo_join_main(&mut self, bmain: usize);
    fn blo_read_file_internal(&mut self, fd: &mut FileData, filepath: &str)
        -> Option<BlendFileData>;
    fn blo_filedata_from_file(&mut self, filepath: &str) -> Option<FileData>;
    fn blo_filedata_from_memory(&mut self, mem: &[u8]) -> Option<FileData>;
    fn blo_filedata_from_memfile(
        &mut self,
        memfile_bytes: &[u8],
        params: &BlendFileReadParams,
    ) -> Option<FileData>;
    fn blo_make_old_idmap_from_main(&mut self, fd: &mut FileData, bmain: usize);
    /// Read an asset-data block; returns next block index.
    fn blo_read_asset_data_block(
        &mut self,
        fd: &mut FileData,
        bhead_index: usize,
    ) -> Option<(usize, Option<String>)>;
    fn blo_cache_storage_init(&mut self, fd: &mut FileData, bmain: usize);
    fn blo_cache_storage_old_bmain_clear(&mut self, fd: &mut FileData, bmain_old: usize);
    fn blo_cache_storage_end(&mut self, fd: &mut FileData);
    fn blo_filedata_free(&mut self, fd: FileData);
    fn blo_bhead_first(&self, fd: &FileData) -> Option<usize>;
    fn blo_bhead_next(&self, fd: &FileData, thisblock: Option<usize>) -> Option<usize>;
    fn blo_bhead_prev(&self, fd: &FileData, thisblock: usize) -> Option<usize>;
    /// ID name of an ID block; `None` if invalid (no NUL terminator
    /// in range, or block too small). Caller ensures it is an ID.
    fn blo_bhead_id_name(&self, fd: &FileData, bhead_index: usize) -> Option<String>;
    /// ID flag, or 0 if the file is too old to locate the member.
    fn blo_bhead_id_flag(&self, fd: &FileData, bhead_index: usize) -> i16;
    fn blo_bhead_library_filepath(&self, fd: &FileData, bhead_index: usize) -> Option<String>;
    fn blo_bhead_library_flag(&self, fd: &FileData, bhead_index: usize) -> u32;
    /// Rename SDNA structs/members before compare-flag computation.
    /// Only when rename-defs are not sufficient: older Blenders
    /// will not see this data. Use with care.
    fn blo_do_versions_dna(&mut self, fd: &mut FileData);
    fn blo_do_versions_oldnewmap_insert(
        &mut self,
        onm: &mut OldNewMap,
        oldaddr: u64,
        newaddr: u64,
        nr: i32,
    );
    /// Library data only.
    fn blo_do_versions_newlibadr(
        &mut self,
        fd: &FileData,
        self_id: Option<u64>,
        is_linked_only: bool,
        adr: u64,
    ) -> Option<u64>;
    /// Pre-2.52.2 patch (introduced 2.27): old track-to -> constraints.
    fn blo_do_version_old_trackto_to_constraints(&mut self, object: u64);
    fn blo_do_versions_key_uidgen(&mut self, key: u64);
    fn blo_do_versions_userdef(&mut self, userdef: u64);
    fn blo_read_get_new_globaldata_address(&self, fd: &FileData, adr: u64) -> Option<u64>;
    /// Mark the Main invalid: abort ASAP, discard read data, report.
    fn blo_readfile_invalidate(&mut self, fd: &mut FileData, bmain: usize, message: &str);
}

/// Versioning passes declared here, in the order `do_versions`
/// runs them. Each `blo_do_versions_*` patches files older than its
/// version; `do_versions_after_linking_*` runs after lib-linking
/// (280+ variants also take the FileData).
pub const VERSIONING_PASSES: &[&str] = &[
    "pre250", "250", "260", "270", "280", "290", "300", "400", "401", "402", "403",
    "404", "405", "500", "501", "502", "503", "504",
];

pub const AFTER_LINKING_PASSES: &[&str] = &[
    "250", "260", "270", "280", "290", "300", "400", "401", "402", "403", "404",
    "405", "500", "501", "502", "503", "504",
];

/// Passes that must run for a file of `version.subversion`: every
/// pass whose version is newer than the file (a pass still runs
/// its own subversion gates internally).
pub fn versioning_passes_for(fileversion: i32) -> Vec<&'static str> {
    VERSIONING_PASSES
        .iter()
        .copied()
        .filter(|pass| match *pass {
            "pre250" => fileversion < 250,
            other => other.parse::<i32>().map(|v| fileversion < v + 10).unwrap_or(false),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_insert_contains_remove() {
        let mut flags = FileDataFlag::default();
        flags.insert(FileDataFlag::FILE_OK);
        flags.insert(FileDataFlag::SWITCH_ENDIAN);
        assert!(flags.contains(FileDataFlag::FILE_OK));
        flags.remove(FileDataFlag::FILE_OK);
        assert!(!flags.contains(FileDataFlag::FILE_OK));
        assert!(BloReadSkip::ALL.contains(BloReadSkip::USERDEF));
        assert!(!BloReadSkip::ALL.contains(BloReadSkip::UNDO_OLD_MAIN));
    }

    #[test]
    fn oldnewmap_rejects_sentinels_and_counts_users() {
        let mut map = OldNewMap::new();
        map.insert(0, 10);
        map.insert(u64::MAX, 10);
        assert!(map.entries.is_empty());
        map.insert(0x1000, 0x2000);
        assert_eq!(map.lookup_and_inc(0x1000), Some(0x2000));
        assert_eq!(map.entries[&0x1000].users, 1);
        map.clear();
        assert_eq!(map.lookup(0x1000), None);
    }

    #[test]
    fn version_at_least_and_pass_selection() {
        let mut fd = FileData::new();
        fd.fileversion = 279;
        fd.filesubversion = 3;
        assert!(fd.version_at_least(279, 3));
        assert!(!fd.version_at_least(280, 0));
        let passes = versioning_passes_for(279);
        assert!(passes.contains(&"280") && passes.contains(&"504"));
        assert!(!passes.contains(&"250") && !passes.contains(&"pre250"));
        assert_eq!(versioning_passes_for(504), Vec::<&str>::new());
    }

    #[test]
    fn bhead_code_string_stops_at_nul() {
        let bh = BHeadN { code: *b"OB\0\0", ..Default::default() };
        assert_eq!(bh.code_str(), "OB");
        assert!(!bh.is_endb());
    }
}
