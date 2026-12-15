//! `.blend` reading entry points and blend-handle inspection queries,
//! over a stand-in `FileData`: an ordered list of block headers (BHeads)
//! with decoded ID names/flags. Actual file parsing, SDNA decoding of
//! asset/preview payloads and `blo_read_file_internal` are seams.
use std::collections::HashSet;
pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/readblenentry.cc";
pub const ORIGINAL_LINES: u32 = 489;
pub const STATUS: &str = "written-partial: file parsing/SDNA decoding and blo_read_file_internal are caller seams; block-scan logic is implemented";

pub fn code(s: &[u8; 4]) -> i32 { i32::from_le_bytes(*s) }
pub const BLO_CODE_ENDB: i32 = i32::from_le_bytes(*b"ENDB");
pub const BLO_CODE_DATA: i32 = i32::from_le_bytes(*b"DATA");
pub const ID_LI: i32 = i32::from_le_bytes([b'L', b'I', 0, 0]);
pub const ID_FLAG_LINKED_AND_PACKED: i16 = 1 << 10;
pub const SDNA_RAW_DATA_STRUCT_INDEX: i32 = -1;
pub const NUM_ICON_SIZES: usize = 2;
pub const PRV_RENDERING: i32 = 1 << 0;

#[derive(Clone, Debug, Default)]
pub struct BHead {
    pub code: i32,
    pub len: usize,
    pub sdna_nr: i32,
    /// Decoded ID name including 2-char prefix, when this is an ID block.
    pub id_name: Option<String>,
    pub id_flag: i16,
    pub has_asset_data: bool,
    /// Library blocks only.
    pub library_filepath: Option<String>,
    pub library_flag: i32,
    /// PreviewImage payload stand-in: (w, h, has_rect) per icon size.
    pub preview: Option<[(i32, i32, bool); NUM_ICON_SIZES]>,
    pub rect_pixels: Option<Vec<u32>>,
}

#[derive(Clone, Debug, Default)]
pub struct FileData {
    pub blocks: Vec<BHead>,
    pub fileversion: i32,
    pub filesubversion: i32,
    pub skip_flags: u32,
    pub relabase: String,
    /// SDNA index of PreviewImage in this file.
    pub sdna_preview_image: i32,
}

/// A blend handle is just the parsed file data.
pub type BlendHandle = FileData;

#[derive(Clone, Debug, Default)]
pub struct BloDataBlockInfo {
    pub name: String,
    pub has_asset_data: bool,
    pub free_asset_data: bool,
    pub no_preview_found: bool,
    pub library_filepath: Option<String>,
    pub library_flag: i32,
}
pub fn blo_datablock_info_free(info: &mut BloDataBlockInfo) {
    if info.free_asset_data { info.has_asset_data = false; info.free_asset_data = false; }
}
pub fn blo_datablock_info_linklist_free(infos: &mut Vec<BloDataBlockInfo>) {
    for i in infos.iter_mut() { blo_datablock_info_free(i); }
    infos.clear();
}

pub fn blo_blendhandle_get_version(bh: &BlendHandle) -> (i32, i32, i32) {
    (bh.fileversion / 100, bh.fileversion % 100, bh.filesubversion)
}

/// Validate an ID block for listing; returns its full name when listable.
/// Packed linked data is never listed; assets-only requires asset data.
fn load_id_data_and_validate<'a>(
    bhead: &'a BHead, use_assets_only: bool, want_library: bool,
) -> Option<&'a str> {
    let name = bhead.id_name.as_deref()?;
    if name.is_empty() { return None; }
    if want_library && bhead.library_filepath.is_none() { return None; }
    if bhead.id_flag & ID_FLAG_LINKED_AND_PACKED != 0 { return None; }
    if use_assets_only && !bhead.has_asset_data { return None; }
    Some(name)
}

