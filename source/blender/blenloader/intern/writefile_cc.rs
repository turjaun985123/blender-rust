//! Rust port of upstream `source/blender/blenloader/intern/writefile.cc`.
//!
//! Blend-file writing over stand-in DNA: WriteWrap sinks (raw, zstd-framed,
//! memory), buffered `mywrite`, BHead block headers, stable address IDs for
//! undo, ID/global/render-info/thumbnail blocks, library placeholders and
//! the file header. Real struct serialization (BlendWriter/DNA) is the
//! named omission; block framing and addressing are implemented.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/writefile.cc";
pub const ORIGINAL_LINES: u32 = 2458;
pub const STATUS: &str =
    "written-partial: per-ID DNA struct serialization (BlendWriter), zstd compression itself and userdef/keymap item writing omitted; framing, buffering, stable IDs and block writers implemented over stand-ins";

use std::collections::{HashMap, HashSet};
use std::io::Write as _;

// Block codes (BLO_CODE_*), stored as 4-char tags.
pub const BLO_CODE_DATA: &[u8; 4] = b"DATA";
pub const BLO_CODE_GLOB: &[u8; 4] = b"GLOB";
pub const BLO_CODE_REND: &[u8; 4] = b"REND";
pub const BLO_CODE_TEST: &[u8; 4] = b"TEST";
pub const BLO_CODE_ENDB: &[u8; 4] = b"ENDB";
pub const BLO_CODE_DNA1: &[u8; 4] = b"DNA1";
pub const GENERATED_ADDRESS_ID_ON_UNDO_FLAG: u64 = 1 << 63;
/// `BLEN_THUMB_MEMSIZE_FILE(w, h)`: header + RGBA pixels.
pub fn blen_thumb_memsize_file(width: i32, height: i32) -> usize {
    8 + (width.max(0) as usize) * (height.max(0) as usize) * 4
}

// --- WriteWrap sinks ----------------------------------------------------------

/// `WriteWrap` interface.
pub trait WriteWrap {
    fn open(&mut self, filepath: &str) -> bool;
    fn close(&mut self) -> bool;
    fn write(&mut self, buf: &[u8]) -> bool;
    fn bytes_written(&self) -> u64;
}

/// `RawWriteWrap`: direct file (or memory when filepath is empty, tests).
#[derive(Default)]
pub struct RawWriteWrap {
    file: Option<std::fs::File>,
    pub memory: Vec<u8>,
    use_memory: bool,
    written: u64,
}

impl WriteWrap for RawWriteWrap {
    fn open(&mut self, filepath: &str) -> bool {
        self.written = 0;
        if filepath.is_empty() {
            self.use_memory = true;
            self.memory.clear();
            return true;
        }
        match std::fs::File::create(filepath) {
            Ok(file) => {
                self.file = Some(file);
                self.use_memory = false;
                true
            }
            Err(_) => false,
        }
    }
    fn close(&mut self) -> bool {
        if let Some(mut file) = self.file.take() {
            return file.flush().is_ok();
        }
        true
    }
    fn write(&mut self, buf: &[u8]) -> bool {
        let ok = if self.use_memory {
            self.memory.extend_from_slice(buf);
            true
        } else if let Some(file) = &mut self.file {
            file.write_all(buf).is_ok()
        } else {
            false
        };
        if ok {
            self.written += buf.len() as u64;
        }
        ok
    }
    fn bytes_written(&self) -> u64 {
        self.written
    }
}

/// One seekable zstd frame (`ZstdFrame`): uncompressed size + payload.
/// Compression itself is omitted; framing matches the seekable format's
/// bookkeeping (frame table written at close).
#[derive(Debug, Clone)]
pub struct ZstdFrame {
    pub uncompressed_size: u64,
    pub compressed: Vec<u8>,
}

/// `ZstdWriteWrap`: buffers into frames, writes seekable frame table.
#[derive(Default)]
pub struct ZstdWriteWrap {
    pub frames: Vec<ZstdFrame>,
    pending: Vec<u8>,
    pub frame_capacity: usize,
    written: u64,
    is_open: bool,
}

