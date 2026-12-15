//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/array_map.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! ArrayMap: graph map whose elements are constructed/destroyed
//! dynamically as items appear/disappear (Option slots here, instead
//! of raw placement-new storage). Notifier callbacks are explicit.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/array_map.h";
pub const ORIGINAL_LINES: u32 = 351;
pub const STATUS: &str = "written-partial: raw placement-new storage and notifier auto-attach replaced by Option slots and explicit on_add/on_erase/on_clear/on_build callbacks";
#[derive(Debug, Clone, PartialEq)]
pub struct ArrayMap<V> {
    slots: Vec<Option<V>>,
    /// Value used to construct newly added elements.
    prototype: Option<V>,
    attached: bool,
}
impl<V: Clone> ArrayMap<V> {
    /// Sized to max_id+1, elements constructed for live ids only.
    pub fn new(max_id: i32, live_ids: &[usize]) -> Self
    where V: Default {
        let mut m = Self::with_prototype(max_id, V::default());
        for &id in live_ids { m.construct(id); }
        m
    }
    pub fn with_prototype(max_id: i32, value: V) -> Self {
        let n = if max_id < 0 { 0 } else { max_id as usize + 1 };
        Self { slots: vec![None; n], prototype: Some(value), attached: true }
    }
    pub fn with_value(max_id: i32, live_ids: &[usize], value: V) -> Self {
        let mut m = Self::with_prototype(max_id, value);
        for &id in live_ids { m.construct(id); }
        m
    }
    fn ensure(&mut self, id: usize) {
        if id >= self.slots.len() { self.slots.resize_with(id + 1, || None); }
    }
    /// Construct the element for `id` from the prototype if absent.
    pub fn construct(&mut self, id: usize) {
        self.ensure(id);
        if self.slots[id].is_none() { self.slots[id] = self.prototype.clone(); }
    }
    /// Destroy the element for `id` (slot becomes empty).
    pub fn destroy(&mut self, id: usize) {
        if id < self.slots.len() { self.slots[id] = None; }
    }
    pub fn get(&self, key: usize) -> &V {
        self.slots[key].as_ref().expect("ArrayMap: element not constructed")
    }
    pub fn get_mut(&mut self, key: usize) -> &mut V {
        self.slots[key].as_mut().expect("ArrayMap: element not constructed")
    }
    pub fn try_get(&self, key: usize) -> Option<&V> {
        self.slots.get(key).and_then(|s| s.as_ref())
    }
    pub fn set(&mut self, key: usize, value: V) {
        self.ensure(key);
        self.slots[key] = Some(value);
    }
    pub fn is_constructed(&self, key: usize) -> bool { self.try_get(key).is_some() }
    pub fn len(&self) -> usize { self.slots.len() }
    pub fn is_empty(&self) -> bool { self.slots.is_empty() }
    pub fn constructed_count(&self) -> usize {
        self.slots.iter().filter(|s| s.is_some()).count()
    }
    pub fn iter(&self) -> impl Iterator<Item = (usize, &V)> {
        self.slots.iter().enumerate()
            .filter_map(|(i, s)| s.as_ref().map(|v| (i, v)))
    }
    // Notifier observer callbacks.
    pub fn on_add(&mut self, id: usize) { if self.attached { self.construct(id); } }
    pub fn on_add_many(&mut self, ids: &[usize]) {
        for &id in ids { self.on_add(id); }
    }
    pub fn on_erase(&mut self, id: usize) { if self.attached { self.destroy(id); } }
    pub fn on_clear(&mut self) {
        if self.attached { for s in &mut self.slots { *s = None; } }
    }
    /// `build`: (re)construct for exactly the live ids, destroy rest.
    pub fn on_build(&mut self, max_id: i32, live_ids: &[usize]) {
        let n = if max_id < 0 { 0 } else { max_id as usize + 1 };
        self.slots.resize_with(n, || None);
        for s in &mut self.slots { *s = None; }
        for &id in live_ids { self.construct(id); }
    }
    pub fn attach(&mut self) { self.attached = true; }
    pub fn detach(&mut self) { self.attached = false; }
    pub fn attached(&self) -> bool { self.attached }
    /// Assignment from another readable map over live ids.
    pub fn assign_from(&mut self, live_ids: &[usize], mut read: impl FnMut(usize) -> V) {
        for &id in live_ids { self.set(id, read(id)); }
    }
}
impl<V: Clone> std::ops::Index<usize> for ArrayMap<V> {
    type Output = V;
    fn index(&self, key: usize) -> &V { self.get(key) }
}
impl<V: Clone> std::ops::IndexMut<usize> for ArrayMap<V> {
    fn index_mut(&mut self, key: usize) -> &mut V { self.get_mut(key) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dynamic_construction() {
        let mut m = ArrayMap::with_value(4, &[0, 2], String::from("x"));
        assert_eq!(m.constructed_count(), 2);
        assert!(m.is_constructed(0) && !m.is_constructed(1));
        m.set(2, "y".to_string());
        assert_eq!(m[2], "y");
        m.on_add(7);
        assert_eq!(m[7], "x");
        m.on_erase(0);
        assert!(!m.is_constructed(0));
        m.detach();
        m.on_add(9);
        assert!(!m.is_constructed(9));
        m.attach();
        m.on_build(3, &[1, 3]);
        assert_eq!(m.iter().map(|(i, _)| i).collect::<Vec<_>>(), vec![1, 3]);
        m.assign_from(&[1], |_| "z".to_string());
        assert_eq!(m[1], "z");
        m.on_clear();
        assert_eq!(m.constructed_count(), 0);
    }
}
