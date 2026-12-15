//! Rust mirror of `engines/eevee/eevee_cryptomatte.cc`.
//! CPU-mirror: session setup from enabled passes, per-object hash sync,
//! material registration, metadata store. Hashing is a CPU stand-in for
//! `BKE_cryptomatte_hash` / `hash_to_float` (same contract, not bit-equal).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/eevee/eevee_cryptomatte.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 142;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const PASS_CRYPTOMATTE_OBJECT: u32 = 1 << 0;
pub const PASS_CRYPTOMATTE_ASSET: u32 = 1 << 1;
pub const PASS_CRYPTOMATTE_MATERIAL: u32 = 1 << 2;
pub const PASS_CRYPTOMATTE_ALL: u32 =
    PASS_CRYPTOMATTE_OBJECT | PASS_CRYPTOMATTE_ASSET | PASS_CRYPTOMATTE_MATERIAL;
/// Dummy buffer size ensured for API validation when object/asset off.
pub const DUMMY_BUF_LEN: usize = 16;
/// `MAX_NAME` for ID names; the 2-char type prefix is skipped.
pub const MAX_NAME: usize = 66;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerKind { Object, Asset, Material }

impl LayerKind {
    pub fn pass_bit(self) -> u32 {
        match self {
            LayerKind::Object => PASS_CRYPTOMATTE_OBJECT,
            LayerKind::Asset => PASS_CRYPTOMATTE_ASSET,
            LayerKind::Material => PASS_CRYPTOMATTE_MATERIAL,
        }
    }
    pub fn name_suffix(self) -> &'static str {
        match self {
            LayerKind::Object => "CryptoObject",
            LayerKind::Asset => "CryptoAsset",
            LayerKind::Material => "CryptoMaterial",
        }
    }
}

/// Murmur-style finalizer stand-in for the cryptomatte name hash.
pub fn cryptomatte_hash(name: &str) -> u32 {
    let mut h: u32 = 0;
    for &b in name.as_bytes() {
        h = h.wrapping_mul(0x5bd1_e995);
        h ^= b as u32;
        h ^= h >> 15;
    }
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    h
}

/// Hash to float: keep exponent in a safe range, as the original does by
/// masking exponent bits (contract mirror, not bit-identical).
pub fn hash_to_float(hash: u32) -> f32 {
    let masked = (hash & 0x007f_ffff) | 0x3f80_0000;
    f32::from_bits(masked) - 1.0
}

#[derive(Debug, Clone, Default)]
pub struct Layer {
    pub name: String,
    pub kind: Option<LayerKind>,
    /// name -> hash registrations, insertion ordered.
    pub registered: Vec<(String, u32)>,
}

impl Layer {
    pub fn add_id(&mut self, id_name: &str) -> u32 {
        let short = id_short_name(id_name);
        if let Some((_, hash)) = self.registered.iter().find(|(n, _)| n == short) {
            return *hash;
        }
        let hash = cryptomatte_hash(short);
        self.registered.push((short.to_string(), hash));
        hash
    }
}

/// ID name without its 2-char type prefix, truncated to MAX_NAME-2.
pub fn id_short_name(id_name: &str) -> &str {
    let skipped = if id_name.len() > 2 { &id_name[2..] } else { id_name };
    let max = MAX_NAME - 2;
    if skipped.len() > max { &skipped[..max] } else { skipped }
}

#[derive(Debug, Clone, Default)]
pub struct Session { pub layers: Vec<Layer> }

/// Object handle stand-in: id name, parent chain root name, resource ids.
#[derive(Debug, Clone)]
pub struct ObjectHandle {
    pub id_name: String,
    pub asset_root_name: String,
    pub resource_ids: Vec<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct Cryptomatte {
    pub session: Option<Session>,
    pub object_layer: Option<usize>,
    pub asset_layer: Option<usize>,
    pub material_layer: Option<usize>,
    pub object_buf: Vec<[f32; 2]>,
    pub pushed_updates: u32,
    pub metadata_stored: u32,
}

impl Cryptomatte {
    pub fn new() -> Self { Self::default() }

