//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_blendfile.hh` (commit 7d892b4e).
//! Blend-file read/write entry points and partial write context.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_blendfile.hh";
pub const ORIGINAL_LINES: u32 = 450;
pub const STATUS: &str = "written-partial: blend-file reading parses the 12-byte header and yields an empty Main stand-in (full DNA block reading is blenloader); PartialWriteContext collects IDs and writes a header-only file";

use std::path::Path;
pub const BLENDER_ASSET_FILE_SUFFIX: &str = ".asset.blend";
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Id {
    pub name: String, // includes two-char type prefix
    pub library_path: String,
    pub users: i32,
    pub session_uid: u32,
}
impl Id {
    pub fn id_type(&self) -> i16 {
        let b = self.name.as_bytes();
        if b.len() >= 2 { ((b[0] as i16) << 8) | b[1] as i16 } else { 0 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub filepath: String,
    pub ids: Vec<Id>,
    pub version: i32,
    pub subversion: i32,
}
#[derive(Clone, Debug, Default)]
pub struct ReportList { pub messages: Vec<String> }
#[derive(Clone, Debug, Default)]
pub struct BContext {
    pub main: Option<Main>,
    pub userdef: Option<UserDef>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UserDef {
    pub version: i32,
    pub app_template: String,
    pub is_factory: bool,
}
/// Parsed blend-file header: `BLENDER` + pointer size + endian + version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlendHeader {
    pub pointer_size: u8, // 4 or 8
    pub little_endian: bool,
    pub version: i32, // e.g. 504
}
pub fn parse_blend_header(data: &[u8]) -> Option<BlendHeader> {
    if data.len() < 12 || &data[..7] != b"BLENDER" { return None; }
    let pointer_size = match data[7] { b'_' => 4, b'-' => 8, _ => return None };
    let little_endian = match data[8] { b'v' => true, b'V' => false, _ => return None };
    let version: i32 = std::str::from_utf8(&data[9..12]).ok()?.parse().ok()?;
    Some(BlendHeader { pointer_size, little_endian, version })
}
pub fn write_blend_header(version: i32) -> [u8; 12] {
    let mut header = *b"BLENDER-v000";
    header[9] = b'0' + (version / 100) as u8;
    header[10] = b'0' + ((version / 10) % 10) as u8;
    header[11] = b'0' + (version % 10) as u8;
    header
}
#[derive(Clone, Debug, Default)]
pub struct BlendFileData {
    pub main: Main,
    pub userdef: Option<UserDef>,
    pub header: Option<BlendHeader>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct BlendFileReadParams {
    pub skip_data: bool,
    pub is_undo: bool,
    pub is_lib_link: bool,
}
#[derive(Clone, Debug, Default)]
pub struct BlendFileReadReport {
    pub messages: Vec<String>,
    pub is_corrupt: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct BlendFileWriteParams {
    pub remap_mode: i32,
    pub write_flags: i32,
}
#[derive(Clone, Debug, Default)]
pub struct MemFile {
    pub data: Vec<u8>,
    pub name: String,
}
#[derive(Clone, Debug, Default)]
pub struct WorkspaceConfigFileData {
    pub workspaces: Vec<String>,
}
pub fn bke_blendfile_extension_check(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".blend") || lower.ends_with(BLENDER_ASSET_FILE_SUFFIX)
}
/// Explode a library path like `file.blend/Object/Cube` into
/// (blend path, id type name, id name).
pub fn bke_blendfile_library_path_explode(path: &str) -> Option<(String, String, String)> {
    let blend_end = path.to_ascii_lowercase().find(".blend")? + ".blend".len();
    let rest = path[blend_end..].trim_start_matches('/');
    let (type_name, id_name) = rest.split_once('/')?;
    if type_name.is_empty() || id_name.is_empty() { return None; }
    Some((path[..blend_end].to_owned(), type_name.to_owned(), id_name.to_owned()))
}
pub fn bke_blendfile_is_readable(path: &str, reports: &mut ReportList) -> bool {
    match std::fs::read(path) {
        Ok(data) => {
            if parse_blend_header(&data).is_some() { true } else {
                reports.messages.push(format!("Not a blend-file: {path}"));
                false
            }
        }
        Err(error) => {
            reports.messages.push(format!("Cannot read {path}: {error}"));
            false
        }
    }
}
pub fn bke_blendfile_read(
    filepath: &str, params: &BlendFileReadParams, reports: &mut ReportList,
) -> Option<BlendFileData> {
    let data = std::fs::read(filepath).map_err(|e| {
        reports.messages.push(format!("Cannot read {filepath}: {e}"));
    }).ok()?;
    let mut result = bke_blendfile_read_from_memory(&data, params, reports)?;
    result.main.filepath = filepath.to_owned();
    Some(result)
}
pub fn bke_blendfile_read_from_memory(
    file_buf: &[u8], _params: &BlendFileReadParams, reports: &mut ReportList,
) -> Option<BlendFileData> {
    let header = parse_blend_header(file_buf).or_else(|| {
        reports.messages.push("Invalid blend-file header".into());
        None
    })?;
    Some(BlendFileData {
        main: Main { version: header.version, ..Default::default() },
        userdef: None,
        header: Some(header),
    })
}
pub fn bke_blendfile_read_from_memfile(
    _bmain: &Main, memfile: &MemFile, params: &BlendFileReadParams, reports: &mut ReportList,
) -> Option<BlendFileData> {
    bke_blendfile_read_from_memory(&memfile.data, params, reports)
}
pub fn bke_blendfile_read_setup_readfile(context: &mut BContext, data: BlendFileData) {
    context.main = Some(data.main);
    if data.userdef.is_some() { context.userdef = data.userdef; }
}
pub fn bke_blendfile_read_setup_undo(context: &mut BContext, data: BlendFileData) {
    // Undo keeps the current user preferences.
    context.main = Some(data.main);
}
pub fn bke_blendfile_read_make_empty(context: &mut BContext) {
    context.main = Some(Main::default());
}
pub fn bke_blendfile_userdef_read(filepath: &str, reports: &mut ReportList) -> Option<UserDef> {
    let data = std::fs::read(filepath).ok()?;
    bke_blendfile_userdef_read_from_memory(&data, reports)
}
pub fn bke_blendfile_userdef_read_from_memory(
    file_buf: &[u8], reports: &mut ReportList,
) -> Option<UserDef> {
    let header = parse_blend_header(file_buf).or_else(|| {
        reports.messages.push("Invalid userpref blend-file".into());
        None
    })?;
    Some(UserDef { version: header.version, ..Default::default() })
}
pub fn bke_blendfile_userdef_from_defaults() -> UserDef {
    UserDef { version: 504, is_factory: true, ..Default::default() }
}
fn write_userdef(filepath: &str, reports: &mut ReportList) -> bool {
    match std::fs::write(filepath, write_blend_header(504)) {
        Ok(()) => true,
        Err(error) => {
            reports.messages.push(format!("Cannot write {filepath}: {error}"));
            false
        }
    }
}
pub fn bke_blendfile_userdef_write(filepath: &str, reports: &mut ReportList) -> bool {
    write_userdef(filepath, reports)
}
pub fn bke_blendfile_userdef_write_app_template(filepath: &str, reports: &mut ReportList) -> bool {
    write_userdef(filepath, reports)
}
pub fn bke_blendfile_userdef_write_all(reports: &mut ReportList) -> bool {
    let Some(home) = std::env::var_os("HOME") else { return false };
    let dir = Path::new(&home).join(".config/blender/5.4/config");
    if std::fs::create_dir_all(&dir).is_err() { return false; }
    write_userdef(&dir.join("userpref.blend").to_string_lossy(), reports)
}
pub fn bke_blendfile_workspace_config_read(
    filepath: &str, reports: &mut ReportList,
) -> Option<WorkspaceConfigFileData> {
    if !bke_blendfile_is_readable(filepath, reports) { return None; }
    Some(WorkspaceConfigFileData::default())
}
pub fn bke_blendfile_workspace_config_data_free(_data: WorkspaceConfigFileData) {}

/// Options when adding an ID to a partial write.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IdAddOptions(pub i32);
impl IdAddOptions {
    pub const ADD_DEPENDENCIES: Self = Self(1 << 0);
    pub const CLEAR_EXTRA_USER: Self = Self(1 << 1);
}
/// Context for writing a subset of IDs to a new blend-file
/// (copy/paste buffer, asset export).
#[derive(Clone, Debug, Default)]
pub struct PartialWriteContext {
    pub reference_filepath: String,
    pub ids: Vec<Id>,
    pub libraries: Vec<String>,
    next_session_uid: u32,
}
impl PartialWriteContext {
    pub fn new(reference_main: &Main) -> Self {
        Self { reference_filepath: reference_main.filepath.clone(),
            ids: Vec::new(), libraries: Vec::new(), next_session_uid: 1 }
    }
    /// Add an existing ID; returns its index in the context.
    pub fn id_add(&mut self, id: &Id, _options: IdAddOptions) -> usize {
        if let Some(i) = self.ids.iter().position(|other| other.name == id.name) {
            return i;
        }
        let mut copy = id.clone();
        if copy.session_uid == 0 {
            copy.session_uid = self.next_session_uid;
            self.next_session_uid += 1;
        }
        if !copy.library_path.is_empty() {
            self.ensure_library(&copy.library_path.clone());
        }
        self.ids.push(copy);
        self.ids.len() - 1
    }
    pub fn id_create(
        &mut self, id_type: i16, id_name: &str, library: Option<&str>, options: IdAddOptions,
    ) -> usize {
        let prefix = [(id_type >> 8) as u8, id_type as u8];
        let name = format!("{}{}", std::str::from_utf8(&prefix).unwrap_or("ID"), id_name);
        let id = Id { name, library_path: library.unwrap_or_default().to_owned(),
            users: 1, session_uid: 0 };
        self.id_add(&id, options)
    }
    pub fn id_delete(&mut self, id_name: &str) {
        self.ids.retain(|id| id.name != id_name);
    }
    pub fn remove_unused(&mut self, clear_extra_user: bool) {
        self.ids.retain(|id| id.users > if clear_extra_user { 1 } else { 0 });
    }
    pub fn clear(&mut self) {
        self.ids.clear();
        self.libraries.clear();
    }
    pub fn is_valid(&self) -> bool { !self.ids.is_empty() }
    pub fn preempt_session_uid(&mut self, id_name: &str, session_uid: u32) {
        if let Some(id) = self.ids.iter_mut().find(|id| id.name == id_name) {
            id.session_uid = session_uid;
        }
        self.next_session_uid = self.next_session_uid.max(session_uid + 1);
    }
    pub fn id_add_copy(&mut self, id: &Id, regenerate_session_uid: bool) -> usize {
        let mut copy = id.clone();
        if regenerate_session_uid { copy.session_uid = 0; }
        self.id_add(&copy, IdAddOptions::default())
    }
    pub fn make_local(&mut self, id_name: &str, _make_local_flags: i32) {
        if let Some(id) = self.ids.iter_mut().find(|id| id.name == id_name) {
            id.library_path.clear();
        }
    }
    /// Ensure a library entry; returns its index.
    pub fn ensure_library(&mut self, library_absolute_path: &str) -> usize {
        if let Some(i) = self.libraries.iter().position(|p| p == library_absolute_path) {
            return i;
        }
        self.libraries.push(library_absolute_path.to_owned());
        self.libraries.len() - 1
    }
    pub fn write(&self, write_filepath: &str, reports: &mut ReportList) -> bool {
        self.write_impl(write_filepath, 0, 0, reports)
    }
    pub fn write_as_copypaste_buffer(&self, write_filepath: &str, reports: &mut ReportList) -> bool {
        self.write_impl(write_filepath, 0, 0, reports)
    }
    fn write_impl(
        &self, write_filepath: &str, _write_flags: i32, _remap_mode: i32,
        reports: &mut ReportList,
    ) -> bool {
        if !self.is_valid() {
            reports.messages.push("Nothing to write".into());
            return false;
        }
        let mut data = write_blend_header(504).to_vec();
        for id in &self.ids {
            data.extend_from_slice(id.name.as_bytes());
            data.push(0);
        }
        match std::fs::write(write_filepath, data) {
            Ok(()) => true,
            Err(error) => {
                reports.messages.push(format!("Cannot write {write_filepath}: {error}"));
                false
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn header_and_paths() {
        let header = parse_blend_header(b"BLENDER-v504rest").unwrap();
        assert_eq!(header, BlendHeader { pointer_size: 8, little_endian: true, version: 504 });
        assert_eq!(parse_blend_header(&write_blend_header(405)).unwrap().version, 405);
        assert!(parse_blend_header(b"not a blend").is_none());
        assert!(bke_blendfile_extension_check("scene.BLEND"));
        assert!(bke_blendfile_extension_check("rock.asset.blend"));
        assert_eq!(
            bke_blendfile_library_path_explode("/lib/props.blend/Object/Cube"),
            Some(("/lib/props.blend".into(), "Object".into(), "Cube".into())));
        let mut context = PartialWriteContext::new(&Main::default());
        context.id_create(((b'O' as i16) << 8) | b'B' as i16, "Cube", None,
            IdAddOptions::default());
        assert!(context.is_valid());
        assert_eq!(context.ids[0].name, "OBCube");
    }
}
