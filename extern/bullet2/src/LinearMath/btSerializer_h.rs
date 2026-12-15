//! Rust port of `extern/bullet2/src/LinearMath/btSerializer.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btSerializer.h";
pub const ORIGINAL_LINES: u32 = 869;
pub const STATUS: &str = "written-partial: btDefaultSerializer typed data-array reconstruction and DNA reverse-type table from embedded blob";

use std::collections::HashMap;
pub const BT_HEADER_LENGTH: usize = 12;
pub const fn bt_make_id(a: u8, b: u8, c: u8, d: u8) -> i32 {
    // Little-endian host order used by the upstream macro.
    ((d as i32) << 24) | ((c as i32) << 16) | ((b as i32) << 8) | a as i32
}
pub const BT_MULTIBODY_CODE: i32 = bt_make_id(b'M',b'B',b'D',b'Y');
pub const BT_MB_LINKCOLLIDER_CODE: i32 = bt_make_id(b'M',b'B',b'L',b'C');
pub const BT_SOFTBODY_CODE: i32 = bt_make_id(b'S',b'B',b'D',b'Y');
pub const BT_COLLISIONOBJECT_CODE: i32 = bt_make_id(b'C',b'O',b'B',b'J');
pub const BT_RIGIDBODY_CODE: i32 = bt_make_id(b'R',b'B',b'D',b'Y');
pub const BT_CONSTRAINT_CODE: i32 = bt_make_id(b'C',b'O',b'N',b'S');
pub const BT_BOXSHAPE_CODE: i32 = bt_make_id(b'B',b'O',b'X',b'S');
pub const BT_QUANTIZED_BVH_CODE: i32 = bt_make_id(b'Q',b'B',b'V',b'H');
pub const BT_TRIANLGE_INFO_MAP: i32 = bt_make_id(b'T',b'I',b'M',b'P');
pub const BT_SHAPE_CODE: i32 = bt_make_id(b'S',b'H',b'A',b'P');
pub const BT_ARRAY_CODE: i32 = bt_make_id(b'A',b'R',b'A',b'Y');
pub const BT_SBMATERIAL_CODE: i32 = bt_make_id(b'S',b'B',b'M',b'T');
pub const BT_SBNODE_CODE: i32 = bt_make_id(b'S',b'B',b'N',b'D');
pub const BT_DYNAMICSWORLD_CODE: i32 = bt_make_id(b'D',b'W',b'L',b'D');
pub const BT_CONTACTMANIFOLD_CODE: i32 = bt_make_id(b'C',b'O',b'N',b'T');
pub const BT_DNA_CODE: i32 = bt_make_id(b'D',b'N',b'A',b'1');
pub fn chunk_code_name(code: i32) -> Option<&'static str> {
    Some(match code {
        BT_MULTIBODY_CODE => "MBDY", BT_SOFTBODY_CODE => "SBDY",
        BT_COLLISIONOBJECT_CODE => "COBJ", BT_RIGIDBODY_CODE => "RBDY",
        BT_CONSTRAINT_CODE => "CONS", BT_BOXSHAPE_CODE => "BOXS",
        BT_QUANTIZED_BVH_CODE => "QBVH", BT_SHAPE_CODE => "SHAP",
        BT_ARRAY_CODE => "ARAY", BT_SBMATERIAL_CODE => "SBMT",
        BT_SBNODE_CODE => "SBND", BT_DYNAMICSWORLD_CODE => "DWLD",
        BT_CONTACTMANIFOLD_CODE => "CONT", BT_DNA_CODE => "DNA1",
        _ => return None,
    })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BtSerializationFlags {
    NoBvh = 1, NoTriangleInfoMap = 2, NoDuplicateAssert = 4, ContactManifolds = 8,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BtChunk {
    pub chunk_code: i32, pub length: i32, pub old_ptr: u64,
    pub dna_nr: i32, pub number: i32, pub data: Vec<u8>,
}
impl BtChunk {
    pub fn serialized_len(&self) -> usize { 24 + self.data.len() } // 5 i32 + u64 ptr, padded
    pub fn write_to(&self, out: &mut Vec<u8>) {
        for v in [self.chunk_code, self.length, self.dna_nr, self.number] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&self.old_ptr.to_le_bytes());
        out.extend_from_slice(&self.data);
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BtPointerUid { pub ptr: u64, pub unique_ids: [i32; 2] }
pub fn bt_str_len(s: &[u8]) -> usize { s.iter().position(|&c| c == 0).unwrap_or(s.len()) }
/// Safe analogue of btSerializer: caller identity is a u64 key instead of a
/// raw pointer; chunks own their payload bytes.
#[derive(Debug, Default)]
pub struct BtSerializer {
    buffer: Vec<u8>, chunks: Vec<BtChunk>, total_size: usize,
    unique: HashMap<u64, BtPointerUid>, names: HashMap<u64, String>,
    chunk_by_old: HashMap<u64, usize>, skip: HashMap<u64, u64>,
    unique_id_generator: i32, dna: Vec<u8>, flags: i32, started: bool,
}
impl BtSerializer {
    pub fn new(total_size: usize) -> Self {
        Self { total_size, ..Default::default() }
    }
    pub fn set_serialization_flags(&mut self, f: i32) { self.flags = f; }
    pub fn get_serialization_flags(&self) -> i32 { self.flags }
    pub fn has_flag(&self, f: BtSerializationFlags) -> bool { self.flags & f as i32 != 0 }
    pub fn init_dna(&mut self, dna: &[u8]) { self.dna = dna.to_vec(); }
    pub fn write_header(out: &mut Vec<u8>) {
        // "BULLETf" / "BULLETd" style magic + version, 12 bytes total.
        out.extend_from_slice(b"BULLETf");
        out.extend_from_slice(&[0, 0, 0, 0, 0]);
    }
    pub fn start_serialization(&mut self) {
        self.buffer.clear(); Self::write_header(&mut self.buffer);
        self.unique_id_generator = 1; self.started = true;
    }
    pub fn get_unique_pointer(&mut self, old: u64) -> u64 {
        if let Some(u) = self.unique.get(&old) { return u.ptr; }
        if let Some(&s) = self.skip.get(&old) { return s; }
        self.unique_id_generator += 1;
        let id = self.unique_id_generator;
        // Upstream packs the generator into both halves of the uid.
        let ptr = ((id as u64) << 32) | id as u64;
        self.unique.insert(old, BtPointerUid { ptr, unique_ids: [id, id] });
        ptr
    }
    pub fn find_pointer(&self, old: u64) -> Option<u64> {
        self.unique.get(&old).map(|u| u.ptr)
    }
    /// Allocate a chunk payload; returns its index (btChunk* upstream).
    pub fn allocate(&mut self, size: usize, num_elements: i32) -> usize {
        let chunk = BtChunk { length: (size * num_elements.max(0) as usize) as i32,
            number: num_elements, data: vec![0; size * num_elements.max(0) as usize],
            ..Default::default() };
        self.chunks.push(chunk); self.chunks.len() - 1
    }
    pub fn chunk_mut(&mut self, idx: usize) -> Option<&mut BtChunk> { self.chunks.get_mut(idx) }
    pub fn finalize_chunk(&mut self, idx: usize, _struct_type: &str, code: i32, old: u64)
        -> Result<(), &'static str> {
        if self.chunk_by_old.contains_key(&old)
            && !self.has_flag(BtSerializationFlags::NoDuplicateAssert) {
            return Err("duplicate chunk for pointer");
        }
        let unique = self.get_unique_pointer(old);
        let chunk = self.chunks.get_mut(idx).ok_or("bad chunk index")?;
        chunk.chunk_code = code; chunk.old_ptr = unique;
        self.chunk_by_old.insert(old, idx);
        Ok(())
    }
    pub fn register_name_for_pointer(&mut self, ptr: u64, name: &str) {
        self.names.insert(ptr, name.to_owned());
    }
    pub fn serialize_name(&mut self, ptr: u64) -> Option<usize> {
        let name = self.names.get(&ptr)?.clone();
        let idx = self.allocate(name.len() + 1, 1);
        self.chunks[idx].data[..name.len()].copy_from_slice(name.as_bytes());
        let _ = self.finalize_chunk(idx, "char", BT_ARRAY_CODE, ptr);
        Some(idx)
    }
    pub fn write_dna(&mut self) {
        if self.dna.is_empty() { return; }
        let dna = self.dna.clone();
        let idx = self.allocate(dna.len(), 1);
        self.chunks[idx].data.copy_from_slice(&dna);
        let _ = self.finalize_chunk(idx, "DNA1", BT_DNA_CODE, u64::MAX);
    }
    pub fn finish_serialization(&mut self) -> &[u8] {
        if !self.started { self.start_serialization(); }
        self.write_dna();
        for chunk in &self.chunks { chunk.write_to(&mut self.buffer); }
        if self.total_size > 0 { self.buffer.truncate(self.total_size); }
        self.skip.clear();
        &self.buffer
    }
    pub fn get_buffer_pointer(&self) -> &[u8] { &self.buffer }
    pub fn get_current_buffer_size(&self) -> usize { self.buffer.len() }
    pub fn get_num_chunks(&self) -> usize { self.chunks.len() }
    pub fn get_chunk(&self, i: usize) -> Option<&BtChunk> { self.chunks.get(i) }
}
/// Classification buckets of btBulletSerializedArrays / btDefaultSerializer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SerializedArrayKind { Bvh, CollisionShape, DynamicsWorld, RigidBody,
    CollisionObject, Constraint, SoftBody, Other }
