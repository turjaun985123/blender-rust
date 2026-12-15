//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_bake_items_serialize.hh` (commit 7d892b4e).
//! Serializing bake values to meta stream + blob files/memory.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_bake_items_serialize.hh";
pub const ORIGINAL_LINES: u32 = 272;
pub const STATUS: &str = "written-partial: BakeValues reduced to id->float map; meta format is a line-based stand-in for io::serialize JSON, blob sharing dedupes by content hash";

use std::collections::HashMap;
use std::path::Path;
/// Slice of a blob file/memory buffer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlobSlice {
    pub name: String,
    /// Byte range within the named blob.
    pub range: (i64, i64),
}
impl BlobSlice {
    /// Serialize to a dictionary-like line: `name start size`.
    pub fn serialize(&self) -> String {
        format!("{} {} {}", self.name, self.range.0, self.range.1 - self.range.0)
    }
    pub fn deserialize(text: &str) -> Option<Self> {
        let mut parts = text.split_whitespace();
        let name = parts.next()?.to_owned();
        let start: i64 = parts.next()?.parse().ok()?;
        let size: i64 = parts.next()?.parse().ok()?;
        Some(Self { name, range: (start, start + size) })
    }
    pub fn size(&self) -> i64 { self.range.1 - self.range.0 }
}
pub trait BlobReader {
    /// Read the slice into a new buffer. True on success upstream.
    fn read(&self, slice: &BlobSlice) -> Option<Vec<u8>>;
    fn read_as_stream(&self, slice: &BlobSlice, func: &mut dyn FnMut(&[u8]) -> bool) -> bool {
        match self.read(slice) {
            Some(data) => func(&data),
            None => false,
        }
    }
}
pub trait BlobWriter {
    fn write(&mut self, data: &[u8]) -> BlobSlice;
    /// Write via a stream callback; returns the slice written.
    fn write_as_stream(
        &mut self, file_extension: &str, func: &mut dyn FnMut(&mut Vec<u8>) -> bool,
    ) -> Option<BlobSlice> {
        let mut buffer = Vec::new();
        if !func(&mut buffer) { return None; }
        let _ = file_extension;
        Some(self.write(&buffer))
    }
    fn written_size(&self) -> i64;
}
/// Deduplicates identical blobs while writing.
#[derive(Clone, Debug, Default)]
pub struct BlobWriteSharing {
    seen: HashMap<u64, BlobSlice>,
}
impl BlobWriteSharing {
    pub fn new() -> Self { Self::default() }
    fn hash(data: &[u8]) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for &b in data { h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3); }
        h
    }
    pub fn write_shared(&mut self, writer: &mut dyn BlobWriter, data: &[u8]) -> BlobSlice {
        let hash = Self::hash(data);
        if let Some(slice) = self.seen.get(&hash) { return slice.clone(); }
        let slice = writer.write(data);
        self.seen.insert(hash, slice.clone());
        slice
    }
}
/// Caches blob reads so shared slices are read once.
#[derive(Clone, Debug, Default)]
pub struct BlobReadSharing {
    cache: HashMap<(String, i64, i64), Vec<u8>>,
}
impl BlobReadSharing {
    pub fn new() -> Self { Self::default() }
    pub fn read_shared(&mut self, reader: &dyn BlobReader, slice: &BlobSlice) -> Option<Vec<u8>> {
        let key = (slice.name.clone(), slice.range.0, slice.range.1);
        if let Some(data) = self.cache.get(&key) { return Some(data.clone()); }
        let data = reader.read(slice)?;
        self.cache.insert(key, data.clone());
        Some(data)
    }
}
#[derive(Clone, Debug)]
pub struct DiskBlobReader {
    pub blobs_dir: String,
}
impl BlobReader for DiskBlobReader {
    fn read(&self, slice: &BlobSlice) -> Option<Vec<u8>> {
        let data = std::fs::read(Path::new(&self.blobs_dir).join(&slice.name)).ok()?;
        let (start, end) = (slice.range.0 as usize, slice.range.1 as usize);
        data.get(start..end).map(|s| s.to_vec())
    }
}
#[derive(Clone, Debug)]
pub struct DiskBlobWriter {
    pub blob_dir: String,
    pub base_name: String,
    buffer: Vec<u8>,
    written: i64,
    files: Vec<String>,
}
impl DiskBlobWriter {
    pub fn new(blob_dir: impl Into<String>, base_name: impl Into<String>) -> Self {
        Self { blob_dir: blob_dir.into(), base_name: base_name.into(),
            buffer: Vec::new(), written: 0, files: Vec::new() }
    }
    fn flush(&mut self) -> BlobSlice {
        let name = format!("{}.blob", self.base_name);
        let _ = std::fs::create_dir_all(&self.blob_dir);
        let _ = std::fs::write(Path::new(&self.blob_dir).join(&name), &self.buffer);
        if !self.files.contains(&name) { self.files.push(name.clone()); }
        BlobSlice { name, range: (0, self.buffer.len() as i64) }
    }
    pub fn remove_files(&mut self) {
        for file in &self.files {
            let _ = std::fs::remove_file(Path::new(&self.blob_dir).join(file));
        }
        self.files.clear();
        self.buffer.clear();
        self.written = 0;
    }
}
impl BlobWriter for DiskBlobWriter {
    fn write(&mut self, data: &[u8]) -> BlobSlice {
        let start = self.buffer.len() as i64;
        self.buffer.extend_from_slice(data);
        self.written += data.len() as i64;
        let mut slice = self.flush();
        slice.range = (start, start + data.len() as i64);
        slice
    }
    fn written_size(&self) -> i64 { self.written }
}
#[derive(Clone, Debug, Default)]
pub struct MemoryBlobWriter {
    pub base_name: String,
    streams: HashMap<String, Vec<u8>>,
    written: i64,
}
impl MemoryBlobWriter {
    pub fn new(base_name: impl Into<String>) -> Self {
        Self { base_name: base_name.into(), streams: HashMap::new(), written: 0 }
    }
    pub fn stream_by_name(&self) -> &HashMap<String, Vec<u8>> { &self.streams }
    pub fn into_reader(self) -> MemoryBlobReader {
        MemoryBlobReader { blobs: self.streams }
    }
}
impl BlobWriter for MemoryBlobWriter {
    fn write(&mut self, data: &[u8]) -> BlobSlice {
        let name = format!("{}.blob", self.base_name);
        let stream = self.streams.entry(name.clone()).or_default();
        let start = stream.len() as i64;
        stream.extend_from_slice(data);
        self.written += data.len() as i64;
        BlobSlice { name, range: (start, start + data.len() as i64) }
    }
    fn written_size(&self) -> i64 { self.written }
}
#[derive(Clone, Debug, Default)]
pub struct MemoryBlobReader {
    pub blobs: HashMap<String, Vec<u8>>,
}
impl MemoryBlobReader {
    pub fn add(&mut self, name: &str, blob: &[u8]) {
        self.blobs.insert(name.to_owned(), blob.to_vec());
    }
}
impl BlobReader for MemoryBlobReader {
    fn read(&self, slice: &BlobSlice) -> Option<Vec<u8>> {
        let data = self.blobs.get(&slice.name)?;
        data.get(slice.range.0 as usize..slice.range.1 as usize).map(|s| s.to_vec())
    }
}
/// Baked values (minimal form: id to named float value).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BakeValues {
    pub values: HashMap<i32, (Option<String>, f32)>,
}
impl BakeValues {
    pub fn is_empty(&self) -> bool { self.values.is_empty() }
}
/// Serialize bake values: value payloads go to blobs, the meta stream
/// gets `id name slice` lines.
pub fn serialize_bake(
    bake_values: &BakeValues, blob_writer: &mut dyn BlobWriter,
    blob_sharing: &mut BlobWriteSharing,
) -> Vec<u8> {
    let mut ids: Vec<i32> = bake_values.values.keys().copied().collect();
    ids.sort();
    let mut lines = Vec::new();
    for id in ids {
        let (name, value) = &bake_values.values[&id];
        let slice = blob_sharing.write_shared(blob_writer, &value.to_le_bytes());
        lines.push(format!("{id} {} {}", name.as_deref().unwrap_or("-"), slice.serialize()));
    }
    lines.join("\n").into_bytes()
}
pub fn deserialize_bake(
    stream: &[u8], blob_reader: &dyn BlobReader, blob_sharing: &mut BlobReadSharing,
) -> Option<BakeValues> {
    let mut values = HashMap::new();
    for line in String::from_utf8_lossy(stream).lines() {
        let mut parts = line.splitn(3, ' ');
        let id: i32 = parts.next()?.parse().ok()?;
        let name = parts.next()?;
        let slice = BlobSlice::deserialize(parts.next()?)?;
        let data = blob_sharing.read_shared(blob_reader, &slice)?;
        if data.len() != 4 { return None; }
        let value = f32::from_le_bytes(data.try_into().ok()?);
        values.insert(id, (if name == "-" { None } else { Some(name.to_owned()) }, value));
    }
    Some(BakeValues { values })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bake_round_trip_memory() {
        let mut bake = BakeValues::default();
        bake.values.insert(1, (Some("Scale".into()), 2.5));
        bake.values.insert(2, (None, 2.5));
        let mut writer = MemoryBlobWriter::new("bake");
        let mut sharing = BlobWriteSharing::new();
        let meta = serialize_bake(&bake, &mut writer, &mut sharing);
        assert_eq!(writer.written_size(), 4, "identical blobs shared");
        let reader = writer.into_reader();
        let back = deserialize_bake(&meta, &reader, &mut BlobReadSharing::new()).unwrap();
        assert_eq!(back, bake);
        let slice = BlobSlice { name: "a.blob".into(), range: (4, 12) };
        assert_eq!(BlobSlice::deserialize(&slice.serialize()), Some(slice));
    }
}
