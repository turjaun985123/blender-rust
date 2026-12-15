//! Rust port of upstream Blender file `source/blender/blenlib/BLI_hash_fwd.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_hash_fwd.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 18;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Forward declaration of the default hash function (definition in the
//! hash module); a working default is provided here.
use std::hash::{Hash, Hasher};

/// Default hash of a value, optionally combined with extra arguments.
pub fn get_default_hash<T: Hash>(value: &T) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}
pub fn get_default_hash_with<T: Hash, A: Hash>(value: &T, arg: &A) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hasher);
    arg.hash(&mut hasher);
    hasher.finish()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn deterministic() {
        assert_eq!(get_default_hash(&42), get_default_hash(&42));
        assert_ne!(get_default_hash_with(&42, &1), get_default_hash_with(&42, &2));
    }
}
