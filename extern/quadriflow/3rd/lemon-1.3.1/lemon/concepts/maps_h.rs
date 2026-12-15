//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/maps.h`
//! (LEMON 1.3.1, EGRES; Boost Software License 1.0, see upstream LICENSE).
//! Reimplemented in Rust; no verbatim C++.
//!
//! Map concepts: read, write, read-write and reference maps. Rust
//! traits carry the concepts; concrete maps over index keys follow.

pub const ORIGINAL_PATH: &str =
    "extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/maps.h";
pub const ORIGINAL_LINES: u32 = 223;
pub const STATUS: &str =
    "written-partial: C++ concept-check template machinery (Constraints/checkConcept, enable_if tags) replaced by Rust traits";

pub trait ReadMap {
    type Key;
    type Value;
    fn get(&self, key: &Self::Key) -> Self::Value;
}
pub trait WriteMap {
    type Key;
    type Value;
    fn set(&mut self, key: &Self::Key, value: Self::Value);
}
pub trait ReadWriteMap: ReadMap + WriteMap {}
pub trait ReferenceMap: ReadWriteMap {
    fn get_ref(&mut self, key: &Self::Key) -> &mut Self::Value;
    fn get_const_ref(&self, key: &Self::Key) -> &Self::Value;
}

#[derive(Clone, Copy, Debug)]
pub struct ConstMap<V: Clone>(pub V);
impl<K, V: Clone> ReadMap for ConstMap<V> {
    type Key = K;
    type Value = V;
    fn get(&self, _key: &K) -> V {
        self.0.clone()
    }
}

#[derive(Clone, Debug)]
pub struct VectorMap<V: Clone> {
    values: Vec<V>,
    default: V,
}
impl<V: Clone> VectorMap<V> {
    pub fn new(size: usize, default: V) -> Self {
        Self {
            values: vec![default.clone(); size],
            default,
        }
    }
    pub fn resize(&mut self, size: usize) {
        self.values.resize(size, self.default.clone());
    }
    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
    pub fn as_slice(&self) -> &[V] {
        &self.values
    }
    fn ensure(&mut self, key: usize) {
        if key >= self.values.len() {
            self.resize(key + 1);
        }
    }
}
impl<V: Clone> ReadMap for VectorMap<V> {
    type Key = usize;
    type Value = V;
    fn get(&self, key: &usize) -> V {
        self.values
            .get(*key)
            .cloned()
            .unwrap_or_else(|| self.default.clone())
    }
}
impl<V: Clone> WriteMap for VectorMap<V> {
    type Key = usize;
    type Value = V;
    fn set(&mut self, key: &usize, value: V) {
        self.ensure(*key);
        self.values[*key] = value;
    }
}
impl<V: Clone> ReadWriteMap for VectorMap<V> {}
impl<V: Clone> ReferenceMap for VectorMap<V> {
    fn get_ref(&mut self, key: &usize) -> &mut V {
        self.ensure(*key);
        &mut self.values[*key]
    }
    fn get_const_ref(&self, key: &usize) -> &V {
        self.values.get(*key).unwrap_or(&self.default)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct IdentityMap;
impl ReadMap for IdentityMap {
    type Key = usize;
    type Value = usize;
    fn get(&self, key: &usize) -> usize {
        *key
    }
}

#[derive(Clone, Debug)]
pub struct NegMap<M>(pub M);
impl<M: ReadMap<Value = i64>> ReadMap for NegMap<M> {
    type Key = M::Key;
    type Value = i64;
    fn get(&self, key: &M::Key) -> i64 {
        -self.0.get(key)
    }
}

/// Composition: `outer[inner[key]]`.
#[derive(Clone, Debug)]
pub struct ComposeMap<Outer, Inner> {
    pub outer: Outer,
    pub inner: Inner,
}
impl<Outer, Inner> ReadMap for ComposeMap<Outer, Inner>
where
    Inner: ReadMap,
    Outer: ReadMap<Key = Inner::Value>,
{
    type Key = Inner::Key;
    type Value = Outer::Value;
    fn get(&self, key: &Inner::Key) -> Outer::Value {
        self.outer.get(&self.inner.get(key))
    }
}

pub fn copy_map<R, W>(from: &R, to: &mut W, keys: &[R::Key])
where
    R: ReadMap,
    W: WriteMap<Key = R::Key, Value = R::Value>,
{
    for k in keys {
        to.set(k, from.get(k));
    }
}

/// Constraint analogue: read back what was written.
pub fn check_read_write<M>(map: &mut M, key: &M::Key, value: M::Value) -> bool
where
    M: ReadWriteMap,
    M::Value: PartialEq + Clone,
{
    map.set(key, value.clone());
    map.get(key) == value
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_read_write_and_compose() {
        let mut m: VectorMap<i64> = VectorMap::new(3, -1);
        assert!(check_read_write(&mut m, &2, 42));
        *m.get_ref(&0) = 7;
        assert_eq!(m.get(&0), 7);
        assert_eq!(m.get(&99), -1);
        let neg = NegMap(ConstMap(5i64));
        assert_eq!(neg.get(&0usize), -5);
        let comp = ComposeMap {
            outer: m.clone(),
            inner: IdentityMap,
        };
        assert_eq!(comp.get(&2), 42);
        let mut dst: VectorMap<i64> = VectorMap::new(0, 0);
        copy_map(&m, &mut dst, &[0, 2]);
        assert_eq!(dst.as_slice(), &[7, 0, 42]);
    }
}
