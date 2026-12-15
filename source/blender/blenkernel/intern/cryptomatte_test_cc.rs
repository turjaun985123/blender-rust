//! Cryptomatte tests: metadata keys, layer-name extraction, manifest
//! round-trips (including quoted and malformed manifests) and a
//! session rebuilt from stamp data. ImBuf/RenderResult are plain
//! key/value maps here; that live integration is the named omission.
//! A minimal local implementation is included so the file is
//! self-contained.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/cryptomatte_test.cc";
pub const ORIGINAL_LINES: u32 = 170;
pub const STATUS: &str = "written-partial: ImBuf/RenderResult stamp integration replaced by key/value maps; all upstream test cases reproduced against a local implementation";

fn hash_mm3(data: &[u8]) -> u32 {
    const C1: u32 = 0xcc9e_2d51;
    const C2: u32 = 0x1b87_3593;
    let mut h = 0u32;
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
        for &b in tail.iter().rev() { k = (k << 8) | u32::from(b); }
        h ^= k.wrapping_mul(C1).rotate_left(15).wrapping_mul(C2);
    }
    h ^= data.len() as u32;
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

pub fn meta_data_key(layer_name: &str, key: &str) -> String {
    format!("cryptomatte/{:.7}/{key}", format!("{:08x}", hash_mm3(layer_name.as_bytes())))
}

pub fn extract_layer_name(pass: &str) -> &str {
    pass.trim_end_matches(|c: char| c.is_ascii_digit())
}

pub fn extract_layer_hash(key: &str) -> &str {
    let (Some(a), Some(b)) = (key.find('/'), key.rfind('/')) else { return "" };
    if b <= a { "" } else { &key[a + 1..b] }
}

#[derive(Default, PartialEq, Debug)]
pub struct Layer {
    pub entries: Vec<(String, u32)>,
}

impl Layer {
    pub fn add_hash(&mut self, name: &str, hash: u32) {
        if let Some(e) = self.entries.iter_mut().find(|(n, _)| n == name) {
            e.1 = hash;
        } else {
            self.entries.push((name.to_owned(), hash));
        }
    }
    pub fn manifest(&self) -> String {
        let parts: Vec<String> = self.entries.iter().map(|(name, hash)| {
            let mut quoted = String::from("\"");
            for c in name.chars() {
                if c == '"' || c == '\\' { quoted.push('\\'); }
                quoted.push(c);
            }
            format!("{quoted}\":\"{hash:08x}\"")
        }).collect();
        format!("{{{}}}", parts.join(","))
    }
    pub fn read_from_manifest(manifest: &str) -> Layer {
        let mut layer = Layer::default();
        let mut rest = manifest.trim_start();
        if !rest.starts_with('{') { return layer; }
        rest = &rest[1..];
        loop {
            rest = rest.trim_start();
            if rest.is_empty() { break; }
            match rest.as_bytes()[0] {
                b'"' => {
                    let Some((name, after)) = take_quoted(rest) else { break };
                    let after = after.trim_start();
                    if !after.starts_with(':') { break; }
                    let after = after[1..].trim_start();
                    let Some((hex, after)) = take_quoted(after) else { break };
                    layer.add_hash(&name.replace('\\', ""),
                        u32::from_str_radix(&hex, 16).unwrap_or(0));
                    rest = after;
                }
                b',' => rest = &rest[1..],
                b'}' => break,
                _ => break,
            }
        }
        layer
    }
}

fn take_quoted(s: &str) -> Option<(String, &str)> {
    if !s.starts_with('"') { return None; }
    let bytes = s.as_bytes();
    let mut i = 1;
    let mut skip = false;
    while i < bytes.len() {
        if skip {
            skip = false;
        } else if bytes[i] == b'\\' {
            skip = true;
        } else if bytes[i] == b'"' {
            return Some((s[1..i].to_owned(), &s[i + 1..]));
        }
        i += 1;
    }
    None
}

