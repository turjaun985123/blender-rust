//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Export buffer accumulation with meshopt fallback handling.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/exp/buffer.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 129;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BufferView {
    pub buffer: usize,
    pub byte_length: usize,
    pub byte_offset: usize,
    pub byte_stride: Option<usize>,
    pub target: Option<i64>,
    /// Meshopt extension dict: buffer/byteOffset patched on insert,
    /// other keys carried through.
    pub extensions: Option<BTreeMap<String, MeshoptExt>>,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MeshoptExt {
    pub buffer: usize,
    pub byte_offset: usize,
    pub byte_length: usize,
    pub byte_stride: usize,
    pub count: usize,
    pub mode: String,
    pub filter: Option<String>,
    /// Compressed payload, moved into the additional buffer on insert.
    pub compressed_data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinaryData {
    pub data: Vec<u8>,
    pub buffer_view_target: Option<i64>,
    pub extensions: Option<BTreeMap<String, MeshoptExt>>,
}
impl BinaryData {
    pub fn byte_length(&self) -> usize { self.data.len() }
}

fn padding4(len: usize) -> usize { (4 - (len % 4)) % 4 }

/// Binary data for a glTF `buffer` property. With meshopt, compressed
/// data goes to an additional buffer while the main buffer view keeps
/// a fake (fallback) length/offset with no real bytes.
#[derive(Debug, Clone)]
pub struct Buffer {
    pub is_glb: bool,
    pub meshopt_extension: String,
    data: Vec<u8>,
    buffer_index: usize,
    fake_bytelength: usize,
}
impl Buffer {
    pub fn new(is_glb: bool, meshopt_extension: &str, buffer_index: usize,
               initial_data: Option<&[u8]>) -> Self {
        Self { is_glb, meshopt_extension: meshopt_extension.to_string(),
               data: initial_data.unwrap_or(&[]).to_vec(),
               buffer_index, fake_bytelength: 0 }
    }
    pub fn add_fake_bytelength(&mut self, byte_length: usize) {
        self.fake_bytelength += byte_length;
    }
    pub fn get_fake_bytelength(&self) -> usize { self.fake_bytelength }
    pub fn byte_length(&self) -> usize { self.data.len() }
    pub fn to_bytes(&self) -> &[u8] { &self.data }
    pub fn clear(&mut self) { self.data.clear(); }
    pub fn to_embed_string(&self) -> String {
        format!("data:application/octet-stream;base64,{}", base64_encode(&self.data))
    }

    pub fn add_and_get_view(&mut self, binary_data: &BinaryData,
                            additional: Option<&mut Buffer>) -> BufferView {
        let has_ext = binary_data.extensions.is_some();
        let length = binary_data.byte_length();
        let (offset, fake_byte_length, buffer_index, mut extensions) =
            match additional {
                None => {
                    let offset = self.data.len();
                    self.data.extend_from_slice(&binary_data.data);
                    self.data.extend(std::iter::repeat(0).take(padding4(length)));
                    (offset, self.fake_bytelength, self.buffer_index, None)
                }
                Some(additional) => {
                    let offset = additional.data.len();
                    let fake_byte_length = self.fake_bytelength;
                    if !has_ext {
                        additional.data.extend_from_slice(&binary_data.data);
                        additional.data.extend(
                            std::iter::repeat(0).take(padding4(length)));
                    } else {
                        self.add_fake_bytelength(length);
                        self.add_fake_bytelength(padding4(length));
                    }
                    let buffer_index = if !self.is_glb {
                        if has_ext { self.buffer_index }
                        else { additional.buffer_index }
                    } else if has_ext { 1 } else { 0 };
                    let mut extensions = None;
                    if has_ext {
                        let mut exts = binary_data.extensions.clone().unwrap();
                        if let Some(ext) = exts.get_mut(&self.meshopt_extension) {
                            let compressed = std::mem::take(&mut ext.compressed_data);
                            additional.data.extend_from_slice(&compressed);
                            additional.data.extend(std::iter::repeat(0)
                                .take(padding4(compressed.len())));
                            ext.buffer = if self.is_glb { 0 }
                                         else { additional.buffer_index };
                            ext.byte_offset = offset;
                        }
                        extensions = Some(exts);
                    }
                    (offset, fake_byte_length, buffer_index, extensions)
                }
            };
        if extensions.is_none() && has_ext {
            extensions = binary_data.extensions.clone();
        }
        BufferView {
            buffer: buffer_index,
            byte_length: length,
            byte_offset: if has_ext { fake_byte_length } else { offset },
            byte_stride: None,
            target: binary_data.buffer_view_target,
            extensions,
        }
    }
}

pub fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        out.push(TABLE[(b[0] >> 2) as usize] as char);
        out.push(TABLE[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char
        } else { '=' });
        out.push(if chunk.len() > 2 {
            TABLE[(b[2] & 63) as usize] as char
        } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bd(data: Vec<u8>) -> BinaryData {
        BinaryData { data, buffer_view_target: None, extensions: None }
    }
    #[test]
    fn plain_views_are_padded_to_4() {
        let mut buf = Buffer::new(false, "EXT_meshopt_compression", 0, None);
        let v1 = buf.add_and_get_view(&bd(vec![1, 2, 3]), None);
        assert_eq!((v1.byte_offset, v1.byte_length), (0, 3));
        let v2 = buf.add_and_get_view(&bd(vec![4]), None);
        assert_eq!(v2.byte_offset, 4);
        assert_eq!(buf.byte_length(), 8);
    }
    #[test]
    fn meshopt_fallback_offsets() {
        let mut main = Buffer::new(true, "EXT_meshopt_compression", 0, None);
        let mut extra = Buffer::new(true, "EXT_meshopt_compression", 1, None);
        let mut exts = BTreeMap::new();
        exts.insert("EXT_meshopt_compression".to_string(), MeshoptExt {
            compressed_data: vec![9, 9], ..Default::default() });
        let compressed = BinaryData { data: vec![0; 10],
            buffer_view_target: None, extensions: Some(exts) };
        let view = main.add_and_get_view(&compressed, Some(&mut extra));
        assert_eq!(view.buffer, 1); // GLB fallback buffer
        assert_eq!(view.byte_offset, 0);
        assert_eq!(main.get_fake_bytelength(), 12); // 10 + padding
        assert_eq!(extra.byte_length(), 4); // compressed + padding
        let ext = &view.extensions.unwrap()["EXT_meshopt_compression"];
        assert_eq!(ext.buffer, 0);
    }
    #[test]
    fn embed_string() {
        let buf = Buffer::new(false, "", 0, Some(b"hi"));
        assert_eq!(buf.to_embed_string(),
                   "data:application/octet-stream;base64,aGk=");
    }
}
