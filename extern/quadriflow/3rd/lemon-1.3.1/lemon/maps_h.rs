//! Map types: read/write maps and map adaptors.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/maps.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: upstream `MapBase<K, V>` plus the
//! ReadMap/WriteMap concepts become the `ReadMap`/`WriteMap` traits
//! below (`get`/`set` instead of `operator[]`/`set`). Graph-bound maps
//! (IdMap, SourceMap, degree maps, ...) take explicit id/arc lists
//! instead of a graph object and do not auto-update on graph edits.
//! The compile-time `ConstMap<K, Const<V, v>>` specialization is
//! `ConstValueMap`. Reference-proxy and iterator classes of the
//! iterable maps are replaced by key/value collection queries.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/maps.h";
pub const ORIGINAL_LINES: u32 = 4057;
pub const STATUS: &str =
    "written-partial: reference-proxy/iterator classes, graph-observer auto-update of degree/id maps, most factory-function overloads";

use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// A readable map from `Key` to `Value` (upstream ReadMap concept,
/// with `MapBase`'s Key/Value typedefs as associated types).
pub trait ReadMap {
    type Key;
    type Value;
    fn get(&self, key: &Self::Key) -> Self::Value;
}

/// A writable map (upstream WriteMap concept).
pub trait WriteMap: ReadMap {
    fn set(&mut self, key: &Self::Key, value: Self::Value);
}

/// Marker mirroring upstream `MapBase`: every read map is one.
pub trait MapBase: ReadMap {}
impl<M: ReadMap> MapBase for M {}

/// Null map: reads as `Value::default()`, writes are discarded.
#[derive(Debug, Clone, Copy, Default)]
pub struct NullMap<K, V> {
    marker: PhantomData<(K, V)>,
}
impl<K, V> NullMap<K, V> {
    pub fn new() -> Self {
        NullMap { marker: PhantomData }
    }
}
impl<K, V: Default> ReadMap for NullMap<K, V> {
    type Key = K;
    type Value = V;
    fn get(&self, _key: &K) -> V {
        V::default()
    }
}
impl<K, V: Default> WriteMap for NullMap<K, V> {
    fn set(&mut self, _key: &K, _value: V) {}
}
pub fn null_map<K, V>() -> NullMap<K, V> {
    NullMap::new()
}

/// Constant map: every key reads as the stored value; `set` is a
/// no-op, `set_all` changes the constant (upstream semantics).
#[derive(Debug, Clone)]
pub struct ConstMap<K, V> {
    value: V,
    marker: PhantomData<K>,
}
impl<K, V: Clone> ConstMap<K, V> {
    pub fn new(value: V) -> Self {
        ConstMap {
            value,
            marker: PhantomData,
        }
    }
    pub fn set_all(&mut self, value: V) {
        self.value = value;
    }
}
impl<K, V: Default> Default for ConstMap<K, V> {
    fn default() -> Self {
        ConstMap::new(V::default())
    }
}
impl<K, V: Clone> ReadMap for ConstMap<K, V> {
    type Key = K;
    type Value = V;
    fn get(&self, _key: &K) -> V {
        self.value.clone()
    }
}
impl<K, V: Clone> WriteMap for ConstMap<K, V> {
    fn set(&mut self, _key: &K, _value: V) {}
}
pub fn const_map<K, V: Clone>(value: V) -> ConstMap<K, V> {
    ConstMap::new(value)
}

/// Upstream `Const<T, v>` compile-time constant wrapper.
#[derive(Debug, Clone, Copy, Default)]
pub struct Const<const V: i64>;

/// Upstream `ConstMap<K, Const<V, v>>` specialization.
#[derive(Debug, Clone, Copy, Default)]
pub struct ConstValueMap<K, const V: i64> {
    marker: PhantomData<K>,
}
impl<K, const V: i64> ReadMap for ConstValueMap<K, V> {
    type Key = K;
    type Value = i64;
    fn get(&self, _key: &K) -> i64 {
        V
    }
}
impl<K, const V: i64> WriteMap for ConstValueMap<K, V> {
    fn set(&mut self, _key: &K, _value: i64) {}
}

/// Identity map: the key is its own value.
#[derive(Debug, Clone, Copy, Default)]
pub struct IdentityMap<T> {
    marker: PhantomData<T>,
}
impl<T: Clone> ReadMap for IdentityMap<T> {
    type Key = T;
    type Value = T;
    fn get(&self, key: &T) -> T {
        key.clone()
    }
}
pub fn identity_map<T>() -> IdentityMap<T> {
    IdentityMap { marker: PhantomData }
}

/// Map over the integer range `0..size`, backed by a vector.
#[derive(Debug, Clone, Default)]
pub struct RangeMap<V> {
    vector: Vec<V>,
}
impl<V: Clone> RangeMap<V> {
    pub fn new(size: usize, value: V) -> Self {
        RangeMap {
            vector: vec![value; size],
        }
    }
    pub fn from_vec(vector: Vec<V>) -> Self {
        RangeMap { vector }
    }
    pub fn size(&self) -> usize {
        self.vector.len()
    }
    pub fn resize(&mut self, size: usize, value: V) {
        self.vector.resize(size, value);
    }
    pub fn as_slice(&self) -> &[V] {
        &self.vector
    }
}
impl<V: Clone> ReadMap for RangeMap<V> {
    type Key = usize;
    type Value = V;
    fn get(&self, key: &usize) -> V {
        self.vector[*key].clone()
    }
}
impl<V: Clone> WriteMap for RangeMap<V> {
    fn set(&mut self, key: &usize, value: V) {
        self.vector[*key] = value;
    }
}
impl<V> std::ops::Index<usize> for RangeMap<V> {
    type Output = V;
    fn index(&self, key: usize) -> &V {
        &self.vector[key]
    }
}
impl<V> std::ops::IndexMut<usize> for RangeMap<V> {
    fn index_mut(&mut self, key: usize) -> &mut V {
        &mut self.vector[key]
    }
}
pub fn range_map<V: Clone>(size: usize, value: V) -> RangeMap<V> {
    RangeMap::new(size, value)
}