/// Rebuild (layer name, manifest) pairs from stamp metadata, then
/// re-stamp them under freshly hashed keys.
pub fn session_from_stamp_data(stamp: &[(String, String)]) -> Vec<(String, String)> {
    let mut names: Vec<(&str, &str)> = Vec::new();
    for (k, v) in stamp {
        if k.starts_with("cryptomatte/") && k.ends_with("/name") {
            names.push((extract_layer_hash(k), v));
        }
    }
    let mut layers: Vec<(String, Layer)> = Vec::new();
    for (k, v) in stamp {
        if k.starts_with("cryptomatte/") && k.ends_with("/manifest") {
            if let Some((_, name)) = names.iter().find(|(h, _)| *h == extract_layer_hash(k)) {
                layers.push(((*name).to_owned(), Layer::read_from_manifest(v)));
            }
        }
    }
    let mut out = Vec::new();
    for (name, layer) in &layers {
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

pub fn validate_stamp_data(stamp: &[(String, String)]) -> Vec<String> {
    let expected: [(&str, &str); 8] = [
        ("cryptomatte/67da54b/name", "layer1"),
        ("cryptomatte/67da54b/hash", "MurmurHash3_32"),
        ("cryptomatte/67da54b/conversion", "uint32_to_float32"),
        ("cryptomatte/67da54b/manifest", "{\"Object\":\"12345678\"}"),
        ("cryptomatte/79b2306/name", "layer2"),
        ("cryptomatte/79b2306/hash", "MurmurHash3_32"),
        ("cryptomatte/79b2306/conversion", "uint32_to_float32"),
        ("cryptomatte/79b2306/manifest", "{\"Object2\":\"87654321\"}"),
    ];
    let mut errors = Vec::new();
    for (key, value) in stamp {
        if !key.starts_with("cryptomatte/") { continue; }
        match expected.iter().find(|(k, _)| k == key) {
            Some((_, want)) if want == value => {}
            _ => errors.push(format!("Unhandled {key}: {value}")),
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_manifest(expected: &str, manifest: &str) {
        assert_eq!(Layer::read_from_manifest(manifest).manifest(), expected);
    }

    #[test]
    fn meta_data_key_cases() {
        assert_eq!(meta_data_key("ViewLayer.CryptoMaterial", "key"),
            "cryptomatte/c7dbf5e/key");
        assert_eq!(meta_data_key("𝖚𝖓𝖎𝖈𝖔𝖉𝖊.CryptoMaterial", "𝓴𝓮𝔂"),
            "cryptomatte/b990b65/𝓴𝓮𝔂");
    }

    #[test]
    fn extract_layer_name_cases() {
        assert_eq!(extract_layer_name("ViewLayer.CryptoMaterial00"),
            "ViewLayer.CryptoMaterial");
        assert_eq!(extract_layer_name("𝖚𝖓𝖎𝖈𝖔𝖉𝖊13"), "𝖚𝖓𝖎𝖈𝖔𝖉𝖊");
        assert_eq!(extract_layer_name("NoTrailingSampleNumber"),
            "NoTrailingSampleNumber");
        assert_eq!(extract_layer_name("W1thM1dd13Numb3rs09"), "W1thM1dd13Numb3rs");
        assert_eq!(extract_layer_name("0123"), "");
        assert_eq!(extract_layer_name(""), "");
    }

    #[test]
    fn layer_and_quoted() {
        let mut layer = Layer::default();
        assert_eq!(layer.manifest(), "{}");
        layer.add_hash("Object", 123);
        assert_eq!(layer.manifest(), "{\"Object\":\"0000007b\"}");
        layer.add_hash("Object2", 123_245_678);
        assert_eq!(layer.manifest(),
            "{\"Object\":\"0000007b\",\"Object2\":\"0758946e\"}");
        let mut quoted = Layer::default();
        quoted.add_hash("\"Object\"", 123);
        assert_eq!(quoted.manifest(), "{\"\\\"Object\\\"\":\"0000007b\"}");
    }

    #[test]
    fn layer_from_manifest_cases() {
        check_manifest("{}", "{}");
        check_manifest("{\"Object\":\"12345678\"}", "{\"Object\": \"12345678\"}");
        check_manifest("{\"Object\":\"12345678\",\"Object2\":\"87654321\"}",
            "  {  \"Object\"  :  \"12345678\"  ,  \"Object2\"  :  \"87654321\"  }  ");
        check_manifest("{\"Object\\\"01\\\"\":\"12345678\"}",
            "{\"Object\\\"01\\\"\": \"12345678\"}");
    }

    #[test]
    fn extract_layer_hash_cases() {
        assert_eq!(extract_layer_hash("cryptomatte/eb4c67b/conversion"), "eb4c67b");
        assert_eq!(extract_layer_hash("cryptomatte/qwerty/name"), "qwerty");
        assert_eq!(extract_layer_hash("cryptomatte/name"), "");
        assert_eq!(extract_layer_hash("cryptomatte/"), "");
    }

    #[test]
    fn session_from_stamp_data_case() {
        let stamp: Vec<(String, String)> = [
            ("cryptomatte/qwerty/name", "layer1"),
            ("cryptomatte/qwerty/manifest", "{\"Object\":\"12345678\"}"),
            ("cryptomatte/uiop/name", "layer2"),
            ("cryptomatte/uiop/manifest", "{\"Object2\":\"87654321\"}"),
        ].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        let restamped = session_from_stamp_data(&stamp);
        assert_eq!(restamped.len(), 8);
        assert!(validate_stamp_data(&restamped).is_empty(),
            "{:?}", validate_stamp_data(&restamped));
    }

    #[test]
    fn parsing_malformed_manifests() {
        // Escaped slashes are unescaped; a truncated final entry is
        // dropped while complete entries survive.
        check_manifest(
            "{\"/obj/box:polygons:1\":\"9d416418\",\"/obj/instance1:instances:0\":\"0d54c6cc\"}",
            "{\"\\/obj\\/box:polygons:1\":\"9d416418\",\"\\/obj\\/instance1:instances:0\":\"0d54c6cc\",\"\\/obj\\/instance1:instance",
        );
    }
}
