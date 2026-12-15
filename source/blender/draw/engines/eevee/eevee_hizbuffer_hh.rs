//! Rust mirror of `source/blender/draw/engines/eevee/eevee_hizbuffer.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_hizbuffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 136;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU texture/pass dispatch omitted; mip sizing, dirty/swap state and resource descriptors mirrored";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassDesc { pub name: &'static str }

/// Next power of two >= v (HiZ texture is padded to PoT).
pub fn next_power_of_two(v: u32) -> u32 {
    if v <= 1 { 1 } else { v.next_power_of_two() }
}
/// Mip count for a padded extent (down to 1x1).
pub fn mip_count(padded: [u32; 2]) -> u32 {
    let m = padded[0].max(padded[1]);
    if m == 0 { 0 } else { 32 - m.leading_zeros() }
}
pub fn mip_extent(padded: [u32; 2], level: u32) -> [u32; 2] {
    [(padded[0] >> level).max(1), (padded[1] >> level).max(1)]
}

#[derive(Debug, Clone)]
pub struct HiZBuffer {
    pub hiz_update_ps: PassDesc,
    pub hiz_update_layer_ps: PassDesc,
    pub debug_draw_ps: PassDesc,
    pub extent: [u32; 2],
    pub padded_extent: [u32; 2],
    pub layer_count: u32,
    pub current_layer: u32,
    dirty: bool,
    source_set: bool,
    pub uv_scale: [f32; 2],
}
impl Default for HiZBuffer {
    fn default() -> Self {
        Self {
            hiz_update_ps: PassDesc { name: "HizUpdate" },
            hiz_update_layer_ps: PassDesc { name: "HizUpdate.Layer" },
            debug_draw_ps: PassDesc { name: "HizUpdate.Debug" },
            extent: [0, 0], padded_extent: [0, 0], layer_count: 1,
            current_layer: 0, dirty: true, source_set: false,
            uv_scale: [1.0, 1.0],
        }
    }
}
impl HiZBuffer {
    pub fn sync(&mut self, extent: [u32; 2], layers: u32) {
        if extent != self.extent || layers != self.layer_count {
            self.extent = extent;
            self.layer_count = layers.max(1);
            self.padded_extent = [next_power_of_two(extent[0]), next_power_of_two(extent[1])];
            for i in 0..2 {
                self.uv_scale[i] = if self.padded_extent[i] > 0 {
                    extent[i] as f32 / self.padded_extent[i] as f32
                } else { 1.0 };
            }
            self.dirty = true;
        }
    }
    /// Set the depth source texture for the next update.
    pub fn set_source(&mut self) { self.source_set = true; self.dirty = true; }
    pub fn set_dirty(&mut self) { self.dirty = true; }
    pub fn is_dirty(&self) -> bool { self.dirty }
    /// Advance to the next layer (multi-layer / multiview update).
    pub fn swap_layer(&mut self) {
        if self.layer_count > 0 {
            self.current_layer = (self.current_layer + 1) % self.layer_count;
        }
    }
    pub fn swap(&mut self) { self.swap_layer(); }
    /// Run the update if dirty and a source exists; returns the mip
    /// levels that would be dispatched.
    pub fn update(&mut self) -> Vec<[u32; 2]> {
        if !self.dirty || !self.source_set { return Vec::new(); }
        self.dirty = false;
        (0..mip_count(self.padded_extent)).map(|l| mip_extent(self.padded_extent, l)).collect()
    }
    pub fn debug_draw(&self) -> PassDesc { self.debug_draw_ps }
    pub fn bind_resources(&self) -> (&'static str, [f32; 2]) { ("hiz_tx", self.uv_scale) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizing_and_update() {
        let mut h = HiZBuffer::default();
        h.sync([1000, 500], 1);
        assert_eq!(h.padded_extent, [1024, 512]);
        assert_eq!(mip_count(h.padded_extent), 11);
        assert!(h.update().is_empty()); // no source yet
        h.set_source();
        let levels = h.update();
        assert_eq!(levels.len(), 11);
        assert_eq!(*levels.last().unwrap(), [1, 1]);
        assert!(h.update().is_empty()); // clean now
    }
}
