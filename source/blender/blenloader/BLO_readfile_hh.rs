//! Public `.blend` reading API: whole-file load, blend handles for
//! inspecting a file without loading it, and library link/append.
//! Stand-in DNA: datablocks are names/ids, not pointers.
use std::collections::HashMap;
pub const ORIGINAL_PATH: &str = "source/blender/blenloader/BLO_readfile.hh";
pub const ORIGINAL_LINES: u32 = 663;
pub const STATUS: &str = "written";

pub const FILE_MAX: usize = 1024;
pub const MAX_ID_NAME: usize = 258;
pub const BLO_GROUP_MAX: usize = 32;
pub const BLO_EMBEDDED_STARTUP_BLEND: &str = "<startup.blend>";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BlenFileType { Blend = 1 }

#[derive(Clone, Debug, Default)]
pub struct Main {
    pub filepath: String,
    /// ID names (with 2-char prefix) by type code.
    pub ids_by_type: HashMap<i32, Vec<String>>,
    pub is_read_invalid: bool,
}
#[derive(Clone, Debug, Default)]
pub struct UserDef { pub experimental_features: Vec<String> }

#[derive(Clone, Debug, Default)]
pub struct WorkspaceConfigFileData {
    pub main: Option<Main>,
    pub workspaces: Vec<String>,
}

