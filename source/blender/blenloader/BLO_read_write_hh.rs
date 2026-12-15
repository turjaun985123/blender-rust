//! Per-datablock blend read/write API used by ID-type `blend_read` /
//! `blend_write` callbacks. Stand-in DNA: structs are byte blocks keyed
//! by old address; the writer records blocks, the reader resolves old
//! addresses to new block indices with upstream's user-count rules.
use std::collections::HashMap;
pub const ORIGINAL_PATH: &str = "source/blender/blenloader/BLO_read_write.hh";
pub const ORIGINAL_LINES: u32 = 809;
pub const STATUS: &str = "written-partial: SDNA struct layout/endianness conversion, implicit-sharing payloads, and globmap internals are stand-ins (byte blocks + address map)";

pub const BLO_CODE_DATA: i32 = i32::from_le_bytes(*b"DATA");
pub const ID_TAG_KEEP_ON_UNDO: i32 = 1 << 0;

/// One recorded block: file code, DNA struct id (-1 = raw), payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenBlock {
    pub filecode: i32,
    pub struct_id: i32,
    pub address: u64,
    pub data: Vec<u8>,
}

/// Mutable shallow copy handed to a struct-writer callback.
#[derive(Debug)]
pub struct BlendStructWriterVoid<'a> {
    pub struct_nr: i32,
    pub data: &'a mut [u8],
    pub generated_ptr_offsets: Vec<i64>,
}
impl BlendStructWriterVoid<'_> {
    pub fn generated_ptr(&mut self, offset: i64) {
        self.generated_ptr_offsets.push(offset);
    }
    /// Zero a pointer-sized field (runtime pointers are cleared on write).
    pub fn clear_ptr(&mut self, offset: usize) {
        if let Some(s) = self.data.get_mut(offset..offset + 8) { s.fill(0); }
    }
}
pub type BlendStructWriterFn<'a> = &'a mut dyn FnMut(&mut BlendStructWriterVoid);

/// Records blocks in write order; stands in for `WriteData`.
#[derive(Clone, Debug, Default)]
pub struct BlendWriter {
    pub blocks: Vec<WrittenBlock>,
    pub undo: bool,
    pub filepath: String,
    struct_ids: HashMap<String, i32>,
    generated: Vec<u64>,
    next_address: u64,
}
impl BlendWriter {
    pub fn new(undo: bool, filepath: String) -> Self {
        Self { undo, filepath, next_address: 0x1000, ..Default::default() }
    }
    pub fn is_undo(&self) -> bool { self.undo }
    pub fn filepath(&self) -> &str { &self.filepath }

    pub fn register_struct(&mut self, name: &str, id: i32) {
        self.struct_ids.insert(name.to_string(), id);
    }
    pub fn struct_id_by_name(&self, name: &str) -> i32 {
        self.struct_ids.get(name).copied().unwrap_or(-1)
    }
    pub fn generated_pointer_tag(&mut self, address: u64) {
        if !self.generated.contains(&address) { self.generated.push(address); }
    }
    pub fn is_generated(&self, address: u64) -> bool { self.generated.contains(&address) }

    fn fresh_address(&mut self) -> u64 {
        let a = self.next_address; self.next_address += 0x10; a
    }

    pub fn write_struct_at_address_by_id_with_filecode(
        &mut self, filecode: i32, struct_id: i32, address: u64,
        data: Option<&[u8]>, mut callback: Option<BlendStructWriterFn>,
    ) {
        let Some(data) = data else { return }; // NULL data writes nothing
        let mut copy = data.to_vec();
        if let Some(cb) = callback.as_deref_mut() {
            let mut w = BlendStructWriterVoid {
                struct_nr: struct_id, data: &mut copy, generated_ptr_offsets: Vec::new(),
            };
            cb(&mut w);
        }
        self.blocks.push(WrittenBlock { filecode, struct_id, address, data: copy });
    }
    pub fn write_struct_by_id(&mut self, struct_id: i32, data: Option<&[u8]>,
                              callback: Option<BlendStructWriterFn>) {
        let addr = self.fresh_address();
        self.write_struct_at_address_by_id_with_filecode(BLO_CODE_DATA, struct_id, addr, data, callback);
    }
    pub fn write_struct_by_name(&mut self, name: &str, data: Option<&[u8]>,
                                callback: Option<BlendStructWriterFn>) {
        let id = self.struct_id_by_name(name);
        self.write_struct_by_id(id, data, callback);
    }
    pub fn write_struct_array_by_id(&mut self, struct_id: i32, array_size: i64,
                                    data: Option<&[u8]>, callback: Option<BlendStructWriterFn>) {
        if array_size <= 0 { return; }
        self.write_struct_by_id(struct_id, data, callback);
    }
    pub fn write_struct_array_by_name(&mut self, name: &str, array_size: i64,
                                      data: Option<&[u8]>, callback: Option<BlendStructWriterFn>) {
        let id = self.struct_id_by_name(name);
        self.write_struct_array_by_id(id, array_size, data, callback);
    }
    /// Write each list element as its own block, in list order.
    pub fn write_struct_list_by_id(&mut self, struct_id: i32, items: &[Vec<u8>],
                                   mut callback: Option<BlendStructWriterFn>) {
        for item in items {
            self.write_struct_by_id(struct_id, Some(item), callback.as_deref_mut());
        }
    }
    pub fn write_struct_list_by_name(&mut self, name: &str, items: &[Vec<u8>],
                                     callback: Option<BlendStructWriterFn>) {
        let id = self.struct_id_by_name(name);
        self.write_struct_list_by_id(id, items, callback);
    }

