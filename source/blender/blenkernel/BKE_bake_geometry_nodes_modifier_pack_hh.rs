//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_bake_geometry_nodes_modifier_pack.hh` (commit 7d892b4e).
//! Packing geometry-nodes bakes into the blend-file and unpacking them.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_bake_geometry_nodes_modifier_pack.hh";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written-partial: packed bake is a name-to-bytes map read/written with std::fs; modifier/bake DNA reduced to path+packed fields";

use std::collections::BTreeMap;
use std::path::Path;
/// Bake directory layout (duplicated minimal form).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BakePath { pub meta_dir: String, pub blobs_dir: String, pub bake_dir: Option<String> }
#[derive(Clone, Debug, Default)]
pub struct ReportList { pub messages: Vec<String> }
#[derive(Clone, Debug, Default)]
pub struct Main { pub filepath: String }
#[derive(Clone, Debug, Default)]
pub struct Object { pub name: String }
/// Packed bake stored in the blend-file: file name to contents.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodesModifierPackedBake { pub files: BTreeMap<String, Vec<u8>> }
#[derive(Clone, Debug, Default)]
pub struct NodesModifierBake {
    pub bake_path: Option<BakePath>,
    pub packed: Option<NodesModifierPackedBake>,
}
#[derive(Clone, Debug, Default)]
pub struct NodesModifierData { pub name: String, pub bakes: Vec<NodesModifierBake> }
/// How to handle existing files when unpacking (upstream `ePF_FileStatus`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PfFileStatus { UseOriginal, WriteLocal, RemovePack, Ask }

fn read_dir_files(dir: &str, into: &mut BTreeMap<String, Vec<u8>>, prefix: &str) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            if let Ok(bytes) = std::fs::read(entry.path()) {
                into.insert(format!("{prefix}/{}", entry.file_name().to_string_lossy()), bytes);
            }
        }
    }
}
/// Read a bake from disk into a packed representation.
pub fn pack_bake_from_disk(bake_path: &BakePath, reports: &mut ReportList) -> Option<NodesModifierPackedBake> {
    let mut packed = NodesModifierPackedBake::default();
    read_dir_files(&bake_path.meta_dir, &mut packed.files, "meta");
    read_dir_files(&bake_path.blobs_dir, &mut packed.files, "blobs");
    if packed.files.is_empty() {
        reports.messages.push(format!("No bake data found in {}", bake_path.meta_dir));
        return None;
    }
    Some(packed)
}
/// Write a packed bake back to disk.
pub fn unpack_bake_to_disk(packed_bake: &NodesModifierPackedBake, bake_path: &BakePath, reports: &mut ReportList) -> bool {
    for (name, bytes) in &packed_bake.files {
        let (dir, file) = match name.split_once('/') {
            Some(("meta", f)) => (&bake_path.meta_dir, f),
            Some(("blobs", f)) => (&bake_path.blobs_dir, f),
            _ => continue,
        };
        if std::fs::create_dir_all(dir).is_err()
            || std::fs::write(Path::new(dir).join(file), bytes).is_err() {
            reports.messages.push(format!("Failed to write bake file {name}"));
            return false;
        }
    }
    true
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackGeometryNodesBakeResult { NoDataFound, PackedAlready, Success }
pub fn pack_geometry_nodes_bake(
    _bmain: &mut Main, reports: &mut ReportList, _object: &Object,
    _nmd: &mut NodesModifierData, bake: &mut NodesModifierBake,
) -> PackGeometryNodesBakeResult {
    if bake.packed.is_some() { return PackGeometryNodesBakeResult::PackedAlready; }
    let Some(path) = &bake.bake_path else { return PackGeometryNodesBakeResult::NoDataFound };
    match pack_bake_from_disk(path, reports) {
        Some(packed) => { bake.packed = Some(packed); PackGeometryNodesBakeResult::Success }
        None => PackGeometryNodesBakeResult::NoDataFound,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnpackGeometryNodesBakeResult { BlendFileNotSaved, NoPackedData, Error, Success }
pub fn unpack_geometry_nodes_bake(
    bmain: &mut Main, reports: &mut ReportList, _object: &Object,
    _nmd: &mut NodesModifierData, bake: &mut NodesModifierBake, how: PfFileStatus,
) -> UnpackGeometryNodesBakeResult {
    if bmain.filepath.is_empty() { return UnpackGeometryNodesBakeResult::BlendFileNotSaved; }
    let Some(packed) = &bake.packed else { return UnpackGeometryNodesBakeResult::NoPackedData };
    let Some(path) = &bake.bake_path else { return UnpackGeometryNodesBakeResult::Error };
    if !unpack_bake_to_disk(packed, path, reports) { return UnpackGeometryNodesBakeResult::Error; }
    if how == PfFileStatus::RemovePack { bake.packed = None; }
    UnpackGeometryNodesBakeResult::Success
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pack_unpack_round_trip() {
        let dir = std::env::temp_dir().join("bke_bake_pack_test");
        let meta = dir.join("meta");
        std::fs::create_dir_all(&meta).unwrap();
        std::fs::write(meta.join("000001_000.meta"), b"meta-bytes").unwrap();
        let path = BakePath { meta_dir: meta.to_string_lossy().into_owned(),
            blobs_dir: dir.join("blobs").to_string_lossy().into_owned(), bake_dir: None };
        let mut reports = ReportList::default();
        let packed = pack_bake_from_disk(&path, &mut reports).unwrap();
        assert_eq!(packed.files.len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(unpack_bake_to_disk(&packed, &path, &mut reports));
        assert_eq!(std::fs::read(meta.join("000001_000.meta")).unwrap(), b"meta-bytes");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
