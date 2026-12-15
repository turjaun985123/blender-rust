//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! glTF importer: file reading, GLB chunks, checks, buffer loading.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/imp/gltf2_io_gltf.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 211;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: JSON parsing and gltf_from_dict delegated to caller (GLB container parsing, version/extension checks, buffer/URI loading incl. base64 modelled over plain data)";

use std::collections::HashMap;

pub const HOOK_LOAD_BUFFER_BEFORE: &str = "load_buffer_before_hook";
pub const HOOK_LOAD_BUFFER_AFTER: &str = "load_buffer_after_hook";
pub const GLB_MAGIC: &[u8; 4] = b"glTF";
pub const GLB_VERSION: u32 = 2;
pub const GLB_HEADER_SIZE: usize = 12;

/// Extensions this add-on version manages, in original order.
pub const EXTENSIONS_MANAGED: &[&str] = &[
    "KHR_materials_pbrSpecularGlossiness", "KHR_lights_punctual",
    "KHR_materials_unlit", "KHR_texture_transform",
    "KHR_materials_clearcoat", "KHR_mesh_quantization",
    "EXT_meshopt_compression", "KHR_meshopt_compression",
    "EXT_mesh_gpu_instancing", "KHR_draco_mesh_compression",
    "KHR_materials_variants", "KHR_materials_emissive_strength",
    "KHR_materials_transmission", "KHR_materials_specular",
    "KHR_materials_sheen", "KHR_materials_ior",
    "KHR_animation_pointer", "KHR_materials_volume",
    "EXT_texture_webp", "KHR_texture_basisu",
    "KHR_materials_anisotropy", "KHR_materials_dispersion",
    "KHR_materials_iridescence", "KHR_node_visibility",
    "KHR_gaussian_splatting",
];

/// Managed list plus required extensions declared by user extensions.
pub fn extensions_managed(custom_required: &[&str]) -> Vec<String> {
    let mut managed: Vec<String> =
        EXTENSIONS_MANAGED.iter().map(|s| s.to_string()).collect();
    for ext in custom_required { managed.push(ext.to_string()); }
    managed
}

/// checks(): required extensions must be used and managed; used but
/// unmanaged extensions are non-blocking.
pub fn checks(extensions_required: Option<&[String]>,
              extensions_used: Option<&[String]>,
              managed: &[String]) -> Result<(), String> {
    if let Some(required) = extensions_required {
        for extension in required {
            if !extensions_used.map(|u| u.contains(extension)).unwrap_or(false) {
                return Err("Extension required must be in Extension Used too".into());
            }
            if !managed.contains(extension) {
                return Err(format!(
                    "Extension {extension} is not available on this addon version"));
            }
        }
    }
    Ok(())
}

/// check_version(), run before gltf_from_dict.
pub fn check_version(has_asset: bool, version: Option<&str>) -> Result<(), String> {
    if !has_asset { return Err("Bad glTF: no asset in json".into()); }
    match version {
        None => Err("Bad glTF: no version".into()),
        Some("2.0") => Ok(()),
        Some(v) => Err(format!("glTF version must be 2.0; got {v}")),
    }
}