/// Sparse map: only explicitly set keys are stored; others read as
/// the default value. `set_all` resets the default and clears storage.
#[derive(Debug, Clone)]
pub struct SparseMap<K, V> {
    map: BTreeMap<K, V>,
    value: V,
}
impl<K: Ord + Clone, V: Clone> SparseMap<K, V> {
    pub fn new(value: V) -> Self {
        SparseMap {
            map: BTreeMap::new(),
            value,
        }
    }
    pub fn from_map(map: BTreeMap<K, V>, value: V) -> Self {
        SparseMap { map, value }
    }
    pub fn set_all(&mut self, value: V) {
        self.value = value;
        self.map.clear();
    }
    pub fn stored_len(&self) -> usize {
        self.map.len()
    }
}
impl<K: Ord + Clone, V: Clone> ReadMap for SparseMap<K, V> {
    type Key = K;
    type Value = V;
    fn get(&self, key: &K) -> V {
        self.map.get(key).cloned().unwrap_or_else(|| self.value.clone())
    }
}
impl<K: Ord + Clone, V: Clone> WriteMap for SparseMap<K, V> {
    fn set(&mut self, key: &K, value: V) {
        self.map.insert(key.clone(), value);
    }
}
pub fn sparse_map<K: Ord + Clone, V: Clone>(value: V) -> SparseMap<K, V> {
    SparseMap::new(value)
}

/// Composition: `get(k) = m1.get(m2.get(k))`. Writable through `m1`.
#[derive(Debug, Clone)]
pub struct ComposeMap<M1, M2> {
    pub map1: M1,
    pub map2: M2,
}
impl<M1, M2> ComposeMap<M1, M2> {
    pub fn new(map1: M1, map2: M2) -> Self {
        ComposeMap { map1, map2 }
    }
}
impl<M1, M2> ReadMap for ComposeMap<M1, M2>
where
    M1: ReadMap,
    M2: ReadMap<Value = M1::Key>,
{
    type Key = M2::Key;
    type Value = M1::Value;
    fn get(&self, key: &M2::Key) -> M1::Value {
        self.map1.get(&self.map2.get(key))
    }
}
impl<M1, M2> WriteMap for ComposeMap<M1, M2>
where
    M1: WriteMap,
    M2: ReadMap<Value = M1::Key>,
{
    fn set(&mut self, key: &M2::Key, value: M1::Value) {
        let inner = self.map2.get(key);
        self.map1.set(&inner, value);
    }
}
pub fn compose_map<M1, M2>(map1: M1, map2: M2) -> ComposeMap<M1, M2> {
    ComposeMap::new(map1, map2)
}

/// Combination of two maps by a binary functor.
#[derive(Debug, Clone)]
pub struct CombineMap<M1, M2, F> {
    pub map1: M1,
    pub map2: M2,
    pub functor: F,
}
impl<M1, M2, F> CombineMap<M1, M2, F> {
    pub fn new(map1: M1, map2: M2, functor: F) -> Self {
        CombineMap {
            map1,
            map2,
            functor,
        }
    }
}
impl<M1, M2, F, V> ReadMap for CombineMap<M1, M2, F>
where
    M1: ReadMap,
    M2: ReadMap<Key = M1::Key>,
    F: Fn(M1::Value, M2::Value) -> V,
{
    type Key = M1::Key;
    type Value = V;
    fn get(&self, key: &M1::Key) -> V {
        (self.functor)(self.map1.get(key), self.map2.get(key))
    }
}

/// Turns a functor `Fn(&K) -> V` into a map.
#[derive(Debug, Clone)]
pub struct FunctorToMap<K, V, F> {
    pub functor: F,
    marker: PhantomData<(K, V)>,
}
impl<K, V, F> FunctorToMap<K, V, F> {
    pub fn new(functor: F) -> Self {
        FunctorToMap {
            functor,
            marker: PhantomData,
        }
    }
}
impl<K, V, F: Fn(&K) -> V> ReadMap for FunctorToMap<K, V, F> {
    type Key = K;
    type Value = V;
    fn get(&self, key: &K) -> V {
        (self.functor)(key)
    }
}

/// Turns a map into a callable functor wrapper.
#[derive(Debug, Clone)]
pub struct MapToFunctor<M> {
    pub map: M,
}
impl<M: ReadMap> MapToFunctor<M> {
    pub fn new(map: M) -> Self {
        MapToFunctor { map }
    }
    pub fn call(&self, key: &M::Key) -> M::Value {
        self.map.get(key)
    }
}
impl<M: ReadMap> ReadMap for MapToFunctor<M> {
    type Key = M::Key;
    type Value = M::Value;
    fn get(&self, key: &M::Key) -> M::Value {
        self.map.get(key)
    }
}

/// Converts values through a functor.
#[derive(Debug, Clone)]
pub struct ConvertMap<M, F> {
    pub map: M,
    pub functor: F,
}
impl<M, F> ConvertMap<M, F> {
    pub fn new(map: M, functor: F) -> Self {
        ConvertMap { map, functor }
    }
}
impl<M, F, V> ReadMap for ConvertMap<M, F>
where
    M: ReadMap,
    F: Fn(M::Value) -> V,
{
    type Key = M::Key;
    type Value = V;
    fn get(&self, key: &M::Key) -> V {
        (self.functor)(self.map.get(key))
    }
}

/// Fork map: reads from the first map, writes go to both.
#[derive(Debug, Clone)]
pub struct ForkMap<M1, M2> {
    pub map1: M1,
    pub map2: M2,
}
impl<M1, M2> ForkMap<M1, M2> {
    pub fn new(map1: M1, map2: M2) -> Self {
        ForkMap { map1, map2 }
    }
}
impl<M1, M2> ReadMap for ForkMap<M1, M2>
where
    M1: ReadMap,
    M2: ReadMap<Key = M1::Key, Value = M1::Value>,
{
    type Key = M1::Key;
    type Value = M1::Value;
    fn get(&self, key: &M1::Key) -> M1::Value {
        self.map1.get(key)
    }
}
impl<M1, M2> WriteMap for ForkMap<M1, M2>
where
    M1: WriteMap,
    M2: WriteMap<Key = M1::Key, Value = M1::Value>,
    M1::Value: Clone,
{
    fn set(&mut self, key: &M1::Key, value: M1::Value) {
        self.map1.set(key, value.clone());
        self.map2.set(key, value);
    }
}

