//! Packed files: external file data embedded in a blend file.
//!
//! Core buffer handling (seek/read/duplicate), packing from disk, writing
//! back out with backup/restore on failure, comparison, and the
//! pack/unpack sweeps over images, fonts, sounds, volumes, libraries and
//! geometry-nodes bakes. `Main` and its datablocks are duplicated in
//! minimal form; reports collect into a list instead of the report system.

use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/packedFile.cc";
pub const ORIGINAL_LINES: u32 = 977;
pub const STATUS: &str = "written-partial: blend write/read as explicit byte serialization \
    (no DNA/BLO shared-pointer machinery); image tile-token and sound/volume reload hooks \
    represented as flags; essentials-library path check by substring; geometry-nodes bake \
    pack/unpack toggles packed state only (no bake file format)";

// Values verified against BKE_packedFile.hh.
pub const PF_CMP_EQUAL: i32 = 0;
pub const PF_CMP_DIFFERS: i32 = 1;
pub const PF_CMP_NOFILE: i32 = 2;
pub const PF_WRITE_ORIGINAL: i32 = 3;
pub const PF_WRITE_LOCAL: i32 = 4;
pub const PF_USE_LOCAL: i32 = 5;
pub const PF_USE_ORIGINAL: i32 = 6;
pub const PF_KEEP: i32 = 7;
pub const PF_REMOVE: i32 = 8;
pub const PF_ASK: i32 = 10;
/// Largest packable file (2 GiB - 1).
pub const PACKED_FILE_MAX_SIZE: i64 = i32::MAX as i64;

pub const RET_OK: i32 = 0;
pub const RET_ERROR: i32 = 1;

// Image source values verified against DNA_image_types.h.
pub const IMA_SRC_FILE: i32 = 1;
pub const IMA_SRC_SEQUENCE: i32 = 2;
pub const IMA_SRC_MOVIE: i32 = 3;
pub const IMA_SRC_TILED: i32 = 6;

/// Datablock kinds that can carry a packed file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdKind {
    Image,
    VFont,
    Sound,
    Volume,
    Library,
    Other,
}

impl IdKind {
    fn unpack_dir(self) -> Option<&'static str> {
        match self {
            IdKind::VFont => Some("fonts"),
            IdKind::Sound => Some("sounds"),
            IdKind::Image => Some("textures"),
            IdKind::Volume => Some("volumes"),
            _ => None,
        }
    }
}

/// Collected user-facing messages.
#[derive(Debug, Default)]
pub struct ReportList {
    pub messages: Vec<(i32, String)>, // (level, text); 1=info 2=warning 3=error
}
impl ReportList {
    pub fn info(&mut self, msg: String) {
        self.messages.push((1, msg));
    }
    pub fn warning(&mut self, msg: String) {
        self.messages.push((2, msg));
    }
    pub fn error(&mut self, msg: String) {
        self.messages.push((3, msg));
    }
}

/// Embedded file bytes with a read cursor. Data is shared on duplicate,
/// mirroring the upstream implicit-sharing reference count.
#[derive(Clone, Debug)]
pub struct PackedFile {
    data: Arc<Vec<u8>>,
    pub seek: usize,
}

impl PackedFile {
    pub fn from_memory(data: Vec<u8>) -> Self {
        Self {
            data: Arc::new(data),
            seek: 0,
        }
    }
    pub fn size(&self) -> usize {
        self.data.len()
    }
    pub fn data(&self) -> &[u8] {
        &self.data
    }
    /// Shared duplicate: same bytes, independent cursor (copied).
    pub fn duplicate(&self) -> Self {
        Self {
            data: Arc::clone(&self.data),
            seek: self.seek,
        }
    }
    /// Seek with clamping; returns the previous position.
    /// `whence`: 0 = set, 1 = current, 2 = end (SEEK_* values).
    pub fn seek_to(&mut self, offset: i64, whence: i32) -> i64 {
        let old = self.seek as i64;
        let target = match whence {
            1 => old + offset,
            2 => self.size() as i64 + offset,
            0 => offset,
            _ => return -1,
        };
        self.seek = target.clamp(0, self.size() as i64) as usize;
        old
    }
    pub fn rewind(&mut self) {
        self.seek_to(0, 0);
    }
    /// Read up to `buf.len()` bytes; returns bytes read.
    pub fn read(&mut self, buf: &mut [u8]) -> usize {
        let available = self.size().saturating_sub(self.seek);
        let count = buf.len().min(available);
        buf[..count].copy_from_slice(&self.data[self.seek..self.seek + count]);
        self.seek += count;
        count
    }
}