/// JSON constants NaN/Infinity/-Infinity are rejected (bad_constant).
pub fn reject_bad_constants(json_text: &str) -> Result<(), String> {
    for constant in ["NaN", "Infinity", "-Infinity"] {
        if json_text.contains(constant) {
            return Err(format!("Bad glTF: json contained {constant}"));
        }
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlbParts {
    pub json: Vec<u8>,
    pub binary: Option<Vec<u8>>,
}

pub fn load_chunk(content: &[u8], offset: usize)
    -> Result<([u8; 4], usize, &[u8], usize), String> {
    if content.len() < offset + 8 {
        return Err("Bad GLB: truncated chunk header".into());
    }
    let length = u32::from_le_bytes(
        content[offset..offset + 4].try_into().unwrap()) as usize;
    let chunk_type: [u8; 4] = content[offset + 4..offset + 8].try_into().unwrap();
    let start = offset + 8;
    let end = (start + length).min(content.len());
    Ok((chunk_type, length, &content[start..end], start + length))
}

pub fn load_glb(content: &[u8]) -> Result<GlbParts, String> {
    if content.len() < GLB_HEADER_SIZE || &content[0..4] != GLB_MAGIC {
        return Err("This file is not a glTF/glb file".into());
    }
    let version = u32::from_le_bytes(content[4..8].try_into().unwrap());
    if version != GLB_VERSION {
        return Err(format!("GLB version must be 2; got {version}"));
    }
    let file_size = u32::from_le_bytes(content[8..12].try_into().unwrap()) as usize;
    if file_size != content.len() {
        return Err("Bad GLB: file size doesn't match".into());
    }
    let (chunk_type, length, json_bytes, offset) =
        load_chunk(content, GLB_HEADER_SIZE)?;
    if &chunk_type != b"JSON" {
        return Err("Bad GLB: first chunk not JSON".into());
    }
    if length != json_bytes.len() {
        return Err("Bad GLB: length of json chunk doesn't match".into());
    }
    let mut binary = None;
    if offset < content.len() {
        let (chunk_type, length, data, _) = load_chunk(content, offset)?;
        if &chunk_type == b"BIN\0" {
            if length != data.len() {
                return Err("Bad GLB: length of BIN chunk doesn't match".into());
            }
            binary = Some(data.to_vec());
        }
    }
    Ok(GlbParts { json: json_bytes.to_vec(), binary })
}

pub fn is_glb(content: &[u8]) -> bool {
    content.len() >= 4 && &content[0..4] == GLB_MAGIC
}

/// Data URI payload after `;base64,`, if this is a base64 data URI.
pub fn data_uri_payload(uri: &str) -> Option<&str> {
    if !uri.starts_with("data:") { return None; }
    let sep = ";base64,";
    uri.find(sep).map(|idx| &uri[idx + sep.len()..])
}

pub fn base64_decode(input: &str) -> Option<Vec<u8>> {
    fn val(b: u8) -> Option<u32> {
        Some(match b {
            b'A'..=b'Z' => (b - b'A') as u32,
            b'a'..=b'z' => (b - b'a' + 26) as u32,
            b'0'..=b'9' => (b - b'0' + 52) as u32,
            b'+' => 62, b'/' => 63,
            _ => return None,
        })
    }
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out = Vec::new();
    for chunk in clean.chunks(4) {
        if chunk.len() < 2 { return None; }
        let mut acc = 0u32;
        let mut pads = 0;
        for &b in chunk {
            acc <<= 6;
            if b == b'=' { pads += 1; } else { acc |= val(b)?; }
        }
        acc <<= 6 * (4 - chunk.len());
        out.push((acc >> 16) as u8);
        if chunk.len() > 2 && pads < 2 { out.push((acc >> 8) as u8); }
        if chunk.len() > 3 && pads < 1 { out.push(acc as u8); }
    }
    Some(out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BufferSource {
    Uri(String),
    GlbBinary,
    /// Hook supplied the data, or nothing available.
    HookOrNone,
}
pub fn buffer_source(uri: Option<&str>, buffer_idx: usize,
                     has_glb_buffer: bool, hook_data: bool) -> BufferSource {
    if hook_data { return BufferSource::HookOrNone; }
    if let Some(uri) = uri {
        if !uri.is_empty() { return BufferSource::Uri(uri.to_string()); }
    }
    if buffer_idx == 0 && has_glb_buffer {
        BufferSource::GlbBinary
    } else {
        BufferSource::HookOrNone
    }
}

/// Importer state fields with their initial values.
#[derive(Debug, Default)]
pub struct ImporterState {
    pub glb_buffer: Option<Vec<u8>>,
    pub buffers: HashMap<usize, Option<Vec<u8>>>,
    pub accessor_cache: HashMap<usize, Vec<Vec<f64>>>,
    pub decode_accessor_cache: HashMap<usize, Vec<Vec<f64>>>,
    pub variant_mapping: HashMap<String, String>,
}
pub const DEFAULT_LOGLEVEL_CRITICAL: i64 = 50;

#[cfg(test)]
mod tests {
    use super::*;
    fn make_glb(json: &[u8], bin: Option<&[u8]>) -> Vec<u8> {
        let mut out = Vec::new();
        let json_padded = json.len() + (4 - json.len() % 4) % 4;
        let bin_padded = bin.map(|b| b.len() + (4 - b.len() % 4) % 4).unwrap_or(0);
        let total = 12 + 8 + json_padded
            + if bin.is_some() { 8 + bin_padded } else { 0 };
        out.extend_from_slice(b"glTF");
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&(total as u32).to_le_bytes());
        out.extend_from_slice(&(json_padded as u32).to_le_bytes());
        out.extend_from_slice(b"JSON");
        out.extend_from_slice(json);
        out.extend(std::iter::repeat(b' ').take(json_padded - json.len()));
        if let Some(bin) = bin {
            out.extend_from_slice(&(bin_padded as u32).to_le_bytes());
            out.extend_from_slice(b"BIN\0");
            out.extend_from_slice(bin);
            out.extend(std::iter::repeat(0).take(bin_padded - bin.len()));
        }
        out
    }
    #[test]
    fn glb_round_trip() {
        let glb = make_glb(b"{}", Some(&[1, 2, 3]));
        let parts = load_glb(&glb).unwrap();
        assert_eq!(&parts.json[..2], b"{}");
        assert_eq!(parts.binary.unwrap()[..3], [1, 2, 3]);
        assert!(load_glb(b"nope").is_err());
    }
    #[test]
    fn extension_checks() {
        let managed = extensions_managed(&[]);
        assert!(checks(Some(&["KHR_lights_punctual".into()]),
                       Some(&["KHR_lights_punctual".into()]), &managed).is_ok());
        assert!(checks(Some(&["KHR_lights_punctual".into()]),
                       Some(&[]), &managed).is_err());
        assert!(checks(Some(&["EXT_unknown".into()]),
                       Some(&["EXT_unknown".into()]), &managed).is_err());
    }
    #[test]
    fn base64_and_data_uri() {
        assert_eq!(base64_decode("aGk="), Some(b"hi".to_vec()));
        assert_eq!(data_uri_payload("data:application/octet-stream;base64,aGk="),
                   Some("aGk="));
        assert_eq!(data_uri_payload("buffer.bin"), None);
    }
}