macro_rules! binary_arith_map {
    ($name:ident, $op_trait:ident, $op:tt, $doc:expr) => {
        #[doc = $doc]
        #[derive(Debug, Clone)]
        pub struct $name<M1, M2> {
            pub map1: M1,
            pub map2: M2,
        }
        impl<M1, M2> $name<M1, M2> {
            pub fn new(map1: M1, map2: M2) -> Self {
                $name { map1, map2 }
            }
        }
        impl<M1, M2> ReadMap for $name<M1, M2>
        where
            M1: ReadMap,
            M2: ReadMap<Key = M1::Key>,
            M1::Value: $op_trait<M2::Value>,
        {
            type Key = M1::Key;
            type Value = <M1::Value as $op_trait<M2::Value>>::Output;
            fn get(&self, key: &M1::Key) -> Self::Value {
                self.map1.get(key) $op self.map2.get(key)
            }
        }
    };
}
binary_arith_map!(AddMap, Add, +, "Pointwise sum of two maps.");
binary_arith_map!(SubMap, Sub, -, "Pointwise difference of two maps.");
binary_arith_map!(MulMap, Mul, *, "Pointwise product of two maps.");
binary_arith_map!(DivMap, Div, /, "Pointwise quotient of two maps.");

/// Shifted view: `get(k) = map.get(k) + shift` (read-only).
#[derive(Debug, Clone)]
pub struct ShiftMap<M>
where
    M: ReadMap,
{
    pub map: M,
    pub shift: M::Value,
}
impl<M: ReadMap> ShiftMap<M> {
    pub fn new(map: M, shift: M::Value) -> Self {
        ShiftMap { map, shift }
    }
}
impl<M> ReadMap for ShiftMap<M>
where
    M: ReadMap,
    M::Value: Add<Output = M::Value> + Clone,
{
    type Key = M::Key;
    type Value = M::Value;
    fn get(&self, key: &M::Key) -> M::Value {
        self.map.get(key) + self.shift.clone()
    }
}

/// Shifted writable view: reads add the shift, writes subtract it.
#[derive(Debug, Clone)]
pub struct ShiftWriteMap<M>
where
    M: ReadMap,
{
    pub map: M,
    pub shift: M::Value,
}
impl<M: ReadMap> ShiftWriteMap<M> {
    pub fn new(map: M, shift: M::Value) -> Self {
        ShiftWriteMap { map, shift }
    }
}
impl<M> ReadMap for ShiftWriteMap<M>
where
    M: ReadMap,
    M::Value: Add<Output = M::Value> + Clone,
{
    type Key = M::Key;
    type Value = M::Value;
    fn get(&self, key: &M::Key) -> M::Value {
        self.map.get(key) + self.shift.clone()
    }
}
impl<M> WriteMap for ShiftWriteMap<M>
where
    M: WriteMap,
    M::Value: Add<Output = M::Value> + Sub<Output = M::Value> + Clone,
{
    fn set(&mut self, key: &M::Key, value: M::Value) {
        let stored = value - self.shift.clone();
        self.map.set(key, stored);
    }
}

/// Scaled view: `get(k) = map.get(k) * scale` (read-only).
#[derive(Debug, Clone)]
pub struct ScaleMap<M>
where
    M: ReadMap,
{
    pub map: M,
    pub scale: M::Value,
}
impl<M: ReadMap> ScaleMap<M> {
    pub fn new(map: M, scale: M::Value) -> Self {
        ScaleMap { map, scale }
    }
}
impl<M> ReadMap for ScaleMap<M>
where
    M: ReadMap,
    M::Value: Mul<Output = M::Value> + Clone,
{
    type Key = M::Key;
    type Value = M::Value;
    fn get(&self, key: &M::Key) -> M::Value {
        self.map.get(key) * self.scale.clone()
    }
}

/// Scaled writable view: reads multiply, writes divide by the scale.
#[derive(Debug, Clone)]
pub struct ScaleWriteMap<M>
where
    M: ReadMap,
{
    pub map: M,
    pub scale: M::Value,
}
impl<M: ReadMap> ScaleWriteMap<M> {
    pub fn new(map: M, scale: M::Value) -> Self {
        ScaleWriteMap { map, scale }
    }
}
impl<M> ReadMap for ScaleWriteMap<M>
where
    M: ReadMap,
    M::Value: Mul<Output = M::Value> + Clone,
{
    type Key = M::Key;
    type Value = M::Value;
    fn get(&self, key: &M::Key) -> M::Value {
        self.map.get(key) * self.scale.clone()
    }
}
impl<M> WriteMap for ScaleWriteMap<M>
where
    M: WriteMap,
    M::Value: Mul<Output = M::Value> + Div<Output = M::Value> + Clone,
{
    fn set(&mut self, key: &M::Key, value: M::Value) {
        let stored = value / self.scale.clone();
        self.map.set(key, stored);
    }
}

/// Negated view (read-only).
#[derive(Debug, Clone)]
pub struct NegMap<M> {
    pub map: M,
}
impl<M> NegMap<M> {
    pub fn new(map: M) -> Self {
        NegMap { map }
    }
}
impl<M> ReadMap for NegMap<M>
where
    M: ReadMap,
    M::Value: Neg<Output = M::Value>,
{
    type Key = M::Key;
    type Value = M::Value;
    fn get(&self, key: &M::Key) -> M::Value {
        -self.map.get(key)
    }
}

/// Negated writable view.
#[derive(Debug, Clone)]
pub struct NegWriteMap<M> {
    pub map: M,
}
impl<M> NegWriteMap<M> {
    pub fn new(map: M) -> Self {
        NegWriteMap { map }
    }
}
impl<M> ReadMap for NegWriteMap<M>
where
    M: ReadMap,
    M::Value: Neg<Output = M::Value>,
{
    type Key = M::Key;
    type Value = M::Value;
    fn get(&self, key: &M::Key) -> M::Value {
        -self.map.get(key)
    }
}
impl<M> WriteMap for NegWriteMap<M>
where
    M: WriteMap,
    M::Value: Neg<Output = M::Value>,
{
    fn set(&mut self, key: &M::Key, value: M::Value) {
        self.map.set(key, -value);
    }
}

/// Absolute value support for `AbsMap` (upstream uses `std::abs`).
pub trait AbsValue {
    fn abs_value(self) -> Self;
}
macro_rules! impl_abs {
    ($($t:ty),*) => {
        $(impl AbsValue for $t {
            fn abs_value(self) -> Self {
                self.abs()
            }
        })*
    };
}
impl_abs!(i32, i64, isize, f32, f64);

