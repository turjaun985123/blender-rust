//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/intern/listbase.cc`.
//!
//! Upstream commit: 7d892b4e. The intrusive doubly-linked `ListBase`/`Link`
//! (first_/last_, next/prev) becomes an owning `ListBase<T>` backed by a
//! `Vec<T>`: link identity is the index, `first`/`last` are the ends, and
//! every upstream operation keeps its semantics (including failure cases
//! returning `false`/`None`/`-1`). The `offset`-based finders
//! (`BLI_findstring`, `BLI_findptr`, `BLI_listbase_bytes_find`, ...) take a
//! closure extracting the compared field instead of a byte offset.
//! `BLI_freelist`/`BLI_freelistN`/`BLI_freelinkN` are `clear`/`remove`
//! (dropping owns the free). Sort is stable, like upstream's merge sort
//! (`list_sort_impl.h`).

use std::cmp::Ordering;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/listbase.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 953;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Upstream `LinkData` (from `BLI_genericNodeN`): a link holding data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkData<T> {
    pub data: T,
}

/// Upstream `BLI_genericNodeN(data)`: `None` for null data upstream;
/// here `Option<T>` in, `Option<LinkData<T>>` out.
pub fn generic_node_n<T>(data: Option<T>) -> Option<LinkData<T>> {
    data.map(|data| LinkData { data })
}

/// Owning doubly-linked-list equivalent; see module docs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListBase<T> {
    items: Vec<T>,
}