/// Result of reading a whole blend file (non-copyable upstream).
#[derive(Clone, Debug)]
pub struct BlendFileData {
    pub main: Option<Main>,
    pub user: Option<UserDef>,
    pub fileflags: i32,
    pub globalf: i32,
    pub filepath: String,
    pub curscreen: Option<String>,
    pub curscene: Option<String>,
    pub cur_view_layer: Option<String>,
    pub file_type: Option<BlenFileType>,
}
impl Default for BlendFileData {
    fn default() -> Self {
        Self { main: None, user: None, fileflags: 0, globalf: 0, filepath: String::new(),
               curscreen: None, curscene: None, cur_view_layer: None, file_type: None }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BlendFileReadWmSetupData {
    pub has_old_wm: bool,
    pub is_read_homefile: bool,
    pub is_factory_startup: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BlendFileReadParams {
    pub skip_flags: u32, // BloReadSkip bits (3 bits upstream)
    pub is_startup: bool,
    pub is_factory_settings: bool,
    pub undo_direction: i32,
}

/// Skip flags for partial reads.
pub mod blo_read_skip {
    pub const NONE: u32 = 0;
    pub const USERDEF: u32 = 1 << 0;
    pub const DATA: u32 = 1 << 1; // only read userdef
    pub const UNDO_OLD_MAIN: u32 = 1 << 2;
    pub const ALL: u32 = USERDEF | DATA;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ReadDurations {
    pub whole: f64, pub libraries: f64, pub lib_overrides: f64,
    pub lib_overrides_resync: f64, pub lib_overrides_recursive_resync: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ReadCounts {
    pub missing_libraries: i32,
    pub missing_linked_id: i32,
    pub missing_obdata: i32,
    pub missing_obproxies: i32,
    pub resynced_lib_overrides: i32,
    pub proxies_to_lib_overrides_success: i32,
    pub proxies_to_lib_overrides_failures: i32,
    pub sequence_strips_skipped: i32,
}
#[derive(Clone, Debug, Default)]
pub struct BlendFileReadReport {
    pub errors: Vec<String>,
    pub duration: ReadDurations,
    pub count: ReadCounts,
    pub resynced_lib_overrides_libraries_count: i32,
    pub do_resynced_lib_overrides_libraries_list: bool,
    pub resynced_lib_overrides_libraries: Vec<String>,
    pub pre_animato_file_loaded: bool,
}
impl BlendFileReadReport {
    pub fn error(&mut self, msg: String) { self.errors.push(msg); }
}

/// Per-datablock info returned by blend-handle queries.
#[derive(Clone, Debug, Default)]
pub struct BloDataBlockInfo {
    pub name: String, // without 2-char prefix, MAX_ID_NAME-2 upstream
    pub has_asset_data: bool,
    pub free_asset_data: bool,
    pub no_preview_found: bool,
    /// Library IDs only.
    pub library_filepath: Option<String>,
    pub library_flag: i32,
}
impl BloDataBlockInfo {
    /// `BLO_datablock_info_free`: drop owned asset data (idempotent).
    pub fn free_asset(&mut self) {
        if self.free_asset_data { self.has_asset_data = false; self.free_asset_data = false; }
    }
}
pub fn blo_datablock_info_linklist_free(infos: &mut Vec<BloDataBlockInfo>) {
    for i in infos.iter_mut() { i.free_asset(); }
    infos.clear();
}

/// Library link/append flags (upper 16 bits; low bits are file-selector flags).
pub mod blo_liblink {
    pub const USE_PLACEHOLDERS: i32 = 1 << 16;
    pub const FORCE_INDIRECT: i32 = 1 << 17;
    pub const APPEND_SET_OB_ACTIVE_CLIPBOARD: i32 = 1 << 18;
    pub const APPEND_SET_FAKEUSER: i32 = 1 << 19;
    pub const APPEND_RECURSIVE: i32 = 1 << 20;
    pub const APPEND_LOCAL_ID_REUSE: i32 = 1 << 21;
    pub const APPEND_ASSET_DATA_CLEAR: i32 = 1 << 22;
    pub const OBDATA_INSTANCE: i32 = 1 << 24;
    pub const COLLECTION_INSTANCE: i32 = 1 << 25;
    pub const COLLECTION_NO_HIERARCHY_REBUILD: i32 = 1 << 26;
    pub const PACK: i32 = 1 << 27;
    pub const ALLOW_LOCAL_ID_REFERENCES: i32 = 1 << 28;
}

#[derive(Clone, Debug, Default)]
pub struct LibraryLinkContext {
    pub scene: Option<String>,
    pub view_layer: Option<String>,
    pub has_view3d: bool,
}
#[derive(Clone, Debug, Default)]
pub struct LibraryLinkParams {
    pub flag: i32,
    pub id_tag_extra: i32,
    pub context: LibraryLinkContext,
}
impl LibraryLinkParams {
    pub fn init(flag: i32, id_tag_extra: i32) -> Self {
        Self { flag, id_tag_extra, context: LibraryLinkContext::default() }
    }
    pub fn init_with_context(flag: i32, id_tag_extra: i32, context: LibraryLinkContext) -> Self {
        Self { flag, id_tag_extra, context }
    }
    pub fn has(&self, flag: i32) -> bool { self.flag & flag != 0 }
}

#[derive(Clone, Debug, Default)]
pub struct TempLibraryContext {
    pub has_base_main: bool,
    pub bf_reports: BlendFileReadReport,
    pub temp_id: Option<String>,
}

/// Preview image stand-in (per icon size).
#[derive(Clone, Debug, Default)]
pub struct PreviewImage {
    pub w: [i32; 2], pub h: [i32; 2],
    pub rect: [Option<Vec<u32>>; 2],
    pub flag: [i32; 2],
}
pub const PRV_RENDERING: i32 = 1 << 0;
pub fn blen_thumb_memsize_file(x: usize, y: usize) -> usize { 4 * (2 + x * y) }

#[derive(Clone, Debug, Default)]
pub struct BlendThumbnail { pub width: i32, pub height: i32, pub rect: Vec<u8> }

/// Tags on `ID.runtime.readfile_data`, only during reading.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IdReadfileTags {
    pub is_link_placeholder: bool,
    pub needs_expanding: bool,
    pub needs_linking: bool,
    pub is_local_id: bool,
    pub used_by_no_undo_id: bool,
    pub action_assignment_needs_slot: bool,
}

/// Backend seam: the actual reader lives in `intern/readfile.cc` /
/// `readblenentry.cc`; this header only declares the surface.
pub trait BlendFileReader {
    fn read_from_file(&mut self, filepath: &str, skip_flags: u32,
                      reports: &mut BlendFileReadReport) -> Option<BlendFileData>;
    fn read_from_memory(&mut self, mem: &[u8], skip_flags: u32,
                        reports: &mut BlendFileReadReport) -> Option<BlendFileData>;
    fn thumbnail_from_file(&mut self, filepath: &str) -> Option<BlendThumbnail>;
    fn version_from_file(&mut self, filepath: &str) -> i16;
    fn update_defaults_startup_blend(&mut self, main: &mut Main, app_template: Option<&str>);
    fn update_defaults_workspace(&mut self, workspace: &str, app_template: Option<&str>);
    fn sanitize_experimental_features_userpref_blend(&mut self, userdef: &mut UserDef);
    fn read_do_version_after_setup(&mut self, main: &mut Main, reports: &mut BlendFileReadReport);
}

/// Mark a Main invalid with a message (`BLO_read_invalidate_message`).
pub fn blo_read_invalidate_message(main: &mut Main, reports: &mut BlendFileReadReport, message: &str) {
    main.is_read_invalid = true;
    reports.error(message.to_string());
}

/// `BLO_read_assert_message`: invalidate and signal failure when `check` fails.
/// Returns true when reading may continue.
pub fn blo_read_assert_message(check: bool, main: &mut Main,
                               reports: &mut BlendFileReadReport, message: &str) -> bool {
    if !check { blo_read_invalidate_message(main, reports, message); }
    check
}

/// Split a stored file version (e.g. 402) into (major, minor, subversion).
pub fn blendhandle_version(fileversion: i32, filesubversion: i32) -> (i32, i32, i32) {
    (fileversion / 100, fileversion % 100, filesubversion)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_and_version() {
        assert_eq!(blo_read_skip::ALL, 0b011);
        let p = LibraryLinkParams::init(blo_liblink::PACK | blo_liblink::USE_PLACEHOLDERS, 0);
        assert!(p.has(blo_liblink::PACK));
        assert_eq!(blendhandle_version(402, 3), (4, 2, 3));
        assert_eq!(blen_thumb_memsize_file(2, 2), 24);
    }
    #[test]
    fn invalidate() {
        let mut m = Main::default();
        let mut r = BlendFileReadReport::default();
        assert!(!blo_read_assert_message(false, &mut m, &mut r, "bad"));
        assert!(m.is_read_invalid);
    }
}
