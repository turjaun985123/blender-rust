//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Texture export: EXT_texture_webp / KHR_texture_basisu extension
//! decision table, PNG-fallback source swapping, group-path string
//! encoding for sampler lookup. Image encoding itself (bpy image
//! data) is the named omission; every branch decision is modelled.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/material/texture.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 388;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy image encoding/IO omitted (webp/ktx2 extension decision table, fallback source swap and group-path encoding modelled over plain data)";

pub const HOOK: &str = "gather_texture_hook";
pub const GROUP_SEP: &str = "##~~gltf-sep~~##";
pub const GROUP_INSIDE_SEP: &str = "##~~gltf-inside-sep~~##";
pub const MULTI_NODE_SAMPLER_WARNING: &str =
    "More than one shader node tex image used for a texture. The resulting glTF sampler will behave like the first shader node tex image.";
pub const EMPTY_IMAGE_WARNING: &str = "Image data is empty, not exporting image";

/// Export settings driving the decision table.
#[derive(Debug, Clone, PartialEq)]
pub struct TextureSettings {
    /// gltf_image_format: "NONE" | "AUTO" | "WEBP" | "KTX2" | ...
    pub image_format: String,
    pub keep_original_textures: bool,
    pub add_compressed_images: bool,
    /// gltf_compressed_images_type: "WEBP" | "KTX2"
    pub compressed_type: String,
    pub compressed_fallback: bool,
    /// gltf_format == "GLTF_SEPARATE"
    pub separate: bool,
}

/// `__filter_texture`: no textures when image format is NONE.
/// (Original returns None/True; both falsy/truthy as here.)
pub fn filter_texture(settings: &TextureSettings) -> bool {
    settings.image_format != "NONE"
}

/// One compressed-format extension outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtSource {
    /// Extension absent.
    None,
    /// Extension source is the original source image.
    OriginalSource,
    /// Extension source is a newly encoded compressed image.
    NewlyEncoded,
    /// Extension source is the pre-made webp/ktx2 fallback image.
    PreMade,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtensionDecision {
    pub webp: ExtSource,
    pub webp_required: bool,
    pub ktx2: ExtSource,
    pub ktx2_required: bool,
    pub remove_source: bool,
    /// Encoding a new compressed image is required (webp / ktx2).
    pub encode_webp: bool,
    pub encode_ktx2: bool,
}

/// `__gather_extensions` decision table. `source_mime` is the main
/// source image mime (None = no source); `has_webp_image` /
/// `has_ktx2_image` are the pre-made alternates from gather_source.
pub fn gather_extensions_decision(
    s: &TextureSettings,
    source_mime: Option<&str>,
    has_webp_image: bool,
    has_ktx2_image: bool,
) -> ExtensionDecision {
    let mut d = ExtensionDecision {
        webp: ExtSource::None,
        webp_required: false,
        ktx2: ExtSource::None,
        ktx2_required: false,
        remove_source: false,
        encode_webp: false,
        encode_ktx2: false,
    };
    let is_webp = source_mime == Some("image/webp");
    let is_ktx2 = source_mime == Some("image/ktx2");
    let has_source = source_mime.is_some();

    if s.keep_original_textures && is_webp {
        d.webp = ExtSource::OriginalSource;
        d.remove_source = true;
        d.webp_required = true;
    }
    if s.keep_original_textures && is_ktx2 {
        d.ktx2 = ExtSource::OriginalSource;
        d.remove_source = true;
        d.ktx2_required = true;
    }
    if s.image_format == "WEBP" {
        d.webp = ExtSource::OriginalSource;
        d.remove_source = true;
        d.webp_required = true;
    }
    if s.image_format == "KTX2" {
        d.ktx2 = ExtSource::OriginalSource;
        d.remove_source = true;
        d.ktx2_required = true;
    }
    if s.image_format != "WEBP"
        && s.add_compressed_images
        && s.compressed_type == "WEBP"
        && has_source
        && !is_webp
    {
        d.encode_webp = true;
        d.webp = ExtSource::NewlyEncoded;
    }
    if s.image_format != "KTX2"
        && s.add_compressed_images
        && s.compressed_type == "KTX2"
        && has_source
        && !is_ktx2
    {
        d.encode_ktx2 = true;
        d.ktx2 = ExtSource::NewlyEncoded;
    }
    if s.image_format != "WEBP" && is_webp && !s.compressed_fallback {
        d.webp = ExtSource::OriginalSource;
        d.remove_source = true;
        d.webp_required = true;
    }
    if s.image_format != "KTX2" && is_ktx2 && !s.compressed_fallback {
        d.ktx2 = ExtSource::OriginalSource;
        d.remove_source = true;
        d.ktx2_required = true;
    }
    if s.image_format != "WEBP" && has_webp_image && s.compressed_fallback {
        d.webp = ExtSource::PreMade;
    }
    if s.image_format != "KTX2" && has_ktx2_image && s.compressed_fallback {
        d.ktx2 = ExtSource::PreMade;
    }
    d
}

