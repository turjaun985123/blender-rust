//! Rust mirror of upstream `blender_undo.cc` (commit 7d892b4e): global
//! (memfile) undo encode/decode.
//!
//! The actual DNA serialisation lives in the `BLO_*` read/write-file code,
//! which is outside this file; here it is injected as reader/writer closures
//! so the undo bookkeeping of this file — flag juggling, filepath restore,
//! memfile future clearing, disk-counter naming — is implemented for real.
//! Omitted: the `UNDO_DISK` compile-time branch is modelled as a runtime
//! option instead of a preprocessor switch (upstream it is hard-coded off).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/blender_undo.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 151;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: BLO blend-file read/write injected as closures";

/// `G.fileflags` bits used here.
pub const G_FILE_NO_UI: i32 = 1 << 0;
pub const G_FILE_RECOVER_WRITE: i32 = 1 << 1;
/// `BLO_READ_SKIP_UNDO_OLD_MAIN`.
pub const BLO_READ_SKIP_UNDO_OLD_MAIN: u32 = 1 << 0;

/// Direction of an undo step (`eUndoStepDir`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UndoStepDir {
    Undo,
    Redo,
}

/// One chunk of an in-memory blend file (`MemFileChunk`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemFileChunk {
    pub data: Vec<u8>,
}

/// `MemFile`: chunked in-memory file with a total byte size.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemFile {
    pub chunks: Vec<MemFileChunk>,
    pub size: usize,
}

impl MemFile {
    pub fn push_chunk(&mut self, data: Vec<u8>) {
        self.size += data.len();
        self.chunks.push(MemFileChunk { data });
    }

    /// `BLO_memfile_clear_future`: forget chunks written after this step was
    /// superseded. Modelled as dropping every chunk past `keep_chunks`.
    pub fn clear_future(&mut self, keep_chunks: usize) {
        if keep_chunks < self.chunks.len() {
            self.chunks.truncate(keep_chunks);
            self.size = self.chunks.iter().map(|c| c.data.len()).sum();
        }
    }

    /// `BLO_memfile_free`.
    pub fn free(&mut self) {
        self.chunks.clear();
        self.size = 0;
    }
}

/// `MemFileUndoData`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemFileUndoData {
    pub memfile: MemFile,
    pub undo_size: usize,
    /// Only used by the disk variant.
    pub filepath: String,
}

/// Global state this file touches (`G.fileflags`, `U.undosteps`, the session
/// temp dir and `Main::is_memfile_undo_written` / `Main::filepath`).
#[derive(Clone, Debug, Default)]
pub struct UndoGlobals {
    pub fileflags: i32,
    pub undosteps: i32,
    pub tempdir_session: String,
    pub main_filepath: String,
    pub is_memfile_undo_written: bool,
    /// Set when a successful decode tags the depsgraph for visible update.
    pub depsgraph_tagged: bool,
    disk_counter: i32,
}

/// Parameters handed to the injected blend-file reader on decode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UndoReadParams {
    pub undo_direction: UndoStepDir,
    pub skip_flags: u32,
    /// `G_FILE_NO_UI` is forced on while decoding.
    pub fileflags: i32,
}

/// `BKE_memfile_undo_decode`.
///
/// `read_memfile` stands in for `BKE_blendfile_read_from_memfile` +
/// `BKE_blendfile_read_setup_undo` (or the disk read when `use_disk`), and
/// returns whether a blend-file data block was produced. The main filepath
/// and file flags are restored afterwards either way, because decoding
/// reallocates `Main`.
pub fn bke_memfile_undo_decode<F>(
    globals: &mut UndoGlobals,
    mfu: &MemFileUndoData,
    undo_direction: UndoStepDir,
    use_old_bmain_data: bool,
    use_disk: bool,
    mut read_memfile: F,
) -> bool
where
    F: FnMut(&MemFileUndoData, &UndoReadParams) -> bool,
{
    let mainstr = globals.main_filepath.clone();
    let fileflags = globals.fileflags;
    globals.fileflags |= G_FILE_NO_UI;

    let mut params = UndoReadParams {
        undo_direction,
        skip_flags: 0,
        fileflags: globals.fileflags,
    };
    if !use_disk && !use_old_bmain_data {
        params.skip_flags |= BLO_READ_SKIP_UNDO_OLD_MAIN;
    }
    let success = read_memfile(mfu, &params);

    // Restore: Main has been re-allocated by the read.
    globals.main_filepath = mainstr;
    globals.fileflags = fileflags;

    if success {
        // Important not to update time here, else non-keyed transforms are
        // lost; just tag for a visible update.
        globals.depsgraph_tagged = true;
    }
    success
}

