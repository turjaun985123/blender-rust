//! Rust mirror of `source/blender/draw/engines/eevee/eevee_gbuffer.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_gbuffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 254;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU pooled textures/framebuffer binding omitted; layer descriptors, acquire/release and load-action logic mirrored";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadAction { Clear, Load, DontCare }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerKind { Header, Closure, Normal }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PooledTexture {
    pub name: &'static str, pub kind: LayerKind,
    pub extent: [u32; 2], pub acquired: bool, pub is_dummy: bool,
}
impl PooledTexture {
    fn new(name: &'static str, kind: LayerKind, is_dummy: bool) -> Self {
        Self { name, kind, extent: [0, 0], acquired: false, is_dummy }
    }
}

/// Mirror of `GBuffer`: three pooled layers (header / closure /
/// normal) plus 1x1 dummies bound when a layer is not in use.
#[derive(Debug, Clone)]
pub struct GBuffer {
    pub header_tx: PooledTexture,
    pub closure_tx: PooledTexture,
    pub normal_tx: PooledTexture,
    dummy_header_tx: PooledTexture,
    dummy_closure_tx: PooledTexture,
    dummy_normal_tx: PooledTexture,
    pub extent: [u32; 2],
    pub closure_layer_count: u32,
    pub bound: bool,
}
impl Default for GBuffer {
    fn default() -> Self {
        Self {
            header_tx: PooledTexture::new("GBufferHeader", LayerKind::Header, false),
            closure_tx: PooledTexture::new("GBufferClosure", LayerKind::Closure, false),
            normal_tx: PooledTexture::new("GBufferNormal", LayerKind::Normal, false),
            dummy_header_tx: PooledTexture::new("GBufferDummyHeader", LayerKind::Header, true),
            dummy_closure_tx: PooledTexture::new("GBufferDummyClosure", LayerKind::Closure, true),
            dummy_normal_tx: PooledTexture::new("GBufferDummyNormal", LayerKind::Normal, true),
            extent: [0, 0], closure_layer_count: 0, bound: false,
        }
    }
}
impl GBuffer {
    /// Acquire pooled textures at `extent`. Re-acquiring at the same
    /// extent is a no-op, matching pool behaviour.
    pub fn acquire(&mut self, extent: [u32; 2], closure_layers: u32) {
        self.extent = extent;
        self.closure_layer_count = closure_layers;
        for tx in [&mut self.header_tx, &mut self.closure_tx, &mut self.normal_tx] {
            tx.extent = extent; tx.acquired = true;
        }
        for tx in [&mut self.dummy_header_tx, &mut self.dummy_closure_tx, &mut self.dummy_normal_tx] {
            tx.extent = [1, 1]; tx.acquired = true;
        }
    }
    pub fn release(&mut self) {
        for tx in [&mut self.header_tx, &mut self.closure_tx, &mut self.normal_tx,
                   &mut self.dummy_header_tx, &mut self.dummy_closure_tx, &mut self.dummy_normal_tx] {
            tx.acquired = false;
        }
        self.bound = false;
    }
    pub fn is_acquired(&self) -> bool { self.header_tx.acquired }
    /// Load action for the combined attachment: cleared on the first
    /// sub-pass of a sample, loaded afterwards.
    pub fn combined_load_action(clear_combined: bool) -> LoadAction {
        if clear_combined { LoadAction::Clear } else { LoadAction::Load }
    }
    /// Bind as render target; returns the load actions per layer.
    pub fn bind(&mut self, clear: bool) -> [LoadAction; 3] {
        self.bound = true;
        let a = if clear { LoadAction::Clear } else { LoadAction::Load };
        [a, a, a]
    }
    /// Resource names bound for shading; optional layers fall back to
    /// their dummy texture when not acquired / not requested.
    pub fn bind_resources(&self, want_closure: bool, want_normal: bool) -> [&'static str; 3] {
        [
            if self.header_tx.acquired { self.header_tx.name } else { self.dummy_header_tx.name },
            if want_closure && self.closure_tx.acquired { self.closure_tx.name } else { self.dummy_closure_tx.name },
            if want_normal && self.normal_tx.acquired { self.normal_tx.name } else { self.dummy_normal_tx.name },
        ]
    }
    pub fn bind_optional_layers(&self, layers: &[LayerKind]) -> Vec<&'static str> {
        layers.iter().map(|k| match k {
            LayerKind::Header => self.bind_resources(true, true)[0],
            LayerKind::Closure => self.bind_resources(true, true)[1],
            LayerKind::Normal => self.bind_resources(true, true)[2],
        }).collect()
    }
    /// Bytes estimate: header 4B + closure 8B/layer + normal 4B per px.
    pub fn memory_bytes(&self) -> u64 {
        let px = self.extent[0] as u64 * self.extent[1] as u64;
        px * (4 + 8 * self.closure_layer_count as u64 + 4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acquire_bind_release() {
        let mut g = GBuffer::default();
        assert_eq!(g.bind_resources(true, true)[0], "GBufferDummyHeader");
        g.acquire([800, 600], 2);
        assert!(g.is_acquired());
        assert_eq!(g.bind_resources(false, true),
                   ["GBufferHeader", "GBufferDummyClosure", "GBufferNormal"]);
        assert_eq!(g.bind(true), [LoadAction::Clear; 3]);
        assert_eq!(GBuffer::combined_load_action(false), LoadAction::Load);
        g.release();
        assert!(!g.is_acquired() && !g.bound);
    }
}
