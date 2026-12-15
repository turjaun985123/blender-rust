//! Header-only utilities: a light addition to `Python.h`.
//!
//! Logic modelled over stand-in records. The CPython C-API runtime is a
//! named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/python_utildefines.hh";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

/// `PyTuple_SET_ITEMS`: fill a pre-sized tuple in place. Upstream asserts
/// the item count equals the tuple size; here a mismatch is an error and
/// the tuple is left untouched.
pub fn tuple_set_items<T: Clone>(tuple: &mut [Option<T>], items: &[T]) -> Result<(), String> {
    if items.len() != tuple.len() {
        return Err(format!("tuple size {} != item count {}", tuple.len(), items.len()));
    }
    for (slot, item) in tuple.iter_mut().zip(items) { *slot = Some(item.clone()); }
    Ok(())
}
/// `PyList_APPEND`: append and transfer ownership (the caller drops its
/// reference). Returns the append status, 0 on success upstream.
pub fn list_append<T>(list: &mut Vec<T>, value: T) -> i32 { list.push(value); 0 }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn helpers() {
        let mut t: Vec<Option<i32>> = vec![None, None];
        assert!(tuple_set_items(&mut t, &[1, 2]).is_ok());
        assert_eq!(t, vec![Some(1), Some(2)]);
        assert!(tuple_set_items(&mut t, &[1]).is_err());
        let mut l = vec![1];
        assert_eq!(list_append(&mut l, 2), 0);
        assert_eq!(l, vec![1, 2]);
    }
}