    /// ID struct write: clears runtime ID fields in the shallow copy.
    /// `id_fields` locates (tag, session_uid, us) byte offsets.
    pub fn write_id_struct(&mut self, filecode: i32, struct_id: i32, address: u64,
                           data: &[u8], id_fields: IdFieldOffsets,
                           mut callback: Option<BlendStructWriterFn>) {
        let undo = self.undo;
        let mut clear = |w: &mut BlendStructWriterVoid| {
            let put = |w: &mut BlendStructWriterVoid, off: usize, v: i32| {
                if let Some(s) = w.data.get_mut(off..off + 4) {
                    s.copy_from_slice(&v.to_le_bytes());
                }
            };
            if undo {
                if let Some(s) = w.data.get(id_fields.tag..id_fields.tag + 4) {
                    let tag = i32::from_le_bytes(s.try_into().unwrap());
                    put(w, id_fields.tag, tag & ID_TAG_KEEP_ON_UNDO);
                }
            } else {
                put(w, id_fields.tag, 0);
                put(w, id_fields.session_uid, 0);
            }
            put(w, id_fields.us, 0);
            if let Some(cb) = callback.as_deref_mut() { cb(w); }
        };
        self.write_struct_at_address_by_id_with_filecode(
            filecode, struct_id, address, Some(data), Some(&mut clear));
    }
    pub fn write_embedded_id_struct(&mut self, struct_id: i32, address: u64,
                                    data: &[u8], id_fields: IdFieldOffsets,
                                    callback: Option<BlendStructWriterFn>) {
        self.write_id_struct(BLO_CODE_DATA, struct_id, address, data, id_fields, callback);
    }

    pub fn write_raw(&mut self, data: &[u8]) {
        let addr = self.fresh_address();
        self.blocks.push(WrittenBlock { filecode: BLO_CODE_DATA, struct_id: -1, address: addr, data: data.to_vec() });
    }
    pub fn write_string(&mut self, s: &str) {
        let mut bytes = s.as_bytes().to_vec(); bytes.push(0);
        self.write_raw(&bytes);
    }
    /// Typed arrays share the raw path; endianness is the reader's concern.
    pub fn write_typed_array<T: Copy>(&mut self, items: &[T], encode: impl Fn(T) -> Vec<u8>) {
        let mut bytes = Vec::new();
        for it in items { bytes.extend(encode(*it)); }
        if !bytes.is_empty() { self.write_raw(&bytes); }
    }
    pub fn write_int32_array(&mut self, items: &[i32]) {
        self.write_typed_array(items, |v| v.to_le_bytes().to_vec());
    }
    pub fn write_float_array(&mut self, items: &[f32]) {
        self.write_typed_array(items, |v| v.to_le_bytes().to_vec());
    }
    pub fn write_pointer_array(&mut self, items: &[u64]) {
        self.write_typed_array(items, |v| v.to_le_bytes().to_vec());
    }