/// `BKE_memfile_undo_encode`.
///
/// `write_mem` stands in for `BLO_write_file_mem` (given the previous step's
/// memfile for diffing, after its future has been cleared) and `write_disk`
/// for `BLO_write_file`. Both receive the write file flags, which always
/// include `G_FILE_RECOVER_WRITE`.
pub fn bke_memfile_undo_encode<W, D>(
    globals: &mut UndoGlobals,
    mfu_prev: Option<&mut MemFileUndoData>,
    use_disk: bool,
    mut write_mem: W,
    mut write_disk: D,
) -> MemFileUndoData
where
    W: FnMut(Option<&MemFile>, &mut MemFile, i32),
    D: FnMut(&str, i32),
{
    let mut mfu = MemFileUndoData::default();
    // Undo steps are written like a quit/recovery file.
    let fileflags = globals.fileflags | G_FILE_RECOVER_WRITE;

    if use_disk {
        globals.disk_counter += 1;
        if globals.undosteps > 0 {
            globals.disk_counter %= globals.undosteps;
        }
        let numstr = format!("{}.blend", globals.disk_counter);
        let filepath = if globals.tempdir_session.is_empty()
            || globals.tempdir_session.ends_with('/')
        {
            format!("{}{}", globals.tempdir_session, numstr)
        } else {
            format!("{}/{}", globals.tempdir_session, numstr)
        };
        write_disk(&filepath, fileflags);
        mfu.filepath = filepath;
    } else {
        let prevfile = match mfu_prev {
            Some(prev) => {
                // Everything after the previous step is obsolete now.
                let keep = prev.memfile.chunks.len();
                prev.memfile.clear_future(keep);
                Some(&prev.memfile)
            }
            None => None,
        };
        write_mem(prevfile, &mut mfu.memfile, fileflags);
        mfu.undo_size = mfu.memfile.size;
    }

    globals.is_memfile_undo_written = true;
    mfu
}

/// `BKE_memfile_undo_free`.
pub fn bke_memfile_undo_free(mut mfu: MemFileUndoData) {
    mfu.memfile.free();
    drop(mfu);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_roundtrip_flags() {
        let mut globals = UndoGlobals {
            fileflags: 0,
            undosteps: 32,
            main_filepath: "/tmp/scene.blend".into(),
            ..Default::default()
        };
        let mfu = bke_memfile_undo_encode(
            &mut globals,
            None,
            false,
            |prev, memfile, flags| {
                assert!(prev.is_none());
                assert_ne!(flags & G_FILE_RECOVER_WRITE, 0);
                memfile.push_chunk(vec![1, 2, 3]);
            },
            |_, _| panic!("disk writer must not run"),
        );
        assert_eq!(mfu.undo_size, 3);
        assert!(globals.is_memfile_undo_written);

        let ok = bke_memfile_undo_decode(
            &mut globals,
            &mfu,
            UndoStepDir::Undo,
            false,
            false,
            |data, params| {
                assert_eq!(data.memfile.size, 3);
                assert_ne!(params.fileflags & G_FILE_NO_UI, 0);
                assert_ne!(params.skip_flags & BLO_READ_SKIP_UNDO_OLD_MAIN, 0);
                true
            },
        );
        assert!(ok);
        assert_eq!(globals.fileflags, 0);
        assert_eq!(globals.main_filepath, "/tmp/scene.blend");
        assert!(globals.depsgraph_tagged);
        bke_memfile_undo_free(mfu);
    }

    #[test]
    fn disk_counter_wraps_at_undosteps() {
        let mut globals = UndoGlobals {
            undosteps: 2,
            tempdir_session: "/tmp/session".into(),
            ..Default::default()
        };
        let mut paths = Vec::new();
        for _ in 0..3 {
            let mfu = bke_memfile_undo_encode(
                &mut globals,
                None,
                true,
                |_, _, _| panic!("mem writer must not run"),
                |path, _| paths.push(path.to_owned()),
            );
            assert_eq!(mfu.filepath, *paths.last().unwrap());
        }
        assert_eq!(
            paths,
            vec![
                "/tmp/session/1.blend",
                "/tmp/session/0.blend",
                "/tmp/session/1.blend"
            ]
        );
    }
}
