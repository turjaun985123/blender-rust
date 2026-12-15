//! Cryptomatte session, layer, hash and manifest handling.
//! DNA Main/Scene/ViewLayer/Object/Material, ImBuf metadata and
//! RenderResult stamp storage are plain name lists / key-value pairs
//! here; those live integrations are the named omission.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/cryptomatte.cc";
pub const ORIGINAL_LINES: u32 = 656;
pub const STATUS: &str = "written-partial: DNA Main/Scene/ViewLayer/Object/Material traversal, ImBuf metadata and RenderResult stamp storage replaced by plain data; hashing, manifest, session and matte-id logic implemented";

pub const PASS_OBJECT: &str = "CryptoObject";
pub const PASS_ASSET: &str = "CryptoAsset";
pub const PASS_MATERIAL: &str = "CryptoMaterial";

/// MurmurHash3 x86 32-bit, as used for cryptomatte identifiers.
pub fn hash_mm3(data: &[u8], seed: u32) -> u32 {
    const C1: u32 = 0xcc9e_2d51;
    const C2: u32 = 0x1b87_3593;
    let mut h = seed;
    let mut chunks = data.chunks_exact(4);
    for chunk in &mut chunks {
        let mut k = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        k = k.wrapping_mul(C1).rotate_left(15).wrapping_mul(C2);
        h ^= k;
        h = h.rotate_left(13).wrapping_mul(5).wrapping_add(0xe654_6b64);
    }
    let tail = chunks.remainder();
    if !tail.is_empty() {
        let mut k = 0u32;
        for &b in tail.iter().rev() {
            k = (k << 8) | u32::from(b);
        }
        k = k.wrapping_mul(C1).rotate_left(15).wrapping_mul(C2);
        h ^= k;
    }
    h ^= data.len() as u32;
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CryptomatteHash(pub u32);

impl CryptomatteHash {
    pub fn from_name(name: &str) -> Self { Self(hash_mm3(name.as_bytes(), 0)) }
    pub fn from_hex_encoded(s: &str) -> Self {
        Self(u32::from_str_radix(s.trim(), 16).unwrap_or(0))
    }
    pub fn hex_encoded(self) -> String { format!("{:08x}", self.0) }
    /// Reinterpret hash bits as float, clamping exponent away from
    /// zero, infinities and NaNs.
    pub fn float_encoded(self) -> f32 {
        let mantissa = self.0 & ((1 << 23) - 1);
        let exponent = ((self.0 >> 23) & 0xff).clamp(1, 254) << 23;
        f32::from_bits(((self.0 >> 31) << 31) | exponent | mantissa)
    }
}

pub fn cryptomatte_hash(name: &str) -> u32 { CryptomatteHash::from_name(name).0 }
pub fn hash_to_float(hash: u32) -> f32 { CryptomatteHash(hash).float_encoded() }

fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        if c == '"' || c == '\\' { out.push('\\'); }
        out.push(c);
    }
    out.push('"');
    out
}

/// Length including both quotes of the quoted string starting `s`.
fn quoted_len(s: &str) -> usize {
    let bytes = s.as_bytes();
    let mut len = 1usize;
    let mut skip_next = false;
    while len < bytes.len() {
        let c = bytes[len];
        if skip_next {
            skip_next = false;
        } else {
            if c == b'\\' { skip_next = true; }
            if c == b'"' { return len + 1; }
        }
        len += 1;
    }
    len
}

fn unquote(s: &str) -> String { s.chars().filter(|&c| c != '\\').collect() }
fn skip_ws(s: &str) -> &str { s.trim_start_matches(|c: char| c.is_ascii_whitespace()) }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CryptomatteLayer {
    pub hashes: Vec<(String, CryptomatteHash)>,
}

