//! Rust mirror of `engines/eevee/eevee_cryptomatte.hh`.
//! Cryptomatte hashes are stored in an array texture during rasterization
//! and resampled by the film pass; samples sorted/merged for final render.
//! CPU-mirror: session/layer/buffer descriptors over stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/eevee/eevee_cryptomatte.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 80;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `CRYPTOMATTE_BUF_SLOT` storage-buffer slot.
pub const CRYPTOMATTE_BUF_SLOT: i32 = 7;
/// Inline capacity of the object hash buffer (`StorageArrayBuffer<float2, 16>`).
pub const OBJECT_BUF_INLINE_CAPACITY: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Material(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Id(pub u64);

/// Which cryptomatte layer a registration targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CryptomatteLayerKind { Object, Asset, Material }

impl CryptomatteLayerKind {
    pub const ALL: [CryptomatteLayerKind; 3] = [
        CryptomatteLayerKind::Object,
        CryptomatteLayerKind::Asset,
        CryptomatteLayerKind::Material,
    ];
    pub fn pass_name_suffix(self) -> &'static str {
        match self {
            CryptomatteLayerKind::Object => "CryptoObject",
            CryptomatteLayerKind::Asset => "CryptoAsset",
            CryptomatteLayerKind::Material => "CryptoMaterial",
        }
    }
}

/// Stand-in cryptomatte layer: registered names in insertion order.
#[derive(Debug, Clone, Default)]
pub struct CryptomatteLayer {
    pub kind: Option<CryptomatteLayerKind>,
    pub registered: Vec<String>,
}

impl CryptomatteLayer {
    pub fn new(kind: CryptomatteLayerKind) -> Self {
        Self { kind: Some(kind), registered: Vec::new() }
    }
}

/// Stand-in session (`CryptomatteSessionPtr`).
#[derive(Debug, Clone, Default)]
pub struct CryptomatteSession {
    pub layers: Vec<CryptomatteLayer>,
}

/// Per-object hashes (object, asset), indexed by resource id.
#[derive(Debug, Clone, Default)]
pub struct CryptomatteObjectBuf {
    pub entries: Vec<[f32; 2]>,
    pub pushed_updates: u32,
}

impl CryptomatteObjectBuf {
    pub fn resize(&mut self, len: usize) { self.entries.resize(len, [0.0, 0.0]); }
    pub fn get_or_resize(&mut self, index: usize) -> &mut [f32; 2] {
        if index >= self.entries.len() { self.resize(index + 1); }
        &mut self.entries[index]
    }
    pub fn push_update(&mut self) { self.pushed_updates += 1; }
}

/// Binding recorded by `bind_resources(pass)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SsboBinding { pub slot: i32, pub entry_count: usize }

/// `Cryptomatte` state; layer pointers become indices into the session.
#[derive(Debug, Clone, Default)]
pub struct Cryptomatte {
    pub session: Option<CryptomatteSession>,
    pub object_layer: Option<usize>,
    pub asset_layer: Option<usize>,
    pub material_layer: Option<usize>,
    pub object_buf: CryptomatteObjectBuf,
}

impl Cryptomatte {
    pub fn new() -> Self { Self::default() }
    pub fn bind_resources(&self) -> SsboBinding {
        SsboBinding { slot: CRYPTOMATTE_BUF_SLOT,
            entry_count: self.object_buf.entries.len() }
    }
    pub fn layer_index(&self, kind: CryptomatteLayerKind) -> Option<usize> {
        match kind {
            CryptomatteLayerKind::Object => self.object_layer,
            CryptomatteLayerKind::Asset => self.asset_layer,
            CryptomatteLayerKind::Material => self.material_layer,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buffer_and_binding() {
        let mut crypto = Cryptomatte::new();
        crypto.object_buf.resize(OBJECT_BUF_INLINE_CAPACITY);
        *crypto.object_buf.get_or_resize(20) = [1.0, 2.0];
        assert_eq!(crypto.object_buf.entries.len(), 21);
        assert_eq!(crypto.bind_resources().slot, 7);
        assert_eq!(CryptomatteLayerKind::Material.pass_name_suffix(),
            "CryptoMaterial");
    }
}
