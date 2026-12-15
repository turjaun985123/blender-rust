//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/vector_map.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! VectorMap: dense Vec-backed map keyed by graph item id. Original
//! auto-resizes via notifier observer; here resize is explicit
//! (`on_add`/`on_erase`/`on_clear` mirror the notifier callbacks).
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/vector_map.h";
pub const ORIGINAL_LINES: u32 = 244;
pub const STATUS: &str = "written-partial: notifier-observer auto-attach replaced by explicit on_add/on_erase/on_clear callbacks";
#[derive(Debug, Clone, PartialEq)]
pub struct VectorMap<V> {
    container: Vec<V>,
    default: V,
}
impl<V: Clone> VectorMap<V> {
    /// Sized to max_id+1 like the original constructor.
    pub fn new(max_id: i32, value: V) -> Self {
        let n = if max_id < 0 { 0 } else { max_id as usize + 1 };
        Self { container: vec![value.clone(); n], default: value }
    }
    pub fn with_len(len: usize, value: V) -> Self { Self::new(len as i32 - 1, value) }
    pub fn get(&self, key: usize) -> &V { &self.container[key] }
    pub fn get_mut(&mut self, key: usize) -> &mut V { &mut self.container[key] }
    pub fn set(&mut self, key: usize, value: V) {
        if key >= self.container.len() { self.container.resize(key + 1, self.default.clone()); }
        self.container[key] = value;
    }
    pub fn try_get(&self, key: usize) -> Option<&V> { self.container.get(key) }
    pub fn len(&self) -> usize { self.container.len() }
    pub fn is_empty(&self) -> bool { self.container.is_empty() }
    pub fn as_slice(&self) -> &[V] { &self.container }
    pub fn iter(&self) -> std::slice::Iter<'_, V> { self.container.iter() }
    /// Notifier `add`: grow so `id` is addressable, filled with default.
    pub fn on_add(&mut self, id: usize) {
        if id >= self.container.len() { self.container.resize(id + 1, self.default.clone()); }
    }
    pub fn on_add_many(&mut self, ids: &[usize]) { for &id in ids { self.on_add(id); } }
    /// Notifier `erase`: value reset to default (slot retained, as original).
    pub fn on_erase(&mut self, id: usize) {
        if id < self.container.len() { self.container[id] = self.default.clone(); }
    }
    pub fn on_clear(&mut self) { self.container.clear(); }
    /// Assign from another readable map over live ids (original operator=).
    pub fn assign_from(&mut self, live_ids: &[usize], mut read: impl FnMut(usize) -> V) {
        for &id in live_ids { self.set(id, read(id)); }
    }
    pub fn fill(&mut self, value: V) { for v in &mut self.container { *v = value.clone(); } }
}
impl<V: Clone> std::ops::Index<usize> for VectorMap<V> {
    type Output = V;
    fn index(&self, key: usize) -> &V { &self.container[key] }
}
impl<V: Clone> std::ops::IndexMut<usize> for VectorMap<V> {
    fn index_mut(&mut self, key: usize) -> &mut V { &mut self.container[key] }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vector_map_ops() {
        let mut m = VectorMap::new(2, 10i32);
        assert_eq!(m.len(), 3);
        m.set(5, 99);
        assert_eq!(m[5], 99);
        assert_eq!(m[3], 10);
        m.on_erase(5);
        assert_eq!(m[5], 10);
        m.assign_from(&[0, 1], |i| i as i32 * 7);
        assert_eq!((m[0], m[1]), (0, 7));
        m.on_clear();
        assert!(m.is_empty());
    }
}