impl ZstdWriteWrap {
    pub fn new() -> Self {
        ZstdWriteWrap { frame_capacity: 256 * 1024, ..Default::default() }
    }
    /// `compress_task_run` stand-in: identity "compression" into a frame.
    fn compress_pending(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let data = std::mem::take(&mut self.pending);
        self.frames.push(ZstdFrame {
            uncompressed_size: data.len() as u64,
            compressed: data,
        });
    }
    /// `write_compressed_frames` + `write_seekable_frames`: serialize frames
    /// and the seek table (frame count, sizes, magic) as the file tail.
    pub fn write_seekable_frames(&self, out: &mut Vec<u8>) {
        for frame in &self.frames {
            out.extend_from_slice(&frame.compressed);
        }
        // Seek table: per-frame (compressed, uncompressed) u32 pairs + footer.
        for frame in &self.frames {
            out.extend_from_slice(&(frame.compressed.len() as u32).to_le_bytes());
            out.extend_from_slice(&(frame.uncompressed_size as u32).to_le_bytes());
        }
        out.extend_from_slice(&(self.frames.len() as u32).to_le_bytes());
        out.extend_from_slice(&[0u8; 5]); // descriptor + reserved
        out.extend_from_slice(&0x8F92_EAB1u32.to_le_bytes()); // seekable magic
    }
    pub fn write_u32_le(out: &mut Vec<u8>, val: u32) {
        out.extend_from_slice(&val.to_le_bytes());
    }
}

impl WriteWrap for ZstdWriteWrap {
    fn open(&mut self, _filepath: &str) -> bool {
        self.frames.clear();
        self.pending.clear();
        self.written = 0;
        self.is_open = true;
        true
    }
    fn close(&mut self) -> bool {
        self.compress_pending();
        self.is_open = false;
        true
    }
    fn write(&mut self, buf: &[u8]) -> bool {
        if !self.is_open {
            return false;
        }
        self.pending.extend_from_slice(buf);
        self.written += buf.len() as u64;
        if self.pending.len() >= self.frame_capacity {
            self.compress_pending();
        }
        true
    }
    fn bytes_written(&self) -> u64 {
        self.written
    }
}

// --- WriteData / mywrite --------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct IdRef {
    pub id_type: i32,
    pub name: String,
    pub library: Option<String>,
    pub session_uuid: u64,
    /// Stand-in address of the ID in memory.
    pub address: u64,
}

pub struct WriteData {
    pub ww: Box<dyn WriteWrap>,
    pub is_undo: bool,
    pub buffer: Vec<u8>,
    pub buffer_capacity: usize,
    pub current_id: Option<IdRef>,
    pub write_error: bool,
    /// address -> stable ID
    pub address_id_map: HashMap<u64, u64>,
    pub used_stable_ids: HashSet<u64>,
    pub next_generated_id: u64,
    /// (type, name, library) already written.
    pub written_ids: HashSet<(i32, String, String)>,
    pub written_addresses: HashSet<u64>,
}

/// `writedata_new`.
pub fn writedata_new(ww: Box<dyn WriteWrap>, is_undo: bool) -> WriteData {
    WriteData {
        ww,
        is_undo,
        buffer: Vec::new(),
        buffer_capacity: 64 * 1024,
        current_id: None,
        write_error: false,
        address_id_map: HashMap::new(),
        used_stable_ids: HashSet::new(),
        next_generated_id: 1,
        written_ids: HashSet::new(),
        written_addresses: HashSet::new(),
    }
}

/// `writedata_do_write`: straight to the sink, error latching.
pub fn writedata_do_write(wd: &mut WriteData, mem: &[u8]) -> bool {
    if wd.write_error {
        return false;
    }
    if !wd.ww.write(mem) {
        wd.write_error = true;
        return false;
    }
    true
}

/// `mywrite_flush`.
pub fn mywrite_flush(wd: &mut WriteData) -> bool {
    if wd.buffer.is_empty() {
        return !wd.write_error;
    }
    let buffer = std::mem::take(&mut wd.buffer);
    writedata_do_write(wd, &buffer)
}

/// `mywrite`: buffered write; large blocks bypass the buffer.
pub fn mywrite(wd: &mut WriteData, data: &[u8]) -> bool {
    if wd.buffer.len() + data.len() > wd.buffer_capacity {
        if !mywrite_flush(wd) {
            return false;
        }
        if data.len() > wd.buffer_capacity {
            return writedata_do_write(wd, data);
        }
    }
    wd.buffer.extend_from_slice(data);
    true
}

/// `mywrite_begin`: open a write session on `ww`.
pub fn mywrite_begin(ww: Box<dyn WriteWrap>, is_undo: bool) -> WriteData {
    writedata_new(ww, is_undo)
}

/// `mywrite_end`: flush + close; false if anything failed.
pub fn mywrite_end(wd: &mut WriteData) -> bool {
    let flushed = mywrite_flush(wd);
    let closed = wd.ww.close();
    flushed && closed && !wd.write_error
}