impl CryptomatteLayer {
    pub fn new() -> Self { Self::default() }
    pub fn add_hash(&mut self, name: &str, hash: CryptomatteHash) {
        if let Some(e) = self.hashes.iter_mut().find(|(n, _)| n == name) {
            e.1 = hash;
        } else {
            self.hashes.push((name.to_owned(), hash));
        }
    }
    pub fn add_id_name(&mut self, name: &str) -> u32 {
        let hash = CryptomatteHash::from_name(name);
        self.add_hash(name, hash);
        hash.0
    }
    pub fn find_name(&self, encoded: f32) -> Option<&str> {
        self.hashes.iter().find(|(_, h)| h.float_encoded() == encoded).map(|(n, _)| n.as_str())
    }
    pub fn manifest(&self) -> String {
        let mut out = String::from("{");
        for (i, (name, hash)) in self.hashes.iter().enumerate() {
            if i > 0 { out.push(','); }
            out.push_str(&quote(name));
            out.push_str(":\"");
            out.push_str(&hash.hex_encoded());
            out.push('"');
        }
        out.push('}');
        out
    }
    /// Entries parsed before a failure are kept (malformed manifests
    /// in the wild are truncated).
    pub fn read_from_manifest(manifest: &str) -> Self {
        let mut layer = Self::new();
        let _ = layer.parse_manifest(manifest);
        layer
    }
    pub fn parse_manifest(&mut self, manifest: &str) -> bool {
        let mut rest = skip_ws(manifest);
        if !rest.starts_with('{') { return false; }
        rest = &rest[1..];
        loop {
            if rest.is_empty() { return false; }
            match rest.as_bytes()[0] {
                b'"' => {
                    let qlen = quoted_len(rest);
                    if qlen < 2 || qlen > rest.len() { return false; }
                    let name = unquote(&rest[1..qlen - 1]);
                    rest = skip_ws(&rest[qlen..]);
                    if !rest.starts_with(':') { return false; }
                    rest = skip_ws(&rest[1..]);
                    if !rest.starts_with('"') { return false; }
                    let hlen = quoted_len(rest);
                    if hlen < 2 || hlen > rest.len() { return false; }
                    let hash = CryptomatteHash::from_hex_encoded(&rest[1..hlen - 1]);
                    rest = &rest[hlen..];
                    self.add_hash(&name, hash);
                }
                b',' => rest = &rest[1..],
                b'}' => return skip_ws(&rest[1..]).is_empty(),
                _ => return false,
            }
            rest = skip_ws(rest);
        }
    }
}

