//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/default_map.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! DefaultMapSelector: scalar/pointer values use the dense VectorMap,
//! everything else the dynamically-constructing ArrayMap. Rust uses one
//! dense map; the selector survives as a kind tag per value type.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/default_map.h";
pub const ORIGINAL_LINES: u32 = 182;
pub const STATUS: &str = "written-partial: template specialisation selector replaced by DefaultMapSelector trait with MapKind; VectorMap/ArrayMap unified into one dense map";
/// Which backing map the selector picks for a value type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapKind { Vector, Array }
/// `DefaultMapSelector<Graph, Item, Value>`.
pub trait DefaultMapSelector { const KIND: MapKind; }
macro_rules! vector_mapped {
    ($($t:ty),* $(,)?) => { $(impl DefaultMapSelector for $t {
        const KIND: MapKind = MapKind::Vector;
    })* };
}
// bool, char family, integer family, float family (original list).
vector_mapped!(bool, char, i8, u8, i32, u32, i16, u16, i64, u64,
               isize, usize, f32, f64);
impl<T> DefaultMapSelector for *const T { const KIND: MapKind = MapKind::Vector; }
impl<T> DefaultMapSelector for *mut T { const KIND: MapKind = MapKind::Vector; }
impl<T> DefaultMapSelector for Option<T> { const KIND: MapKind = MapKind::Array; }
impl<T> DefaultMapSelector for Vec<T> { const KIND: MapKind = MapKind::Array; }
impl DefaultMapSelector for String { const KIND: MapKind = MapKind::Array; }
pub fn map_kind<V: DefaultMapSelector>() -> MapKind { V::KIND }

/// `DefaultMap`: dense map keyed by item id, sized to the graph's
/// max id + 1, auto-growing on add (notifier callbacks explicit).
#[derive(Debug, Clone, PartialEq)]
pub struct DefaultMap<V> {
    container: Vec<V>,
    default: V,
}
impl<V: Clone + Default> DefaultMap<V> {
    pub fn new(max_id: i32) -> Self { Self::with_value(max_id, V::default()) }
}
impl<V: Clone> DefaultMap<V> {
    pub fn with_value(max_id: i32, value: V) -> Self {
        let n = if max_id < 0 { 0 } else { max_id as usize + 1 };
        Self { container: vec![value.clone(); n], default: value }
    }
    pub fn get(&self, key: usize) -> &V { &self.container[key] }
    pub fn get_mut(&mut self, key: usize) -> &mut V { &mut self.container[key] }
    pub fn set(&mut self, key: usize, value: V) {
        if key >= self.container.len() {
            self.container.resize(key + 1, self.default.clone());
        }
        self.container[key] = value;
    }
    pub fn try_get(&self, key: usize) -> Option<&V> { self.container.get(key) }
    pub fn len(&self) -> usize { self.container.len() }
    pub fn is_empty(&self) -> bool { self.container.is_empty() }
    pub fn as_slice(&self) -> &[V] { &self.container }
    pub fn on_add(&mut self, id: usize) {
        if id >= self.container.len() {
            self.container.resize(id + 1, self.default.clone());
        }
    }
    pub fn on_erase(&mut self, id: usize) {
        if id < self.container.len() { self.container[id] = self.default.clone(); }
    }
    pub fn on_clear(&mut self) { self.container.clear(); }
    /// Assignment from another readable map over live ids.
    pub fn assign_from(&mut self, live_ids: &[usize], mut read: impl FnMut(usize) -> V) {
        for &id in live_ids { self.set(id, read(id)); }
    }
    pub fn fill(&mut self, value: V) {
        for v in &mut self.container { *v = value.clone(); }
    }
}
impl<V: Clone> std::ops::Index<usize> for DefaultMap<V> {
    type Output = V;
    fn index(&self, key: usize) -> &V { &self.container[key] }
}
impl<V: Clone> std::ops::IndexMut<usize> for DefaultMap<V> {
    fn index_mut(&mut self, key: usize) -> &mut V { &mut self.container[key] }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selector_and_map() {
        assert_eq!(map_kind::<bool>(), MapKind::Vector);
        assert_eq!(map_kind::<i32>(), MapKind::Vector);
        assert_eq!(map_kind::<f64>(), MapKind::Vector);
        assert_eq!(map_kind::<*const u8>(), MapKind::Vector);
        assert_eq!(map_kind::<String>(), MapKind::Array);
        let mut m = DefaultMap::with_value(2, 10i32);
        assert_eq!(m.len(), 3);
        m.set(5, 99);
        assert_eq!((m[5], m[3]), (99, 10));
        m.on_erase(5);
        assert_eq!(m[5], 10);
        let other = DefaultMap::with_value(1, 7i32);
        m.assign_from(&[0, 1], |i| other[i]);
        assert_eq!((m[0], m[1]), (7, 7));
        m.on_clear();
        assert!(m.is_empty());
        let d: DefaultMap<i32> = DefaultMap::new(-1);
        assert!(d.is_empty());
    }
}