/// `writedata_free`: drop state (sink closed by mywrite_end beforehand).
pub fn writedata_free(wd: WriteData) -> u64 {
    wd.ww.bytes_written()
}

// --- Stable address IDs -----------------------------------------------------------

/// `get_stable_pointer_hint_for_id`: session UUID is the hint (undo only;
/// regular saves use generated IDs so files stay reproducible).
pub fn get_stable_pointer_hint_for_id(id: &IdRef, is_undo: bool) -> u64 {
    if is_undo {
        id.session_uuid
    } else {
        0
    }
}

/// `stable_id_from_hint`.
pub fn stable_id_from_hint(hint: u64) -> u64 {
    // Mix the hint so sequential UUIDs don't cluster; keep flag bit clear.
    let mut x = hint ^ (hint >> 33);
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x & !GENERATED_ADDRESS_ID_ON_UNDO_FLAG
}

/// `get_next_stable_address_id`: claim the hinted ID or generate one.
pub fn get_next_stable_address_id(wd: &mut WriteData, hint: &mut u64) -> u64 {
    if *hint != 0 {
        let candidate = stable_id_from_hint(*hint);
        if candidate != 0 && !wd.used_stable_ids.contains(&candidate) {
            wd.used_stable_ids.insert(candidate);
            return candidate;
        }
    }
    loop {
        let candidate = wd.next_generated_id | GENERATED_ADDRESS_ID_ON_UNDO_FLAG;
        wd.next_generated_id += 1;
        if wd.used_stable_ids.insert(candidate) {
            *hint = candidate;
            return candidate;
        }
    }
}

/// `get_address_id_int`: stable ID for an address, assigning on first use.
pub fn get_address_id_int(wd: &mut WriteData, address: u64) -> u64 {
    if let Some(id) = wd.address_id_map.get(&address) {
        return *id;
    }
    let mut hint = 0;
    let id = get_next_stable_address_id(wd, &mut hint);
    wd.address_id_map.insert(address, id);
    id
}

/// `get_address_id`: address ID as the pointer value written to file.
pub fn get_address_id(wd: &mut WriteData, address: u64) -> u64 {
    if address == 0 {
        return 0;
    }
    get_address_id_int(wd, address)
}

/// `get_address_id_for_undo`: fresh generated ID for undo-only blocks.
pub fn get_address_id_for_undo(wd: &mut WriteData) -> u64 {
    let mut hint = 0;
    get_next_stable_address_id(wd, &mut hint)
}

// --- Block writing ------------------------------------------------------------------

/// `BHead`: block header (code, length, address ID, SDNA index, count).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BHead {
    pub code: [u8; 4],
    pub len: u32,
    pub address_id: u64,
    pub sdna_index: u32,
    pub count: u32,
}

impl BHead {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(24);
        out.extend_from_slice(&self.code);
        out.extend_from_slice(&self.len.to_le_bytes());
        out.extend_from_slice(&self.address_id.to_le_bytes());
        out.extend_from_slice(&self.sdna_index.to_le_bytes());
        out.extend_from_slice(&self.count.to_le_bytes());
        out
    }
    pub fn decode(bytes: &[u8]) -> Option<BHead> {
        if bytes.len() < 24 {
            return None;
        }
        Some(BHead {
            code: bytes[0..4].try_into().ok()?,
            len: u32::from_le_bytes(bytes[4..8].try_into().ok()?),
            address_id: u64::from_le_bytes(bytes[8..16].try_into().ok()?),
            sdna_index: u32::from_le_bytes(bytes[16..20].try_into().ok()?),
            count: u32::from_le_bytes(bytes[20..24].try_into().ok()?),
        })
    }
}

/// `write_at_address_validate`: an address may be written once per file
/// (DATA blocks excepted by caller); duplicates indicate a writer bug.
pub fn write_at_address_validate(wd: &mut WriteData, _filecode: &[u8; 4], address: u64) -> bool {
    if address == 0 {
        return false;
    }
    wd.written_addresses.insert(address)
}

/// `write_bhead`.
pub fn write_bhead(wd: &mut WriteData, bhead: &BHead) -> bool {
    mywrite(wd, &bhead.encode())
}

/// `writedata` (block form): header + payload.
pub fn writedata_block(
    wd: &mut WriteData,
    filecode: &[u8; 4],
    sdna_index: u32,
    count: u32,
    address: u64,
    payload: &[u8],
) -> bool {
    let address_id = get_address_id(wd, address);
    let bhead = BHead {
        code: *filecode,
        len: payload.len() as u32,
        address_id,
        sdna_index,
        count,
    };
    write_bhead(wd, &bhead) && mywrite(wd, payload)
}

