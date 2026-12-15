//! Rust port of `source/blender/makesdna/DNA_array_utils.hh`.
//!
//! Helpers for arrays stored inside DNA structs. In the original these
//! operate on a raw `T **` plus a separate element count (and optionally
//! an active index), reallocating through Blender's guarded allocator and
//! calling a caller-supplied destructor for removed elements, because DNA
//! structs are trivial types whose elements may still need semantic
//! cleanup. Here the same operations work on a `Vec<T>` plus an optional
//! active index; the destructor callback is kept so callers can run the
//! same per-element cleanup before an element disappears. Element order
//! of the survivors is preserved exactly as in the original.

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_array_utils.hh";
pub const ORIGINAL_LINES: usize = 129;
pub const STATUS: &str = "written";

/// Removes the element at `index`, shifting later elements towards the
/// front. The destructor runs on the removed element. If `active_index`
/// is given, it is clamped so it never points past the new last element
/// (matching the original: an active index equal to the new length moves
/// back by one, never below zero).
///
/// Panics if `index` is out of bounds, mirroring the original's asserts.
pub fn remove_index<T>(
    items: &mut Vec<T>,
    active_index: Option<&mut i32>,
    index: usize,
    destruct_item: impl FnOnce(&mut T),
) {
    assert!(index < items.len(), "remove_index: index out of bounds");
    let mut removed = items.remove(index);
    destruct_item(&mut removed);
    if let Some(active) = active_index {
        let new_len = items.len() as i32;
        let adjusted = if *active == new_len { new_len - 1 } else { *active };
        *active = adjusted.max(0);
    }
}

/// Removes every element for which `predicate` returns true, running the
/// destructor on each removed element. Survivors keep their relative
/// order (the original stable-partitions removals to the back, then
/// truncates; the observable result is the same).
pub fn remove_if<T>(
    items: &mut Vec<T>,
    predicate: impl Fn(&T) -> bool,
    mut destruct_item: impl FnMut(&mut T),
) {
    let mut kept = Vec::with_capacity(items.len());
    for mut item in items.drain(..) {
        if predicate(&item) {
            destruct_item(&mut item);
        } else {
            kept.push(item);
        }
    }
    *items = kept;
}

/// Removes all elements, running the destructor on each, and resets the
/// active index to zero when one is given.
pub fn clear<T>(
    items: &mut Vec<T>,
    active_index: Option<&mut i32>,
    mut destruct_item: impl FnMut(&mut T),
) {
    for item in items.iter_mut() {
        destruct_item(item);
    }
    items.clear();
    if let Some(active) = active_index {
        *active = 0;
    }
}

/// Moves the element at `from_index` to `to_index`, shifting the elements
/// in between by one position. A no-op when both indices are equal.
///
/// Panics if either index is out of bounds, mirroring the original's
/// asserts.
pub fn move_index<T>(items: &mut [T], from_index: usize, to_index: usize) {
    assert!(from_index < items.len(), "move_index: from_index out of bounds");
    assert!(to_index < items.len(), "move_index: to_index out of bounds");
    if from_index == to_index {
        return;
    }
    if from_index < to_index {
        items[from_index..=to_index].rotate_left(1);
    } else {
        items[to_index..=from_index].rotate_right(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn remove_index_shifts_and_destructs() {
        let destructed = RefCell::new(Vec::new());
        let mut items = vec![10, 20, 30, 40];
        let mut active = 3;
        remove_index(&mut items, Some(&mut active), 1, |item| {
            destructed.borrow_mut().push(*item);
        });
        assert_eq!(items, vec![10, 30, 40]);
        assert_eq!(*destructed.borrow(), vec![20]);
        // Active pointed at the old last element; new length is 3, so the
        // original rule (active == new length -> new length - 1) applies.
        assert_eq!(active, 2);
    }

    #[test]
    fn remove_index_active_clamps_at_zero() {
        let mut items = vec![1];
        let mut active = 0;
        remove_index(&mut items, Some(&mut active), 0, |_| {});
        assert!(items.is_empty());
        assert_eq!(active, 0);
    }

    #[test]
    fn remove_if_keeps_order_and_destructs_removed() {
        let destructed = RefCell::new(Vec::new());
        let mut items = vec![1, 2, 3, 4, 5, 6];
        remove_if(&mut items, |x| x % 2 == 0, |item| {
            destructed.borrow_mut().push(*item);
        });
        assert_eq!(items, vec![1, 3, 5]);
        assert_eq!(*destructed.borrow(), vec![2, 4, 6]);
    }

    #[test]
    fn clear_destructs_all_and_resets_active() {
        let destructed = RefCell::new(Vec::new());
        let mut items = vec![7, 8, 9];
        let mut active = 2;
        clear(&mut items, Some(&mut active), |item| {
            destructed.borrow_mut().push(*item);
        });
        assert!(items.is_empty());
        assert_eq!(active, 0);
        assert_eq!(*destructed.borrow(), vec![7, 8, 9]);
    }

    #[test]
    fn move_index_both_directions() {
        let mut items = vec!['a', 'b', 'c', 'd'];
        move_index(&mut items, 0, 2);
        assert_eq!(items, vec!['b', 'c', 'a', 'd']);
        move_index(&mut items, 3, 1);
        assert_eq!(items, vec!['b', 'd', 'c', 'a']);
        move_index(&mut items, 2, 2);
        assert_eq!(items, vec!['b', 'd', 'c', 'a']);
    }
}
