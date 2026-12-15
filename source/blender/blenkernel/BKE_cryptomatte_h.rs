//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_cryptomatte.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Cryptomatte session API: layers collected during rendering, hash
//! lookup by object/material/asset name, matte extraction from ranked
//! (hash, coverage) entries, and metadata storage.
//! Omission: ImBuf/render-result access; entries are plain pairs.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_cryptomatte.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 64;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// MurmurHash3 x86-32, the hash cryptomatte specifies for names.
pub fn hash_mm3(data: &[u8], seed: u32) -> u32 {
    const C1: u32 = 0xcc9e_2d51;
    const C2: u32 = 0x1b87_3593;
    let mut h = seed;
    let mut chunks = data.chunks_exact(4);
    for chunk in &mut chunks {
        let mut k = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        k = k.wrapping_mul(C1);
        k = k.rotate_left(15);
        k = k.wrapping_mul(C2);
        h ^= k;
        h = h.rotate_left(13);
        h = h.wrapping_mul(5).wrapping_add(0xe654_6b64);
    }
    let tail = chunks.remainder();
    let mut k: u32 = 0;
    if tail.len() == 3 { k ^= (tail[2] as u32) << 16; }
    if tail.len() >= 2 { k ^= (tail[1] as u32) << 8; }
    if !tail.is_empty() {
        k ^= tail[0] as u32;
        k = k.wrapping_mul(C1);
        k = k.rotate_left(15);
        k = k.wrapping_mul(C2);
        h ^= k;
    }
    h ^= data.len() as u32;
    // fmix32 finalizer.
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CryptomatteHash(pub u32);
impl CryptomatteHash {
    pub fn from_name(name: &str) -> Self { Self(hash_mm3(name.as_bytes(), 0)) }
    pub fn from_hex_encoded(hex: &str) -> Option<Self> {
        u32::from_str_radix(hex.trim(), 16).ok().map(Self)
    }
    pub fn hex_encoded(&self) -> String { format!("{:08x}", self.0) }
    /// Spec conversion to a float storable in an image: clamp the
    /// exponent away from Inf/NaN patterns.
    pub fn float_encoded(&self) -> f32 {
        let mantissa = self.0 & ((1 << 23) - 1);
        let exponent = ((self.0 >> 23) & 0xff).clamp(1, 254) << 23;
        let sign = (self.0 >> 31) << 31;
        f32::from_bits(sign | exponent | mantissa)
    }
    pub fn from_float_encoded(f: f32) -> Self { Self(f.to_bits()) }
}

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct CryptomatteSession {
    pub layers: BTreeMap<String, BTreeMap<String, CryptomatteHash>>,
    pub metadata: BTreeMap<String, String>,
}
impl CryptomatteSession {
    pub fn init() -> Self { Self::default() }
    /// Session pre-populated with the standard layers of a view layer.
    pub fn init_from_view_layer(use_object: bool, use_material: bool,
                                use_asset: bool) -> Self {
        let mut s = Self::default();
        if use_object { s.add_layer("CryptoObject"); }
        if use_material { s.add_layer("CryptoMaterial"); }
        if use_asset { s.add_layer("CryptoAsset"); }
        s
    }
    pub fn add_layer(&mut self, name: &str) {
        self.layers.entry(name.into()).or_default();
    }
    pub fn layer_names(&self) -> Vec<String> { self.layers.keys().cloned().collect() }
    pub fn hash(&mut self, layer: &str, name: &str) -> u32 {
        let hash = CryptomatteHash::from_name(name);
        self.layers.entry(layer.into()).or_default()
            .insert(name.into(), hash);
        hash.0
    }
    pub fn object_hash(&mut self, object_name: &str) -> u32 {
        self.hash("CryptoObject", object_name)
    }
    pub fn material_hash(&mut self, material_name: &str) -> u32 {
        self.hash("CryptoMaterial", material_name)
    }
    pub fn asset_hash(&mut self, asset_name: &str) -> u32 {
        self.hash("CryptoAsset", asset_name)
    }
    pub fn hash_to_float(hash: u32) -> f32 { CryptomatteHash(hash).float_encoded() }
    pub fn find_name(&self, layer: &str, encoded_hash: f32) -> Option<&str> {
        self.layers.get(layer)?.iter()
            .find(|(_, h)| h.float_encoded().to_bits() == encoded_hash.to_bits())
            .map(|(name, _)| name.as_str())
    }
    pub fn store_metadata(&mut self) {
        for (layer, hashes) in &self.layers {
            let manifest = {
                let entries: Vec<String> = hashes.iter()
                    .map(|(n, h)| format!("{:?}: {:?}", n, h.hex_encoded())).collect();
                format!("{{{}}}", entries.join(", "))
            };
            let key = format!("cryptomatte/{}/manifest",
                CryptomatteHash::from_name(layer).hex_encoded());
            self.metadata.insert(key, manifest);
            let name_key = format!("cryptomatte/{}/name",
                CryptomatteHash::from_name(layer).hex_encoded());
            self.metadata.insert(name_key, layer.clone());
        }
    }
}

/// Coverage of the selected ids in one pixel's ranked entries
/// (`BKE_cryptomatte_entries_to_matte_id`): sum of coverages whose
/// hash is in `matte_ids`.
pub fn entries_to_matte_id(entries: &[(f32, f32)], matte_ids: &[f32]) -> f32 {
    entries.iter()
        .filter(|(hash, _)| matte_ids.iter().any(|id| id.to_bits() == hash.to_bits()))
        .map(|(_, coverage)| coverage)
        .sum()
}
/// Inverse: the ids present in entries, strongest coverage first.
pub fn matte_id_to_entries(entries: &[(f32, f32)]) -> Vec<f32> {
    let mut sorted: Vec<(f32, f32)> = entries.to_vec();
    sorted.sort_by(|a, b| b.1.total_cmp(&a.1));
    sorted.iter().map(|(hash, _)| *hash).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session() {
        let mut s = CryptomatteSession::init_from_view_layer(true, true, false);
        assert_eq!(s.layer_names(), vec!["CryptoMaterial", "CryptoObject"]);
        let h = s.object_hash("Cube");
        let f = CryptomatteSession::hash_to_float(h);
        assert_eq!(s.find_name("CryptoObject", f), Some("Cube"));
        s.store_metadata();
        assert!(s.metadata.keys().any(|k| k.ends_with("/manifest")));
        let entries = [(f, 0.75), (1.0, 0.25)];
        assert_eq!(entries_to_matte_id(&entries, &[f]), 0.75);
        assert_eq!(matte_id_to_entries(&entries)[0], f);
    }
}