/// Resolve a possibly blend-relative (`//...`) path against a base file.
pub fn path_abs(filepath: &str, basepath: &str) -> PathBuf {
    if let Some(rest) = filepath.strip_prefix("//") {
        let base_dir = Path::new(basepath).parent().unwrap_or(Path::new(""));
        base_dir.join(rest)
    } else if Path::new(filepath).is_absolute() {
        PathBuf::from(filepath)
    } else if basepath.is_empty() {
        PathBuf::from(filepath)
    } else {
        // Upstream only absolutises `//` paths; plain relatives stay as-is
        // relative to the working directory.
        PathBuf::from(filepath)
    }
}

pub fn path_is_rel(filepath: &str) -> bool {
    filepath.starts_with("//") || !Path::new(filepath).is_absolute()
}

/// Pack a file from disk. Empty path packs nothing.
pub fn packedfile_new(
    reports: &mut ReportList,
    filepath_rel: &str,
    basepath: &str,
) -> Option<PackedFile> {
    if filepath_rel.is_empty() {
        return None;
    }
    let filepath = path_abs(filepath_rel, basepath);
    let metadata = match std::fs::metadata(&filepath) {
        Ok(m) => m,
        Err(_) => {
            reports.error(format!(
                "Unable to pack file, source path '{}' not found",
                filepath.display()
            ));
            return None;
        }
    };
    if metadata.len() as i64 > PACKED_FILE_MAX_SIZE {
        reports.error(format!(
            "Unable to pack files over 2gb, source path '{}'",
            filepath.display()
        ));
        return None;
    }
    match std::fs::read(&filepath) {
        Ok(data) => Some(PackedFile::from_memory(data)),
        Err(_) => {
            reports.error(format!(
                "Unable to pack file, source path '{}' not found",
                filepath.display()
            ));
            None
        }
    }
}

/// Write packed data to disk, keeping a numbered backup of any existing
/// file and restoring it if the write fails.
pub fn packedfile_write_to_file(
    reports: &mut ReportList,
    ref_file_name: &str,
    filepath_rel: &str,
    pf: &PackedFile,
) -> i32 {
    let filepath = path_abs(filepath_rel, ref_file_name);
    let mut backup: Option<PathBuf> = None;
    if filepath.exists() {
        for number in 1..=999 {
            let candidate = PathBuf::from(format!("{}.{number:03}_", filepath.display()));
            if !candidate.exists() {
                if std::fs::copy(&filepath, &candidate).is_ok() {
                    backup = Some(candidate);
                }
                break;
            }
        }
    }
    if let Some(parent) = filepath.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    let mut ret = RET_OK;
    match std::fs::write(&filepath, pf.data()) {
        Ok(()) => reports.info(format!("Saved packed file to: {}", filepath.display())),
        Err(_) => {
            reports.error(format!("Error creating file '{}'", filepath.display()));
            ret = RET_ERROR;
        }
    }
    if let Some(backup) = backup {
        if ret == RET_ERROR {
            if std::fs::rename(&backup, &filepath).is_err() {
                reports.error(format!(
                    "Error restoring temp file (check files '{}' '{}')",
                    backup.display(),
                    filepath.display()
                ));
            }
        } else if std::fs::remove_file(&backup).is_err() {
            reports.error(format!(
                "Error deleting '{}' (ignored)",
                backup.display()
            ));
        }
    }
    ret
}

/// Compare packed data with the file on disk.
pub fn packedfile_compare_to_file(ref_file_name: &str, filepath_rel: &str, pf: &PackedFile) -> i32 {
    let filepath = path_abs(filepath_rel, ref_file_name);
    match std::fs::read(&filepath) {
        Err(_) => PF_CMP_NOFILE,
        Ok(on_disk) => {
            if on_disk.len() != pf.size() || on_disk.as_slice() != pf.data() {
                PF_CMP_DIFFERS
            } else {
                PF_CMP_EQUAL
            }
        }
    }
}