    /// `begin_sync`: session only for non-viewport renders with passes on;
    /// layers matched by name suffix; dummy buffer when object/asset off.
    pub fn begin_sync(&mut self, enabled_passes: u32, is_viewport: bool,
        layer_names: &[String]) {
        let enabled = enabled_passes & PASS_CRYPTOMATTE_ALL;
        self.session = None;
        self.object_layer = None;
        self.asset_layer = None;
        self.material_layer = None;
        if enabled != 0 && !is_viewport {
            let mut session = Session::default();
            for name in layer_names {
                let kind = [LayerKind::Object, LayerKind::Asset, LayerKind::Material]
                    .into_iter()
                    .find(|k| name.ends_with(k.name_suffix()));
                let index = session.layers.len();
                match kind {
                    Some(LayerKind::Object) => self.object_layer = Some(index),
                    Some(LayerKind::Asset) => self.asset_layer = Some(index),
                    Some(LayerKind::Material) => self.material_layer = Some(index),
                    None => {}
                }
                session.layers.push(Layer {
                    name: name.clone(), kind, registered: Vec::new() });
            }
            self.session = Some(session);
        }
        if enabled & (PASS_CRYPTOMATTE_OBJECT | PASS_CRYPTOMATTE_ASSET) == 0 {
            self.object_buf.resize(DUMMY_BUF_LEN, [0.0, 0.0]);
        }
    }

    /// `sync_object`: object hash and asset (root parent) hash per
    /// resource id of the object.
    pub fn sync_object(&mut self, enabled_passes: u32, handle: &ObjectHandle) {
        if enabled_passes & (PASS_CRYPTOMATTE_OBJECT | PASS_CRYPTOMATTE_ASSET) == 0 {
            return;
        }
        let mut hashes = [0.0f32, 0.0];
        if enabled_passes & PASS_CRYPTOMATTE_OBJECT != 0 {
            hashes[0] = self.register_id(LayerKind::Object, &handle.id_name);
        }
        if enabled_passes & PASS_CRYPTOMATTE_ASSET != 0 {
            hashes[1] = self.register_id(LayerKind::Asset, &handle.asset_root_name);
        }
        for &resource_id in &handle.resource_ids {
            let index = resource_id as usize;
            if index >= self.object_buf.len() {
                self.object_buf.resize(index + 1, [0.0, 0.0]);
            }
            self.object_buf[index] = hashes;
        }
    }

    /// `sync_material`: hashes come from shader codegen; registration here
    /// only feeds metadata.
    pub fn sync_material(&mut self, material_id_name: Option<&str>) {
        if let (Some(index), Some(name)) = (self.material_layer, material_id_name) {
            if let Some(session) = &mut self.session {
                if let Some(layer) = session.layers.get_mut(index) {
                    layer.add_id(name);
                }
            }
        }
    }

    /// `end_sync`: push buffer, drop cached layer pointers.
    pub fn end_sync(&mut self) {
        self.pushed_updates += 1;
        self.object_layer = None;
        self.asset_layer = None;
        self.material_layer = None;
    }

    /// `register_id`: via session layer if present, else direct name hash.
    pub fn register_id(&mut self, kind: LayerKind, id_name: &str) -> f32 {
        let layer_index = match kind {
            LayerKind::Object => self.object_layer,
            LayerKind::Asset => self.asset_layer,
            LayerKind::Material => self.material_layer,
        };
        let hash = match (&mut self.session, layer_index) {
            (Some(session), Some(index)) => session.layers
                .get_mut(index)
                .map(|layer| layer.add_id(id_name))
                .unwrap_or_else(|| cryptomatte_hash(id_short_name(id_name))),
            _ => cryptomatte_hash(id_short_name(id_name)),
        };
        hash_to_float(hash)
    }

    /// `store_metadata`: only with a session.
    pub fn store_metadata(&mut self) -> bool {
        if self.session.is_some() {
            self.metadata_stored += 1;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_sync_flow() {
        let mut c = Cryptomatte::new();
        let names = vec!["ViewLayer.CryptoObject".to_string(),
            "ViewLayer.CryptoMaterial".to_string()];
        c.begin_sync(PASS_CRYPTOMATTE_ALL, false, &names);
        assert_eq!(c.object_layer, Some(0));
        assert_eq!(c.material_layer, Some(1));
        let handle = ObjectHandle { id_name: "OBCube".to_string(),
            asset_root_name: "OBRoot".to_string(), resource_ids: vec![3] };
        c.sync_object(PASS_CRYPTOMATTE_OBJECT | PASS_CRYPTOMATTE_ASSET, &handle);
        assert_ne!(c.object_buf[3], [0.0, 0.0]);
        c.sync_material(Some("MAMaterial"));
        c.end_sync();
        assert_eq!(c.pushed_updates, 1);
        assert!(c.object_layer.is_none());
        assert!(c.store_metadata());
    }
    #[test]
    fn viewport_gets_dummy_and_direct_hash() {
        let mut c = Cryptomatte::new();
        c.begin_sync(PASS_CRYPTOMATTE_MATERIAL, true, &[]);
        assert!(c.session.is_none());
        assert_eq!(c.object_buf.len(), DUMMY_BUF_LEN);
        let h = c.register_id(LayerKind::Object, "OBCube");
        assert_eq!(h, hash_to_float(cryptomatte_hash("Cube")));
        assert!(!c.store_metadata());
    }
}
