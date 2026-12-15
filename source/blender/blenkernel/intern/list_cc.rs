//! Rust port of Blender's generic list (`list.cc`, `bke::GList`).
//!
//! The C++ type is a type-erased list that either stores every element in
//! an array or stores a single value that stands for all elements, with
//! implicit sharing between copies and copy-on-write on mutable access.
//! Here the element type is a generic parameter instead of a runtime
//! `CPPType`, and implicit sharing is expressed with [`Rc`]: cloning is
//! cheap, and the first mutable access through a shared list copies the
//! storage, mirroring `span_for_write` / `value_for_write`.

use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/list.cc";
pub const ORIGINAL_LINES: usize = 225;
pub const STATUS: &str = "written";

/// Storage variant: a full array, or one value repeated `size` times.
/// The `Rc` provides implicit sharing; `Rc::make_mut` is the copy-on-write
/// the original performs by hand.
#[derive(Clone, Debug)]
enum Data<T> {
    Array(Rc<Vec<T>>),
    Single(Rc<T>),
}

/// A list of `T` that may compress a run of equal values into one stored
/// element. `size` is the logical count, which for the single variant can
/// be far larger than the storage.
#[derive(Clone, Debug)]
pub struct GList<T> {
    data: Data<T>,
    size: usize,
}

/// Read view: either a slice or the single repeated value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GListValues<'a, T> {
    Span(&'a [T]),
    Single(&'a T),
}

/// Mutable view, after copy-on-write has run.
pub enum GListValuesMut<'a, T> {
    Span(&'a mut [T]),
    Single(&'a mut T),
}

impl<T: Clone> GList<T> {
    /// `GList::from_garray` / `create` from array storage.
    pub fn from_array(values: Vec<T>) -> Self {
        let size = values.len();
        GList { data: Data::Array(Rc::new(values)), size }
    }

    /// `ArrayData::ForValue`: array filled with copies of `value`.
    /// (The original fast-paths all-zero trivial values through calloc;
    /// the observable result is the same filled array.)
    pub fn array_filled(value: T, size: usize) -> Self {
        GList { data: Data::Array(Rc::new(vec![value; size])), size }
    }

    /// `GList::from_single` / `SingleData::ForValue`.
    pub fn from_single(value: T, size: usize) -> Self {
        GList { data: Data::Single(Rc::new(value)), size }
    }

    /// `ArrayData::ForConstructed`: default-constructed array elements.
    /// `ForUninitialized` has no safe Rust equivalent and is not exposed;
    /// callers must initialise, which is strictly safer.
    pub fn array_default(size: usize) -> Self
    where
        T: Default,
    {
        GList {
            data: Data::Array(Rc::new((0..size).map(|_| T::default()).collect())),
            size,
        }
    }

    /// `SingleData::ForDefaultValue` / `ArrayData::ForDefaultValue` single form.
    pub fn single_default(size: usize) -> Self
    where
        T: Default,
    {
        Self::from_single(T::default(), size)
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    pub fn is_single(&self) -> bool {
        matches!(self.data, Data::Single(_))
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        if index >= self.size {
            return None;
        }
        match &self.data {
            Data::Array(values) => values.get(index),
            Data::Single(value) => Some(value),
        }
    }

    /// `GList::values`.
    pub fn values(&self) -> GListValues<'_, T> {
        match &self.data {
            Data::Array(values) => GListValues::Span(&values[..self.size.min(values.len())]),
            Data::Single(value) => GListValues::Single(value),
        }
    }

    /// `GList::values_for_write`. For the single variant this mutates the
    /// one stored value, changing every logical element, as upstream.
    pub fn values_for_write(&mut self) -> GListValuesMut<'_, T> {
        match &mut self.data {
            Data::Array(values) => {
                let size = self.size;
                GListValuesMut::Span(&mut Rc::make_mut(values)[..size])
            }
            Data::Single(value) => GListValuesMut::Single(Rc::make_mut(value)),
        }
    }

    /// `GList::ensure_array_storage`: expand the single form, return slice.
    pub fn ensure_array_storage(&mut self) -> &[T] {
        if let Data::Single(value) = &self.data {
            let expanded = vec![(**value).clone(); self.size];
            self.data = Data::Array(Rc::new(expanded));
        }
        match &self.data {
            Data::Array(values) => &values[..self.size],
            Data::Single(_) => unreachable!("storage was just expanded"),
        }
    }

    /// `GList::ensure_span_for_write`.
    pub fn ensure_span_for_write(&mut self) -> &mut [T] {
        self.ensure_array_storage();
        match &mut self.data {
            Data::Array(values) => {
                let size = self.size;
                &mut Rc::make_mut(values)[..size]
            }
            Data::Single(_) => unreachable!("storage was just expanded"),
        }
    }

    /// `GList::resize`. Array storage keeps the common prefix and
    /// default-constructs new elements; single storage only adjusts the
    /// logical size. Note upstream array resize always allocates fresh
    /// storage (breaking sharing); `Rc::make_mut` does the same whenever
    /// the storage is actually shared.
    pub fn resize(&mut self, new_size: usize)
    where
        T: Default,
    {
        if let Data::Array(values) = &mut self.data {
            let values = Rc::make_mut(values);
            values.truncate(new_size);
            while values.len() < new_size {
                values.push(T::default());
            }
        }
        self.size = new_size;
    }

    /// `GList::varray` equivalent: iterate logical elements without
    /// expanding single storage.
    pub fn iter(&self) -> GListIter<'_, T> {
        GListIter { list: self, index: 0 }
    }

    /// `count_memory`: array counts every element, single counts one.
    pub fn count_memory(&self) -> usize {
        match &self.data {
            Data::Array(_) => std::mem::size_of::<T>() * self.size,
            Data::Single(_) => std::mem::size_of::<T>(),
        }
    }

    /// Identity token of the shared allocation, so a memory counter can
    /// deduplicate shared storage as the original does. Never dereferenced.
    pub fn shared_storage_id(&self) -> usize {
        match &self.data {
            Data::Array(values) => Rc::as_ptr(values) as usize,
            Data::Single(value) => Rc::as_ptr(value) as usize,
        }
    }

    pub fn sharing_count(&self) -> usize {
        match &self.data {
            Data::Array(values) => Rc::strong_count(values),
            Data::Single(value) => Rc::strong_count(value),
        }
    }
}

