//! Rust port of `io_scene_gltf2/__init__.py`: add-on metadata, the full
//! import/export operator property definitions, panel layout tables,
//! registration lists, and the export-settings derivation (extracted as
//! ordered assignments with their conditions, evaluated by
//! `derive_export_settings`).

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/__init__.py";
pub const ORIGINAL_LINES: u32 = 2406;
pub const STATUS: &str = "written-partial: bpy operator execution / file-browser UI (property, panel and registration tables extracted fully; settings derivation implemented)";

use std::collections::HashMap;

pub const BL_INFO_NAME: &str = "glTF 2.0 format";
pub const BL_INFO_AUTHOR: &str = "Blender Foundation, Khronos Group";
pub const BL_INFO_VERSION: (u32, u32, u32) = (5, 4, 24);
pub const BL_INFO_BLENDER: (u32, u32, u32) = (5, 3, 0);
pub const BL_INFO_LOCATION: &str = "File > Import-Export";
pub const BL_INFO_DESCRIPTION: &str = "Import-Export as glTF 2.0";
pub const BL_INFO_DOC_URL: &str = "{BLENDER_MANUAL_URL}/addons/import_export/scene_gltf2.html";
pub const BL_INFO_TRACKER_URL: &str = "https://github.com/KhronosGroup/glTF-Blender-IO/issues/";
pub const BL_INFO_SUPPORT: &str = "OFFICIAL";
pub const BL_INFO_CATEGORY: &str = "Import-Export";

pub fn get_version_string() -> String {
    format!("{}.{}.{}", BL_INFO_VERSION.0, BL_INFO_VERSION.1, BL_INFO_VERSION.2)
}

/// `ensure_filepath_matches_export_format`.
pub fn ensure_filepath_matches_export_format(filepath: &str, export_format: &str) -> String {
    let filename = filepath.rsplit('/').next().unwrap_or(filepath);
    if filename.is_empty() {
        return filepath.to_string();
    }
    let (stem, ext) = match filename.rfind('.') {
        Some(idx) if idx > 0 => (&filename[..idx], &filename[idx..]),
        Some(_) => ("", filename),
        None => (filename, ""),
    };
    let _ = stem;
    let desired_ext = if export_format == "GLB" { ".glb" } else { ".gltf" };
    let ext_lower = ext.to_ascii_lowercase();
    if ext_lower != ".glb" && ext_lower != ".gltf" {
        format!("{filepath}{desired_ext}")
    } else if ext_lower != desired_ext {
        format!("{}{desired_ext}", &filepath[..filepath.len() - ext.len()])
    } else {
        filepath.to_string()
    }
}

pub fn filter_glob_for_format(export_format: &str) -> &'static str {
    if export_format == "GLB" { "*.glb" } else { "*.gltf" }
}

/// `get_format_items`; the embedded format appears only when the
/// add-on preference allows it.
pub fn get_format_items(allow_embedded_format: bool) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut items = vec![
        ("GLB", "glTF Binary (.glb)",
         "Exports a single file, with all data packed in binary form. Most efficient and portable, but more difficult to edit later"),
        ("GLTF_SEPARATE", "glTF Separate (.gltf + .bin + textures)",
         "Exports multiple files, with separate JSON, binary and texture data. Easiest to edit later"),
    ];
    if allow_embedded_format {
        items.push(("GLTF_EMBEDDED", "glTF Embedded (.gltf)",
                    "Exports a single file, with all data packed in JSON. Less efficient than binary, but easier to edit later"));
    }
    items
}

/// `set_debug_log`: Blender debug value -> logging level name.
pub fn set_debug_log(debug_value: i64) -> &'static str {
    match debug_value {
        1 => "WARNING",
        2 => "ERROR",
        3 => "CRITICAL",
        4 => "DEBUG",
        _ => "INFO",
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropDefault {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(&'static str),
}

#[derive(Clone, Copy, Debug)]
pub struct PropDef {
    pub owner: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub default: PropDefault,
    pub items: &'static [(&'static str, &'static str, &'static str)],
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub subtype: &'static str,
    pub options: &'static str,
    pub update: &'static str,
    pub pointer_type: &'static str,
}

