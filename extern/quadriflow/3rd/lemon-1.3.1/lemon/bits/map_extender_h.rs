//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/map_extender.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! MapExtender wraps a base map adding MapIt/ConstMapIt iteration over
//! live item ids; SubMapExtender restricts to a subset. Plain ids here.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/map_extender.h";
pub const ORIGINAL_LINES: u32 = 332;
pub const STATUS: &str = "written-partial: template map/notifier plumbing replaced by Vec-backed map over plain ids";
/// Iterator over (id, value) pairs — original MapIt / ConstMapIt.
#[derive(Debug, Clone)]
pub struct MapIt<'a, V> { ids: std::slice::Iter<'a, usize>, values: &'a [Option<V>] }
impl<'a, V> Iterator for MapIt<'a, V> {
    type Item = (usize, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        for &id in self.ids.by_ref() {
            if let Some(Some(v)) = self.values.get(id) { return Some((id, v)); }
        }
        None
    }
}
pub type ConstMapIt<'a, V> = MapIt<'a, V>;
/// Iterator over live item ids only — original ItemIt.
#[derive(Debug, Clone)]
pub struct ItemIt<'a, V> { inner: MapIt<'a, V> }
impl<'a, V> Iterator for ItemIt<'a, V> {
    type Item = usize;
    fn next(&mut self) -> Option<usize> { self.inner.next().map(|(id, _)| id) }
}
#[derive(Debug, Clone, PartialEq)]
pub struct MapExtender<V> {
    values: Vec<Option<V>>,
    live: Vec<usize>, // sorted live ids
}
impl<V: Clone> MapExtender<V> {
    pub fn new() -> Self { Self { values: Vec::new(), live: Vec::new() } }
    pub fn with_default(live_ids: &[usize], value: V) -> Self {
        let mut m = Self::new();
        for &id in live_ids { m.set(id, value.clone()); }
        m
    }
    pub fn set(&mut self, id: usize, value: V) {
        if id >= self.values.len() { self.values.resize_with(id + 1, || None); }
        if self.values[id].is_none() {
            match self.live.binary_search(&id) { Err(pos) => self.live.insert(pos, id), Ok(_) => {} }
        }
        self.values[id] = Some(value);
    }
    pub fn get(&self, id: usize) -> Option<&V> { self.values.get(id).and_then(|o| o.as_ref()) }
    pub fn get_mut(&mut self, id: usize) -> Option<&mut V> { self.values.get_mut(id).and_then(|o| o.as_mut()) }
    pub fn erase(&mut self, id: usize) -> Option<V> {
        let old = self.values.get_mut(id).and_then(|o| o.take());
        if old.is_some() {
            if let Ok(pos) = self.live.binary_search(&id) { self.live.remove(pos); }
        }
        old
    }
    pub fn clear(&mut self) { self.values.clear(); self.live.clear(); }
    pub fn contains(&self, id: usize) -> bool { self.get(id).is_some() }
    pub fn len(&self) -> usize { self.live.len() }
    pub fn is_empty(&self) -> bool { self.live.is_empty() }
    pub fn live_ids(&self) -> &[usize] { &self.live }
    pub fn map_it(&self) -> MapIt<'_, V> { MapIt { ids: self.live.iter(), values: &self.values } }
    pub fn const_map_it(&self) -> ConstMapIt<'_, V> { self.map_it() }
    pub fn item_it(&self) -> ItemIt<'_, V> { ItemIt { inner: self.map_it() } }
    /// First live id >= `id` (iterator seek), if any.
    pub fn lower_bound(&self, id: usize) -> Option<usize> {
        match self.live.binary_search(&id) {
            Ok(p) => self.live.get(p).copied(),
            Err(p) => self.live.get(p).copied(),
        }
    }
}
impl<V: Clone> Default for MapExtender<V> { fn default() -> Self { Self::new() } }
/// View restricted to a subset of ids (original SubMapExtender).
#[derive(Debug, Clone, PartialEq)]
pub struct SubMapExtender<V> {
    base: MapExtender<V>,
    subset: Vec<usize>, // sorted
}
impl<V: Clone> SubMapExtender<V> {
    pub fn new(base: MapExtender<V>, mut subset: Vec<usize>) -> Self {
        subset.sort_unstable(); subset.dedup();
        Self { base, subset }
    }
    pub fn in_subset(&self, id: usize) -> bool { self.subset.binary_search(&id).is_ok() }
    pub fn get(&self, id: usize) -> Option<&V> {
        if self.in_subset(id) { self.base.get(id) } else { None }
    }
    pub fn set(&mut self, id: usize, value: V) -> bool {
        if !self.in_subset(id) { return false; }
        self.base.set(id, value); true
    }
    pub fn map_it(&self) -> MapIt<'_, V> { MapIt { ids: self.subset.iter(), values: &self.base.values } }
    pub fn item_it(&self) -> ItemIt<'_, V> { ItemIt { inner: self.map_it() } }
    pub fn subset(&self) -> &[usize] { &self.subset }
    pub fn base(&self) -> &MapExtender<V> { &self.base }
    pub fn into_base(self) -> MapExtender<V> { self.base }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_extender_iterates_live() {
        let mut m = MapExtender::new();
        m.set(3, "c"); m.set(1, "a"); m.set(7, "g");
        assert_eq!(m.item_it().collect::<Vec<_>>(), vec![1, 3, 7]);
        assert_eq!(m.map_it().map(|(_, v)| *v).collect::<Vec<_>>(), vec!["a", "c", "g"]);
        assert_eq!(m.erase(3), Some("c"));
        assert_eq!(m.lower_bound(2), Some(7));
        let sub = SubMapExtender::new(m, vec![7, 1, 42]);
        assert_eq!(sub.item_it().collect::<Vec<_>>(), vec![1, 7]);
        assert_eq!(sub.get(42), None);
    }
}