    /// Shared data: serialise only the first time an address is seen.
    pub fn write_shared(&mut self, address: u64, _approx_size: usize,
                        shared: &mut HashMap<u64, usize>,
                        write_fn: &mut dyn FnMut(&mut BlendWriter)) {
        if shared.contains_key(&address) { return; }
        let before = self.blocks.len();
        write_fn(self);
        shared.insert(address, before);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct IdFieldOffsets { pub tag: usize, pub session_uid: usize, pub us: usize }

/// Shallow-copy buffer for ID writes (8192-byte static buffer upstream).
#[derive(Clone, Debug)]
pub struct BloWriteIdBuffer { pub data: Vec<u8>, pub is_placeholder: bool }
impl BloWriteIdBuffer {
    pub const STATIC_SIZE: usize = 8192;
    pub fn new(id_data: &[u8], _is_undo: bool, is_placeholder: bool) -> Self {
        Self { data: id_data.to_vec(), is_placeholder }
    }
    pub fn get(&self) -> &[u8] { &self.data }
}

/// Reader: old address -> block, with single-user enforcement.
#[derive(Debug, Default)]
pub struct BlendDataReader {
    pub blocks: HashMap<u64, Vec<u8>>,
    used: HashMap<u64, u32>,
    pub fileversion: i32,
    pub is_undo: bool,
    pub invalid: Option<String>,
    pub need_preview_render_restart: bool,
    pub current_library: Option<String>,
    pub shared_data_by_stored_address: HashMap<u64, Vec<u8>>,
    globmap: HashMap<u64, u64>,
}
impl BlendDataReader {
    pub fn new(blocks: Vec<WrittenBlock>, fileversion: i32, is_undo: bool) -> Self {
        Self {
            blocks: blocks.into_iter().map(|b| (b.address, b.data)).collect(),
            fileversion, is_undo, ..Default::default()
        }
    }
    fn resolve(&mut self, old: u64, increase_users: bool, allow_multi: bool) -> Option<&[u8]> {
        if old == 0 { return None; }
        if !self.blocks.contains_key(&old) { return None; }
        let users = self.used.entry(old).or_insert(0);
        if increase_users {
            if *users > 0 && !allow_multi {
                self.invalid = Some("data block used more than once".into());
                return None;
            }
            *users += 1;
        }
        self.blocks.get(&old).map(|v| v.as_slice())
    }
    pub fn read_raw_address(&mut self, old: u64) -> Option<&[u8]> {
        self.resolve(old, true, false)
    }
    pub fn read_raw_address_no_us(&mut self, old: u64) -> Option<&[u8]> {
        self.resolve(old, false, true)
    }
    /// Size-checked struct read; mismatch invalidates the file.
    pub fn read_struct(&mut self, old: u64, expected_size: usize, allow_multi: bool) -> Option<&[u8]> {
        let data = self.resolve(old, true, allow_multi)?;
        if data.len() != expected_size {
            self.invalid = Some("struct size mismatch".into());
            return None;
        }
        Some(data)
    }
    pub fn read_struct_nonnull(&mut self, old: u64, expected_size: usize, allow_multi: bool) -> Option<&[u8]> {
        let r = self.read_struct(old, expected_size, allow_multi);
        if old != 0 && r.is_none() && self.invalid.is_none() {
            self.invalid = Some("non-null pointer failed to resolve".into());
        }
        r
    }
    pub fn read_struct_no_us(&mut self, old: u64, expected_size: usize) -> Option<&[u8]> {
        let data = self.resolve(old, false, true)?;
        if data.len() < expected_size {
            self.invalid = Some("struct size mismatch".into());
            return None;
        }
        Some(data)
    }
    pub fn read_struct_by_name_array(&mut self, struct_sizes: &HashMap<String, usize>,
                                     name: &str, items: i64, old: u64) -> Option<&[u8]> {
        let size = struct_sizes.get(name).copied()? * items.max(0) as usize;
        self.read_struct(old, size, false)
    }
    /// Derived-struct read: `type_size` inspects the payload; too-small
    /// data invalidates the file.
    pub fn read_struct_with_type_size(&mut self, old: u64, base_size: usize,
                                      type_size: impl Fn(&[u8]) -> usize) -> Option<&[u8]> {
        let data = self.resolve(old, true, false)?;
        if data.len() < base_size || data.len() < type_size(data) {
            self.invalid = Some("derived struct data too small".into());
            return None;
        }
        Some(data)
    }
    /// Resolve a list of old addresses in order, dropping nulls.
    pub fn read_struct_list(&mut self, olds: &[u64], expected_elem_size: usize) -> Vec<Vec<u8>> {
        olds.iter().filter(|&&o| o != 0)
            .filter_map(|&o| self.read_struct(o, expected_elem_size, false).map(|d| d.to_vec()))
            .collect()
    }
    /// Array read with size validation; false means caller zeroes its size.
    pub fn read_array(&mut self, old: u64, array_size: i64, elems: i32,
                      elem_size: usize, allow_multi: bool) -> Option<&[u8]> {
        if array_size < 0 { return None; }
        let expect = array_size as usize * elems.max(0) as usize * elem_size;
        let data = self.resolve(old, true, allow_multi)?;
        if data.len() != expect { return None; }
        Some(data)
    }
    pub fn read_array_and_validate_size(&mut self, old: u64, size: &mut i64,
                                        elems: i32, elem_size: usize) -> bool {
        let ok = self.read_array(old, *size, elems, elem_size, false).is_some();
        if !ok { *size = 0; }
        ok
    }
    pub fn read_pointer_array(&mut self, old: u64, array_size: i64) -> Option<Vec<u64>> {
        let data = self.read_array(old, array_size, 1, 8, false)?;
        Some(data.chunks_exact(8)
            .map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect())
    }
    pub fn read_string(&mut self, old: u64) -> Option<String> {
        let data = self.resolve(old, true, false)?;
        let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
        Some(String::from_utf8_lossy(&data[..end]).into_owned())
    }
    /// Shared data: return existing payload or read it via `read_fn` once.
    pub fn read_shared(&mut self, stored_address: u64,
                       read_fn: impl FnOnce() -> Option<Vec<u8>>) -> Option<&[u8]> {
        if !self.shared_data_by_stored_address.contains_key(&stored_address) {
            let data = read_fn()?;
            self.shared_data_by_stored_address.insert(stored_address, data);
        }
        self.shared_data_by_stored_address.get(&stored_address).map(|v| v.as_slice())
    }
    pub fn fileversion_get(&self) -> i32 { self.fileversion }
    pub fn data_is_undo(&self) -> bool { self.is_undo }
    pub fn globmap_add(&mut self, old: u64, new: u64) { self.globmap.insert(old, new); }
    pub fn globmap_get(&self, old: u64) -> Option<u64> { self.globmap.get(&old).copied() }
    pub fn invalidate(&mut self, message: &str) { self.invalid = Some(message.to_string()); }
    pub fn set_need_preview_render_restart(&mut self) { self.need_preview_render_restart = true; }
}

/// Library-linking reader: resolves ID pointers only.
#[derive(Debug, Default)]
pub struct BlendLibReader {
    pub is_undo: bool,
    /// old address -> (new ID name, is_linked)
    pub id_map: HashMap<u64, (String, bool)>,
    pub session_uid_map: HashMap<u32, String>,
}
impl BlendLibReader {
    pub fn get_new_id_address(&self, _self_id: &str, is_linked_only: bool, old: u64) -> Option<&str> {
        let (name, linked) = self.id_map.get(&old)?;
        if is_linked_only && !linked { return None; }
        Some(name)
    }
    pub fn get_new_id_address_from_session_uid(&self, uid: u32) -> Option<&str> {
        self.session_uid_map.get(&uid).map(|s| s.as_str())
    }
    pub fn lib_is_undo(&self) -> bool { self.is_undo }
}

/// Report wrapper that also prints (library-link errors must be visible).
pub fn blo_reportf_wrap(reports: &mut Vec<String>, _report_type: u16, message: String) {
    eprintln!("{message}");
    reports.push(message);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn write_then_read_round_trip_single_user() {
        let mut w = BlendWriter::new(false, "x.blend".into());
        w.write_string("hello");
        let addr = w.blocks[0].address;
        let mut r = BlendDataReader::new(w.blocks, 402, false);
        assert_eq!(r.read_string(addr).as_deref(), Some("hello"));
        assert!(r.read_string(addr).is_none()); // second use rejected
        assert!(r.invalid.is_some());
    }
    #[test]
    fn id_write_clears_runtime_fields() {
        let mut w = BlendWriter::new(false, String::new());
        let mut data = vec![0u8; 16];
        data[0..4].copy_from_slice(&7i32.to_le_bytes());
        w.write_id_struct(1, 2, 0x50, &data,
                          IdFieldOffsets { tag: 0, session_uid: 4, us: 8 }, None);
        assert_eq!(&w.blocks[0].data[0..4], &0i32.to_le_bytes());
    }
    #[test]
    fn array_size_validation_zeroes() {
        let mut w = BlendWriter::new(false, String::new());
        w.write_int32_array(&[1, 2, 3]);
        let addr = w.blocks[0].address;
        let mut r = BlendDataReader::new(w.blocks, 402, false);
        let mut size = 5i64;
        assert!(!r.read_array_and_validate_size(addr, &mut size, 1, 4));
        assert_eq!(size, 0);
    }
}
