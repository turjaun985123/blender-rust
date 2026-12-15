//! Result meta data.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/meta_data.cc";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written";

pub fn hash_combine(seed: u64, value: u64) -> u64 {
    let mut h = seed ^ value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}
pub fn hash_f32(v: f32) -> u64 { hash_combine(0, v.to_bits() as u64) }
pub fn hash_str(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CryptomatteMetaData {
    pub manifest: String, pub hash: String, pub conversion: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MetaData {
    pub is_non_color_data: bool,
    pub cryptomatte: CryptomatteMetaData,
    pub fields: std::collections::HashMap<String, String>,
}
pub type MetaDataPtr = std::sync::Arc<MetaData>;
impl MetaData {
    pub fn create() -> MetaDataPtr { std::sync::Arc::new(Self::default()) }
    pub fn copy(&self) -> MetaDataPtr {
        std::sync::Arc::new(Self { is_non_color_data: self.is_non_color_data,
            cryptomatte: self.cryptomatte.clone(), fields: self.fields.clone() })
    }
    pub fn is_cryptomatte_layer(&self) -> bool {
        !self.cryptomatte.manifest.is_empty() || !self.cryptomatte.hash.is_empty()
            || !self.cryptomatte.conversion.is_empty()
    }
    pub fn set_field(&mut self, key: &str, value: &str) {
        self.fields.insert(key.to_string(), value.to_string());
    }
    pub fn get_field(&self, key: &str) -> Option<&str> {
        self.fields.get(key).map(String::as_str)
    }
    pub fn set_cryptomatte_layer(&mut self, layer_name: &str, manifest: &str) {
        self.cryptomatte.manifest = manifest.to_string();
        self.cryptomatte.hash = format!("{:08x}", hash_str(layer_name) as u32);
        self.cryptomatte.conversion = "float32".to_string();
    }
    pub fn delete_self(self) {}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn copy_and_cryptomatte_detection() {
        let mut meta = MetaData::default();
        assert!(!meta.is_cryptomatte_layer());
        meta.set_field("Scene", "S");
        meta.set_cryptomatte_layer("CryptoObject", "{}");
        assert!(meta.is_cryptomatte_layer());
        let copied = meta.copy();
        assert_eq!(copied.get_field("Scene"), Some("S"));
    }
}