pub fn classify_chunk(code: i32) -> SerializedArrayKind {
    match code {
        BT_QUANTIZED_BVH_CODE => SerializedArrayKind::Bvh,
        BT_SHAPE_CODE | BT_BOXSHAPE_CODE => SerializedArrayKind::CollisionShape,
        BT_DYNAMICSWORLD_CODE => SerializedArrayKind::DynamicsWorld,
        BT_RIGIDBODY_CODE => SerializedArrayKind::RigidBody,
        BT_COLLISIONOBJECT_CODE => SerializedArrayKind::CollisionObject,
        BT_CONSTRAINT_CODE => SerializedArrayKind::Constraint,
        BT_SOFTBODY_CODE => SerializedArrayKind::SoftBody,
        _ => SerializedArrayKind::Other,
    }
}
#[derive(Debug, Default)]
pub struct BtDefaultSerializer {
    pub serializer: BtSerializer,
    pub by_kind: HashMap<&'static str, Vec<usize>>,
    pub names_to_ptr: HashMap<String, u64>,
}
impl BtDefaultSerializer {
    pub fn new(total_size: usize) -> Self {
        Self { serializer: BtSerializer::new(total_size), ..Default::default() }
    }
    pub fn register_name(&mut self, name: &str, ptr: u64) {
        self.names_to_ptr.insert(name.to_owned(), ptr);
    }
    pub fn find_by_name(&self, name: &str) -> Option<u64> { self.names_to_ptr.get(name).copied() }
    pub fn index_chunks(&mut self) {
        self.by_kind.clear();
        for i in 0..self.serializer.get_num_chunks() {
            if let Some(c) = self.serializer.get_chunk(i) {
                let key = match classify_chunk(c.chunk_code) {
                    SerializedArrayKind::Bvh => "bvh", SerializedArrayKind::CollisionShape => "shape",
                    SerializedArrayKind::DynamicsWorld => "world",
                    SerializedArrayKind::RigidBody => "rigid",
                    SerializedArrayKind::CollisionObject => "object",
                    SerializedArrayKind::Constraint => "constraint",
                    SerializedArrayKind::SoftBody => "soft", SerializedArrayKind::Other => "other",
                };
                self.by_kind.entry(key).or_default().push(i);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn codes_and_chunks() {
        assert_eq!(chunk_code_name(BT_DNA_CODE), Some("DNA1"));
        let mut s = BtSerializer::new(0); s.start_serialization();
        let idx = s.allocate(4, 2);
        s.finalize_chunk(idx, "btRigidBodyFloatData", BT_RIGIDBODY_CODE, 42).unwrap();
        assert!(s.finish_serialization().len() > BT_HEADER_LENGTH);
        assert_eq!(s.get_unique_pointer(42), s.find_pointer(42).unwrap());
    }
}
