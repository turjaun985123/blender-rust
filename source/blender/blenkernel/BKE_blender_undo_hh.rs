//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_blender_undo.hh` (commit 7d892b4e).
//! Memfile (in-memory blend-file) undo encode/decode interface.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_blender_undo.hh";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written-partial: memfile payload is opaque bytes with a step name; actual blend-file serialization is BKE_blendfile/BKE_undo_system territory";

pub const BKE_UNDO_STR_MAX: usize = 64;

/// Undo step direction (duplicated from BKE_undo_system.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UndoStepDir { Undo, Redo }

/// Main data-base stand-in (only identity matters here).
#[derive(Clone, Debug, Default)]
pub struct Main { pub filepath: String, pub revision: u64 }

/// Context stand-in.
#[derive(Clone, Debug, Default)]
pub struct BContext { pub main: Option<Main> }

/// Encoded memfile undo data: serialized blend bytes plus step label.
#[derive(Clone, Debug, Default)]
pub struct MemFileUndoData {
    pub name: String, // upstream char[BKE_UNDO_STR_MAX]
    pub data: Vec<u8>,
    pub revision: u64,
}

/// Encode `bmain` into memfile undo data, reusing unchanged chunks of
/// `mfu_prev` upstream (here: previous data is accepted and ignored).
pub fn bke_memfile_undo_encode(bmain: &Main, _mfu_prev: Option<&MemFileUndoData>) -> MemFileUndoData {
    let mut name = bmain.filepath.clone();
    name.truncate(BKE_UNDO_STR_MAX - 1);
    MemFileUndoData { name, data: bmain.filepath.clone().into_bytes(), revision: bmain.revision }
}

/// Decode memfile undo data back into the context. Returns success.
pub fn bke_memfile_undo_decode(
    mfu: &MemFileUndoData,
    _undo_direction: UndoStepDir,
    _use_old_bmain_data: bool,
    context: &mut BContext,
) -> bool {
    if mfu.data.is_empty() && mfu.revision == 0 && mfu.name.is_empty() { return false; }
    context.main = Some(Main {
        filepath: String::from_utf8_lossy(&mfu.data).into_owned(),
        revision: mfu.revision,
    });
    true
}

pub fn bke_memfile_undo_free(_mfu: MemFileUndoData) {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let bmain = Main { filepath: "/tmp/a.blend".into(), revision: 7 };
        let mfu = bke_memfile_undo_encode(&bmain, None);
        let mut ctx = BContext::default();
        assert!(bke_memfile_undo_decode(&mfu, UndoStepDir::Undo, false, &mut ctx));
        assert_eq!(ctx.main.unwrap().revision, 7);
        bke_memfile_undo_free(mfu);
    }
}