/// Every operator/preference property, in declaration order.
pub const PROPERTIES: &[PropDef] = &[
    PropDef { owner: "ConvertGLTF2_Base", name: "export_import_convert_lighting_mode", kind: "EnumProperty", label: "Lighting Mode", description: "Optional backwards compatibility for non-standard render engines. Applies to lights", default: PropDefault::Str("SPEC"), items: &[("SPEC", "Standard", "Physically-based glTF lighting units (cd, lx, nt)"), ("COMPAT", "Unitless", "Non-physical, unitless lighting. Useful when exposure controls are not available"), ("RAW", "Raw (Deprecated)", "Blender lighting strengths with no conversion")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "gltf_export_id", kind: "StringProperty", label: "Identifier", description: "Identifier of caller (in case of add-on calling this exporter). Can be useful in case of Extension added by other add-ons", default: PropDefault::Str(""), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_use_gltfpack", kind: "BoolProperty", label: "Use Gltfpack", description: "Use gltfpack to simplify the mesh and/or compress its textures", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gltfpack_tc", kind: "BoolProperty", label: "KTX2 Compression", description: "Convert all textures to KTX2 with BasisU supercompression", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gltfpack_tq", kind: "IntProperty", label: "Texture Encoding Quality", description: "Texture encoding quality", default: PropDefault::Int(8), items: &[], min: Some(1.0), max: Some(10.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gltfpack_si", kind: "FloatProperty", label: "Mesh Simplification Ratio", description: "Simplify meshes targeting triangle count ratio", default: PropDefault::Float(1.0), items: &[], min: Some(0.0), max: Some(1.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gltfpack_sa", kind: "BoolProperty", label: "Aggressive Mesh Simplification", description: "Aggressively simplify to the target ratio disregarding quality", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gltfpack_slb", kind: "BoolProperty", label: "Lock Mesh Border Vertices", description: "Lock border vertices during simplification to avoid gaps on connected meshes", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gltfpack_vp", kind: "IntProperty", label: "Position Quantization", description: "Use N-bit quantization for positions", default: PropDefault::Int(14), items: &[], min: Some(1.0), max: Some(16.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gltfpack_vt", kind: "IntProperty", label: "Texture Coordinate Quantization", description: "Use N-bit quantization for texture coordinates", default: PropDefault::Int(12), items: &[], min: Some(1.0), max: Some(16.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gltfpack_vn", kind: "IntProperty", label: "Normal/Tangent Quantization", description: "Use N-bit quantization for normals and tangents", default: PropDefault::Int(8), items: &[], min: Some(1.0), max: Some(16.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gltfpack_vc", kind: "IntProperty", label: "Vertex Color Quantization", description: "Use N-bit quantization for colors", default: PropDefault::Int(8), items: &[], min: Some(1.0), max: Some(16.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gltfpack_vpi", kind: "EnumProperty", label: "Vertex Position Attributes", description: "Type to use for vertex position attributes", default: PropDefault::Str("Integer"), items: &[("Integer", "Integer", "Use integer attributes for positions"), ("Normalized", "Normalized", "Use normalized attributes for positions"), ("Floating-point", "Floating-point", "Use floating-point attributes for positions")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gltfpack_noq", kind: "BoolProperty", label: "Disable Quantization", description: "Disable quantization; produces much larger glTF files with no extensions", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gltfpack_kn", kind: "BoolProperty", label: "Keep Named Nodes", description: "Restrict some optimization to keep named nodes and meshes attached to named nodes so that named nodes can be transformed externally", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_format", kind: "EnumProperty", label: "Format", description: "Output format. Binary is most efficient, but JSON may be easier to edit later", default: PropDefault::Int(0), items: &[], min: None, max: None, subtype: "", options: "", update: "on_export_format_changed", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "ui_tab", kind: "EnumProperty", label: "ui_tab", description: "Export setting categories", default: PropDefault::None, items: &[("GENERAL", "General", "General settings"), ("MESHES", "Meshes", "Mesh settings"), ("OBJECTS", "Objects", "Object settings"), ("ANIMATION", "Animation", "Animation settings")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_copyright", kind: "StringProperty", label: "Copyright", description: "Legal rights and conditions for the model", default: PropDefault::Str(""), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_image_format", kind: "EnumProperty", label: "Images", description: "Output format for images. PNG is lossless and generally preferred, but JPEG might be preferable for web applications due to the smaller file size. Alternatively they can be omitted if they are not needed", default: PropDefault::Str("AUTO"), items: &[("AUTO", "Automatic", "Save PNGs as PNGs, JPEGs as JPEGs, WebPs as WebPs. For other formats, use PNG"), ("JPEG", "JPEG Format (.jpg)", "Save images as JPEGs. (Images that need alpha are saved as PNGs though.) Be aware of a possible loss in quality"), ("WEBP", "WebP Format", "Save images as WebPs as main image (no fallback)"), ("NONE", "None", "Don't export images")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_image_add_compressed_images", kind: "BoolProperty", label: "Create Compressed Images", description: "Creates compressed textures (WebP or KTX2)for every texture. For already compressed textures, nothing happens", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_compressed_images_fallback", kind: "BoolProperty", label: "Compressed Images Fallback", description: "For all compressed textures (WebP or KTX2), create a PNG fallback texture", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_compressed_images_type", kind: "EnumProperty", label: "Compressed Images Type", description: "Choose the format for compressed textures fallback (WebP or KTX2 with BasisU supercompression)", default: PropDefault::Str("WEBP"), items: &[("WEBP", "WebP", "Use WebP format for compressed textures"), ("KTX2", "KTX2", "Use KTX2 format with BasisU supercompression for compressed textures")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_use_ktx_compression", kind: "BoolProperty", label: "Zstandard Compression", description: "Enable Zstandard compression for (UASTC) non-color KTX2 textures", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_ktx_zstd_level", kind: "IntProperty", label: "Zstandard Compression Level", description: "Set the Zstandard compression level for (UASTC) non-color KTX2 textures (1 is fastest/lowest ratio, 22 is slowest/highest ratio)", default: PropDefault::Int(1), items: &[], min: Some(1.0), max: Some(22.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_texture_dir", kind: "StringProperty", label: "Textures", description: "Folder to place texture files in. Relative to the .gltf file", default: PropDefault::Str(""), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_jpeg_quality", kind: "IntProperty", label: "JPEG Quality", description: "Quality of JPEG export", default: PropDefault::Int(75), items: &[], min: Some(0.0), max: Some(100.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_image_quality", kind: "IntProperty", label: "Image Quality", description: "Quality of image export", default: PropDefault::Int(75), items: &[], min: Some(0.0), max: Some(100.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_keep_originals", kind: "BoolProperty", label: "Keep Original", description: "Keep original textures files if possible. WARNING: if you use more than one texture, where pbr standard requires only one, only one texture will be used. This can lead to unexpected results", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_texcoords", kind: "BoolProperty", label: "UVs", description: "Export UVs (texture coordinates) with meshes", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_normals", kind: "BoolProperty", label: "Normals", description: "Export vertex normals with meshes", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gn_mesh", kind: "BoolProperty", label: "Geometry Nodes Instances (Experimental)", description: "Export Geometry nodes instance meshes", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_meshopt_compression_enable", kind: "BoolProperty", label: "Meshopt Compression", description: "Compress mesh using Meshopt", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_meshopt_extension", kind: "EnumProperty", label: "Meshopt Extension", description: "Extension to use for meshopt compression", default: PropDefault::Str("EXT_meshopt_compression"), items: &[("EXT_meshopt_compression", "EXT_meshopt_compression", "Use EXT_meshopt_compression extension for mesh compression"), ("KHR_meshopt_compression", "KHR_meshopt_compression", "Use KHR_meshopt_compression extension for mesh compression")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_draco_mesh_compression_enable", kind: "BoolProperty", label: "Draco Mesh Compression", description: "Compress mesh using Draco", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_draco_mesh_compression_level", kind: "IntProperty", label: "Compression Level", description: "Compression level (0 = most speed, 6 = most compression, higher values currently not supported)", default: PropDefault::Int(6), items: &[], min: Some(0.0), max: Some(10.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_draco_position_quantization", kind: "IntProperty", label: "Position Quantization Bits", description: "Quantization bits for position values (0 = no quantization)", default: PropDefault::Int(14), items: &[], min: Some(0.0), max: Some(30.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_draco_normal_quantization", kind: "IntProperty", label: "Normal Quantization Bits", description: "Quantization bits for normal values (0 = no quantization)", default: PropDefault::Int(10), items: &[], min: Some(0.0), max: Some(30.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_draco_texcoord_quantization", kind: "IntProperty", label: "Texcoord Quantization Bits", description: "Quantization bits for texture coordinate values (0 = no quantization)", default: PropDefault::Int(12), items: &[], min: Some(0.0), max: Some(30.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_draco_color_quantization", kind: "IntProperty", label: "Color Quantization Bits", description: "Quantization bits for color values (0 = no quantization)", default: PropDefault::Int(10), items: &[], min: Some(0.0), max: Some(30.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_draco_generic_quantization", kind: "IntProperty", label: "Generic Quantization Bits", description: "Quantization bits for generic values like weights or joints (0 = no quantization)", default: PropDefault::Int(12), items: &[], min: Some(0.0), max: Some(30.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_tangents", kind: "BoolProperty", label: "Tangents", description: "Export vertex tangents with meshes", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_materials", kind: "EnumProperty", label: "Materials", description: "Export materials", default: PropDefault::Str("EXPORT"), items: &[("EXPORT", "Export", "Export all materials used by included objects"), ("PLACEHOLDER", "Placeholder", "Do not export materials, but write multiple primitive groups per mesh, keeping material slot information"), ("VIEWPORT", "Viewport", "Export minimal materials as defined in Viewport display properties"), ("NONE", "No Export", "Do not export materials, and combine mesh primitive groups, losing material slot information")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_unused_images", kind: "BoolProperty", label: "Unused Images", description: "Export images not assigned to any material", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_unused_textures", kind: "BoolProperty", label: "Prepare Unused Textures", description: "Export image texture nodes not assigned to any material. This feature is not standard and needs an external extension to be included in the glTF file", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_vertex_color", kind: "EnumProperty", label: "Use Vertex Color", description: "How to export vertex color", default: PropDefault::Str("MATERIAL"), items: &[("MATERIAL", "Material", "Export vertex color when used by material"), ("ACTIVE", "Active", "Export active vertex color"), ("NAME", "Name", "Export vertex color with this name"), ("NONE", "None", "Do not export vertex color")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_vertex_color_name", kind: "StringProperty", label: "Vertex Color Name", description: "Name of vertex color to export", default: PropDefault::Str("Color"), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_all_vertex_colors", kind: "BoolProperty", label: "Export All Vertex Colors", description: "Export all vertex colors, even if not used by any material. If no Vertex Color is used in the mesh materials, a fake COLOR_0 will be created, in order to keep material unchanged", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_active_vertex_color_when_no_material", kind: "BoolProperty", label: "Export Active Vertex Color When No Material", description: "When there is no material on object, export active vertex color", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_attributes", kind: "BoolProperty", label: "Attributes", description: "Export Attributes (when starting with underscore)", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "use_mesh_edges", kind: "BoolProperty", label: "Loose Edges", description: "Export loose edges as lines, using the material from the first material slot", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "use_mesh_vertices", kind: "BoolProperty", label: "Loose Points", description: "Export loose points as glTF points, using the material from the first material slot", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_pointclouds", kind: "BoolProperty", label: "Point Clouds", description: "Export point clouds", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_cameras", kind: "BoolProperty", label: "Cameras", description: "Export cameras", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "use_selection", kind: "BoolProperty", label: "Selected Objects", description: "Export selected objects only", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "use_visible", kind: "BoolProperty", label: "Visible Objects", description: "Export visible objects only", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "use_renderable", kind: "BoolProperty", label: "Renderable Objects", description: "Export renderable objects only", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "use_active_collection_with_nested", kind: "BoolProperty", label: "Include Nested Collections", description: "Include active collection and nested collections", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "use_active_collection", kind: "BoolProperty", label: "Active Collection", description: "Export objects in the active collection only", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "use_active_scene", kind: "BoolProperty", label: "Active Scene", description: "Export active scene only", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "collection", kind: "StringProperty", label: "Source Collection", description: "Export only objects from this collection (and its children)", default: PropDefault::Str(""), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "collection_center_mode", kind: "EnumProperty", label: "Collection Center", description: "Scene origin of exported collection", default: PropDefault::Str("WORLD_ORIGIN"), items: &[("WORLD_ORIGIN", "World Origin", "Export at world origin as scene origin"), ("CENTER_MASS", "Center of Mass", "Export at Collection center of mass of root objects of the collection"), ("OBJECT_POSITION", "Object Position", "Export at object position as scene origin"), ("INSTANCE_OFFSET", "Instance Offset", "Export at collection Instance Offset as scene origin")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "collection_center_object", kind: "StringProperty", label: "Center Object", description: "Object to use as exported scene origin", default: PropDefault::Str(""), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_extras", kind: "BoolProperty", label: "Custom Properties", description: "Export custom properties as glTF extras", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_yup", kind: "BoolProperty", label: "+Y Up", description: "Export using glTF convention, +Y up", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_apply", kind: "BoolProperty", label: "Apply Modifiers", description: "Apply modifiers (excluding Armatures) to mesh objects -WARNING: prevents exporting shape keys", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_shared_accessors", kind: "BoolProperty", label: "Shared Accessors", description: "Export Primitives using shared accessors for attributes", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_animations", kind: "BoolProperty", label: "Animations", description: "Exports active actions and NLA tracks as glTF animations", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_frame_range", kind: "BoolProperty", label: "Limit to Playback Range", description: "Clips animations to selected playback range", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_frame_step", kind: "IntProperty", label: "Sampling Rate", description: "How often to evaluate animated values (in frames)", default: PropDefault::Int(1), items: &[], min: Some(1.0), max: Some(120.0), subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_force_sampling", kind: "BoolProperty", label: "Always Sample Animations", description: "Apply sampling to all animations", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_sampling_interpolation_fallback", kind: "EnumProperty", label: "Sampling Interpolation Fallback", description: "Interpolation fallback for sampled animations, when the property is not keyed", default: PropDefault::Str("LINEAR"), items: &[("LINEAR", "Linear", "Linear interpolation between keyframes"), ("STEP", "Step", "No interpolation between keyframes")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_pointer_animation", kind: "BoolProperty", label: "Export Animation Pointer (Experimental)", description: "Export material, Light & Camera animation as Animation Pointer. Available only for baked animation mode 'NLA Tracks' and 'Scene'", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_animation_mode", kind: "EnumProperty", label: "Animation Mode", description: "Export Animation mode", default: PropDefault::Str("ACTIONS"), items: &[("ACTIONS", "Actions", "Export actions (actives and on NLA tracks) as separate animations"), ("ACTIVE_ACTIONS", "Active actions merged", "All the currently assigned actions become one glTF animation"), ("BROADCAST", "Broadcast actions", "Broadcast all compatible actions to all objects. Animated objects will get all actions compatible with them, others will get no animation at all"), ("NLA_TRACKS", "NLA Tracks", "Export individual NLA Tracks as separate animation"), ("SCENE", "Scene", "Export baked scene as a single animation")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_nla_strips_merged_animation_name", kind: "StringProperty", label: "Merged Animation Name", description: "Name of single glTF animation to be exported", default: PropDefault::Str("Animation"), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_def_bones", kind: "BoolProperty", label: "Export Deformation Bones Only", description: "Export Deformation bones only", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_hierarchy_flatten_bones", kind: "BoolProperty", label: "Flatten Bone Hierarchy", description: "Flatten Bone Hierarchy. Useful in case of non decomposable transformation matrix", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_hierarchy_flatten_objs", kind: "BoolProperty", label: "Flatten Object Hierarchy", description: "Flatten Object Hierarchy. Useful in case of non decomposable transformation matrix", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_armature_object_remove", kind: "BoolProperty", label: "Remove Armature Object", description: "Remove Armature object if possible. If Armature has multiple root bones, object will not be removed", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_leaf_bone", kind: "BoolProperty", label: "Add Leaf Bones", description: "Append a final bone to the end of each chain to specify last bone length (use this when you intend to edit the armature from exported data)", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_optimize_animation_size", kind: "BoolProperty", label: "Optimize Animation Size", description: "Reduce exported file size by removing duplicate keyframes", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_optimize_animation_keep_anim_armature", kind: "BoolProperty", label: "Force Keeping Channels for Bones", description: "If all keyframes are identical in a rig, force keeping the minimal animation. When off, all possible channels for the bones will be exported, even if empty (minimal animation, 2 keyframes)", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_optimize_animation_keep_anim_object", kind: "BoolProperty", label: "Force Keeping Channel for Objects", description: "If all keyframes are identical for object transformations, force keeping the minimal animation", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_optimize_disable_viewport", kind: "BoolProperty", label: "Disable Viewport for Other Objects", description: "When exporting animations, disable viewport for other objects, for performance", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_negative_frame", kind: "EnumProperty", label: "Negative Frames", description: "Negative Frames are slid or cropped", default: PropDefault::Str("SLIDE"), items: &[("SLIDE", "Slide", "Slide animation to start at frame 0"), ("CROP", "Crop", "Keep only frames above frame 0")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_anim_slide_to_zero", kind: "BoolProperty", label: "Set All glTF Animation Starting at 0", description: "Set all glTF animation starting at 0.0s. Can be useful for looping animations", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_bake_animation", kind: "BoolProperty", label: "Bake All Objects Animations", description: "Force exporting animation on every object. Can be useful when using constraints or driver. Also useful when exporting only selection", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_merge_animation", kind: "EnumProperty", label: "Merge Animation", description: "Merge Animations", default: PropDefault::Str("ACTION"), items: &[("NLA_TRACK", "NLA Track Names", "Merge by NLA Track Names"), ("ACTION", "Actions", "Merge by Actions"), ("NONE", "No Merge", "Do Not Merge Animations")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_anim_single_armature", kind: "BoolProperty", label: "Export all Armature Actions", description: "Export all actions, bound to a single armature. WARNING: Option does not support exports including multiple armatures", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_reset_pose_bones", kind: "BoolProperty", label: "Reset Pose Bones Between Actions", description: "Reset pose bones between each action exported. This is needed when some bones are not keyed on some animations", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_current_frame", kind: "BoolProperty", label: "Use Current Frame as Object Rest Transformations", description: "Export the scene in the current animation frame. When off, frame 0 is used as rest transformations for objects", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_rest_position_armature", kind: "BoolProperty", label: "Use Rest Position Armature", description: "Export armatures using rest position as joints' rest pose. When off, current frame pose is used as rest pose", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_anim_scene_split_object", kind: "BoolProperty", label: "Split Animation by Object", description: "Export Scene as seen in Viewport, But split animation by Object", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_skins", kind: "BoolProperty", label: "Skinning", description: "Export skinning (armature) data", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_influence_nb", kind: "IntProperty", label: "Bone Influences", description: "Choose how many Bone influences to export", default: PropDefault::Int(4), items: &[], min: Some(1.0), max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_all_influences", kind: "BoolProperty", label: "Include All Bone Influences", description: "Allow export of all joint vertex influences. Models may appear incorrectly in many viewers", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_morph", kind: "BoolProperty", label: "Shape Keys", description: "Export shape keys (morph targets)", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_morph_normal", kind: "BoolProperty", label: "Shape Key Normals", description: "Export vertex normals with shape keys (morph targets)", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_morph_tangent", kind: "BoolProperty", label: "Shape Key Tangents", description: "Export vertex tangents with shape keys (morph targets)", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_morph_animation", kind: "BoolProperty", label: "Shape Key Animations", description: "Export shape keys animations (morph targets)", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_morph_reset_sk_data", kind: "BoolProperty", label: "Reset Shape Keys Between Actions", description: "Reset shape keys between each action exported. This is needed when some SK channels are not keyed on some animations", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_lights", kind: "BoolProperty", label: "Punctual Lights", description: "Export directional, point, and spot lights. Uses \"KHR_lights_punctual\" glTF extension", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_try_sparse_sk", kind: "BoolProperty", label: "Use Sparse Accessor if Better", description: "Try using Sparse Accessor if it saves space", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_try_omit_sparse_sk", kind: "BoolProperty", label: "Omitting Sparse Accessor if Data is Empty", description: "Omitting Sparse Accessor if data is empty", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_gpu_instances", kind: "BoolProperty", label: "GPU Instances", description: "Export using EXT_mesh_gpu_instancing. Limited to children of a given Empty. Multiple materials might be omitted", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_khr_node_visibility", kind: "BoolProperty", label: "KHR Node Visibility", description: "Export node visibility using KHR_node_visibility extension", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_action_filter", kind: "BoolProperty", label: "Filter Actions", description: "Filter Actions to be exported", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "on_export_action_filter_changed", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_convert_animation_pointer", kind: "BoolProperty", label: "Convert TRS/Weights to Animation Pointer", description: "Export TRS and weights as Animation Pointer. Using KHR_animation_pointer extension", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_nla_strips", kind: "BoolProperty", label: "Group by NLA Track", description: "When on, multiple actions become part of the same glTF animation if they're pushed onto NLA tracks with the same name. When off, all the currently assigned actions become one glTF animation", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_original_specular", kind: "BoolProperty", label: "Export Original PBR Specular", description: "Export original glTF PBR Specular, instead of Blender Principled Shader Specular", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "will_save_settings", kind: "BoolProperty", label: "Remember Export Settings", description: "Store glTF export settings in the Blender project", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_hierarchy_full_collections", kind: "BoolProperty", label: "Full Collection Hierarchy", description: "Export full hierarchy, including intermediate collections", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_extra_animations", kind: "BoolProperty", label: "Prepare Extra Animations", description: "Export additional animations.\nThis feature is not standard and needs an external extension to be included in the glTF file", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2_Base", name: "export_loglevel", kind: "IntProperty", label: "Log Level", description: "Log Level", default: PropDefault::Int(-1), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ExportGLTF2", name: "filter_glob", kind: "StringProperty", label: "", description: "", default: PropDefault::Str("*.glb"), items: &[], min: None, max: None, subtype: "", options: "{'HIDDEN'}", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "filter_glob", kind: "StringProperty", label: "", description: "", default: PropDefault::Str("*.glb;*.gltf"), items: &[], min: None, max: None, subtype: "", options: "{'HIDDEN'}", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "directory", kind: "StringProperty", label: "", description: "", default: PropDefault::None, items: &[], min: None, max: None, subtype: "DIR_PATH", options: "{'HIDDEN', 'SKIP_PRESET'}", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "files", kind: "CollectionProperty", label: "File Path", description: "", default: PropDefault::None, items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "bpy.types.OperatorFileListElement" },
    PropDef { owner: "ImportGLTF2", name: "loglevel", kind: "IntProperty", label: "Log Level", description: "Log Level", default: PropDefault::None, items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "import_pack_images", kind: "BoolProperty", label: "Pack Images", description: "Pack all images into .blend file", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "merge_vertices", kind: "BoolProperty", label: "Merge Vertices", description: "The glTF format requires discontinuous normals, UVs, and other vertex attributes to be stored as separate vertices, as required for rendering on typical graphics hardware. This option attempts to combine co-located vertices where possible. Currently cannot combine verts with different normals", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "import_shading", kind: "EnumProperty", label: "Shading", description: "How normals are computed during import", default: PropDefault::Str("NORMALS"), items: &[("NORMALS", "Use Normal Data", ""), ("FLAT", "Flat Shading", ""), ("SMOOTH", "Smooth Shading", "")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "bone_heuristic", kind: "EnumProperty", label: "Bone Dir", description: "Heuristic for placing bones. Tries to make bones pretty", default: PropDefault::Str("BLENDER"), items: &[("BLENDER", "Blender (best for import/export round trip)", "Good for re-importing glTFs exported from Blender, and re-exporting glTFs to glTFs after Blender editing. Bone tips are placed on their local +Y axis (in glTF space)"), ("TEMPERANCE", "Temperance (average)", "Decent all-around strategy. A bone with one child has its tip placed on the local axis closest to its child"), ("FORTUNE", "Fortune (may look better, less accurate)", "Might look better than Temperance, but also might have errors. A bone with one child has its tip placed at its child's root. Non-uniform scalings may get messed up though, so beware")], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "disable_bone_shape", kind: "BoolProperty", label: "Disable Bone Shape", description: "Do not create bone shapes", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "bone_shape_scale_factor", kind: "FloatProperty", label: "Bone Shape Scale", description: "Scale factor for bone shapes", default: PropDefault::Float(1.0), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "guess_original_bind_pose", kind: "BoolProperty", label: "Guess Original Bind Pose", description: "Try to guess the original bind pose for skinned meshes from the inverse bind matrices. When off, use default/rest pose as bind pose", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "import_webp_texture", kind: "BoolProperty", label: "Import WebP Textures", description: "If a texture exists in WebP format, loads the WebP texture instead of the fallback PNG/JPEG one", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "import_ktx_texture", kind: "BoolProperty", label: "Import KTX Textures", description: "If a texture exists in KTX format, loads the KTX texture instead of the fallback PNG/JPEG one", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "import_unused_materials", kind: "BoolProperty", label: "Import Unused Materials & Images", description: "Import materials & Images not assigned to any mesh", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "import_select_created_objects", kind: "BoolProperty", label: "Select Imported Objects", description: "Select created objects at the end of the import", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "import_scene_extras", kind: "BoolProperty", label: "Import Scene Extras", description: "Import scene extras as custom properties. Existing custom properties will be overwritten", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "import_scene_as_collection", kind: "BoolProperty", label: "Import Scene as Collection", description: "Import the scene as a collection", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "import_merge_material_slots", kind: "BoolProperty", label: "Merge Material Slot when possible", description: "Merge material slots when possible", default: PropDefault::Bool(true), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "ImportGLTF2", name: "import_point_as_pointcloud", kind: "BoolProperty", label: "Import Points as Point Cloud", description: "Import mesh with only POINTS primitives as Point Cloud objects", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "GLTF2_filter_action", name: "keep", kind: "BoolProperty", label: "Keep Animation", description: "", default: PropDefault::None, items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "GLTF2_filter_action", name: "action", kind: "PointerProperty", label: "", description: "", default: PropDefault::None, items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "bpy.types.Action" },
    PropDef { owner: "GLTF_AddonPreferences", name: "settings_node_ui", kind: "BoolProperty", label: "", description: "Displays glTF Material Output node in Shader Editor (Menu Add > Output)", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
    PropDef { owner: "GLTF_AddonPreferences", name: "KHR_materials_variants_ui", kind: "BoolProperty", label: "", description: "Displays glTF UI to manage material variants", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "gltf_variant_ui_update", pointer_type: "" },
    PropDef { owner: "GLTF_AddonPreferences", name: "animation_ui", kind: "BoolProperty", label: "", description: "Display glTF UI to manage animations", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "gltf_animation_ui_update", pointer_type: "" },
    PropDef { owner: "GLTF_AddonPreferences", name: "gltfpack_path_ui", kind: "StringProperty", label: "glTFpack file path", description: "Path to gltfpack binary", default: PropDefault::Str(""), items: &[], min: None, max: None, subtype: "FILE_PATH", options: "", update: "", pointer_type: "" },
    PropDef { owner: "GLTF_AddonPreferences", name: "allow_embedded_format", kind: "BoolProperty", label: "Allow glTF Embedded format", description: "Allow glTF Embedded format", default: PropDefault::Bool(false), items: &[], min: None, max: None, subtype: "", options: "", update: "", pointer_type: "" },
];

#[derive(Clone, Copy, Debug)]
pub struct PanelDef {
    pub owner: &'static str,
    pub function: &'static str,
    pub panel_ids: &'static [&'static str],
    pub props: &'static [&'static str],
    pub labels: &'static [&'static str],
    pub operators: &'static [&'static str],
}

/// Panel/draw layout: properties shown, in draw order, per panel.
pub const PANELS: &[PanelDef] = &[
    PanelDef { owner: "", function: "export_main", panel_ids: &[], props: &["export_format", "export_copyright", "export_keep_originals", "will_save_settings", "export_texture_dir"], labels: &["This is the least efficient of the available forms, and should only be used when required."], operators: &[] },
    PanelDef { owner: "", function: "export_panel_collection", panel_ids: &["GLTF_export_collection"], props: &["collection_center_mode", "objects"], labels: &["Collection"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_include", panel_ids: &["GLTF_export_include"], props: &["export_extras", "export_cameras", "export_lights", "use_selection", "use_visible", "use_renderable", "use_active_collection", "use_active_scene", "use_active_collection_with_nested"], labels: &["Include"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_transform", panel_ids: &["GLTF_export_transform"], props: &["export_yup"], labels: &["Transform"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_data", panel_ids: &["GLTF_export_data"], props: &[], labels: &["Data"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_data_scene_graph", panel_ids: &["GLTF_export_data_scene_graph"], props: &["export_gn_mesh", "export_hierarchy_flatten_objs", "export_hierarchy_full_collections"], labels: &["Scene Graph"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_data_scene_graph_extensions", panel_ids: &["GLTF_export_data_scene_graph_extensions"], props: &["export_gpu_instances", "export_khr_node_visibility"], labels: &["Scene Graph Extensions"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_data_mesh", panel_ids: &["GLTF_export_data_mesh", "GLTF_export_data_material_vertex_color"], props: &["export_apply", "export_texcoords", "export_normals", "export_tangents", "export_attributes", "use_mesh_edges", "use_mesh_vertices", "export_shared_accessors", "export_vertex_color", "export_all_vertex_colors", "export_active_vertex_color_when_no_material", "export_vertex_color_name"], labels: &["Mesh", "Vertex Colors", "Note that fully compliant glTF 2.0 engine/viewer will use it as multiplicative factor for base color.", "If you want to use VC for any other purpose than vertex color, you should use custom attributes."], operators: &[] },
    PanelDef { owner: "", function: "export_panel_data_pointclouds", panel_ids: &["GLTF_export_data_pointclouds"], props: &["export_pointclouds"], labels: &["Point Clouds"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_data_material", panel_ids: &["GLTF_export_data_material", "GLTF_export_data_material_unused"], props: &["export_materials", "export_image_format", "export_image_add_compressed_images", "export_compressed_images_type", "export_compressed_images_fallback", "export_image_quality", "export_use_ktx_compression", "export_unused_images", "export_unused_textures", "export_ktx_zstd_level"], labels: &["Material", "Unused Textures & Images"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_data_shapekeys", panel_ids: &["GLTF_export_data_shapekeys", "GLTF_export_data_shapekeys_optimize"], props: &["export_morph", "export_morph_normal", "export_morph_tangent", "export_try_sparse_sk", "export_try_omit_sparse_sk"], labels: &["Shape Keys", "Optimize Shape Keys"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_data_armature", panel_ids: &["GLTF_export_data_armature"], props: &["export_rest_position_armature", "export_def_bones", "export_armature_object_remove", "export_hierarchy_flatten_bones", "export_leaf_bone"], labels: &["Armature", "Export only deformation bones is not possible when not sampling animation"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_data_skinning", panel_ids: &["GLTF_export_data_skinning"], props: &["export_skins", "export_influence_nb", "export_all_influences"], labels: &["Skinning"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_data_lighting", panel_ids: &["GLTF_export_data_lighting"], props: &["export_import_convert_lighting_mode"], labels: &["Lighting"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_data_compression", panel_ids: &["GLTF_export_data_compression"], props: &["export_draco_mesh_compression_enable", "export_draco_mesh_compression_level", "export_draco_position_quantization", "export_draco_normal_quantization", "export_draco_texcoord_quantization", "export_draco_color_quantization", "export_draco_generic_quantization"], labels: &["Draco Compression"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_data_meshopt_compression", panel_ids: &["GLTF_export_data_meshopt_compression"], props: &["export_meshopt_compression_enable", "export_meshopt_extension"], labels: &["Meshopt Compression"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_animation", panel_ids: &["GLTF_export_animation"], props: &["export_animations", "export_animation_mode", "export_nla_strips_merged_animation_name"], labels: &["Animation"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_animation_notes", panel_ids: &["GLTF_export_animation_notes"], props: &[], labels: &["Notes", "Scene mode uses full bake mode:", "- sampling is active", "- baking all objects is active", "- Using scene frame range", "Track mode uses full bake mode:", "- sampling is active", "- baking all objects is active"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_animation_bake_and_merge", panel_ids: &["GLTF_export_animation_bake_and_merge"], props: &["export_bake_animation", "export_merge_animation", "export_anim_scene_split_object"], labels: &["Bake & Merge"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_animation_ranges", panel_ids: &["GLTF_export_animation_ranges"], props: &["export_current_frame", "export_frame_range", "export_anim_slide_to_zero", "export_negative_frame"], labels: &["Rest & Ranges"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_animation_armature", panel_ids: &["GLTF_export_animation_armature"], props: &["export_anim_single_armature", "export_reset_pose_bones"], labels: &["Armature"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_animation_shapekeys", panel_ids: &["GLTF_export_animation_shapekeys"], props: &["export_morph_animation", "export_morph_reset_sk_data"], labels: &["Shape Keys Animation"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_animation_sampling", panel_ids: &["GLTF_export_animation_sampling"], props: &["export_force_sampling", "export_frame_step", "export_sampling_interpolation_fallback"], labels: &["Sampling Animations"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_animation_pointer", panel_ids: &["GLTF_export_animation_pointer"], props: &["export_pointer_animation", "export_convert_animation_pointer"], labels: &["Animation Pointer (Experimental)"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_animation_optimize", panel_ids: &["GLTF_export_animation_optimize"], props: &["export_optimize_animation_size", "export_optimize_animation_keep_anim_armature", "export_optimize_animation_keep_anim_object", "export_optimize_disable_viewport"], labels: &["Optimize Animations"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_animation_extra", panel_ids: &["GLTF_export_animation_extra"], props: &["export_extra_animations"], labels: &["Extra Animations"], operators: &[] },
    PanelDef { owner: "", function: "export_panel_gltfpack", panel_ids: &["GLTF_export_gltfpack"], props: &["export_use_gltfpack", "export_gltfpack_tc", "export_gltfpack_tq", "export_gltfpack_si", "export_gltfpack_sa", "export_gltfpack_slb", "export_gltfpack_vp", "export_gltfpack_vt", "export_gltfpack_vn", "export_gltfpack_vc", "export_gltfpack_vpi", "export_gltfpack_noq", "export_gltfpack_kn"], labels: &["gltfpack"], operators: &[] },
    PanelDef { owner: "ImportGLTF2", function: "draw", panel_ids: &[], props: &["import_shading", "export_import_convert_lighting_mode"], labels: &[], operators: &[] },
    PanelDef { owner: "", function: "import_mesh_panel", panel_ids: &["GLTF_import_mesh"], props: &["merge_vertices", "import_merge_material_slots", "import_point_as_pointcloud"], labels: &["Mesh"], operators: &[] },
    PanelDef { owner: "", function: "import_bone_panel", panel_ids: &["GLTF_import_bone"], props: &["bone_heuristic", "guess_original_bind_pose", "disable_bone_shape", "bone_shape_scale_factor"], labels: &["Bones & Skin"], operators: &[] },
    PanelDef { owner: "", function: "import_ux_panel", panel_ids: &["GLTF_import_ux"], props: &["import_scene_as_collection", "import_scene_extras", "import_select_created_objects"], labels: &["Pipeline"], operators: &[] },
    PanelDef { owner: "", function: "import_texture_panel", panel_ids: &["GLTF_import_texture"], props: &["import_pack_images", "import_webp_texture", "import_ktx_texture", "import_unused_materials"], labels: &["Texture"], operators: &[] },
    PanelDef { owner: "GLTF_AddonPreferences", function: "draw", panel_ids: &[], props: &["settings_node_ui", "KHR_materials_variants_ui", "animation_ui", "gltfpack_path_ui", "allow_embedded_format"], labels: &["This is the least efficient of the available forms, and should only be used when required."], operators: &[] },
];

/// Classes registered by `register()`, in order.
pub const REGISTER_CLASSES: &[&str] = &[
    "ExportGLTF2",
    "ImportGLTF2",
    "IO_FH_gltf2",
    "GLTF2_filter_action",
    "GLTF_AddonPreferences",
];

pub const EXPORT_OPERATOR_IDNAME: &str = "export_scene.gltf";
pub const EXPORT_OPERATOR_LABEL: &str = "Export glTF 2.0";
pub const IMPORT_OPERATOR_IDNAME: &str = "import_scene.gltf";
pub const IMPORT_OPERATOR_LABEL: &str = "Import glTF 2.0";
pub const IMPORT_OPERATOR_OPTIONS: &[&str] = &["REGISTER", "UNDO", "PRESET"];
pub const EXPORT_OPERATOR_OPTIONS: &[&str] = &["PRESET"];
pub const FILE_HANDLER_IDNAME: &str = "IO_FH_gltf2";
pub const FILE_HANDLER_EXTENSIONS: &str = ".glb;.gltf";
pub const MENU_EXPORT: &str = "TOPBAR_MT_file_export";
pub const MENU_IMPORT: &str = "TOPBAR_MT_file_import";
pub const SCENE_KEY: &str = "glTF2ExportSettings";

/// Properties persisted by `save_settings` beyond `export_*`.
pub const SAVE_SETTINGS_EXCEPTIONAL: &[&str] = &[
    "use_selection",
    "use_visible",
    "use_renderable",
    "use_active_collection_with_nested",
    "use_active_collection",
    "use_mesh_edges",
    "use_mesh_vertices",
    "use_active_scene",
    "collection",
];

pub fn is_saved_setting(name: &str) -> bool {
    name.starts_with("export_") || SAVE_SETTINGS_EXCEPTIONAL.contains(&name)
}

/// Action-filter scene properties installed by
/// `on_export_action_filter_changed`.
pub const ACTION_FILTER_SCENE_PROPS: &[(&str, &str)] = &[
    ("gltf_action_filter", "CollectionProperty(type=GLTF2_filter_action)"),
    ("gltf_action_filter_active", "IntProperty()"),
];

#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    None,
    EmptyDict,
    EmptyList,
    EmptyBytes,
}

impl SettingValue {
    pub fn truthy(&self) -> bool {
        match self {
            SettingValue::Bool(b) => *b,
            SettingValue::Int(i) => *i != 0,
            SettingValue::Float(f) => *f != 0.0,
            SettingValue::Str(s) => !s.is_empty(),
            SettingValue::None => false,
            SettingValue::EmptyDict | SettingValue::EmptyList | SettingValue::EmptyBytes => false,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self { SettingValue::Str(s) => Some(s), _ => None }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SettingAssign {
    pub key: &'static str,
    pub expr: &'static str,
    pub conditions: &'static [&'static str],
}

/// Ordered `export_settings[...] = ...` assignments from `execute`,
/// each with the conditions enclosing it.
pub const EXPORT_SETTING_ASSIGNMENTS: &[SettingAssign] = &[
    SettingAssign { key: "gltf_loglevel", expr: "self.export_loglevel", conditions: &[] },
    SettingAssign { key: "loglevel", expr: "set_debug_log()", conditions: &["export_settings['gltf_loglevel'] < 0"] },
    SettingAssign { key: "exported_images", expr: "{}", conditions: &[] },
    SettingAssign { key: "exported_texture_nodes", expr: "[]", conditions: &[] },
    SettingAssign { key: "additional_texture_export", expr: "[]", conditions: &[] },
    SettingAssign { key: "additional_texture_export_current_idx", expr: "{}", conditions: &[] },
    SettingAssign { key: "material_identifiers", expr: "{}", conditions: &[] },
    SettingAssign { key: "mesh_identifiers", expr: "{}", conditions: &[] },
    SettingAssign { key: "timestamp", expr: "datetime.datetime.now()", conditions: &[] },
    SettingAssign { key: "gltf_export_id", expr: "self.gltf_export_id", conditions: &[] },
    SettingAssign { key: "gltf_filepath", expr: "self.filepath", conditions: &[] },
    SettingAssign { key: "gltf_filedirectory", expr: "os.path.dirname(export_settings['gltf_filepath']) + '/'", conditions: &[] },
    SettingAssign { key: "gltf_texturedirectory", expr: "os.path.join(export_settings['gltf_filedirectory'], self.export_texture_dir)", conditions: &[] },
    SettingAssign { key: "gltf_keep_original_textures", expr: "self.export_keep_originals", conditions: &[] },
    SettingAssign { key: "gltf_format", expr: "self.export_format", conditions: &[] },
    SettingAssign { key: "gltf_image_format", expr: "self.export_image_format", conditions: &[] },
    SettingAssign { key: "gltf_add_compressed_images", expr: "self.export_image_add_compressed_images", conditions: &[] },
    SettingAssign { key: "gltf_compressed_images_fallback", expr: "self.export_compressed_images_fallback", conditions: &[] },
    SettingAssign { key: "gltf_compressed_images_type", expr: "self.export_compressed_images_type", conditions: &[] },
    SettingAssign { key: "gltf_use_zstd", expr: "self.export_use_ktx_compression", conditions: &[] },
    SettingAssign { key: "gltf_ktx_zstd_level", expr: "self.export_ktx_zstd_level", conditions: &[] },
    SettingAssign { key: "gltf_image_quality", expr: "self.export_image_quality", conditions: &[] },
    SettingAssign { key: "gltf_copyright", expr: "self.export_copyright", conditions: &[] },
    SettingAssign { key: "gltf_texcoords", expr: "self.export_texcoords", conditions: &[] },
    SettingAssign { key: "gltf_normals", expr: "self.export_normals", conditions: &[] },
    SettingAssign { key: "gltf_tangents", expr: "self.export_tangents and self.export_normals", conditions: &[] },
    SettingAssign { key: "gltf_loose_edges", expr: "self.use_mesh_edges", conditions: &[] },
    SettingAssign { key: "gltf_loose_points", expr: "self.use_mesh_vertices", conditions: &[] },
    SettingAssign { key: "gltf_pointclouds", expr: "self.export_pointclouds", conditions: &[] },
    SettingAssign { key: "gltf_draco_mesh_compression", expr: "self.export_draco_mesh_compression_enable", conditions: &["is_draco_available()"] },
    SettingAssign { key: "gltf_draco_mesh_compression_level", expr: "self.export_draco_mesh_compression_level", conditions: &["is_draco_available()"] },
    SettingAssign { key: "gltf_draco_position_quantization", expr: "self.export_draco_position_quantization", conditions: &["is_draco_available()"] },
    SettingAssign { key: "gltf_draco_normal_quantization", expr: "self.export_draco_normal_quantization", conditions: &["is_draco_available()"] },
    SettingAssign { key: "gltf_draco_texcoord_quantization", expr: "self.export_draco_texcoord_quantization", conditions: &["is_draco_available()"] },
    SettingAssign { key: "gltf_draco_color_quantization", expr: "self.export_draco_color_quantization", conditions: &["is_draco_available()"] },
    SettingAssign { key: "gltf_draco_generic_quantization", expr: "self.export_draco_generic_quantization", conditions: &["is_draco_available()"] },
    SettingAssign { key: "gltf_draco_mesh_compression", expr: "False", conditions: &["not (is_draco_available())"] },
    SettingAssign { key: "gltf_meshopt_compression", expr: "self.export_meshopt_compression_enable", conditions: &["is_meshopt_available()"] },
    SettingAssign { key: "gltf_meshopt_extension", expr: "self.export_meshopt_extension", conditions: &["is_meshopt_available()"] },
    SettingAssign { key: "gltf_meshopt_compression", expr: "False", conditions: &["not (is_meshopt_available())"] },
    SettingAssign { key: "gltf_meshopt_extension", expr: "self.export_meshopt_extension", conditions: &["not (is_meshopt_available())"] },
    SettingAssign { key: "gltf_gn_mesh", expr: "self.export_gn_mesh", conditions: &[] },
    SettingAssign { key: "gltf_materials", expr: "self.export_materials", conditions: &[] },
    SettingAssign { key: "gltf_attributes", expr: "self.export_attributes", conditions: &[] },
    SettingAssign { key: "gltf_cameras", expr: "self.export_cameras", conditions: &[] },
    SettingAssign { key: "gltf_vertex_color", expr: "self.export_vertex_color", conditions: &[] },
    SettingAssign { key: "gltf_all_vertex_colors", expr: "False", conditions: &["self.export_vertex_color == 'NONE'"] },
    SettingAssign { key: "gltf_active_vertex_color_when_no_material", expr: "False", conditions: &["self.export_vertex_color == 'NONE'"] },
    SettingAssign { key: "gltf_all_vertex_colors", expr: "self.export_all_vertex_colors", conditions: &["not (self.export_vertex_color == 'NONE')"] },
    SettingAssign { key: "gltf_active_vertex_color_when_no_material", expr: "self.export_active_vertex_color_when_no_material", conditions: &["not (self.export_vertex_color == 'NONE')"] },
    SettingAssign { key: "gltf_vertex_color_name", expr: "self.export_vertex_color_name", conditions: &["self.export_vertex_color == 'NAME'"] },
    SettingAssign { key: "gltf_vertex_color_name", expr: "''", conditions: &["not (self.export_vertex_color == 'NAME')"] },
    SettingAssign { key: "gltf_unused_textures", expr: "self.export_unused_textures", conditions: &["self.export_materials == 'EXPORT'"] },
    SettingAssign { key: "gltf_unused_images", expr: "self.export_unused_images", conditions: &["self.export_materials == 'EXPORT'"] },
    SettingAssign { key: "gltf_unused_textures", expr: "False", conditions: &["not (self.export_materials == 'EXPORT')"] },
    SettingAssign { key: "gltf_unused_images", expr: "False", conditions: &["not (self.export_materials == 'EXPORT')"] },
    SettingAssign { key: "gltf_visible", expr: "self.use_visible", conditions: &[] },
    SettingAssign { key: "gltf_renderable", expr: "self.use_renderable", conditions: &[] },
    SettingAssign { key: "gltf_active_collection", expr: "self.use_active_collection", conditions: &[] },
    SettingAssign { key: "gltf_active_collection_with_nested", expr: "self.use_active_collection_with_nested", conditions: &["self.use_active_collection"] },
    SettingAssign { key: "gltf_active_collection_with_nested", expr: "False", conditions: &["not (self.use_active_collection)"] },
    SettingAssign { key: "gltf_active_scene", expr: "self.use_active_scene", conditions: &[] },
    SettingAssign { key: "gltf_collection", expr: "self.collection", conditions: &[] },
    SettingAssign { key: "gltf_collection_center_mode", expr: "self.collection_center_mode", conditions: &[] },
    SettingAssign { key: "gltf_collection_center_object", expr: "context.scene.objects.get(self.collection_center_object)", conditions: &["self.collection_center_mode == 'OBJECT_POSITION'"] },
    SettingAssign { key: "gltf_selected", expr: "self.use_selection", conditions: &[] },
    SettingAssign { key: "gltf_layers", expr: "True", conditions: &[] },
    SettingAssign { key: "gltf_extras", expr: "self.export_extras", conditions: &[] },
    SettingAssign { key: "gltf_yup", expr: "self.export_yup", conditions: &[] },
    SettingAssign { key: "gltf_apply", expr: "self.export_apply", conditions: &[] },
    SettingAssign { key: "gltf_shared_accessors", expr: "self.export_shared_accessors", conditions: &[] },
    SettingAssign { key: "gltf_current_frame", expr: "self.export_current_frame", conditions: &[] },
    SettingAssign { key: "gltf_animations", expr: "self.export_animations", conditions: &[] },
    SettingAssign { key: "gltf_def_bones", expr: "self.export_def_bones", conditions: &[] },
    SettingAssign { key: "gltf_flatten_bones_hierarchy", expr: "self.export_hierarchy_flatten_bones", conditions: &[] },
    SettingAssign { key: "gltf_flatten_obj_hierarchy", expr: "self.export_hierarchy_flatten_objs", conditions: &[] },
    SettingAssign { key: "gltf_armature_object_remove", expr: "self.export_armature_object_remove", conditions: &[] },
    SettingAssign { key: "gltf_leaf_bone", expr: "self.export_leaf_bone", conditions: &[] },
    SettingAssign { key: "gltf_frame_range", expr: "self.export_frame_range", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_force_sampling", expr: "self.export_force_sampling", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_sampling_interpolation_fallback", expr: "self.export_sampling_interpolation_fallback", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_def_bones", expr: "False", conditions: &["self.export_animations", "not self.export_force_sampling"] },
    SettingAssign { key: "gltf_bake_animation", expr: "False", conditions: &["self.export_animations", "not self.export_force_sampling"] },
    SettingAssign { key: "gltf_animation_mode", expr: "self.export_animation_mode", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_force_sampling", expr: "True", conditions: &["self.export_animations", "export_settings['gltf_animation_mode'] == 'NLA_TRACKS'"] },
    SettingAssign { key: "gltf_anim_scene_split_object", expr: "self.export_anim_scene_split_object", conditions: &["self.export_animations", "export_settings['gltf_animation_mode'] == 'SCENE'"] },
    SettingAssign { key: "gltf_anim_scene_split_object", expr: "False", conditions: &["self.export_animations", "not (export_settings['gltf_animation_mode'] == 'SCENE')"] },
    SettingAssign { key: "gltf_export_anim_pointer", expr: "self.export_pointer_animation", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_trs_w_animation_pointer", expr: "self.export_convert_animation_pointer", conditions: &["self.export_animations", "self.export_pointer_animation"] },
    SettingAssign { key: "gltf_trs_w_animation_pointer", expr: "False", conditions: &["self.export_animations", "not (self.export_pointer_animation)"] },
    SettingAssign { key: "gltf_merge_animation", expr: "'NLA_TRACK'", conditions: &["self.export_animations", "export_settings['gltf_animation_mode'] != 'ACTIONS'"] },
    SettingAssign { key: "gltf_merge_animation", expr: "self.export_merge_animation", conditions: &["self.export_animations", "not (export_settings['gltf_animation_mode'] != 'ACTIONS')"] },
    SettingAssign { key: "gltf_export_anim_single_armature", expr: "self.export_anim_single_armature", conditions: &["self.export_animations", "export_settings['gltf_animation_mode'] == 'ACTIONS'"] },
    SettingAssign { key: "gltf_export_anim_single_armature", expr: "False", conditions: &["self.export_animations", "not (export_settings['gltf_animation_mode'] == 'ACTIONS')"] },
    SettingAssign { key: "gltf_nla_strips_merged_animation_name", expr: "self.export_nla_strips_merged_animation_name", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_optimize_animation", expr: "self.export_optimize_animation_size", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_optimize_animation_keep_armature", expr: "self.export_optimize_animation_keep_anim_armature", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_optimize_animation_keep_object", expr: "self.export_optimize_animation_keep_anim_object", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_optimize_disable_viewport", expr: "self.export_optimize_disable_viewport", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_export_reset_pose_bones", expr: "self.export_reset_pose_bones", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_export_reset_sk_data", expr: "self.export_morph_reset_sk_data", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_bake_animation", expr: "self.export_bake_animation", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_negative_frames", expr: "self.export_negative_frame", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_anim_slide_to_zero", expr: "self.export_anim_slide_to_zero", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_export_extra_animations", expr: "self.export_extra_animations", conditions: &["self.export_animations"] },
    SettingAssign { key: "gltf_export_anim_pointer", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_trs_w_animation_pointer", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_frame_range", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_force_sampling", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_bake_animation", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_optimize_animation", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_optimize_animation_keep_armature", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_optimize_animation_keep_object", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_optimize_disable_viewport", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_export_anim_single_armature", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_export_reset_pose_bones", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_export_reset_sk_data", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_export_extra_animations", expr: "False", conditions: &["not (self.export_animations)"] },
    SettingAssign { key: "gltf_skins", expr: "self.export_skins", conditions: &[] },
    SettingAssign { key: "gltf_all_vertex_influences", expr: "self.export_all_influences", conditions: &["self.export_skins"] },
    SettingAssign { key: "gltf_vertex_influences_nb", expr: "self.export_influence_nb", conditions: &["self.export_skins"] },
    SettingAssign { key: "gltf_all_vertex_influences", expr: "False", conditions: &["not (self.export_skins)"] },
    SettingAssign { key: "gltf_def_bones", expr: "False", conditions: &["not (self.export_skins)"] },
    SettingAssign { key: "gltf_rest_position_armature", expr: "self.export_rest_position_armature", conditions: &[] },
    SettingAssign { key: "gltf_frame_step", expr: "self.export_frame_step", conditions: &[] },
    SettingAssign { key: "gltf_morph", expr: "self.export_morph", conditions: &[] },
    SettingAssign { key: "gltf_morph_normal", expr: "self.export_morph_normal", conditions: &["self.export_morph"] },
    SettingAssign { key: "gltf_morph_tangent", expr: "self.export_morph_tangent", conditions: &["self.export_morph"] },
    SettingAssign { key: "gltf_morph_anim", expr: "self.export_morph_animation", conditions: &["self.export_morph"] },
    SettingAssign { key: "gltf_morph_normal", expr: "False", conditions: &["not (self.export_morph)"] },
    SettingAssign { key: "gltf_morph_tangent", expr: "False", conditions: &["not (self.export_morph)"] },
    SettingAssign { key: "gltf_morph_anim", expr: "False", conditions: &["not (self.export_morph)"] },
    SettingAssign { key: "gltf_lights", expr: "self.export_lights", conditions: &[] },
    SettingAssign { key: "gltf_lighting_mode", expr: "self.export_import_convert_lighting_mode", conditions: &[] },
    SettingAssign { key: "gltf_gpu_instances", expr: "self.export_gpu_instances", conditions: &[] },
    SettingAssign { key: "gltf_khr_node_visibility", expr: "self.export_khr_node_visibility", conditions: &[] },
    SettingAssign { key: "gltf_try_sparse_sk", expr: "self.export_try_sparse_sk", conditions: &[] },
    SettingAssign { key: "gltf_try_omit_sparse_sk", expr: "self.export_try_omit_sparse_sk", conditions: &[] },
    SettingAssign { key: "gltf_try_omit_sparse_sk", expr: "False", conditions: &["not self.export_try_sparse_sk"] },
    SettingAssign { key: "gltf_hierarchy_full_collections", expr: "self.export_hierarchy_full_collections", conditions: &[] },
    SettingAssign { key: "gltf_use_gltfpack", expr: "self.export_use_gltfpack", conditions: &[] },
    SettingAssign { key: "gltf_gltfpack_tc", expr: "self.export_gltfpack_tc", conditions: &["self.export_use_gltfpack"] },
    SettingAssign { key: "gltf_gltfpack_tq", expr: "self.export_gltfpack_tq", conditions: &["self.export_use_gltfpack"] },
    SettingAssign { key: "gltf_gltfpack_si", expr: "self.export_gltfpack_si", conditions: &["self.export_use_gltfpack"] },
    SettingAssign { key: "gltf_gltfpack_sa", expr: "self.export_gltfpack_sa", conditions: &["self.export_use_gltfpack"] },
    SettingAssign { key: "gltf_gltfpack_slb", expr: "self.export_gltfpack_slb", conditions: &["self.export_use_gltfpack"] },
    SettingAssign { key: "gltf_gltfpack_vp", expr: "self.export_gltfpack_vp", conditions: &["self.export_use_gltfpack"] },
    SettingAssign { key: "gltf_gltfpack_vt", expr: "self.export_gltfpack_vt", conditions: &["self.export_use_gltfpack"] },
    SettingAssign { key: "gltf_gltfpack_vn", expr: "self.export_gltfpack_vn", conditions: &["self.export_use_gltfpack"] },
    SettingAssign { key: "gltf_gltfpack_vc", expr: "self.export_gltfpack_vc", conditions: &["self.export_use_gltfpack"] },
    SettingAssign { key: "gltf_gltfpack_vpi", expr: "self.export_gltfpack_vpi", conditions: &["self.export_use_gltfpack"] },
    SettingAssign { key: "gltf_gltfpack_noq", expr: "self.export_gltfpack_noq", conditions: &["self.export_use_gltfpack"] },
    SettingAssign { key: "gltf_gltfpack_kn", expr: "self.export_gltfpack_kn", conditions: &["self.export_use_gltfpack"] },
    SettingAssign { key: "gltf_binary", expr: "bytearray()", conditions: &[] },
    SettingAssign { key: "gltf_binaryfilename", expr: "path_to_uri(os.path.splitext(os.path.basename(self.filepath))[0] + '.bin')", conditions: &[] },
    SettingAssign { key: "warning_joint_weight_exceed_already_displayed", expr: "False", conditions: &[] },
    SettingAssign { key: "image_names", expr: "[]", conditions: &[] },
    SettingAssign { key: "gltf_user_extensions", expr: "user_extensions", conditions: &[] },
    SettingAssign { key: "pre_export_callbacks", expr: "pre_export_callbacks", conditions: &[] },
    SettingAssign { key: "post_export_callbacks", expr: "post_export_callbacks", conditions: &[] },
    SettingAssign { key: "log", expr: "Log(export_settings['loglevel'])", conditions: &[] },
];

fn eval_condition(
    cond: &str,
    props: &HashMap<String, SettingValue>,
    settings: &HashMap<String, SettingValue>,
    draco_available: bool,
    meshopt_available: bool,
) -> bool {
    let cond = cond.trim();
    if let Some(inner) = cond.strip_prefix("not (").and_then(|c| c.strip_suffix(')')) {
        return !eval_condition(inner, props, settings, draco_available, meshopt_available);
    }
    if let Some(inner) = cond.strip_prefix("not ") {
        return !eval_condition(inner, props, settings, draco_available, meshopt_available);
    }
    if cond == "is_draco_available()" {
        return draco_available;
    }
    if cond == "is_meshopt_available()" {
        return meshopt_available;
    }
    for op in [" == ", " != ", " < "] {
        if let Some(idx) = cond.find(op) {
            let (lhs, rhs) = (&cond[..idx], &cond[idx + op.len()..]);
            let left = eval_expr(lhs, props, settings);
            let right = eval_expr(rhs, props, settings);
            return match op {
                " == " => left == right,
                " != " => left != right,
                _ => match (&left, &right) {
                    (SettingValue::Int(a), SettingValue::Int(b)) => a < b,
                    (SettingValue::Float(a), SettingValue::Int(b)) => *a < *b as f64,
                    _ => false,
                },
            };
        }
    }
    eval_expr(cond, props, settings).truthy()
}

fn eval_expr(
    expr: &str,
    props: &HashMap<String, SettingValue>,
    settings: &HashMap<String, SettingValue>,
) -> SettingValue {
    let expr = expr.trim();
    if let Some(idx) = expr.find(" and ") {
        let left = eval_expr(&expr[..idx], props, settings);
        if !left.truthy() {
            return left;
        }
        return eval_expr(&expr[idx + 5..], props, settings);
    }
    if let Some(name) = expr.strip_prefix("self.") {
        return props.get(name).cloned().unwrap_or(SettingValue::None);
    }
    if let Some(rest) = expr.strip_prefix("export_settings['") {
        if let Some(key) = rest.strip_suffix("']") {
            return settings.get(key).cloned().unwrap_or(SettingValue::None);
        }
    }
    match expr {
        "True" => return SettingValue::Bool(true),
        "False" => return SettingValue::Bool(false),
        "None" => return SettingValue::None,
        "{}" => return SettingValue::EmptyDict,
        "[]" => return SettingValue::EmptyList,
        "bytearray()" => return SettingValue::EmptyBytes,
        "set_debug_log()" => return SettingValue::Str("INFO".into()),
        _ => {}
    }
    if (expr.starts_with('\'') && expr.ends_with('\''))
        || (expr.starts_with('"') && expr.ends_with('"'))
    {
        return SettingValue::Str(expr[1..expr.len() - 1].to_string());
    }
    if let Ok(i) = expr.parse::<i64>() {
        return SettingValue::Int(i);
    }
    // Path/timestamp/user-extension expressions, resolved from props.
    if expr.contains("gltf_filepath") || expr.contains("dirname") {
        let fp = settings.get("gltf_filepath").and_then(|v| v.as_str()).unwrap_or("");
        let dir = match fp.rfind('/') {
            Some(idx) => &fp[..idx],
            None => "",
        };
        return SettingValue::Str(format!("{dir}/"));
    }
    if expr.contains("os.path.join") {
        let base = settings.get("gltf_filedirectory").and_then(|v| v.as_str()).unwrap_or("");
        let sub = props.get("export_texture_dir").and_then(|v| v.as_str()).unwrap_or("");
        return SettingValue::Str(format!("{base}{sub}"));
    }
    if expr.contains("path_to_uri") {
        let fp = props.get("filepath").and_then(|v| v.as_str()).unwrap_or("");
        let name = fp.rsplit('/').next().unwrap_or(fp);
        let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
        return SettingValue::Str(format!("{stem}.bin"));
    }
    if expr.contains("collection_center_object") {
        return props
            .get("export_collection_center_object")
            .cloned()
            .unwrap_or(SettingValue::None);
    }
    // datetime / Log / user_extensions / callbacks: opaque placeholders.
    SettingValue::None
}

/// Derive the full `export_settings` dict from operator properties,
/// applying the extracted assignments in order under their conditions.
/// `filepath` must be present in `props`.
pub fn derive_export_settings(
    props: &HashMap<String, SettingValue>,
    draco_available: bool,
    meshopt_available: bool,
) -> HashMap<String, SettingValue> {
    let mut settings: HashMap<String, SettingValue> = HashMap::new();
    for assign in EXPORT_SETTING_ASSIGNMENTS {
        if assign
            .conditions
            .iter()
            .all(|c| eval_condition(c, props, &settings, draco_available, meshopt_available))
        {
            let value = eval_expr(assign.expr, props, &settings);
            settings.insert(assign.key.to_string(), value);
        }
    }
    settings
}

/// Default operator properties from the property table (export side).
pub fn default_operator_props() -> HashMap<String, SettingValue> {
    let mut props = HashMap::new();
    for prop in PROPERTIES {
        let value = match &prop.default {
            PropDefault::Bool(b) => SettingValue::Bool(*b),
            // Enum defaults may be an item index (export_format: 0 = GLB,
            // its items come from the get_format_items callable).
            PropDefault::Int(i) if prop.kind == "EnumProperty" => {
                let item = prop.items.get(*i as usize).map(|item| item.0);
                SettingValue::Str(item.unwrap_or("GLB").to_string())
            }
            PropDefault::Int(i) => SettingValue::Int(*i),
            PropDefault::Float(f) => SettingValue::Float(*f),
            PropDefault::Str(s) => SettingValue::Str(s.to_string()),
            PropDefault::None => continue,
        };
        props.insert(prop.name.to_string(), value);
    }
    props
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filepath_format() {
        assert_eq!(ensure_filepath_matches_export_format("/tmp/model", "GLB"), "/tmp/model.glb");
        assert_eq!(
            ensure_filepath_matches_export_format("/tmp/model.gltf", "GLB"),
            "/tmp/model.glb"
        );
        assert_eq!(
            ensure_filepath_matches_export_format("/tmp/model.GLB", "GLB"),
            "/tmp/model.GLB"
        );
        assert_eq!(get_version_string(), "5.4.24");
        assert_eq!(get_format_items(false).len(), 2);
        assert_eq!(get_format_items(true).len(), 3);
    }
    #[test]
    fn tables_complete() {
        assert!(PROPERTIES.len() > 130);
        assert!(PANELS.iter().any(|p| p.function == "export_panel_animation"));
        assert!(EXPORT_SETTING_ASSIGNMENTS.len() > 150);
        assert!(is_saved_setting("export_format"));
        assert!(is_saved_setting("use_selection"));
        assert!(!is_saved_setting("filepath"));
    }
    #[test]
    fn derive_settings() {
        let mut props = default_operator_props();
        props.insert("filepath".into(), SettingValue::Str("/tmp/model.glb".into()));
        let settings = derive_export_settings(&props, false, false);
        assert_eq!(settings["gltf_format"], SettingValue::Str("GLB".into()));
        assert_eq!(settings["gltf_draco_mesh_compression"], SettingValue::Bool(false));
        assert_eq!(settings["gltf_filedirectory"], SettingValue::Str("/tmp/".into()));
    }
}
