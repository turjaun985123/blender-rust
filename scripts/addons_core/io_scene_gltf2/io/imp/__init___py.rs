//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! IO imp package marker.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/imp/__init__.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 5;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const PACKAGE_DOC: &str = "IO imp package.";
/// Modules of the imp package in this batch.
pub const MODULES: &[&str] = &[
    "gltf2_io_binary", "gltf2_io_binary_meshopt", "gltf2_io_gltf",
    "gltf2_io_ktx", "user_extensions",
];