impl<T> ListBase<T> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }
    /// Upstream `BLI_listbase_is_empty` / `first_ == nullptr`.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    /// Upstream `BLI_listbase_count`.
    pub fn count(&self) -> i32 {
        self.items.len() as i32
    }
    /// Upstream `BLI_listbase_count_at_most(count_max)`.
    pub fn count_at_most(&self, count_max: i32) -> i32 {
        (self.items.len() as i32).min(count_max.max(0))
    }
    pub fn first(&self) -> Option<&T> {
        self.items.first()
    }
    pub fn last(&self) -> Option<&T> {
        self.items.last()
    }
    pub fn first_mut(&mut self) -> Option<&mut T> {
        self.items.first_mut()
    }
    pub fn last_mut(&mut self) -> Option<&mut T> {
        self.items.last_mut()
    }
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.items.iter_mut()
    }
    /// Upstream `LISTBASE_FOREACH_BACKWARD`.
    pub fn iter_rev(&self) -> std::iter::Rev<std::slice::Iter<'_, T>> {
        self.items.iter().rev()
    }
    pub fn as_slice(&self) -> &[T] {
        &self.items
    }
    pub fn into_vec(self) -> Vec<T> {
        self.items
    }
    /// Upstream `BLI_listbase_clear` / `BLI_freelist` / `BLI_freelistN`
    /// (elements are dropped, which is the free).
    pub fn clear(&mut self) {
        self.items.clear();
    }
    /// Upstream `BLI_listbase_validate`: the Vec backing cannot be corrupt,
    /// so this always holds; kept for API parity.
    pub fn validate(&self) -> bool {
        true
    }

    /// Upstream `BLI_addhead`.
    pub fn add_head(&mut self, link: T) {
        self.items.insert(0, link);
    }
    /// Upstream `BLI_addtail`.
    pub fn add_tail(&mut self, link: T) {
        self.items.push(link);
    }
    /// Upstream `BLI_pophead`.
    pub fn pop_head(&mut self) -> Option<T> {
        if self.items.is_empty() {
            None
        } else {
            Some(self.items.remove(0))
        }
    }
    /// Upstream `BLI_poptail`.
    pub fn pop_tail(&mut self) -> Option<T> {
        self.items.pop()
    }
    /// Upstream `BLI_remlink` (by index); returns the removed element.
    pub fn remove_at(&mut self, index: usize) -> Option<T> {
        if index < self.items.len() {
            Some(self.items.remove(index))
        } else {
            None
        }
    }
    /// Upstream `BLI_freelinkN`: remove and drop.
    pub fn free_link_at(&mut self, index: usize) -> bool {
        self.remove_at(index).is_some()
    }
    /// Upstream `BLI_insertlinkafter(prev, new)`: `None` prev inserts at head.
    pub fn insert_after(&mut self, prev: Option<usize>, new_link: T) {
        match prev {
            None => self.add_head(new_link),
            Some(i) => self.items.insert((i + 1).min(self.items.len()), new_link),
        }
    }
    /// Upstream `BLI_insertlinkbefore(next, new)`: `None` next appends.
    pub fn insert_before(&mut self, next: Option<usize>, new_link: T) {
        match next {
            None => self.add_tail(new_link),
            Some(i) => self.items.insert(i.min(self.items.len()), new_link),
        }
    }
    /// Upstream `BLI_insertlinkreplace(old, new)`: returns the replaced one.
    pub fn insert_replace(&mut self, index: usize, new_link: T) -> Option<T> {
        if index < self.items.len() {
            Some(std::mem::replace(&mut self.items[index], new_link))
        } else {
            None
        }
    }
    /// Upstream `BLI_listbase_swaplinks(a, b)`.
    pub fn swap_links(&mut self, a: usize, b: usize) {
        if a < self.items.len() && b < self.items.len() {
            self.items.swap(a, b);
        }
    }
    /// Upstream `BLI_movelisttolist(dst, src)`: append all of `src`, emptying it.
    pub fn move_list_to_list(dst: &mut Self, src: &mut Self) {
        dst.items.append(&mut src.items);
    }
    /// Upstream `BLI_movelisttolist_reverse(dst, src)`: despite the name,
    /// `src` is prepended to `dst` in its original order; `src` is emptied.
    pub fn move_list_to_list_reverse(dst: &mut Self, src: &mut Self) {
        let mut moved = std::mem::take(&mut src.items);
        moved.append(&mut dst.items);
        dst.items = moved;
    }
    /// Upstream `BLI_listbase_split_after(original, split, link)`: elements
    /// after `link` move to the returned list; `None` moves everything,
    /// splitting after the last element moves nothing.
    pub fn split_after(&mut self, link: Option<usize>) -> Self {
        match link {
            None => Self {
                items: std::mem::take(&mut self.items),
            },
            Some(i) if i + 1 >= self.items.len() => Self::new(),
            Some(i) => Self {
                items: self.items.split_off(i + 1),
            },
        }
    }
    /// Upstream `BLI_listbase_sort(cmp)` (stable).
    pub fn sort_by<F: FnMut(&T, &T) -> Ordering>(&mut self, cmp: F) {
        self.items.sort_by(cmp);
    }
    /// Upstream `BLI_listbase_sort_r(cmp, thunk)`: the thunk is captured by
    /// the closure in Rust.
    pub fn sort_by_r<F: FnMut(&T, &T) -> Ordering>(&mut self, cmp: F) {
        self.sort_by(cmp);
    }
    /// Upstream `BLI_listbase_link_move(link, step)`: move by `step`
    /// positions (negative = towards head); false when step is 0 or the
    /// target position is out of range (list unchanged then).
    pub fn link_move(&mut self, index: usize, step: i32) -> bool {
        if step == 0 || index >= self.items.len() {
            return false;
        }
        let target = index as i64 + step as i64;
        if target < 0 || target >= self.items.len() as i64 {
            return false;
        }
        let item = self.items.remove(index);
        self.items.insert(target as usize, item);
        true
    }
    /// Upstream `BLI_listbase_move_index(from, to)`.
    pub fn move_index(&mut self, from: i32, to: i32) -> bool {
        if from == to || from < 0 {
            return false;
        }
        self.link_move(from as usize, to - from)
    }
    /// Upstream `BLI_listbase_reverse`.
    pub fn reverse(&mut self) {
        self.items.reverse();
    }
    /// Upstream `BLI_listbase_rotate_first(link)`: `link` becomes first,
    /// wrapping the preceding elements to the end.
    pub fn rotate_first(&mut self, index: usize) {
        if index < self.items.len() {
            self.items.rotate_left(index);
        }
    }
    /// Upstream `BLI_listbase_rotate_last(link)`: `link` becomes last.
    pub fn rotate_last(&mut self, index: usize) {
        if index + 1 < self.items.len() {
            self.items.rotate_left(index + 1);
        }
    }
    /// Upstream `BLI_findlink(number)`: nth from head, `None` if out of range
    /// or negative.
    pub fn find_link(&self, number: i32) -> Option<&T> {
        if number < 0 {
            None
        } else {
            self.items.get(number as usize)
        }
    }
    /// Upstream `BLI_rfindlink(number)`: nth from tail.
    pub fn rfind_link(&self, number: i32) -> Option<&T> {
        if number < 0 {
            None
        } else {
            self.items.iter().rev().nth(number as usize)
        }
    }
    /// Upstream `BLI_findlinkfrom(start, step)`: index `start + step`.
    pub fn find_link_from(&self, start: usize, step: i32) -> Option<&T> {
        let idx = start as i64 + step as i64;
        if idx < 0 {
            None
        } else {
            self.items.get(idx as usize)
        }
    }
    /// Upstream `BLI_findindex(link)` by predicate; -1 when absent.
    pub fn find_index<F: FnMut(&T) -> bool>(&self, pred: F) -> i32 {
        self.items.iter().position(pred).map_or(-1, |i| i as i32)
    }
    /// Upstream `BLI_remlink_safe(link)`: remove first match, report success.
    pub fn remove_safe<F: FnMut(&T) -> bool>(&mut self, pred: F) -> bool {
        match self.items.iter().position(pred) {
            Some(i) => {
                self.items.remove(i);
                true
            }
            None => false,
        }
    }
    /// Upstream `BLI_findstring(list, id, offset)`: first element whose
    /// extracted name equals `id` (index form: `find_string_index`).
    pub fn find_string<'a, F: Fn(&'a T) -> &'a str>(&'a self, id: &str, name_of: F) -> Option<&'a T> {
        self.items.iter().find(|item| name_of(item) == id)
    }
    /// Upstream `BLI_rfindstring`.
    pub fn rfind_string<'a, F: Fn(&'a T) -> &'a str>(&'a self, id: &str, name_of: F) -> Option<&'a T> {
        self.items.iter().rev().find(|item| name_of(item) == id)
    }
    /// Upstream `BLI_listbase_findafter_string(link, id, offset)`: search
    /// strictly after `index`.
    pub fn find_after_string<'a, F: Fn(&'a T) -> &'a str>(
        &'a self,
        index: usize,
        id: &str,
        name_of: F,
    ) -> Option<&'a T> {
        self.items
            .iter()
            .skip(index + 1)
            .find(|item| name_of(item) == id)
    }
    /// Upstream `BLI_findstring_ptr` / `BLI_rfindstring_ptr` /
    /// `BLI_listbase_findafter_string_ptr`: name field is an optional string
    /// pointer upstream; `None` names never match.
    pub fn find_string_ptr<'a, F: Fn(&'a T) -> Option<&'a str>>(
        &'a self,
        id: &str,
        name_of: F,
    ) -> Option<&'a T> {
        self.items.iter().find(|item| name_of(item) == Some(id))
    }
    pub fn rfind_string_ptr<'a, F: Fn(&'a T) -> Option<&'a str>>(
        &'a self,
        id: &str,
        name_of: F,
    ) -> Option<&'a T> {
        self.items.iter().rev().find(|item| name_of(item) == Some(id))
    }
    pub fn find_after_string_ptr<'a, F: Fn(&'a T) -> Option<&'a str>>(
        &'a self,
        index: usize,
        id: &str,
        name_of: F,
    ) -> Option<&'a T> {
        self.items
            .iter()
            .skip(index + 1)
            .find(|item| name_of(item) == Some(id))
    }
    /// Upstream `BLI_findptr` / `BLI_rfindptr`: first/last element whose
    /// extracted key equals `ptr` (pointer identity upstream).
    pub fn find_ptr<K: PartialEq, F: Fn(&T) -> K>(&self, ptr: &K, key_of: F) -> Option<&T> {
        self.items.iter().find(|item| &key_of(item) == ptr)
    }
    pub fn rfind_ptr<K: PartialEq, F: Fn(&T) -> K>(&self, ptr: &K, key_of: F) -> Option<&T> {
        self.items.iter().rev().find(|item| &key_of(item) == ptr)
    }
    /// Upstream `BLI_listbase_bytes_find` / `BLI_listbase_bytes_rfind`:
    /// memcmp of the extracted byte field against `bytes`.
    pub fn bytes_find<'a, F: Fn(&'a T) -> &'a [u8]>(&'a self, bytes: &[u8], field_of: F) -> Option<&'a T> {
        self.items.iter().find(|item| field_of(item) == bytes)
    }
    pub fn bytes_rfind<'a, F: Fn(&'a T) -> &'a [u8]>(&'a self, bytes: &[u8], field_of: F) -> Option<&'a T> {
        self.items.iter().rev().find(|item| field_of(item) == bytes)
    }
    /// Upstream `BLI_listbase_string_or_index_find`: name match wins;
    /// otherwise the element at `index` (empty/null name skips name search).
    pub fn string_or_index_find<'a, F: Fn(&'a T) -> &'a str>(
        &'a self,
        string: Option<&str>,
        index: i32,
        name_of: F,
    ) -> Option<&'a T> {
        if let Some(s) = string.filter(|s| !s.is_empty()) {
            if let Some(found) = self.find_string(s, &name_of) {
                return Some(found);
            }
        }
        self.find_link(index)
    }
    /// Upstream `BLI_findstringindex`: index of name match or -1.
    pub fn find_string_index<'a, F: Fn(&'a T) -> &'a str>(&'a self, id: &str, name_of: F) -> i32 {
        self.items
            .iter()
            .position(|item| name_of(item) == id)
            .map_or(-1, |i| i as i32)
    }
}

