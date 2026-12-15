//! C-API tracks (simple pipeline): insert image/track observations.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/tracks.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/tracks.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 29;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Observation{pub image:i32,pub track:i32,pub x:f64,pub y:f64,pub weight:f64}
#[derive(Default,Debug)] pub struct LibmvTracks{pub observations:Vec<Observation>}
#[cfg(test)] mod tests{use super::*;
 #[test] fn decl(){let t=LibmvTracks::default();assert!(t.observations.is_empty());}}