/// Unpack according to `how`; returns the path now in effect, if any.
pub fn packedfile_unpack_to_file(
    reports: &mut ReportList,
    ref_file_name: &str,
    abs_name: &str,
    local_name: &str,
    pf: Option<&PackedFile>,
    how: i32,
) -> Option<String> {
    let pf = pf?;
    match how {
        PF_KEEP => None,
        PF_REMOVE => Some(abs_name.to_string()),
        PF_USE_LOCAL => {
            if path_abs(local_name, ref_file_name).exists() {
                Some(local_name.to_string())
            } else if packedfile_write_to_file(reports, ref_file_name, local_name, pf) == RET_OK {
                Some(local_name.to_string())
            } else {
                None
            }
        }
        PF_WRITE_LOCAL => {
            (packedfile_write_to_file(reports, ref_file_name, local_name, pf) == RET_OK)
                .then(|| local_name.to_string())
        }
        PF_USE_ORIGINAL => {
            if path_abs(abs_name, ref_file_name).exists() {
                reports.info(format!("Use existing file (instead of packed): {abs_name}"));
                Some(abs_name.to_string())
            } else if packedfile_write_to_file(reports, ref_file_name, abs_name, pf) == RET_OK {
                Some(abs_name.to_string())
            } else {
                None
            }
        }
        PF_WRITE_ORIGINAL => {
            (packedfile_write_to_file(reports, ref_file_name, abs_name, pf) == RET_OK)
                .then(|| abs_name.to_string())
        }
        _ => None,
    }
}

/// Guess an image extension from magic bytes (subset of imbuf type tests).
fn image_extension_from_memory(data: &[u8]) -> Option<&'static str> {
    if data.starts_with(b"\x89PNG") {
        Some(".png")
    } else if data.starts_with(b"\xff\xd8") {
        Some(".jpg")
    } else if data.starts_with(b"GIF8") {
        Some(".gif")
    } else if data.starts_with(b"BM") {
        Some(".bmp")
    } else if data.starts_with(b"II*\0") || data.starts_with(b"MM\0*") {
        Some(".tif")
    } else if data.len() >= 12 && &data[4..8] == b"ftyp" {
        Some(".jp2")
    } else if data.starts_with(b"#?RADIANCE") || data.starts_with(b"#?RGBE") {
        Some(".hdr")
    } else if data.starts_with(&[0x76, 0x2f, 0x31, 0x01]) {
        Some(".exr")
    } else {
        None
    }
}