/// Absolute-value view (read-only).
#[derive(Debug, Clone)]
pub struct AbsMap<M> {
    pub map: M,
}
impl<M> AbsMap<M> {
    pub fn new(map: M) -> Self {
        AbsMap { map }
    }
}
impl<M> ReadMap for AbsMap<M>
where
    M: ReadMap,
    M::Value: AbsValue,
{
    type Key = M::Key;
    type Value = M::Value;
    fn get(&self, key: &M::Key) -> M::Value {
        self.map.get(key).abs_value()
    }
}

/// Always-true bool map.
#[derive(Debug, Clone, Copy, Default)]
pub struct TrueMap<K> {
    marker: PhantomData<K>,
}
impl<K> ReadMap for TrueMap<K> {
    type Key = K;
    type Value = bool;
    fn get(&self, _key: &K) -> bool {
        true
    }
}

/// Always-false bool map.
#[derive(Debug, Clone, Copy, Default)]
pub struct FalseMap<K> {
    marker: PhantomData<K>,
}
impl<K> ReadMap for FalseMap<K> {
    type Key = K;
    type Value = bool;
    fn get(&self, _key: &K) -> bool {
        false
    }
}

macro_rules! binary_bool_map {
    ($name:ident, $op:tt, $doc:expr) => {
        #[doc = $doc]
        #[derive(Debug, Clone)]
        pub struct $name<M1, M2> {
            pub map1: M1,
            pub map2: M2,
        }
        impl<M1, M2> $name<M1, M2> {
            pub fn new(map1: M1, map2: M2) -> Self {
                $name { map1, map2 }
            }
        }
        impl<M1, M2> ReadMap for $name<M1, M2>
        where
            M1: ReadMap<Value = bool>,
            M2: ReadMap<Key = M1::Key, Value = bool>,
        {
            type Key = M1::Key;
            type Value = bool;
            fn get(&self, key: &M1::Key) -> bool {
                self.map1.get(key) $op self.map2.get(key)
            }
        }
    };
}
binary_bool_map!(AndMap, &&, "Pointwise logical and of two bool maps.");
binary_bool_map!(OrMap, ||, "Pointwise logical or of two bool maps.");

/// Logical negation view (read-only).
#[derive(Debug, Clone)]
pub struct NotMap<M> {
    pub map: M,
}
impl<M> NotMap<M> {
    pub fn new(map: M) -> Self {
        NotMap { map }
    }
}
impl<M: ReadMap<Value = bool>> ReadMap for NotMap<M> {
    type Key = M::Key;
    type Value = bool;
    fn get(&self, key: &M::Key) -> bool {
        !self.map.get(key)
    }
}

/// Logical negation writable view.
#[derive(Debug, Clone)]
pub struct NotWriteMap<M> {
    pub map: M,
}
impl<M> NotWriteMap<M> {
    pub fn new(map: M) -> Self {
        NotWriteMap { map }
    }
}
impl<M: ReadMap<Value = bool>> ReadMap for NotWriteMap<M> {
    type Key = M::Key;
    type Value = bool;
    fn get(&self, key: &M::Key) -> bool {
        !self.map.get(key)
    }
}
impl<M: WriteMap<Value = bool>> WriteMap for NotWriteMap<M> {
    fn set(&mut self, key: &M::Key, value: bool) {
        self.map.set(key, !value);
    }
}

/// Pointwise equality of two maps, as a bool map.
#[derive(Debug, Clone)]
pub struct EqualMap<M1, M2> {
    pub map1: M1,
    pub map2: M2,
}
impl<M1, M2> EqualMap<M1, M2> {
    pub fn new(map1: M1, map2: M2) -> Self {
        EqualMap { map1, map2 }
    }
}
impl<M1, M2> ReadMap for EqualMap<M1, M2>
where
    M1: ReadMap,
    M2: ReadMap<Key = M1::Key>,
    M1::Value: PartialEq<M2::Value>,
{
    type Key = M1::Key;
    type Value = bool;
    fn get(&self, key: &M1::Key) -> bool {
        self.map1.get(key) == self.map2.get(key)
    }
}

/// Pointwise less-than of two maps, as a bool map.
#[derive(Debug, Clone)]
pub struct LessMap<M1, M2> {
    pub map1: M1,
    pub map2: M2,
}
impl<M1, M2> LessMap<M1, M2> {
    pub fn new(map1: M1, map2: M2) -> Self {
        LessMap { map1, map2 }
    }
}
impl<M1, M2> ReadMap for LessMap<M1, M2>
where
    M1: ReadMap,
    M2: ReadMap<Key = M1::Key>,
    M1::Value: PartialOrd<M2::Value>,
{
    type Key = M1::Key;
    type Value = bool;
    fn get(&self, key: &M1::Key) -> bool {
        self.map1.get(key) < self.map2.get(key)
    }
}

/// Bool write map that logs every key set to `true` (upstream writes
/// such keys through an output iterator).
#[derive(Debug, Clone, Default)]
pub struct LoggerBoolMap<K> {
    logged: Vec<K>,
}
impl<K: Clone> LoggerBoolMap<K> {
    pub fn new() -> Self {
        LoggerBoolMap { logged: Vec::new() }
    }
    pub fn logged(&self) -> &[K] {
        &self.logged
    }
    pub fn into_logged(self) -> Vec<K> {
        self.logged
    }
}
impl<K: Clone> ReadMap for LoggerBoolMap<K> {
    type Key = K;
    type Value = bool;
    fn get(&self, _key: &K) -> bool {
        false
    }
}
impl<K: Clone> WriteMap for LoggerBoolMap<K> {
    fn set(&mut self, key: &K, value: bool) {
        if value {
            self.logged.push(key.clone());
        }
    }
}
pub fn logger_bool_map<K: Clone>() -> LoggerBoolMap<K> {
    LoggerBoolMap::new()
}

/// Id map over item ids `0..count`: an item's value is its id, and
/// `from_id`/`inverse` map ids back to items (here items are ids).
#[derive(Debug, Clone, Copy)]
pub struct IdMap {
    count: usize,
}
impl IdMap {
    pub fn new(count: usize) -> Self {
        IdMap { count }
    }
    pub fn from_id(&self, id: usize) -> Option<usize> {
        if id < self.count {
            Some(id)
        } else {
            None
        }
    }
    pub fn inverse(&self) -> IdInverseMap {
        IdInverseMap { count: self.count }
    }
}
impl ReadMap for IdMap {
    type Key = usize;
    type Value = usize;
    fn get(&self, key: &usize) -> usize {
        *key
    }
}
/// Inverse of `IdMap` (upstream nested `InverseMap`).
#[derive(Debug, Clone, Copy)]
pub struct IdInverseMap {
    count: usize,
}
impl ReadMap for IdInverseMap {
    type Key = usize;
    type Value = Option<usize>;
    fn get(&self, key: &usize) -> Option<usize> {
        if *key < self.count {
            Some(*key)
        } else {
            None
        }
    }
}
pub fn id_map(count: usize) -> IdMap {
    IdMap::new(count)
}

