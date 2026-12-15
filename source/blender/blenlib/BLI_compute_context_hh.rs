//! Rust port of upstream Blender file `source/blender/blenlib/BLI_compute_context.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_compute_context.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 174;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Compute contexts identify where a value was computed (e.g. a geometry
//! nodes socket inside nested node groups). Each context links to its
//! parent and hashes to a fixed-size [`ComputeContextHash`] combining the
//! whole path, computed lazily.
//!
//! Omissions: hashing uses a local 128-bit mixer instead of XXH3-128, so
//! hash values differ from upstream (the `.cc` port has the same note);
//! subclassing becomes a label + hash-input closure stored in the node,
//! and parents are shared via `Rc` instead of raw pointers.

use std::cell::OnceCell;
use std::fmt;
use std::rc::Rc;

/// 128-bit context hash (`ComputeContextHash`, a `UniqueHash` upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ComputeContextHash {
    pub v1: u64,
    pub v2: u64,
}

fn mix(mut h: u64, word: u64) -> u64 {
    // splitmix64-style avalanche.
    h = h.wrapping_add(word.wrapping_add(0x9E37_79B9_7F4A_7C15));
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

impl ComputeContextHash {
    pub const ZERO: Self = Self { v1: 0, v2: 0 };
    /// Hash a contiguous buffer (`from_bytes`; not XXH3, see module note).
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
    /// Hash the shallow bytes of the arguments (`from_shallow_bytes`).
    /// Arguments are passed as byte slices; use `to_ne_bytes` at call sites.
    pub fn from_shallow_bytes(parts: &[&[u8]]) -> Self {
        let total: usize = parts.iter().map(|p| p.len()).sum();
        let mut buffer = Vec::with_capacity(total);
        for part in parts {
            buffer.extend_from_slice(part);
        }
        Self::from_bytes(&buffer)
    }
    /// Standard construction: parent hash + type string + extra args
    /// (`ComputeContextHash::from`). The type string includes its NUL
    /// terminator upstream; pass it with a trailing `\0` to match.
    pub fn from(parent: Option<&ComputeContext>, type_str: &str, args: &[&[u8]]) -> Self {
        let parent_hash = parent.map(|p| p.hash()).unwrap_or(Self::ZERO);
        let parent_bytes = [parent_hash.v1.to_ne_bytes(), parent_hash.v2.to_ne_bytes()];
        let mut buffer = Vec::new();
        buffer.extend_from_slice(&parent_bytes[0]);
        buffer.extend_from_slice(&parent_bytes[1]);
        buffer.extend_from_slice(type_str.as_bytes());
        for arg in args {
            buffer.extend_from_slice(arg);
        }
        Self::from_bytes(&buffer)
    }
}

impl fmt::Display for ComputeContextHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "0x{:x}{:x}", self.v1, self.v2)
    }
}

/// One node in a compute-context path.
pub struct ComputeContext {
    parent: Option<Rc<ComputeContext>>,
    hash: OnceCell<ComputeContextHash>,
    parents_num: usize,
    /// Line printed for this context (`print_current_in_line`).
    label: String,
    compute: Box<dyn Fn(Option<&ComputeContext>) -> ComputeContextHash>,
}

impl ComputeContext {
    /// Create a context whose hash is computed by `compute` on first use.
    pub fn new<F>(
        parent: Option<Rc<ComputeContext>>,
        label: impl Into<String>,
        compute: F,
    ) -> Rc<Self>
    where
        F: Fn(Option<&ComputeContext>) -> ComputeContextHash + 'static,
    {
        let parents_num = parent.as_ref().map(|p| p.parents_num + 1).unwrap_or(0);
        Rc::new(Self {
            parent,
            hash: OnceCell::new(),
            parents_num,
            label: label.into(),
            compute: Box::new(compute),
        })
    }
    /// Convenience: hash from parent + type string + shallow arg bytes.
    pub fn from_type(
        parent: Option<Rc<ComputeContext>>,
        type_str: &'static str,
        args: Vec<u8>,
        label: impl Into<String>,
    ) -> Rc<Self> {
        Self::new(parent, label, move |parent| {
            ComputeContextHash::from(parent, type_str, &[&args])
        })
    }
    /// Lazily computed hash of the whole path.
    pub fn hash(&self) -> ComputeContextHash {
        *self.hash.get_or_init(|| (self.compute)(self.parent.as_deref()))
    }
    pub fn parent(&self) -> Option<&ComputeContext> {
        self.parent.as_deref()
    }
    pub fn parents_num(&self) -> usize {
        self.parents_num
    }
    pub fn print_current_in_line(&self) -> &str {
        &self.label
    }
    /// Whole nested stack, root first (`print_stack`).
    pub fn print_stack(&self, name: &str) -> String {
        let mut stack = Vec::new();
        let mut current = Some(self);
        while let Some(ctx) = current {
            stack.push(ctx);
            current = ctx.parent();
        }
        let mut out = format!("Context Stack: {name}\n");
        for ctx in stack.iter().rev() {
            // Upstream prints the (possibly uncomputed) stored hash.
            let hash = ctx.hash.get().copied().unwrap_or(ComputeContextHash::ZERO);
            out.push_str(&format!("-> {} \t(hash: {hash})\n", ctx.label));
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
    fn nested_hashes_differ_by_path() {
        let root_a = ComputeContext::from_type(None, "Group\0", 1i32.to_ne_bytes().to_vec(), "group A");
        let root_b = ComputeContext::from_type(None, "Group\0", 2i32.to_ne_bytes().to_vec(), "group B");
        let child_a = ComputeContext::from_type(
            Some(root_a.clone()),
            "Socket\0",
            0i32.to_ne_bytes().to_vec(),
            "socket",
        );
        let child_b = ComputeContext::from_type(
            Some(root_b),
            "Socket\0",
            0i32.to_ne_bytes().to_vec(),
            "socket",
        );
        assert_ne!(child_a.hash(), child_b.hash());
        assert_eq!(child_a.parents_num(), 1);
        assert_eq!(child_a.hash(), child_a.hash()); // cached, stable
        let stack = child_a.print_stack("test");
        assert!(stack.contains("group A") && stack.contains("socket"));
        assert!(format!("{}", child_a.hash()).starts_with("0x"));
    }
}
