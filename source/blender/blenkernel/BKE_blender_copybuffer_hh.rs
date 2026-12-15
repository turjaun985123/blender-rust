//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_blender_copybuffer.hh` (commit 7d892b4e).
//! Copy/paste buffer between Blender instances (via a temp blend-file).
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_blender_copybuffer.hh";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: copy buffer is an in-memory Main stand-in keyed by library name; blend-file IO and ID remapping are outside this header";

use std::cell::RefCell;
use std::collections::HashMap;
/// Main data-base stand-in: named data-blocks with type codes.
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub filepath: String,
    /// (two-char type code, name) per data-block.
    pub ids: Vec<([u8; 2], String)>,
}
#[derive(Clone, Debug, Default)]
pub struct ReportList { pub messages: Vec<String> }
#[derive(Clone, Debug, Default)]
pub struct BContext { pub main: Main }
thread_local! {
    static BUFFERS: RefCell<HashMap<String, Main>> = RefCell::new(HashMap::new());
}
/// Store a copy buffer under `libname` (the writing side upstream is
/// blend-file writing; exposed here so read/paste have data).
pub fn bke_copybuffer_write(libname: &str, main: &Main) {
    BUFFERS.with(|b| { b.borrow_mut().insert(libname.to_owned(), main.clone()); });
}
fn type_allowed(code: [u8; 2], id_types_mask: u64) -> bool {
    if id_types_mask == 0 { return true; }
    // Mask bit per type code, hashed into 64 bits (upstream uses an
    // explicit per-type bit table).
    let bit = ((code[0] as u64) << 8 | code[1] as u64) % 64;
    id_types_mask & (1u64 << bit) != 0
}
/// Read the copy buffer at `libname` into a new Main, keeping only
/// data-blocks whose type is in `id_types_mask` (0 = all).
pub fn bke_copybuffer_read(
    _reference_bmain: &Main, libname: &str, reports: &mut ReportList, id_types_mask: u64,
) -> Option<Main> {
    BUFFERS.with(|b| {
        let buffers = b.borrow();
        match buffers.get(libname) {
            Some(main) => Some(Main {
                filepath: main.filepath.clone(),
                ids: main.ids.iter().filter(|(code, _)| type_allowed(*code, id_types_mask)).cloned().collect(),
            }),
            None => {
                reports.messages.push(format!("Copy buffer not found: {libname}"));
                None
            }
        }
    })
}
/// Paste the copy buffer into the context's Main. Returns the number
/// of pasted data-blocks, or -1 on failure. `flag` mirrors upstream
/// paste options (e.g. keep selections); unused in this reduction.
pub fn bke_copybuffer_paste(
    context: &mut BContext, libname: &str, _flag: i32, reports: &mut ReportList, id_types_mask: u64,
) -> i32 {
    let reference = context.main.clone();
    match bke_copybuffer_read(&reference, libname, reports, id_types_mask) {
        Some(main) => {
            let count = main.ids.len() as i32;
            context.main.ids.extend(main.ids);
            count
        }
        None => -1,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn read_and_paste() {
        let main = Main { filepath: "copybuffer.blend".into(),
            ids: vec![(*b"OB", "Cube".into()), (*b"ME", "CubeMesh".into())] };
        bke_copybuffer_write("test-buffer", &main);
        let mut reports = ReportList::default();
        let read = bke_copybuffer_read(&Main::default(), "test-buffer", &mut reports, 0).unwrap();
        assert_eq!(read.ids.len(), 2);
        let mut ctx = BContext::default();
        assert_eq!(bke_copybuffer_paste(&mut ctx, "test-buffer", 0, &mut reports, 0), 2);
        assert_eq!(bke_copybuffer_paste(&mut ctx, "missing", 0, &mut reports, 0), -1);
    }
}