/// `mywrite_id_begin` / `mywrite_id_end`: track current ID for errors and
/// duplicate detection.
pub fn mywrite_id_begin(wd: &mut WriteData, id: &IdRef) {
    wd.current_id = Some(id.clone());
    let mut hint = get_stable_pointer_hint_for_id(id, wd.is_undo);
    if hint != 0 && !wd.address_id_map.contains_key(&id.address) {
        let stable = get_next_stable_address_id(wd, &mut hint);
        wd.address_id_map.insert(id.address, stable);
    }
}
pub fn mywrite_id_end(wd: &mut WriteData, _id: &IdRef) {
    if let Some(current) = wd.current_id.take() {
        wd.written_ids.insert((
            current.id_type,
            current.name,
            current.library.unwrap_or_default(),
        ));
    }
}

/// `write_id`: write one ID block (payload supplied by struct serializer).
pub fn write_id(wd: &mut WriteData, id: &IdRef, payload: &[u8]) -> bool {
    mywrite_id_begin(wd, id);
    let code = id_block_code(id.id_type);
    let ok = writedata_block(wd, &code, 0, 1, id.address, payload);
    mywrite_id_end(wd, id);
    ok
}

/// `write_id_placeholder`: linked IDs not written in full get a placeholder
/// so references resolve on load.
pub fn write_id_placeholder(wd: &mut WriteData, id: &IdRef) -> bool {
    let mut payload = Vec::new();
    payload.extend_from_slice(id.name.as_bytes());
    payload.push(0);
    if let Some(library) = &id.library {
        payload.extend_from_slice(library.as_bytes());
        payload.push(0);
    }
    write_id(wd, id, &payload)
}

/// Two-char ID type -> 4-char block code (e.g. OB -> "OB\0\0" style tags
/// are padded; DATA/GLOB etc. are the special codes above).
pub fn id_block_code(id_type: i32) -> [u8; 4] {
    let hi = ((id_type >> 8) & 0xff) as u8;
    let lo = (id_type & 0xff) as u8;
    [hi, lo, 0, 0]
}

/// `write_library_if_needed` / `write_libraries`: each referenced library is
/// written once.
pub fn write_library_if_needed(
    wd: &mut WriteData,
    library_path: &str,
    written_libraries: &mut HashSet<String>,
) -> bool {
    if !written_libraries.insert(library_path.to_string()) {
        return true;
    }
    writedata_block(wd, b"LIB\0", 0, 1, 0, library_path.as_bytes())
}

pub fn write_libraries(wd: &mut WriteData, libraries: &[String]) -> bool {
    let mut written = HashSet::new();
    libraries
        .iter()
        .all(|lib| write_library_if_needed(wd, lib, &mut written))
}

/// `RenderInfo` block payload.
#[derive(Debug, Clone, Default)]
pub struct RenderInfo {
    pub scene_name: String,
    pub start_frame: i32,
    pub end_frame: i32,
}

/// `write_renderinfo`.
pub fn write_renderinfo(wd: &mut WriteData, info: &RenderInfo) -> bool {
    let mut payload = Vec::new();
    payload.extend_from_slice(&info.start_frame.to_le_bytes());
    payload.extend_from_slice(&info.end_frame.to_le_bytes());
    payload.extend_from_slice(info.scene_name.as_bytes());
    payload.push(0);
    writedata_block(wd, BLO_CODE_REND, 0, 1, 0, &payload)
}

/// `write_global`: FileGlobal block (flags, current scene/screen names).
pub fn write_global(
    wd: &mut WriteData,
    fileflags: i32,
    current_scene: &str,
    current_screen: &str,
) -> bool {
    let mut payload = Vec::new();
    payload.extend_from_slice(&fileflags.to_le_bytes());
    payload.extend_from_slice(current_scene.as_bytes());
    payload.push(0);
    payload.extend_from_slice(current_screen.as_bytes());
    payload.push(0);
    writedata_block(wd, BLO_CODE_GLOB, 0, 1, 0, &payload)
}

/// `write_thumb`: thumbnail in a TEST block (older Blenders skip it).
#[derive(Debug, Clone, Default)]
pub struct BlendThumbnail {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u8>,
}

