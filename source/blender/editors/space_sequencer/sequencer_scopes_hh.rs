//! Rust equivalent of the sequencer scopes declarations: histogram storage
//! plus the cached image/frame identity used to avoid recomputation.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_scopes.hh";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";

/// Stand-in for a colour-managed view configuration (identity only here).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColorManagedViewSettings { pub view_transform: u32, pub look: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColorManagedDisplaySettings { pub display_device: u32 }
/// Borrowed image identity; pixel storage lives in the image module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImBufRef { pub id: u64, pub width: u32, pub height: u32 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeHistogram {
    pub data: Vec<[u32; 3]>,
    pub max_value: [u32; 3],
}
impl ScopeHistogram {
    pub const NUM_BINS: usize = 256;
    pub fn new() -> Self { Self { data: Vec::new(), max_value: [0; 3] } }
    pub fn float_to_bin(f: f32) -> usize {
        // Truncation toward zero mirrors the original cast, then clamp.
        let bin = (f * Self::NUM_BINS as f32) as i32;
        bin.clamp(0, Self::NUM_BINS as i32 - 1) as usize
    }
    pub fn bin_to_float(bin: usize) -> f32 { bin as f32 / (Self::NUM_BINS - 1) as f32 }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
}
impl Default for ScopeHistogram { fn default() -> Self { Self::new() } }

/// Non-copyable in the original; Rust moves give the same ownership shape.
#[derive(Clone, Debug, Default)]
pub struct SeqScopes {
    pub last_ibuf: Option<ImBufRef>,
    pub last_timeline_frame: i32,
    pub histogram: ScopeHistogram,
}
impl SeqScopes {
    pub fn new() -> Self { Self::default() }
    pub fn needs_update(&self, ibuf: Option<ImBufRef>, frame: i32) -> bool {
        self.last_ibuf != ibuf || self.last_timeline_frame != frame
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bins_clamp() {
        assert_eq!(ScopeHistogram::float_to_bin(-1.0), 0);
        assert_eq!(ScopeHistogram::float_to_bin(0.5), 128);
        assert_eq!(ScopeHistogram::float_to_bin(2.0), 255);
        assert_eq!(ScopeHistogram::bin_to_float(255), 1.0);
    }
    #[test] fn cache_identity() {
        let s = SeqScopes::new();
        assert!(s.needs_update(None, 3));
    }
}
