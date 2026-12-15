//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! glTF/GLB file saving.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/exp/export.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 122;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: JSON encoding/encoder hook delegated to caller (key ordering, formatting choices and GLB container assembly modelled over plain data)";

pub const HOOK_ENCODED: &str = "gather_gltf_encoded_hook";
pub const GLB_MAGIC: &[u8; 4] = b"glTF";
pub const GLB_VERSION: u32 = 2;
pub const CHUNK_JSON: &[u8; 4] = b"JSON";
pub const CHUNK_BIN: &[u8; 4] = b"BIN\0";

/// Top-level key order for the encoded JSON.
pub const SORT_ORDER: &[&str] = &[
    "asset", "extensionsUsed", "extensionsRequired", "extensions",
    "extras", "scene", "scenes", "nodes", "cameras", "animations",
    "materials", "meshes", "textures", "images", "skins", "accessors",
    "bufferViews", "samplers", "buffers",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GltfFormat {
    pub indent: Option<String>,
    pub separators: (String, String),
}
impl GltfFormat {
    /// GLB: compact. Text glTF: tab indent, no space after ':'.
    pub fn for_format(gltf_format: &str) -> Self {
        if gltf_format == "GLB" {
            Self { indent: None, separators: (",".into(), ":".into()) }
        } else {
            Self { indent: Some("\t".into()),
                   separators: (",".into(), ":".into()) }
        }
    }
}

/// Sort top-level entries by SORT_ORDER; unknown keys sort last in
/// their original relative order (the original raises on unknown keys
/// via list.index; keeping them last is the safer model).
pub fn order_top_level<'a, V>(entries: Vec<(&'a str, V)>) -> Vec<(&'a str, V)> {
    let mut indexed: Vec<(usize, usize, (&str, V))> = entries.into_iter()
        .enumerate()
        .map(|(i, e)| (SORT_ORDER.iter().position(|k| *k == e.0)
                       .unwrap_or(usize::MAX), i, e))
        .collect();
    indexed.sort_by_key(|(rank, i, _)| (*rank, *i));
    indexed.into_iter().map(|(_, _, e)| e).collect()
}

fn pad4(len: usize) -> usize { (4 - (len & 3)) & 3 }

/// Assemble a GLB: 12-byte header, JSON chunk space-padded to 4,
/// optional BIN chunk zero-padded to 4.
pub fn assemble_glb(json: &[u8], binary: &[u8]) -> Vec<u8> {
    let json_padded = json.len() + pad4(json.len());
    let bin_padded = binary.len() + pad4(binary.len());
    let mut total = 12 + 8 + json_padded;
    if bin_padded > 0 { total += 8 + bin_padded; }
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(GLB_MAGIC);
    out.extend_from_slice(&GLB_VERSION.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(json_padded as u32).to_le_bytes());
    out.extend_from_slice(CHUNK_JSON);
    out.extend_from_slice(json);
    out.extend(std::iter::repeat(b' ').take(pad4(json.len())));
    if bin_padded > 0 {
        out.extend_from_slice(&(bin_padded as u32).to_le_bytes());
        out.extend_from_slice(CHUNK_BIN);
        out.extend_from_slice(binary);
        out.extend(std::iter::repeat(0).take(pad4(binary.len())));
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavePlan {
    /// Text .gltf (JSON + trailing newline) plus optional .bin file
    /// when binary exists and buffers are not embedded.
    Text { write_binary_file: bool },
    Glb,
}
pub fn save_plan(gltf_format: &str, binary_len: usize,
                 embed_buffers: bool) -> SavePlan {
    if gltf_format == "GLB" {
        SavePlan::Glb
    } else {
        SavePlan::Text { write_binary_file: binary_len > 0 && !embed_buffers }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glb_layout() {
        let glb = assemble_glb(b"{}", &[1, 2, 3]);
        assert_eq!(&glb[0..4], b"glTF");
        assert_eq!(u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize,
                   glb.len());
        assert_eq!(&glb[16..20], b"JSON");
        assert_eq!(&glb[20..24], b"{}  ");
        assert_eq!(&glb[28..32], b"BIN\0");
        assert_eq!(glb.len(), 12 + 8 + 4 + 8 + 4);
    }
    #[test]
    fn glb_without_binary() {
        let glb = assemble_glb(b"{\"a\":1}", &[]);
        assert_eq!(glb.len(), 12 + 8 + 8);
    }
    #[test]
    fn key_ordering() {
        let ordered = order_top_level(vec![("buffers", 1), ("asset", 2),
                                           ("nodes", 3)]);
        assert_eq!(ordered.iter().map(|e| e.0).collect::<Vec<_>>(),
                   vec!["asset", "nodes", "buffers"]);
    }
}