impl<T: Clone + PartialEq> PartialEq for GList<T> {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && self.iter().eq(other.iter())
    }
}

impl<T: Clone> FromIterator<T> for GList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::from_array(iter.into_iter().collect())
    }
}

pub struct GListIter<'a, T> {
    list: &'a GList<T>,
    index: usize,
}

impl<'a, T: Clone> Iterator for GListIter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        let item = self.list.get(self.index)?;
        self.index += 1;
        Some(item)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.list.size - self.index;
        (remaining, Some(remaining))
    }
}

impl<T: Clone> ExactSizeIterator for GListIter<'_, T> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_storage_reads_as_repeated_value() {
        let list = GList::from_single(7, 4);
        assert!(list.is_single());
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), vec![7, 7, 7, 7]);
        assert_eq!(list.get(4), None);
        assert_eq!(list.values(), GListValues::Single(&7));
        assert_eq!(list.count_memory(), std::mem::size_of::<i32>());
    }

    #[test]
    fn ensure_array_storage_expands() {
        let mut list = GList::from_single(3, 3);
        assert_eq!(list.ensure_array_storage(), &[3, 3, 3]);
        assert!(!list.is_single());
        list.ensure_span_for_write()[1] = 9;
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), vec![3, 9, 3]);
    }

    #[test]
    fn clone_shares_until_written() {
        let mut a = GList::from_array(vec![1, 2, 3]);
        let b = a.clone();
        assert_eq!(a.sharing_count(), 2);
        assert_eq!(a.shared_storage_id(), b.shared_storage_id());
        a.ensure_span_for_write()[0] = 10;
        assert_eq!(b.iter().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
        assert_eq!(a.iter().copied().collect::<Vec<_>>(), vec![10, 2, 3]);
        assert_eq!(a.sharing_count(), 1);
    }

    #[test]
    fn single_write_changes_every_element_but_not_clones() {
        let mut a = GList::from_single(1, 3);
        let b = a.clone();
        match a.values_for_write() {
            GListValuesMut::Single(v) => *v = 5,
            GListValuesMut::Span(_) => panic!("expected single storage"),
        }
        assert_eq!(a.iter().copied().collect::<Vec<_>>(), vec![5, 5, 5]);
        assert_eq!(b.iter().copied().collect::<Vec<_>>(), vec![1, 1, 1]);
    }

    #[test]
    fn resize_array_and_single() {
        let mut list = GList::from_array(vec![1, 2]);
        list.resize(4);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), vec![1, 2, 0, 0]);
        list.resize(1);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), vec![1]);
        let mut single = GList::from_single(8, 2);
        single.resize(5);
        assert!(single.is_single());
        assert_eq!(single.iter().copied().collect::<Vec<_>>(), vec![8; 5]);
        single.resize(0);
        assert!(single.is_empty());
    }

    #[test]
    fn logical_equality_across_storage_forms() {
        assert_eq!(GList::from_single(2, 3), GList::from_array(vec![2, 2, 2]));
        assert_ne!(GList::from_single(2, 3), GList::from_array(vec![2, 2]));
        assert_eq!(GList::<i32>::array_default(2), GList::from_array(vec![0, 0]));
        assert_eq!(GList::<i32>::single_default(2).get(1), Some(&0));
        assert_eq!(GList::array_filled(4, 2).iter().copied().collect::<Vec<_>>(), vec![4, 4]);
    }
}