/// Cross-reference map: a key->value map that also maintains the
/// inverse value->keys relation.
#[derive(Debug, Clone)]
pub struct CrossRefMap<K, V> {
    forward: BTreeMap<K, V>,
    inverse: BTreeMap<V, Vec<K>>,
}
impl<K: Ord + Clone, V: Ord + Clone> CrossRefMap<K, V> {
    pub fn new() -> Self {
        CrossRefMap {
            forward: BTreeMap::new(),
            inverse: BTreeMap::new(),
        }
    }
    /// A key holding `value`, if any (upstream `operator()(value)`).
    pub fn key_of(&self, value: &V) -> Option<&K> {
        self.inverse.get(value).and_then(|keys| keys.first())
    }
    /// How many keys hold `value`.
    pub fn count(&self, value: &V) -> usize {
        self.inverse.get(value).map_or(0, |keys| keys.len())
    }
    pub fn values(&self) -> Vec<&V> {
        self.inverse.keys().collect()
    }
    pub fn inverse(&self) -> CrossRefInverseMap<K, V> {
        CrossRefInverseMap {
            inverse: self.inverse.clone(),
        }
    }
}
impl<K: Ord + Clone, V: Ord + Clone> Default for CrossRefMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: Ord + Clone, V: Ord + Clone + Default> ReadMap for CrossRefMap<K, V> {
    type Key = K;
    type Value = V;
    fn get(&self, key: &K) -> V {
        self.forward.get(key).cloned().unwrap_or_default()
    }
}
impl<K: Ord + Clone, V: Ord + Clone + Default> WriteMap for CrossRefMap<K, V> {
    fn set(&mut self, key: &K, value: V) {
        if let Some(old) = self.forward.insert(key.clone(), value.clone()) {
            if let Some(keys) = self.inverse.get_mut(&old) {
                keys.retain(|k| k != key);
            }
        }
        self.inverse.entry(value).or_default().push(key.clone());
    }
}
/// Inverse view of `CrossRefMap` (upstream nested `InverseMap`).
#[derive(Debug, Clone)]
pub struct CrossRefInverseMap<K, V> {
    inverse: BTreeMap<V, Vec<K>>,
}
impl<K: Clone, V: Ord> ReadMap for CrossRefInverseMap<K, V> {
    type Key = V;
    type Value = Option<K>;
    fn get(&self, key: &V) -> Option<K> {
        self.inverse.get(key).and_then(|keys| keys.first().cloned())
    }
}

/// Range id map: assigns each key a distinct id in `0..n`; ids can be
/// permuted with `swap`.
#[derive(Debug, Clone)]
pub struct RangeIdMap<K> {
    ids: BTreeMap<K, usize>,
    items: Vec<K>,
}
impl<K: Ord + Clone> RangeIdMap<K> {
    pub fn new(keys: &[K]) -> Self {
        let mut ids = BTreeMap::new();
        let mut items = Vec::new();
        for key in keys {
            if !ids.contains_key(key) {
                ids.insert(key.clone(), items.len());
                items.push(key.clone());
            }
        }
        RangeIdMap { ids, items }
    }
    pub fn size(&self) -> usize {
        self.items.len()
    }
    /// The key with the given id (upstream `operator()(id)`).
    pub fn item(&self, id: usize) -> Option<&K> {
        self.items.get(id)
    }
    pub fn swap(&mut self, p: &K, q: &K) {
        if let (Some(&ip), Some(&iq)) = (self.ids.get(p), self.ids.get(q)) {
            self.ids.insert(p.clone(), iq);
            self.ids.insert(q.clone(), ip);
            self.items.swap(ip, iq);
        }
    }
    pub fn inverse(&self) -> RangeIdInverseMap<K> {
        RangeIdInverseMap {
            items: self.items.clone(),
        }
    }
}
impl<K: Ord + Clone> ReadMap for RangeIdMap<K> {
    type Key = K;
    type Value = Option<usize>;
    fn get(&self, key: &K) -> Option<usize> {
        self.ids.get(key).copied()
    }
}
/// Inverse of `RangeIdMap` (upstream nested `InverseMap`).
#[derive(Debug, Clone)]
pub struct RangeIdInverseMap<K> {
    items: Vec<K>,
}
impl<K: Clone> ReadMap for RangeIdInverseMap<K> {
    type Key = usize;
    type Value = Option<K>;
    fn get(&self, key: &usize) -> Option<K> {
        self.items.get(*key).cloned()
    }
}

/// Bool map whose true/false key sets can be enumerated.
#[derive(Debug, Clone)]
pub struct IterableBoolMap<K> {
    map: BTreeMap<K, bool>,
}
impl<K: Ord + Clone> IterableBoolMap<K> {
    pub fn new(keys: &[K], value: bool) -> Self {
        IterableBoolMap {
            map: keys.iter().map(|k| (k.clone(), value)).collect(),
        }
    }
    pub fn set_all(&mut self, value: bool) {
        for v in self.map.values_mut() {
            *v = value;
        }
    }
    pub fn true_num(&self) -> usize {
        self.map.values().filter(|&&v| v).count()
    }
    pub fn false_num(&self) -> usize {
        self.map.len() - self.true_num()
    }
    pub fn keys_with(&self, value: bool) -> Vec<&K> {
        self.map
            .iter()
            .filter(|(_, &v)| v == value)
            .map(|(k, _)| k)
            .collect()
    }
    pub fn true_keys(&self) -> Vec<&K> {
        self.keys_with(true)
    }
    pub fn false_keys(&self) -> Vec<&K> {
        self.keys_with(false)
    }
}
impl<K: Ord + Clone> ReadMap for IterableBoolMap<K> {
    type Key = K;
    type Value = bool;
    fn get(&self, key: &K) -> bool {
        self.map.get(key).copied().unwrap_or(false)
    }
}
impl<K: Ord + Clone> WriteMap for IterableBoolMap<K> {
    fn set(&mut self, key: &K, value: bool) {
        self.map.insert(key.clone(), value);
    }
}