/// Names (without prefix) of datablocks of `ofblocktype`, in file order.
/// Upstream prepends to a link list; order here is normalised to file order.
pub fn blo_blendhandle_get_datablock_names(
    bh: &BlendHandle, ofblocktype: i32, use_assets_only: bool,
) -> Vec<String> {
    let mut names = Vec::new();
    for bhead in &bh.blocks {
        if bhead.code == BLO_CODE_ENDB { break; }
        if bhead.code == ofblocktype {
            if let Some(name) = load_id_data_and_validate(bhead, use_assets_only, false) {
                names.push(name.get(2..).unwrap_or("").to_string());
            }
        }
    }
    names
}

pub fn blo_blendhandle_get_datablock_info(
    bh: &BlendHandle, ofblocktype: i32, use_assets_only: bool,
) -> Vec<BloDataBlockInfo> {
    let is_library = ofblocktype == ID_LI;
    let mut infos = Vec::new();
    for (i, bhead) in bh.blocks.iter().enumerate() {
        if bhead.code == BLO_CODE_ENDB { break; }
        if bhead.code != ofblocktype { continue; }
        let Some(name) = load_id_data_and_validate(bhead, use_assets_only, is_library)
            else { continue };
        // Preview search: following DATA blocks until a non-DATA block.
        let has_preview = bh.blocks[i + 1..].iter()
            .take_while(|b| b.code == BLO_CODE_DATA)
            .any(|b| b.sdna_nr == bh.sdna_preview_image);
        infos.push(BloDataBlockInfo {
            name: name.get(2..).unwrap_or("").to_string(),
            has_asset_data: bhead.has_asset_data,
            free_asset_data: true,
            no_preview_found: !has_preview,
            library_filepath: if is_library { bhead.library_filepath.clone() } else { None },
            library_flag: if is_library { bhead.library_flag } else { 0 },
        });
    }
    infos
}

#[derive(Clone, Debug, Default)]
pub struct PreviewImage {
    pub w: [i32; NUM_ICON_SIZES],
    pub h: [i32; NUM_ICON_SIZES],
    pub rect: [Option<Vec<u32>>; NUM_ICON_SIZES],
    pub flag: [i32; NUM_ICON_SIZES],
}

/// Preview for one named datablock, reading rect blocks that follow the
/// PreviewImage block; malformed rect blocks yield empty sizes.
pub fn blo_blendhandle_get_preview_for_id(
    bh: &BlendHandle, ofblocktype: i32, name: &str,
) -> Option<PreviewImage> {
    let mut looking = false;
    for (i, bhead) in bh.blocks.iter().enumerate() {
        if bhead.code == BLO_CODE_DATA {
            if looking && bhead.sdna_nr == bh.sdna_preview_image {
                let dims = bhead.preview?;
                let mut result = PreviewImage::default();
                let mut cursor = i;
                for idx in 0..NUM_ICON_SIZES {
                    let (w, h, has_rect) = dims[idx];
                    result.flag[idx] &= !PRV_RENDERING;
                    if has_rect && w != 0 && h != 0 {
                        cursor += 1;
                        let pixels = (w as i64) * (h as i64);
                        let rect = bh.blocks.get(cursor).and_then(|b| {
                            if b.sdna_nr == SDNA_RAW_DATA_STRUCT_INDEX
                                && b.len % 4 == 0 && (b.len / 4) as i64 == pixels {
                                b.rect_pixels.clone()
                            } else { None }
                        });
                        match rect {
                            Some(r) => { result.w[idx] = w; result.h[idx] = h; result.rect[idx] = Some(r); }
                            None => { result.w[idx] = 0; result.h[idx] = 0; }
                        }
                    }
                }
                return Some(result);
            }
        } else if looking || bhead.code == BLO_CODE_ENDB {
            break; // preview would have been in the DATA blocks just passed
        } else if bhead.code == ofblocktype {
            if let Some(idname) = &bhead.id_name {
                if idname.get(2..) == Some(name) { looking = true; }
            }
        }
    }
    None
}

/// Distinct linkable datablock type names present, in first-seen order.
/// `type_name` stands in for the ID-type registry lookup.
pub fn blo_blendhandle_get_linkable_groups(
    bh: &BlendHandle, type_name: &dyn Fn(i32) -> Option<&'static str>,
) -> Vec<String> {
    let mut gathered: HashSet<&'static str> = HashSet::new();
    let mut names = Vec::new();
    for bhead in &bh.blocks {
        if bhead.code == BLO_CODE_ENDB { break; }
        if let Some(name) = type_name(bhead.code) {
            if gathered.insert(name) { names.push(name.to_string()); }
        }
    }
    names
}

