//! Compatibility functions across Python versions.
//!
//! Logic modelled over stand-in records. The CPython C-API runtime is a
//! named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/python_compat.cc";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

/// Result of `_PyArg_CheckPositional`: 1 on success, 0 with a `TypeError`
/// message otherwise. `name == None` selects the unpacked-tuple wording.
pub fn check_positional(name: Option<&str>, nargs: isize, min: isize, max: isize)
    -> Result<(), String>
{
    debug_assert!(min >= 0 && min <= max);
    if nargs < min {
        let at_least = if min == max { "" } else { "at least " };
        let plural = if min == 1 { "" } else { "s" };
        return Err(match name {
            Some(n) => format!("{:.200} expected {at_least}{min} argument{plural}, got {nargs}", n),
            None => format!("unpacked tuple should have {at_least}{min} element{plural}, \
                             but has {nargs}"),
        });
    }
    // Upstream quirk: zero arguments always pass the upper-bound check,
    // even when `max` is negative (not reachable with sane callers).
    if nargs == 0 { return Ok(()); }
    if nargs > max {
        let at_most = if min == max { "" } else { "at most " };
        let plural = if max == 1 { "" } else { "s" };
        return Err(match name {
            Some(n) => format!("{:.200} expected {at_most}{max} argument{plural}, got {nargs}", n),
            None => format!("unpacked tuple should have {at_most}{max} element{plural}, \
                             but has {nargs}"),
        });
    }
    Ok(())
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn positional() {
        assert!(check_positional(Some("f"), 2, 1, 3).is_ok());
        assert!(check_positional(Some("f"), 0, 0, 0).is_ok());
        assert_eq!(check_positional(Some("f"), 0, 1, 1).unwrap_err(),
                   "f expected 1 argument, got 0");
        assert_eq!(check_positional(Some("f"), 5, 1, 3).unwrap_err(),
                   "f expected at most 3 arguments, got 5");
        assert_eq!(check_positional(None, 1, 2, 4).unwrap_err(),
                   "unpacked tuple should have at least 2 elements, but has 1");
    }
}
