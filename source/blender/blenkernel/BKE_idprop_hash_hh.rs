//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_idprop_hash.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Recursive value hashing of IDProperties (values only, not UI data).
//! Omissions: xxhash state and the full IDProperty type; a local value enum and FNV-style state stand in.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_idprop_hash.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Debug, PartialEq)]
pub enum IdPropertyValue {
    Bool(bool), Int(i32), Float(f32), Double(f64), String(String),
    IntArray(Vec<i32>), FloatArray(Vec<f32>), Group(Vec<(String, IdPropertyValue)>),
    IdPointer(Option<String>),
}
#[derive(Clone, Debug, PartialEq)]
pub struct IdProperty {
    pub name: String,
    pub value: IdPropertyValue,
}

/// Streaming hash state, the analogue of `XXH3_state_t`.
#[derive(Clone, Debug)]
pub struct HashState { state: u64 }
impl Default for HashState {
    fn default() -> Self { Self { state: 0xcbf2_9ce4_8422_2325 } }
}
impl HashState {
    pub fn new() -> Self { Self::default() }
    pub fn update(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.state ^= b as u64;
            self.state = self.state.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    pub fn digest(&self) -> u64 { self.state }
}

fn hash_value(value: &IdPropertyValue, state: &mut HashState) {
    match value {
        IdPropertyValue::Bool(v) => { state.update(b"b"); state.update(&[*v as u8]); }
        IdPropertyValue::Int(v) => { state.update(b"i"); state.update(&v.to_le_bytes()); }
        IdPropertyValue::Float(v) => { state.update(b"f"); state.update(&v.to_bits().to_le_bytes()); }
        IdPropertyValue::Double(v) => { state.update(b"d"); state.update(&v.to_bits().to_le_bytes()); }
        IdPropertyValue::String(v) => { state.update(b"s"); state.update(v.as_bytes()); }
        IdPropertyValue::IntArray(v) => {
            state.update(b"ia");
            for item in v { state.update(&item.to_le_bytes()); }
        }
        IdPropertyValue::FloatArray(v) => {
            state.update(b"fa");
            for item in v { state.update(&item.to_bits().to_le_bytes()); }
        }
        IdPropertyValue::Group(children) => {
            state.update(b"g");
            for (name, child) in children {
                state.update(name.as_bytes());
                hash_value(child, state);
            }
        }
        IdPropertyValue::IdPointer(name) => {
            state.update(b"id");
            if let Some(name) = name { state.update(name.as_bytes()); }
        }
    }
}
/// Hash the value recursively; the property's own name/UI data is excluded
/// at the root, child names inside groups are part of the value.
pub fn hash(base_prop: &IdProperty, hash_state: &mut HashState) {
    hash_value(&base_prop.value, hash_state);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn value_only_hashing() {
        let a = IdProperty { name: "x".into(), value: IdPropertyValue::Int(3) };
        let b = IdProperty { name: "renamed".into(), value: IdPropertyValue::Int(3) };
        let c = IdProperty { name: "x".into(), value: IdPropertyValue::Int(4) };
        let digest = |p: &IdProperty| { let mut s = HashState::new(); hash(p, &mut s); s.digest() };
        assert_eq!(digest(&a), digest(&b));
        assert_ne!(digest(&a), digest(&c));
    }
}