pub fn write_thumb(wd: &mut WriteData, thumb: &BlendThumbnail) -> bool {
    let mut payload = Vec::with_capacity(blen_thumb_memsize_file(thumb.width, thumb.height));
    payload.extend_from_slice(&thumb.width.to_le_bytes());
    payload.extend_from_slice(&thumb.height.to_le_bytes());
    payload.extend_from_slice(&thumb.pixels);
    writedata_block(wd, BLO_CODE_TEST, 0, 1, 0, &payload)
}

/// `get_blend_file_header`: "BLENDER" + pointer size + endianness + version.
pub fn get_blend_file_header(version: i32, pointer_size: u8, little_endian: bool) -> String {
    let ptr = if pointer_size == 8 { '-' } else { '_' };
    let endian = if little_endian { 'v' } else { 'V' };
    format!("BLENDER{ptr}{endian}{version:03}")
}

/// Write a complete minimal file: header, GLOB, IDs, DNA1, ENDB.
pub fn write_blend_file(
    ww: Box<dyn WriteWrap>,
    version: i32,
    ids: &[(IdRef, Vec<u8>)],
    sdna_payload: &[u8],
) -> bool {
    let mut wd = mywrite_begin(ww, false);
    if !wd.ww.open("") {
        return false;
    }
    let header = get_blend_file_header(version, 8, true);
    let mut ok = mywrite(&mut wd, header.as_bytes());
    ok = ok && write_global(&mut wd, 0, "Scene", "Layout");
    for (id, payload) in ids {
        ok = ok && write_id(&mut wd, id, payload);
    }
    ok = ok && writedata_block(&mut wd, BLO_CODE_DNA1, 0, 1, 0, sdna_payload);
    ok = ok && writedata_block(&mut wd, BLO_CODE_ENDB, 0, 0, 0, &[]);
    ok && mywrite_end(&mut wd)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory_wrap() -> Box<RawWriteWrap> {
        Box::new(RawWriteWrap::default())
    }

    #[test]
    fn header_format() {
        assert_eq!(get_blend_file_header(504, 8, true), "BLENDER-v504");
        assert_eq!(get_blend_file_header(279, 4, false), "BLENDER_V279");
    }

    #[test]
    fn bhead_roundtrip() {
        let bhead = BHead { code: *BLO_CODE_DATA, len: 16, address_id: 42, sdna_index: 3, count: 2 };
        assert_eq!(BHead::decode(&bhead.encode()), Some(bhead));
    }

    #[test]
    fn stable_ids_unique_and_hinted() {
        let mut wd = writedata_new(memory_wrap(), true);
        let a = get_address_id(&mut wd, 0x1000);
        assert_eq!(get_address_id(&mut wd, 0x1000), a); // stable per address
        assert_ne!(get_address_id(&mut wd, 0x2000), a);
        assert_eq!(get_address_id(&mut wd, 0), 0);
        assert!(a & GENERATED_ADDRESS_ID_ON_UNDO_FLAG != 0);
        let id = IdRef { session_uuid: 12345, address: 0x3000, ..Default::default() };
        mywrite_id_begin(&mut wd, &id);
        let hinted = get_address_id(&mut wd, 0x3000);
        assert_eq!(hinted & GENERATED_ADDRESS_ID_ON_UNDO_FLAG, 0);
    }

    #[test]
    fn buffered_write_and_full_file() {
        let ids = vec![(
            IdRef {
                id_type: ((b'O' as i32) << 8) | b'B' as i32,
                name: "Cube".into(),
                address: 0x1000,
                ..Default::default()
            },
            vec![1u8, 2, 3, 4],
        )];
        assert!(write_blend_file(memory_wrap(), 504, &ids, b"SDNA...."));
    }

    #[test]
    fn zstd_frames_seekable_tail() {
        let mut wrap = ZstdWriteWrap::new();
        wrap.frame_capacity = 4;
        assert!(wrap.open(""));
        assert!(wrap.write(b"abcdefghij"));
        assert!(wrap.close());
        assert!(wrap.frames.len() >= 2);
        let mut out = Vec::new();
        wrap.write_seekable_frames(&mut out);
        assert_eq!(&out[out.len() - 4..], &0x8F92_EAB1u32.to_le_bytes());
    }

    #[test]
    fn duplicate_address_validation() {
        let mut wd = writedata_new(memory_wrap(), false);
        assert!(write_at_address_validate(&mut wd, BLO_CODE_DATA, 0x1000));
        assert!(!write_at_address_validate(&mut wd, BLO_CODE_DATA, 0x1000));
        assert!(!write_at_address_validate(&mut wd, BLO_CODE_DATA, 0));
    }
}
