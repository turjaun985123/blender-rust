//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_cryptomatte.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Cryptomatte hashing and layers: name hashes, float encoding, layer
//! manifests (JSON name->hex-hash maps) and metadata keys.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_cryptomatte.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 128;
/// Conversion status of this file.
pub const STATUS: &str = "written";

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

/// `cryptomatte/{hash of layer name}/{key}` metadata key.
pub fn meta_data_key(layer_name: &str, key_name: &str) -> String {
    format!("cryptomatte/{}/{key_name}",
        CryptomatteHash::from_name(layer_name).hex_encoded())
}
/// Layer hash segment of a metadata key, if well-formed.
pub fn extract_layer_hash(key: &str) -> Option<&str> {
    let mut parts = key.split('/');
    if parts.next()? != "cryptomatte" { return None; }
    parts.next()
}
/// Strip the trailing sample number from a pass name:
/// `View Layer.CryptoMaterial02` -> `View Layer.CryptoMaterial`.
pub fn extract_layer_name(render_pass_name: &str) -> &str {
    render_pass_name.trim_end_matches(|c: char| c.is_ascii_digit())
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CryptomatteLayer {
    pub hashes: BTreeMap<String, CryptomatteHash>,
}
impl CryptomatteLayer {
    pub fn add_hash(&mut self, name: &str, hash: CryptomatteHash) {
        self.hashes.insert(name.into(), hash);
    }
    /// Add an ID by name; returns the hash value stored in passes.
    pub fn add_id(&mut self, name: &str) -> u32 {
        let hash = CryptomatteHash::from_name(name);
        self.add_hash(name, hash);
        hash.0
    }
    /// JSON manifest: `{"name": "hexhash", ...}` with sorted keys.
    pub fn manifest(&self) -> String {
        let entries: Vec<String> = self.hashes.iter()
            .map(|(name, hash)| format!("{:?}: {:?}", name, hash.hex_encoded()))
            .collect();
        format!("{{{}}}", entries.join(", "))
    }
    pub fn read_from_manifest(manifest: &str) -> Option<Self> {
        let mut layer = Self::default();
        let body = manifest.trim().strip_prefix('{')?.strip_suffix('}')?;
        if body.trim().is_empty() { return Some(layer); }
        for entry in split_manifest_entries(body) {
            let (name, hex) = entry.split_once(':')?;
            let name = unquote_json(name.trim())?;
            let hex = unquote_json(hex.trim())?;
            layer.add_hash(&name, CryptomatteHash::from_hex_encoded(&hex)?);
        }
        Some(layer)
    }
    /// Name for a float-encoded hash found in a pass, if known.
    pub fn lookup_float(&self, encoded: f32) -> Option<&str> {
        self.hashes.iter()
            .find(|(_, h)| h.float_encoded().to_bits() == encoded.to_bits())
            .map(|(name, _)| name.as_str())
    }
}
fn split_manifest_entries(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut escaped = false;
    for c in body.chars() {
        if escaped { cur.push(c); escaped = false; continue; }
        match c {
            '\\' if in_str => { cur.push(c); escaped = true; }
            '"' => { in_str = !in_str; cur.push(c); }
            ',' if !in_str => { out.push(std::mem::take(&mut cur)); }
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() { out.push(cur); }
    out
}
fn unquote_json(s: &str) -> Option<String> {
    let inner = s.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next()? {
                'n' => out.push('\n'), 't' => out.push('\t'),
                '"' => out.push('"'), '\\' => out.push('\\'),
                '/' => out.push('/'), other => { out.push('\\'); out.push(other); }
            }
        } else { out.push(c); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hashing_and_manifest() {
        // MurmurHash3 x86-32 of empty input with seed 0 is 0.
        assert_eq!(hash_mm3(b"", 0), 0);
        let h = CryptomatteHash::from_name("Cube");
        assert_eq!(CryptomatteHash::from_hex_encoded(&h.hex_encoded()), Some(h));
        assert!(h.float_encoded().is_finite());
        assert_eq!(extract_layer_name("View Layer.CryptoMaterial02"),
                   "View Layer.CryptoMaterial");
        let key = meta_data_key("CryptoObject", "manifest");
        assert_eq!(extract_layer_hash(&key),
                   Some(CryptomatteHash::from_name("CryptoObject").hex_encoded().as_str()));
        let mut layer = CryptomatteLayer::default();
        layer.add_id("Cube");
        layer.add_id("Sphere");
        let parsed = CryptomatteLayer::read_from_manifest(&layer.manifest()).unwrap();
        assert_eq!(parsed, layer);
        assert_eq!(layer.lookup_float(h.float_encoded()), Some("Cube"));
    }
}
