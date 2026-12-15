//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! IO package root: re-exports the imp package.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/__init__.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 5;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Subpackages of io_scene_gltf2.io.
pub const SUBPACKAGES: &[&str] = &["com", "exp", "imp"];
/// The original re-exports everything from `.imp` (`from .imp import *`);
/// imp itself declares no names, so the re-export surface is empty.
pub const REEXPORTS: &[&str] = &[];