fn layer_name_hash(layer_name: &str) -> String {
    format!("{:08x}", hash_mm3(layer_name.as_bytes(), 0))[..7].to_owned()
}
pub fn meta_data_key(layer_name: &str, key_name: &str) -> String {
    format!("cryptomatte/{}/{}", layer_name_hash(layer_name), key_name)
}
pub fn extract_layer_name(render_pass_name: &str) -> &str {
    let bytes = render_pass_name.as_bytes();
    let mut end = bytes.len();
    while end > 0 && bytes[end - 1].is_ascii_digit() { end -= 1; }
    &render_pass_name[..end]
}
pub fn extract_layer_hash(key: &str) -> &str {
    let (Some(start), Some(end)) = (key.find('/'), key.rfind('/')) else { return "" };
    if end <= start { "" } else { &key[start + 1..end] }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CryptomatteFlags { pub object: bool, pub asset: bool, pub material: bool }

#[derive(Clone, Debug, Default)]
pub struct CryptomatteSession {
    pub layers: Vec<(String, CryptomatteLayer)>,
    pub layer_names: Vec<String>,
}

impl CryptomatteSession {
    pub fn new() -> Self { Self::default() }

    pub fn from_names(objects: &[&str], asset_roots: &[&str], materials: &[&str]) -> Self {
        let mut s = Self::new();
        if !objects.is_empty() {
            for n in objects { s.add_layer(PASS_OBJECT).add_id_name(n); }
            for n in asset_roots { s.add_layer(PASS_ASSET).add_id_name(n); }
        }
        for n in materials { s.add_layer(PASS_MATERIAL).add_id_name(n); }
        s
    }

    pub fn from_metadata<'a>(metadata: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let pairs: Vec<(&str, &str)> = metadata.into_iter().collect();
        let mut hash_to_name: Vec<(&str, &str)> = Vec::new();
        for (key, value) in &pairs {
            if key.starts_with("cryptomatte/") && key.ends_with("/name") {
                hash_to_name.push((extract_layer_hash(key), value));
            }
        }
        let mut s = Self::new();
        for (key, value) in &pairs {
            if !key.starts_with("cryptomatte/") || !key.ends_with("/manifest") { continue; }
            let hash = extract_layer_hash(key);
            if let Some((_, name)) = hash_to_name.iter().find(|(h, _)| *h == hash) {
                let name = (*name).to_owned();
                s.add_layer(&name).parse_manifest(value);
            }
        }
        s
    }

    /// Empty flag set means all passes. Names only with build_meta_data.
    pub fn init_view_layer(&mut self, view_layer: &str, flags: CryptomatteFlags,
        build_meta_data: bool, objects: &[&str], asset_roots: &[&str], materials: &[&str]) {
        let flags = if !flags.object && !flags.asset && !flags.material {
            CryptomatteFlags { object: true, asset: true, material: true }
        } else { flags };
        for (enabled, pass, names) in [
            (flags.object, PASS_OBJECT, objects),
            (flags.asset, PASS_ASSET, asset_roots),
            (flags.material, PASS_MATERIAL, materials),
        ] {
            if enabled {
                let layer = self.add_layer(&format!("{view_layer}.{pass}"));
                if build_meta_data {
                    for n in names { layer.add_id_name(n); }
                }
            }
        }
    }

    pub fn add_layer(&mut self, name: &str) -> &mut CryptomatteLayer {
        if !self.layer_names.iter().any(|n| n == name) {
            self.layer_names.push(name.to_owned());
        }
        if let Some(pos) = self.layers.iter().position(|(n, _)| n == name) {
            &mut self.layers[pos].1
        } else {
            self.layers.push((name.to_owned(), CryptomatteLayer::new()));
            &mut self.layers.last_mut().expect("just pushed").1
        }
    }
    pub fn layer(&self, name: &str) -> Option<&CryptomatteLayer> {
        self.layers.iter().find(|(n, _)| n == name).map(|(_, l)| l)
    }
    pub fn layer_mut(&mut self, name: &str) -> Option<&mut CryptomatteLayer> {
        self.layers.iter_mut().find(|(n, _)| n == name).map(|(_, l)| l)
    }
    pub fn find_name(&self, encoded: f32) -> Option<&str> {
        self.layers.iter().find_map(|(_, l)| l.find_name(encoded))
    }
    pub fn object_hash(&mut self, layer: &str, object: &str) -> Option<u32> {
        Some(self.layer_mut(layer)?.add_id_name(object))
    }
    pub fn material_hash(&mut self, layer: &str, material: Option<&str>) -> u32 {
        material.map_or(0, |m| self.object_hash(layer, m).unwrap_or(0))
    }
    pub fn asset_hash(&mut self, layer: &str, parent_chain: &[&str]) -> Option<u32> {
        self.object_hash(layer, parent_chain.last()?)
    }
    pub fn store_metadata(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for (name, layer) in &self.layers {
            for (key, value) in [
                ("name", name.clone()),
                ("hash", "MurmurHash3_32".to_owned()),
                ("conversion", "uint32_to_float32".to_owned()),
                ("manifest", layer.manifest()),
            ] {
                out.push((meta_data_key(name, key), value));
            }
        }
        out
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CryptomatteEntry { pub name: String, pub encoded_hash: f32 }

pub fn entries_to_matte_id(entries: &[CryptomatteEntry]) -> String {
    entries.iter().map(|e| {
        if e.name.is_empty() { format!("<{:.9}>", e.encoded_hash) } else { e.name.clone() }
    }).collect::<Vec<_>>().join(",")
}

pub fn matte_id_to_entries(matte_id: Option<&str>) -> Vec<CryptomatteEntry> {
    let Some(matte_id) = matte_id else { return Vec::new() };
    let mut entries = Vec::new();
    for token in matte_id.split(',') {
        let token = token.trim_matches(' ');
        if token.is_empty() { continue; }
        if token.starts_with('<') && token.ends_with('>') && token.len() >= 2 {
            entries.push(CryptomatteEntry {
                name: String::new(),
                encoded_hash: token[1..token.len() - 1].parse().unwrap_or(0.0),
            });
        } else {
            entries.push(CryptomatteEntry {
                name: token.to_owned(),
                encoded_hash: hash_to_float(cryptomatte_hash(token)),
            });
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest_round_trip_and_quoting() {
        let mut layer = CryptomatteLayer::new();
        assert_eq!(layer.manifest(), "{}");
        layer.add_hash("Object", CryptomatteHash(123));
        layer.add_hash("\"Object2\"", CryptomatteHash(123_245_678));
        assert_eq!(layer.manifest(),
            "{\"Object\":\"0000007b\",\"\\\"Object2\\\"\":\"0758946e\"}");
        assert_eq!(CryptomatteLayer::read_from_manifest(&layer.manifest()), layer);
    }
    #[test]
    fn metadata_and_lookup() {
        assert_eq!(meta_data_key("ViewLayer.CryptoMaterial", "key"),
            "cryptomatte/c7dbf5e/key");
        assert_eq!(extract_layer_name("ViewLayer.CryptoMaterial00"),
            "ViewLayer.CryptoMaterial");
        assert_eq!(extract_layer_name("0123"), "");
        assert_eq!(extract_layer_hash("cryptomatte/eb4c67b/conversion"), "eb4c67b");
        assert_eq!(extract_layer_hash("cryptomatte/name"), "");
        let mut s = CryptomatteSession::from_names(&["Cube"], &["Cube"], &["Mat"]);
        let hash = s.object_hash(PASS_OBJECT, "Cube").expect("layer");
        assert_eq!(s.find_name(hash_to_float(hash)), Some("Cube"));
        let restored = CryptomatteSession::from_metadata(
            s.store_metadata().iter().map(|(k, v)| (k.as_str(), v.as_str())));
        assert_eq!(restored.layer_names, s.layer_names);
    }
    #[test]
    fn matte_id_entries() {
        let entries = matte_id_to_entries(Some("Cube, <1.5>, ,Sphere"));
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[1].encoded_hash, 1.5);
        assert_eq!(entries_to_matte_id(&entries[..1]), "Cube");
        assert!(matte_id_to_entries(None).is_empty());
    }
}