/// Int map whose keys can be enumerated by value.
#[derive(Debug, Clone)]
pub struct IterableIntMap<K> {
    map: BTreeMap<K, i64>,
}
impl<K: Ord + Clone> IterableIntMap<K> {
    pub fn new(keys: &[K], value: i64) -> Self {
        IterableIntMap {
            map: keys.iter().map(|k| (k.clone(), value)).collect(),
        }
    }
    pub fn size(&self) -> usize {
        self.map.len()
    }
    pub fn keys_with(&self, value: i64) -> Vec<&K> {
        self.map
            .iter()
            .filter(|(_, &v)| v == value)
            .map(|(k, _)| k)
            .collect()
    }
    pub fn values(&self) -> Vec<i64> {
        let mut vs: Vec<i64> = self.map.values().copied().collect();
        vs.sort_unstable();
        vs.dedup();
        vs
    }
}
impl<K: Ord + Clone> ReadMap for IterableIntMap<K> {
    type Key = K;
    type Value = i64;
    fn get(&self, key: &K) -> i64 {
        self.map.get(key).copied().unwrap_or(0)
    }
}
impl<K: Ord + Clone> WriteMap for IterableIntMap<K> {
    fn set(&mut self, key: &K, value: i64) {
        self.map.insert(key.clone(), value);
    }
}

/// Value map whose keys/values can be enumerated by value.
#[derive(Debug, Clone)]
pub struct IterableValueMap<K, V> {
    map: BTreeMap<K, V>,
}
impl<K: Ord + Clone, V: Ord + Clone> IterableValueMap<K, V> {
    pub fn new(keys: &[K], value: V) -> Self {
        IterableValueMap {
            map: keys.iter().map(|k| (k.clone(), value.clone())).collect(),
        }
    }
    pub fn keys_with(&self, value: &V) -> Vec<&K> {
        self.map
            .iter()
            .filter(|(_, v)| *v == value)
            .map(|(k, _)| k)
            .collect()
    }
    /// Distinct values in increasing order (upstream begin/endValue).
    pub fn values(&self) -> Vec<&V> {
        let mut vs: Vec<&V> = self.map.values().collect();
        vs.sort();
        vs.dedup();
        vs
    }
}
impl<K: Ord + Clone, V: Ord + Clone + Default> ReadMap for IterableValueMap<K, V> {
    type Key = K;
    type Value = V;
    fn get(&self, key: &K) -> V {
        self.map.get(key).cloned().unwrap_or_default()
    }
}
impl<K: Ord + Clone, V: Ord + Clone + Default> WriteMap for IterableValueMap<K, V> {
    fn set(&mut self, key: &K, value: V) {
        self.map.insert(key.clone(), value);
    }
}

/// Source node of an arc, by arc id into an arc list.
#[derive(Debug, Clone)]
pub struct SourceMap {
    arcs: Vec<(usize, usize)>,
}
impl SourceMap {
    pub fn new(arcs: Vec<(usize, usize)>) -> Self {
        SourceMap { arcs }
    }
}
impl ReadMap for SourceMap {
    type Key = usize;
    type Value = usize;
    fn get(&self, key: &usize) -> usize {
        self.arcs[*key].0
    }
}
pub fn source_map(arcs: Vec<(usize, usize)>) -> SourceMap {
    SourceMap::new(arcs)
}

/// Target node of an arc, by arc id into an arc list.
#[derive(Debug, Clone)]
pub struct TargetMap {
    arcs: Vec<(usize, usize)>,
}
impl TargetMap {
    pub fn new(arcs: Vec<(usize, usize)>) -> Self {
        TargetMap { arcs }
    }
}
impl ReadMap for TargetMap {
    type Key = usize;
    type Value = usize;
    fn get(&self, key: &usize) -> usize {
        self.arcs[*key].1
    }
}
pub fn target_map(arcs: Vec<(usize, usize)>) -> TargetMap {
    TargetMap::new(arcs)
}

/// Forward arc of an edge. Arc-id convention: edge `e` owns arcs
/// `2e` (forward) and `2e + 1` (backward), as in LEMON SmartGraph.
#[derive(Debug, Clone, Copy, Default)]
pub struct ForwardMap;
impl ReadMap for ForwardMap {
    type Key = usize;
    type Value = usize;
    fn get(&self, key: &usize) -> usize {
        2 * key
    }
}
pub fn forward_map() -> ForwardMap {
    ForwardMap
}

/// Backward arc of an edge (see `ForwardMap` for the convention).
#[derive(Debug, Clone, Copy, Default)]
pub struct BackwardMap;
impl ReadMap for BackwardMap {
    type Key = usize;
    type Value = usize;
    fn get(&self, key: &usize) -> usize {
        2 * key + 1
    }
}
pub fn backward_map() -> BackwardMap {
    BackwardMap
}

macro_rules! degree_map {
    ($name:ident, $endpoint:tt, $doc:expr) => {
        #[doc = $doc]
        #[derive(Debug, Clone)]
        pub struct $name {
            deg: Vec<i64>,
        }
        impl $name {
            pub fn new(node_count: usize, arcs: &[(usize, usize)]) -> Self {
                let mut map = $name {
                    deg: vec![0; node_count],
                };
                map.build(arcs);
                map
            }
            pub fn build(&mut self, arcs: &[(usize, usize)]) {
                for d in self.deg.iter_mut() {
                    *d = 0;
                }
                for arc in arcs {
                    self.add_arc(*arc);
                }
            }
            pub fn add_arc(&mut self, arc: (usize, usize)) {
                self.deg[arc.$endpoint] += 1;
            }
            pub fn erase_arc(&mut self, arc: (usize, usize)) {
                self.deg[arc.$endpoint] -= 1;
            }
            pub fn clear(&mut self) {
                for d in self.deg.iter_mut() {
                    *d = 0;
                }
            }
        }
        impl ReadMap for $name {
            type Key = usize;
            type Value = i64;
            fn get(&self, key: &usize) -> i64 {
                self.deg[*key]
            }
        }
    };
}
degree_map!(InDegMap, 1, "In-degree of each node over an arc list.");
degree_map!(OutDegMap, 0, "Out-degree of each node over an arc list.");