fn make_safe_filename(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Generate (absolute, relative) unpack paths for a datablock.
/// `image_info` carries (is_tiled, tile_number, packed data) for images
/// whose filename must be synthesised from the datablock name.
pub fn unpack_generate_paths(
    filepath: &str,
    kind: IdKind,
    id_name: &str,
    image_info: Option<(bool, i32, &[u8])>,
) -> (String, String) {
    let path = Path::new(filepath);
    let mut filename = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut dirname = path
        .parent()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    if filename.is_empty() {
        filename = id_name.to_string();
        if kind == IdKind::Image {
            if let Some((is_tiled, tile_number, data)) = image_info {
                if is_tiled {
                    filename.push_str(&format!(".{tile_number}"));
                }
                if let Some(ext) = image_extension_from_memory(data) {
                    if !filename.to_lowercase().ends_with(ext) {
                        filename.push_str(ext);
                    }
                }
            }
        }
        filename = make_safe_filename(&filename);
    }
    if dirname.is_empty() {
        dirname = "//".to_string();
    }
    let relpath = match kind.unpack_dir() {
        Some(dir) => format!("//{dir}/{filename}"),
        None => String::new(),
    };
    let abspath = if dirname.ends_with('/') {
        format!("{dirname}{filename}")
    } else {
        format!("{dirname}/{filename}")
    };
    (abspath, relpath)
}

// --- Minimal Main / datablock duplicates ---

#[derive(Debug, Default)]
pub struct ImagePackedFile {
    pub filepath: String,
    pub tile_number: i32,
    pub packedfile: Option<PackedFile>,
}

#[derive(Debug, Default)]
pub struct Image {
    pub name: String,
    pub linked: bool,
    pub editable: bool,
    pub source: i32,
    pub filepath: String,
    pub packedfiles: Vec<ImagePackedFile>,
    pub view_filepaths: Vec<String>,
    pub reload_signalled: bool,
}
impl Image {
    pub fn has_packedfile(&self) -> bool {
        self.packedfiles.iter().any(|p| p.packedfile.is_some())
    }
}

#[derive(Debug, Default)]
pub struct FileDatablock {
    pub name: String,
    pub linked: bool,
    pub editable: bool,
    pub filepath: String,
    pub packedfile: Option<PackedFile>,
    pub builtin: bool,
    /// Set when a reload/unload hook would have fired.
    pub reload_requested: bool,
}

#[derive(Debug, Default)]
pub struct Library {
    pub filepath: String,
    pub filepath_abs: String,
    pub packedfile: Option<PackedFile>,
}

#[derive(Debug, Default)]
pub struct NodesBake {
    pub packed: bool,
}

#[derive(Debug, Default)]
pub struct ObjectBakes {
    pub linked: bool,
    pub bakes: Vec<NodesBake>,
}

#[derive(Debug, Default)]
pub struct Main {
    pub blendfile_path: String,
    pub images: Vec<Image>,
    pub fonts: Vec<FileDatablock>,
    pub sounds: Vec<FileDatablock>,
    pub volumes: Vec<FileDatablock>,
    pub libraries: Vec<Library>,
    pub objects: Vec<ObjectBakes>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PackedFileCount {
    pub individual_files: usize,
    pub bakes: usize,
}

pub fn packedfile_count_all(bmain: &Main) -> PackedFileCount {
    let mut count = PackedFileCount::default();
    count.individual_files += bmain
        .images
        .iter()
        .filter(|i| i.has_packedfile() && !i.linked)
        .count();
    for list in [&bmain.fonts, &bmain.sounds, &bmain.volumes] {
        count.individual_files += list
            .iter()
            .filter(|d| d.packedfile.is_some() && !d.linked)
            .count();
    }
    for object in &bmain.objects {
        if object.linked {
            continue;
        }
        count.bakes += object.bakes.iter().filter(|b| b.packed).count();
    }
    count
}

/// Pack every packable datablock in `bmain`.
pub fn packedfile_pack_all(bmain: &mut Main, reports: &mut ReportList, verbose: bool) {
    let mut tot = 0usize;
    let blend_path = bmain.blendfile_path.clone();
    for image in &mut bmain.images {
        if !image.has_packedfile() && image.editable {
            if image.source == IMA_SRC_FILE || image.source == IMA_SRC_TILED {
                if let Some(pf) = packedfile_new(reports, &image.filepath.clone(), &blend_path) {
                    image.packedfiles.push(ImagePackedFile {
                        filepath: image.filepath.clone(),
                        tile_number: 1001,
                        packedfile: Some(pf),
                    });
                }
                tot += 1;
            } else if (image.source == IMA_SRC_MOVIE || image.source == IMA_SRC_SEQUENCE)
                && verbose
            {
                reports.warning(format!(
                    "Image '{}' skipped, packing movies or image sequences not supported",
                    image.name
                ));
            }
        }
    }
    for font in &mut bmain.fonts {
        if font.packedfile.is_none() && font.editable && !font.builtin {
            font.packedfile = packedfile_new(reports, &font.filepath.clone(), &blend_path);
            tot += 1;
        }
    }
    for list in [&mut bmain.sounds, &mut bmain.volumes] {
        for datablock in list.iter_mut() {
            if datablock.packedfile.is_none() && datablock.editable {
                datablock.packedfile =
                    packedfile_new(reports, &datablock.filepath.clone(), &blend_path);
                tot += 1;
            }
        }
    }
    for object in &mut bmain.objects {
        if object.linked {
            continue;
        }
        for bake in &mut object.bakes {
            bake.packed = true;
        }
    }
    if tot > 0 {
        reports.info(format!("Packed {tot} file(s)"));
    } else if verbose {
        reports.info("No new files have been packed".into());
    }
}

fn unpack_datablock(
    bmain_path: &str,
    reports: &mut ReportList,
    kind: IdKind,
    datablock: &mut FileDatablock,
    how: i32,
) -> i32 {
    let (absname, localname) =
        unpack_generate_paths(&datablock.filepath, kind, &datablock.name, None);
    let new_path = packedfile_unpack_to_file(
        reports,
        bmain_path,
        &absname,
        &localname,
        datablock.packedfile.as_ref(),
        how,
    );
    match new_path {
        Some(path) => {
            datablock.filepath = path;
            datablock.packedfile = None;
            datablock.reload_requested = true;
            RET_OK
        }
        None => RET_ERROR,
    }
}

pub fn packedfile_unpack_image(
    bmain_path: &str,
    reports: &mut ReportList,
    image: &mut Image,
    how: i32,
) -> i32 {
    let mut ret = RET_ERROR;
    while let Some(mut imapf) = image.packedfiles.pop() {
        let image_info = imapf
            .packedfile
            .as_ref()
            .map(|pf| (image.source == IMA_SRC_TILED, imapf.tile_number, pf.data()));
        let (absname, localname) =
            unpack_generate_paths(&imapf.filepath, IdKind::Image, &image.name, image_info);
        let new_path = packedfile_unpack_to_file(
            reports,
            bmain_path,
            &absname,
            &localname,
            imapf.packedfile.as_ref(),
            how,
        );
        match new_path {
            Some(path) => {
                if ret != RET_ERROR || image.packedfiles.is_empty() {
                    ret = RET_OK;
                }
                imapf.packedfile = None;
                for view in &mut image.view_filepaths {
                    if *view == imapf.filepath {
                        *view = path.clone();
                    }
                }
                if how != PF_REMOVE {
                    image.filepath = path;
                }
            }
            None => ret = RET_ERROR,
        }
    }
    if ret == RET_OK {
        image.reload_signalled = true;
    }
    ret
}

pub fn packedfile_unpack_all_libraries(bmain: &mut Main, reports: &mut ReportList) -> i32 {
    let mut ret = RET_ERROR;
    let blend_path = bmain.blendfile_path.clone();
    for library in &mut bmain.libraries {
        if library.packedfile.is_some() && !library.filepath.is_empty() {
            let abs = library.filepath_abs.clone();
            let newname = packedfile_unpack_to_file(
                reports,
                &blend_path,
                &abs,
                &abs,
                library.packedfile.as_ref(),
                PF_WRITE_ORIGINAL,
            );
            if newname.is_some() {
                ret = RET_OK;
                library.packedfile = None;
            }
        }
    }
    ret
}

/// Pack libraries; refuses (packing none) if any non-essentials library
/// has an absolute path.
pub fn packedfile_pack_all_libraries(
    bmain: &mut Main,
    reports: &mut ReportList,
    essentials_dir: &str,
) {
    for library in &bmain.libraries {
        if !essentials_dir.is_empty() && library.filepath.contains(essentials_dir) {
            continue;
        }
        if !path_is_rel(&library.filepath) {
            reports.error(format!("Cannot pack absolute file: '{}'", library.filepath));
            return;
        }
    }
    let blend_path = bmain.blendfile_path.clone();
    for library in &mut bmain.libraries {
        if !essentials_dir.is_empty() && library.filepath.contains(essentials_dir) {
            continue;
        }
        if library.packedfile.is_none() {
            library.packedfile = packedfile_new(reports, &library.filepath.clone(), &blend_path);
        }
    }
}

pub fn packedfile_unpack_all(bmain: &mut Main, reports: &mut ReportList, how: i32) {
    let blend_path = bmain.blendfile_path.clone();
    for image in &mut bmain.images {
        if image.has_packedfile() && !image.linked {
            packedfile_unpack_image(&blend_path, reports, image, how);
        }
    }
    for (kind, list) in [
        (IdKind::VFont, &mut bmain.fonts),
        (IdKind::Sound, &mut bmain.sounds),
        (IdKind::Volume, &mut bmain.volumes),
    ] {
        for datablock in list.iter_mut() {
            if datablock.packedfile.is_some() && !datablock.linked {
                unpack_datablock(&blend_path, reports, kind, datablock, how);
            }
        }
    }
    for object in &mut bmain.objects {
        if object.linked {
            continue;
        }
        for bake in &mut object.bakes {
            bake.packed = false;
        }
    }
}

/// Whether a datablock of `kind` carries packed data (image/font/sound/
/// volume/library), given the relevant presence flags.
pub fn packedfile_id_check(kind: IdKind, has_packed: bool) -> bool {
    match kind {
        IdKind::Image | IdKind::VFont | IdKind::Sound | IdKind::Volume | IdKind::Library => {
            has_packed
        }
        IdKind::Other => false,
    }
}

/// Serialise a packed file for blend storage: size + cursor + bytes.
/// (Stand-in for the BLO shared-data write; see STATUS.)
pub fn packedfile_blend_write(pf: Option<&PackedFile>, out: &mut Vec<u8>) {
    match pf {
        None => out.extend_from_slice(&(-1i64).to_le_bytes()),
        Some(pf) => {
            out.extend_from_slice(&(pf.size() as i64).to_le_bytes());
            out.extend_from_slice(&(pf.seek as i64).to_le_bytes());
            out.extend_from_slice(pf.data());
        }
    }
}

/// Read back [`packedfile_blend_write`] output; `None` for absent/corrupt.
pub fn packedfile_blend_read(input: &[u8]) -> Option<PackedFile> {
    let size = i64::from_le_bytes(input.get(..8)?.try_into().ok()?);
    if size < 0 {
        return None;
    }
    let seek = i64::from_le_bytes(input.get(8..16)?.try_into().ok()?);
    let data = input.get(16..16 + size as usize)?.to_vec();
    let mut pf = PackedFile::from_memory(data);
    pf.seek = (seek.max(0) as usize).min(pf.size());
    Some(pf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seek_and_read_clamp() {
        let mut pf = PackedFile::from_memory(b"abcdef".to_vec());
        assert_eq!(pf.seek_to(2, 0), 0);
        let mut buf = [0u8; 3];
        assert_eq!(pf.read(&mut buf), 3);
        assert_eq!(&buf, b"cde");
        assert_eq!(pf.seek_to(100, 0), 5);
        assert_eq!(pf.seek, 6);
        pf.rewind();
        assert_eq!(pf.seek_to(-1, 2), 0);
        assert_eq!(pf.seek, 5);
        assert_eq!(pf.seek_to(0, 99), -1);
    }

    #[test]
    fn duplicate_shares_data() {
        let pf = PackedFile::from_memory(vec![1, 2, 3]);
        let dup = pf.duplicate();
        assert_eq!(dup.data(), pf.data());
        assert!(Arc::ptr_eq(&pf.data, &dup.data));
    }

    #[test]
    fn write_compare_unpack_round_trip() {
        let dir = std::env::temp_dir().join("bk34_packedfile_test");
        let _ = std::fs::create_dir_all(&dir);
        let target = dir.join("out.bin");
        let _ = std::fs::remove_file(&target);
        let pf = PackedFile::from_memory(b"hello".to_vec());
        let mut reports = ReportList::default();
        assert_eq!(
            packedfile_compare_to_file("", target.to_str().unwrap(), &pf),
            PF_CMP_NOFILE
        );
        assert_eq!(
            packedfile_write_to_file(&mut reports, "", target.to_str().unwrap(), &pf),
            RET_OK
        );
        assert_eq!(
            packedfile_compare_to_file("", target.to_str().unwrap(), &pf),
            PF_CMP_EQUAL
        );
        // PF_KEEP yields no path; PF_REMOVE yields the original path.
        assert!(packedfile_unpack_to_file(&mut reports, "", "a", "b", Some(&pf), PF_KEEP).is_none());
        assert_eq!(
            packedfile_unpack_to_file(&mut reports, "", "a", "b", Some(&pf), PF_REMOVE),
            Some("a".to_string())
        );
        let _ = std::fs::remove_file(&target);
    }

    #[test]
    fn generate_paths_synthesises_image_name() {
        let (abs, rel) = unpack_generate_paths(
            "",
            IdKind::Image,
            "My Tex",
            Some((true, 1002, b"\x89PNG....")),
        );
        assert_eq!(rel, "//textures/My_Tex.1002.png");
        assert!(abs.ends_with("My_Tex.1002.png"));
        let (_, rel) = unpack_generate_paths("//a/b/font.ttf", IdKind::VFont, "F", None);
        assert_eq!(rel, "//fonts/font.ttf");
    }

    #[test]
    fn count_pack_unpack_all() {
        let mut bmain = Main {
            blendfile_path: "/tmp/scene.blend".into(),
            ..Default::default()
        };
        bmain.fonts.push(FileDatablock {
            name: "Font".into(),
            editable: true,
            filepath: "//missing.ttf".into(),
            packedfile: Some(PackedFile::from_memory(vec![9])),
            ..Default::default()
        });
        bmain.objects.push(ObjectBakes {
            linked: false,
            bakes: vec![NodesBake { packed: true }],
        });
        let count = packedfile_count_all(&bmain);
        assert_eq!(count.individual_files, 1);
        assert_eq!(count.bakes, 1);
        let mut reports = ReportList::default();
        packedfile_unpack_all(&mut bmain, &mut reports, PF_REMOVE);
        assert!(bmain.fonts[0].packedfile.is_none());
        assert!(!bmain.objects[0].bakes[0].packed);
    }

    #[test]
    fn blend_serialisation_round_trip() {
        let mut pf = PackedFile::from_memory(b"xyz".to_vec());
        pf.seek_to(1, 0);
        let mut bytes = Vec::new();
        packedfile_blend_write(Some(&pf), &mut bytes);
        let back = packedfile_blend_read(&bytes).expect("read back");
        assert_eq!(back.data(), b"xyz");
        assert_eq!(back.seek, 1);
        let mut none_bytes = Vec::new();
        packedfile_blend_write(None, &mut none_bytes);
        assert!(packedfile_blend_read(&none_bytes).is_none());
    }
}