impl<T: Clone> ListBase<T> {
    /// Upstream `BLI_duplicatelist(dst, src)`: deep-copy every element.
    pub fn duplicate(&self) -> Self {
        Self {
            items: self.items.clone(),
        }
    }
}

/// Upstream `BLI_listbases_swaplinks(a_list, b_list, a, b)`: exchange the
/// elements at the given indices of two lists (positions preserved).
pub fn listbases_swap_links<T>(
    list_a: &mut ListBase<T>,
    list_b: &mut ListBase<T>,
    index_a: usize,
    index_b: usize,
) {
    if index_a < list_a.items.len() && index_b < list_b.items.len() {
        std::mem::swap(&mut list_a.items[index_a], &mut list_b.items[index_b]);
    }
}

/// Upstream `BLI_listbase_from_link(some_link)`: recover the whole list from
/// any element. With owned storage the list is already whole; this returns
/// the containing list's bounds as `(first_index, last_index)`, or `None`
/// for an empty list (upstream null link).
pub fn listbase_from_link<T>(list: &ListBase<T>, _index: usize) -> Option<(usize, usize)> {
    if list.is_empty() {
        None
    } else {
        Some((0, list.items.len() - 1))
    }
}

impl<T> From<Vec<T>> for ListBase<T> {
    fn from(items: Vec<T>) -> Self {
        Self { items }
    }
}
impl<T> IntoIterator for ListBase<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}
impl<'a, T> IntoIterator for &'a ListBase<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn list(v: &[i32]) -> ListBase<i32> {
        ListBase::from(v.to_vec())
    }
    #[test]
    fn add_pop_insert() {
        let mut lb = ListBase::new();
        lb.add_tail(2);
        lb.add_head(1);
        lb.add_tail(3);
        assert_eq!(lb.as_slice(), &[1, 2, 3]);
        assert_eq!(lb.pop_head(), Some(1));
        assert_eq!(lb.pop_tail(), Some(3));
        lb.insert_after(None, 0);
        lb.insert_before(None, 9);
        assert_eq!(lb.as_slice(), &[0, 2, 9]);
        assert_eq!(lb.insert_replace(1, 5), Some(2));
        assert_eq!(lb.count(), 3);
        assert_eq!(lb.count_at_most(2), 2);
    }
    #[test]
    fn move_split_rotate() {
        let mut a = list(&[1, 2]);
        let mut b = list(&[3, 4]);
        ListBase::move_list_to_list(&mut a, &mut b);
        assert_eq!(a.as_slice(), &[1, 2, 3, 4]);
        assert!(b.is_empty());
        let mut c = list(&[0]);
        ListBase::move_list_to_list_reverse(&mut c, &mut a);
        assert_eq!(c.as_slice(), &[1, 2, 3, 4, 0]);
        let tail = c.split_after(Some(1));
        assert_eq!(c.as_slice(), &[1, 2]);
        assert_eq!(tail.as_slice(), &[3, 4, 0]);
        let mut d = list(&[1, 2, 3, 4]);
        assert!(d.link_move(0, 2));
        assert_eq!(d.as_slice(), &[2, 3, 1, 4]);
        assert!(!d.link_move(0, -1));
        assert!(d.move_index(3, 0));
        assert_eq!(d.as_slice(), &[4, 2, 3, 1]);
        d.rotate_first(2);
        assert_eq!(d.as_slice(), &[3, 1, 4, 2]);
        d.rotate_last(0);
        assert_eq!(d.as_slice(), &[1, 4, 2, 3]);
        d.reverse();
        assert_eq!(d.as_slice(), &[3, 2, 4, 1]);
    }
    #[test]
    fn find_family() {
        let lb: ListBase<&str> = ListBase::from(vec!["a", "b", "a"]);
        assert_eq!(lb.find_link(1), Some(&"b"));
        assert_eq!(lb.find_link(-1), None);
        assert_eq!(lb.rfind_link(0), Some(&"a"));
        assert_eq!(lb.find_link_from(2, -2), Some(&"a"));
        assert_eq!(lb.find_string_index("b", |s: &&str| *s), 1);
        assert_eq!(lb.find_string_index("z", |s: &&str| *s), -1);
        assert_eq!(lb.find_after_string(0, "a", |s: &&str| *s), Some(&"a"));
        assert_eq!(lb.string_or_index_find(Some("b"), 0, |s: &&str| *s), Some(&"b"));
        assert_eq!(lb.string_or_index_find(Some(""), 2, |s: &&str| *s), Some(&"a"));
        assert_eq!(lb.find_index(|s| *s == "b"), 1);
        let mut lb2 = lb.duplicate();
        assert!(lb2.remove_safe(|s| *s == "b"));
        assert_eq!(lb2.as_slice(), &["a", "a"]);
        let mut x = list(&[1, 2]);
        let mut y = list(&[9]);
        listbases_swap_links(&mut x, &mut y, 0, 0);
        assert_eq!(x.as_slice(), &[9, 2]);
        assert_eq!(y.as_slice(), &[1]);
        assert_eq!(generic_node_n(Some(7)).unwrap().data, 7);
        assert!(generic_node_n::<i32>(None).is_none());
    }
    #[test]
    fn sort_stable() {
        let mut lb = list(&[3, 1, 2, 1]);
        lb.sort_by(|a, b| a.cmp(b));
        assert_eq!(lb.as_slice(), &[1, 1, 2, 3]);
    }
}