/// Potential difference of an arc: `potential[target] - potential[source]`.
#[derive(Debug, Clone)]
pub struct PotentialDifferenceMap<M> {
    arcs: Vec<(usize, usize)>,
    pub potential: M,
}
impl<M> PotentialDifferenceMap<M> {
    pub fn new(arcs: Vec<(usize, usize)>, potential: M) -> Self {
        PotentialDifferenceMap { arcs, potential }
    }
}
impl<M> ReadMap for PotentialDifferenceMap<M>
where
    M: ReadMap<Key = usize>,
    M::Value: Sub<Output = M::Value>,
{
    type Key = usize;
    type Value = M::Value;
    fn get(&self, key: &usize) -> M::Value {
        let (source, target) = self.arcs[*key];
        self.potential.get(&target) - self.potential.get(&source)
    }
}
pub fn potential_difference_map<M>(
    arcs: Vec<(usize, usize)>,
    potential: M,
) -> PotentialDifferenceMap<M> {
    PotentialDifferenceMap::new(arcs, potential)
}

/// Copies values for `keys` from one map to another (upstream mapCopy).
pub fn map_copy<K, F, T>(keys: &[K], from: &F, to: &mut T)
where
    F: ReadMap<Key = K>,
    T: WriteMap<Key = K, Value = F::Value>,
{
    for key in keys {
        let value = from.get(key);
        to.set(key, value);
    }
}

/// Whether two maps agree on all `keys` (upstream mapCompare).
pub fn map_compare<K, M1, M2>(keys: &[K], map1: &M1, map2: &M2) -> bool
where
    M1: ReadMap<Key = K>,
    M2: ReadMap<Key = K>,
    M1::Value: PartialEq<M2::Value>,
{
    keys.iter().all(|k| map1.get(k) == map2.get(k))
}