/// Extension names present for a decision, in original insert order.
pub fn extension_names(d: &ExtensionDecision) -> Vec<(&'static str, bool)> {
    let mut v = Vec::new();
    if d.webp != ExtSource::None {
        v.push(("EXT_texture_webp", d.webp_required));
    }
    if d.ktx2 != ExtSource::None {
        v.push(("KHR_texture_basisu", d.ktx2_required));
    }
    v
}

/// `__gather_source` fallback swap: a kept-format-mismatched
/// webp/ktx2 source gets a PNG main source, original demoted to
/// the extension alternate. Without fallback it stays main.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceOutcome {
    AsIs,
    PngMainWebpAlternate,
    PngMainKtx2Alternate,
}

pub fn gather_source_outcome(s: &TextureSettings, source_mime: Option<&str>) -> SourceOutcome {
    if !s.keep_original_textures && s.compressed_fallback {
        if s.image_format != "KTX2" && source_mime == Some("image/ktx2") {
            return SourceOutcome::PngMainKtx2Alternate;
        }
        if s.image_format != "WEBP" && source_mime == Some("image/webp") {
            return SourceOutcome::PngMainWebpAlternate;
        }
    }
    SourceOutcome::AsIs
}

/// Final texture validity: missing source is only acceptable when
/// the source was deliberately removed into an extension.
pub fn texture_is_valid(has_source: bool, remove_source: bool) -> bool {
    has_source || remove_source
}

/// Encode the group path as the cache-key string `__gather_sampler`
/// builds: material name, then per group node
/// `sep + (tree-or-group name) + inside-sep + node name`.
/// `group_entries` are (owner name, node name) for path[1..], with
/// the first owner's name being the root tree name (original quirk).
pub fn encode_group_path(material_name: &str, group_entries: &[(String, String)]) -> String {
    let mut out = material_name.to_string();
    for (owner, node) in group_entries {
        out.push_str(GROUP_SEP);
        out.push_str(owner);
        out.push_str(GROUP_INSIDE_SEP);
        out.push_str(node);
    }
    out
}

/// Decode side (sampler.py): split into material name and
/// (owner, node) pairs. Empty string means inline node tree.
pub fn decode_group_path(s: &str) -> Option<(String, Vec<(String, String)>)> {
    if s.is_empty() {
        return None;
    }
    let mut parts = s.split(GROUP_SEP);
    let material = parts.next()?.to_string();
    let mut entries = Vec::new();
    for part in parts {
        let mut it = part.splitn(2, GROUP_INSIDE_SEP);
        let owner = it.next()?.to_string();
        let node = it.next()?.to_string();
        entries.push((owner, node));
    }
    Some((material, entries))
}

/// Where an encoded image lands: separate file URI vs buffer view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImagePlacement {
    SeparateUri,
    BufferView,
}

pub fn image_placement(separate: bool) -> ImagePlacement {
    if separate {
        ImagePlacement::SeparateUri
    } else {
        ImagePlacement::BufferView
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> TextureSettings {
        TextureSettings {
            image_format: "AUTO".into(),
            keep_original_textures: false,
            add_compressed_images: false,
            compressed_type: "WEBP".into(),
            compressed_fallback: true,
            separate: false,
        }
    }

    #[test]
    fn webp_format_requires_extension() {
        let mut s = settings();
        s.image_format = "WEBP".into();
        let d = gather_extensions_decision(&s, Some("image/png"), false, false);
        assert!(d.remove_source && d.webp_required);
        assert_eq!(extension_names(&d), vec![("EXT_texture_webp", true)]);
    }

    #[test]
    fn fallback_swap_and_group_path() {
        let s = settings();
        assert_eq!(
            gather_source_outcome(&s, Some("image/webp")),
            SourceOutcome::PngMainWebpAlternate
        );
        let enc = encode_group_path("Mat", &[("Tree".into(), "Group".into())]);
        let (mat, entries) = decode_group_path(&enc).unwrap();
        assert_eq!(mat, "Mat");
        assert_eq!(entries, vec![("Tree".to_string(), "Group".to_string())]);
        assert!(decode_group_path("").is_none());
    }
}
