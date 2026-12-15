//! Rust port of upstream Blender file `source/blender/blenlib/intern/compute_context.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/compute_context.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 57;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Hashing and stack printing for compute contexts.
//!
//! Omission: upstream hashes with XXH3-128 (`XXH3_128bits`); without the
//! xxhash crate this uses a local 128-bit avalanche mixer, so hash values
//! differ from upstream while remaining stable and collision-resistant
//! enough for context identification within one build.

use std::fmt;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ComputeContextHash {
    pub v1: u64,
    pub v2: u64,
}

fn mix(mut h: u64, word: u64) -> u64 {
    h = h.wrapping_add(word.wrapping_add(0x9E37_79B9_7F4A_7C15));
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

impl ComputeContextHash {
    /// `ComputeContextHash::from_bytes`.
    pub fn from_bytes(data: &[u8]) -> Self {
        let mut h1 = 0x243F_6A88_85A3_08D3u64 ^ data.len() as u64;
        let mut h2 = 0x1319_8A2E_0370_7344u64 ^ (data.len() as u64).rotate_left(32);
        let mut chunks = data.chunks_exact(8);
        for chunk in &mut chunks {
            let word = u64::from_le_bytes(chunk.try_into().unwrap());
            h1 = mix(h1, word);
            h2 = mix(h2, word.rotate_left(23) ^ h1);
        }
        let rem = chunks.remainder();
        if !rem.is_empty() {
            let mut buf = [0u8; 8];
            buf[..rem.len()].copy_from_slice(rem);
            let word = u64::from_le_bytes(buf);
            h1 = mix(h1, word);
            h2 = mix(h2, word ^ 0xA409_3822_299F_31D0);
        }
        Self { v1: h1, v2: h2 }
    }
}

impl fmt::Display for ComputeContextHash {
    /// Upstream stream output: `0x` + hex(v1) + hex(v2), no padding.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "0x{:x}{:x}", self.v1, self.v2)
    }
}

/// Minimal context node for stack printing (full type in the header port).
pub struct ComputeContext {
    pub parent: Option<Rc<ComputeContext>>,
    pub label: String,
    pub hash: ComputeContextHash,
}

impl ComputeContext {
    pub fn new(parent: Option<Rc<ComputeContext>>, label: impl Into<String>, hash: ComputeContextHash) -> Rc<Self> {
        Rc::new(Self { parent, label: label.into(), hash })
    }
    /// `ComputeContext::print_stack`: root first, `-> label \t(hash: ...)`.
    pub fn print_stack(&self, name: &str) -> String {
        let mut stack: Vec<&ComputeContext> = Vec::new();
        let mut current = Some(self);
        while let Some(ctx) = current {
            stack.push(ctx);
            current = ctx.parent.as_deref();
        }
        let mut out = format!("Context Stack: {name}\n");
        while let Some(ctx) = stack.pop() {
            out.push_str(&format!("-> {} \t(hash: {})\n", ctx.label, ctx.hash));
        }
        out
    }
}

impl fmt::Display for ComputeContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.print_stack(""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_stable_and_sensitive() {
        let a = ComputeContextHash::from_bytes(b"socket");
        assert_eq!(a, ComputeContextHash::from_bytes(b"socket"));
        assert_ne!(a, ComputeContextHash::from_bytes(b"sockeu"));
        assert_ne!(a, ComputeContextHash::from_bytes(b"socket\0"));
        assert!(format!("{a}").starts_with("0x"));
    }
    #[test]
    fn stack_prints_root_first() {
        let root = ComputeContext::new(None, "group", ComputeContextHash { v1: 1, v2: 2 });
        let child = ComputeContext::new(Some(root), "socket", ComputeContextHash { v1: 3, v2: 4 });
        let text = child.print_stack("demo");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "Context Stack: demo");
        assert!(lines[1].contains("group") && lines[1].contains("0x12"));
        assert!(lines[2].contains("socket") && lines[2].contains("0x34"));
    }
}