/// Key with minimum value among `keys` (upstream mapMin).
pub fn map_min<K: Clone, M>(keys: &[K], map: &M) -> Option<K>
where
    M: ReadMap<Key = K>,
    M::Value: PartialOrd,
{
    keys.iter()
        .min_by(|a, b| {
            map.get(a)
                .partial_cmp(&map.get(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .cloned()
}

/// Key with maximum value among `keys` (upstream mapMax).
pub fn map_max<K: Clone, M>(keys: &[K], map: &M) -> Option<K>
where
    M: ReadMap<Key = K>,
    M::Value: PartialOrd,
{
    keys.iter()
        .max_by(|a, b| {
            map.get(a)
                .partial_cmp(&map.get(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .cloned()
}

/// Minimum value among `keys` (upstream mapMinValue).
pub fn map_min_value<K: Clone, M>(keys: &[K], map: &M) -> Option<M::Value>
where
    M: ReadMap<Key = K>,
    M::Value: PartialOrd,
{
    map_min(keys, map).map(|k| map.get(&k))
}

/// Maximum value among `keys` (upstream mapMaxValue).
pub fn map_max_value<K: Clone, M>(keys: &[K], map: &M) -> Option<M::Value>
where
    M: ReadMap<Key = K>,
    M::Value: PartialOrd,
{
    map_max(keys, map).map(|k| map.get(&k))
}

/// First key whose value equals `value` (upstream mapFind).
pub fn map_find<K: Clone, M>(keys: &[K], map: &M, value: &M::Value) -> Option<K>
where
    M: ReadMap<Key = K>,
    M::Value: PartialEq,
{
    keys.iter().find(|k| &map.get(k) == value).cloned()
}

/// How many of `keys` hold `value` (upstream mapCount).
pub fn map_count<K, M>(keys: &[K], map: &M, value: &M::Value) -> usize
where
    M: ReadMap<Key = K>,
    M::Value: PartialEq,
{
    keys.iter().filter(|k| &map.get(k) == value).count()
}

/// How many of `keys` satisfy `pred` on their value (mapCountIf).
pub fn map_count_if<K, M, P>(keys: &[K], map: &M, pred: P) -> usize
where
    M: ReadMap<Key = K>,
    P: Fn(&M::Value) -> bool,
{
    keys.iter().filter(|k| pred(&map.get(k))).count()
}

/// Sets every key in `keys` to `value` (upstream mapFill).
pub fn map_fill<K, M>(keys: &[K], map: &mut M, value: M::Value)
where
    M: WriteMap<Key = K>,
    M::Value: Clone,
{
    for key in keys {
        map.set(key, value.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_maps() {
        let null: NullMap<usize, i64> = null_map();
        assert_eq!(null.get(&3), 0);
        let mut c: ConstMap<usize, i64> = const_map(7);
        assert_eq!(c.get(&0), 7);
        c.set(&0, 9); // no-op upstream
        assert_eq!(c.get(&0), 7);
        c.set_all(9);
        assert_eq!(c.get(&0), 9);
        let cv: ConstValueMap<usize, 1> = ConstValueMap::default();
        assert_eq!(cv.get(&5), 1);
        assert_eq!(identity_map::<i64>().get(&42), 42);
    }

    #[test]
    fn range_and_sparse() {
        let mut r = range_map(3, 10i64);
        r.set(&1, 20);
        assert_eq!(r[1], 20);
        r.resize(5, 0);
        assert_eq!(r.size(), 5);
        assert_eq!(r.get(&4), 0);

        let mut s: SparseMap<&str, i64> = sparse_map(-1);
        assert_eq!(s.get(&"a"), -1);
        s.set(&"a", 3);
        assert_eq!(s.get(&"a"), 3);
        s.set_all(0);
        assert_eq!(s.get(&"a"), 0);
        assert_eq!(s.stored_len(), 0);
    }

    #[test]
    fn adaptors() {
        let base = RangeMap::from_vec(vec![1i64, 2, 3]);
        let shifted = ShiftMap::new(base.clone(), 10);
        assert_eq!(shifted.get(&2), 13);
        let mut shift_w = ShiftWriteMap::new(base.clone(), 10);
        shift_w.set(&0, 15);
        assert_eq!(shift_w.get(&0), 15);
        assert_eq!(shift_w.map.get(&0), 5);

        let scaled = ScaleMap::new(base.clone(), 3);
        assert_eq!(scaled.get(&1), 6);
        let mut scale_w = ScaleWriteMap::new(base.clone(), 3);
        scale_w.set(&1, 12);
        assert_eq!(scale_w.map.get(&1), 4);

        assert_eq!(NegMap::new(base.clone()).get(&1), -2);
        let mut neg_w = NegWriteMap::new(base.clone());
        neg_w.set(&1, -8);
        assert_eq!(neg_w.map.get(&1), 8);
        assert_eq!(
            AbsMap::new(RangeMap::from_vec(vec![-5i64])).get(&0),
            5
        );

        let other = RangeMap::from_vec(vec![10i64, 20, 30]);
        assert_eq!(AddMap::new(base.clone(), other.clone()).get(&2), 33);
        assert_eq!(SubMap::new(other.clone(), base.clone()).get(&2), 27);
        assert_eq!(MulMap::new(base.clone(), other.clone()).get(&1), 40);
        assert_eq!(DivMap::new(other, base.clone()).get(&1), 10);
        assert!(EqualMap::new(base.clone(), base.clone()).get(&0));
        assert!(LessMap::new(base.clone(), RangeMap::from_vec(vec![9i64, 9, 9])).get(&0));
    }

    #[test]
    fn bool_maps() {
        let t: TrueMap<usize> = TrueMap::default();
        let f: FalseMap<usize> = FalseMap::default();
        assert!(t.get(&0) && !f.get(&0));
        assert!(!AndMap::new(t, f).get(&0));
        assert!(OrMap::new(t, f).get(&0));
        assert!(!NotMap::new(t).get(&0));
        let mut not_w = NotWriteMap::new(RangeMap::from_vec(vec![true]));
        not_w.set(&0, true);
        assert!(!not_w.map.get(&0));

        let mut log: LoggerBoolMap<usize> = logger_bool_map();
        log.set(&1, true);
        log.set(&2, false);
        log.set(&3, true);
        assert_eq!(log.logged(), &[1, 3]);
    }

    #[test]
    fn compose_combine_convert_fork() {
        let inner = RangeMap::from_vec(vec![2usize, 0, 1]);
        let outer = RangeMap::from_vec(vec![10i64, 20, 30]);
        let composed = compose_map(outer, inner);
        assert_eq!(composed.get(&0), 30);

        let combined = CombineMap::new(
            RangeMap::from_vec(vec![1i64]),
            RangeMap::from_vec(vec![2i64]),
            |a, b| a + b,
        );
        assert_eq!(combined.get(&0), 3);

        let functor = FunctorToMap::new(|k: &usize| (*k * 2) as i64);
        assert_eq!(functor.get(&21), 42);
        let as_functor = MapToFunctor::new(RangeMap::from_vec(vec![5i64]));
        assert_eq!(as_functor.call(&0), 5);
        let converted = ConvertMap::new(RangeMap::from_vec(vec![3i64]), |v| v as f64 / 2.0);
        assert_eq!(converted.get(&0), 1.5);

        let mut fork = ForkMap::new(
            RangeMap::from_vec(vec![0i64]),
            RangeMap::from_vec(vec![0i64]),
        );
        fork.set(&0, 7);
        assert_eq!(fork.get(&0), 7);
        assert_eq!(fork.map2.get(&0), 7);
    }

    #[test]
    fn cross_ref_and_range_id() {
        let mut cr: CrossRefMap<usize, i64> = CrossRefMap::new();
        cr.set(&0, 10);
        cr.set(&1, 10);
        cr.set(&2, 20);
        assert_eq!(cr.count(&10), 2);
        assert_eq!(cr.key_of(&20), Some(&2));
        cr.set(&2, 10);
        assert_eq!(cr.count(&20), 0);
        assert_eq!(cr.inverse().get(&10), Some(0));

        let mut rid = RangeIdMap::new(&["a", "b", "c"]);
        assert_eq!(rid.get(&"b"), Some(1));
        rid.swap(&"a", &"c");
        assert_eq!(rid.get(&"a"), Some(2));
        assert_eq!(rid.item(0), Some(&"c"));
        assert_eq!(rid.inverse().get(&1), Some("b"));
    }

    #[test]
    fn iterable_maps() {
        let mut b = IterableBoolMap::new(&[0usize, 1, 2], false);
        b.set(&1, true);
        assert_eq!(b.true_num(), 1);
        assert_eq!(b.false_num(), 2);
        assert_eq!(b.true_keys(), vec![&1]);
        b.set_all(true);
        assert_eq!(b.true_num(), 3);

        let mut i = IterableIntMap::new(&[0usize, 1, 2], 0);
        i.set(&0, 5);
        i.set(&2, 5);
        assert_eq!(i.keys_with(5), vec![&0, &2]);
        assert_eq!(i.values(), vec![0, 5]);

        let mut v = IterableValueMap::new(&[0usize, 1], "x");
        v.set(&1, "y");
        assert_eq!(v.keys_with(&"y"), vec![&1]);
        assert_eq!(v.values(), vec![&"x", &"y"]);
    }

    #[test]
    fn graph_maps_and_algorithms() {
        let arcs = vec![(0usize, 1usize), (1, 2), (0, 2)];
        assert_eq!(source_map(arcs.clone()).get(&2), 0);
        assert_eq!(target_map(arcs.clone()).get(&2), 2);
        assert_eq!(forward_map().get(&3), 6);
        assert_eq!(backward_map().get(&3), 7);
        let indeg = InDegMap::new(3, &arcs);
        assert_eq!(indeg.get(&2), 2);
        let mut outdeg = OutDegMap::new(3, &arcs);
        assert_eq!(outdeg.get(&0), 2);
        outdeg.erase_arc((0, 2));
        assert_eq!(outdeg.get(&0), 1);

        let pot = RangeMap::from_vec(vec![0i64, 5, 9]);
        let diff = potential_difference_map(arcs, pot);
        assert_eq!(diff.get(&0), 5);
        assert_eq!(diff.get(&2), 9);

        let keys = [0usize, 1, 2];
        let from = RangeMap::from_vec(vec![3i64, 1, 2]);
        let mut to = RangeMap::from_vec(vec![0i64, 0, 0]);
        map_copy(&keys, &from, &mut to);
        assert!(map_compare(&keys, &from, &to));
        assert_eq!(map_min(&keys, &from), Some(1));
        assert_eq!(map_max(&keys, &from), Some(0));
        assert_eq!(map_min_value(&keys, &from), Some(1));
        assert_eq!(map_max_value(&keys, &from), Some(3));
        assert_eq!(map_find(&keys, &from, &2), Some(2));
        assert_eq!(map_count(&keys, &from, &2), 1);
        assert_eq!(map_count_if(&keys, &from, |v| *v > 1), 2);
        map_fill(&keys, &mut to, 8);
        assert_eq!(to.get(&1), 8);

        let ids = id_map(3);
        assert_eq!(ids.get(&2), 2);
        assert_eq!(ids.from_id(3), None);
        assert_eq!(ids.inverse().get(&1), Some(1));
    }
}