/// Entry-point seams: parsing + internal read are supplied by readfile.
pub trait ReadEntry {
    type BlendFileData;
    fn filedata_from_file(&mut self, filepath: &str) -> Option<FileData>;
    fn filedata_from_memory(&mut self, mem: &[u8]) -> Option<FileData>;
    fn read_file_internal(&mut self, fd: &mut FileData, filepath: &str)
        -> Option<Self::BlendFileData>;
    fn do_versions_after_setup(&mut self);
}

pub fn blo_read_from_file<E: ReadEntry>(
    entry: &mut E, filepath: &str, skip_flags: u32,
) -> Option<E::BlendFileData> {
    debug_assert!(!filepath.starts_with("//"), "filepath must not be relative");
    let mut fd = entry.filedata_from_file(filepath)?;
    fd.skip_flags = skip_flags;
    entry.read_file_internal(&mut fd, filepath)
}
pub fn blo_read_from_memory<E: ReadEntry>(
    entry: &mut E, mem: &[u8], skip_flags: u32,
) -> Option<E::BlendFileData> {
    let mut fd = entry.filedata_from_memory(mem)?;
    fd.skip_flags = skip_flags;
    entry.read_file_internal(&mut fd, "")
}
/// Undo/redo entry: `prepare_old_main` performs old-ID-map, split-main
/// and cache-storage setup that upstream does around the internal read.
pub fn blo_read_from_memfile<E: ReadEntry>(
    entry: &mut E, filepath: &str, skip_flags: u32,
    fd: Option<FileData>, prepare_old_main: &mut dyn FnMut(&mut FileData),
) -> Option<E::BlendFileData> {
    let mut fd = fd?;
    fd.skip_flags = skip_flags;
    fd.relabase = filepath.chars().take(1023).collect();
    prepare_old_main(&mut fd);
    entry.read_file_internal(&mut fd, filepath)
}
pub fn blo_read_do_version_after_setup<E: ReadEntry>(entry: &mut E) {
    entry.do_versions_after_setup();
}

#[cfg(test)]
mod tests {
    use super::*;
    fn id_block(code_s: &[u8; 4], name: &str) -> BHead {
        BHead { code: code(code_s), id_name: Some(name.into()), ..Default::default() }
    }
    #[test]
    fn names_skip_packed_and_stop_at_endb() {
        let mut packed = id_block(b"OB\0\0", "OBPacked");
        packed.id_flag = ID_FLAG_LINKED_AND_PACKED;
        let bh = FileData { blocks: vec![
            id_block(b"OB\0\0", "OBCube"), packed,
            BHead { code: BLO_CODE_ENDB, ..Default::default() },
            id_block(b"OB\0\0", "OBLate"),
        ], fileversion: 402, filesubversion: 1, ..Default::default() };
        assert_eq!(blo_blendhandle_get_datablock_names(&bh, code(b"OB\0\0"), false),
                   vec!["Cube".to_string()]);
        assert_eq!(blo_blendhandle_get_version(&bh), (4, 2, 1));
    }
    #[test]
    fn preview_rect_validation() {
        let mut prev = BHead { code: BLO_CODE_DATA, sdna_nr: 7,
            preview: Some([(2, 1, true), (0, 0, false)]), ..Default::default() };
        prev.len = 0;
        let rect = BHead { code: BLO_CODE_DATA, sdna_nr: SDNA_RAW_DATA_STRUCT_INDEX,
            len: 8, rect_pixels: Some(vec![10, 20]), ..Default::default() };
        let bh = FileData { blocks: vec![id_block(b"OB\0\0", "OBCube"), prev, rect],
            sdna_preview_image: 7, ..Default::default() };
        let p = blo_blendhandle_get_preview_for_id(&bh, code(b"OB\0\0"), "Cube").unwrap();
        assert_eq!(p.rect[0].as_deref(), Some(&[10, 20][..]));
        assert_eq!(p.w[1], 0);
    }
}
