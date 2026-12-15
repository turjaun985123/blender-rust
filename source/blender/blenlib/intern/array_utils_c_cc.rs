//! Rust port of upstream Blender file `source/blender/blenlib/intern/array_utils_c.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/array_utils_c.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 214;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! C array iteration helpers: span iteration over runs of matching
//! elements, and spiral-square search. Elements are byte slices of
//! `stride`/`elem_size` bytes; the test closure replaces
//! `test_fn(item, user_data)`.

/// Find the next span of consecutive elements passing `test_fn`.
/// `span_step` is the in/out state: initialize to `[arr_len, arr_len]`.
/// On success returns the span length and sets `span_step` to
/// `[first, last]` indices (with wrap, `last < first` is possible).
/// With `use_delimit_bounds == false`, spans touching the bounds are
/// not reported (they are not delimited by failing elements).
pub fn bli_array_iter_span<F: FnMut(&[u8]) -> bool>(
    arr: &[u8],
    arr_len: u32,
    arr_stride: usize,
    use_wrap: bool,
    use_delimit_bounds: bool,
    test_fn: &mut F,
    span_step: &mut [u32; 2],
) -> Option<u32> {
    if arr_len == 0 {
        return None;
    }
    if use_wrap && span_step[0] != arr_len && span_step[0] > span_step[1] {
        return None;
    }
    let item = |index: u32| -> &[u8] {
        let start = index as usize * arr_stride;
        &arr[start..start + arr_stride]
    };
    let (mut i_curr, mut test_prev);
    if span_step[0] == arr_len && span_step[1] == arr_len {
        if use_wrap {
            i_curr = 0;
            test_prev = test_fn(item(arr_len - 1));
        } else if !use_delimit_bounds {
            i_curr = 1;
            test_prev = test_fn(item(0));
        } else {
            i_curr = 0;
            test_prev = false;
        }
    } else if span_step[1] + 2 < arr_len {
        i_curr = span_step[1] + 2;
        test_prev = test_fn(item(span_step[1] + 1));
    } else {
        return None;
    }
    debug_assert!(i_curr < arr_len);
    while i_curr < arr_len {
        let test_curr = test_fn(item(i_curr));
        if !test_prev && test_curr {
            let span_len;
            let mut i_step_prev = i_curr;
            if use_wrap {
                let mut i_step = i_curr + 1;
                if i_step == arr_len {
                    i_step = 0;
                }
                while test_fn(item(i_step)) {
                    i_step_prev = i_step;
                    i_step += 1;
                    if i_step == arr_len {
                        i_step = 0;
                    }
                }
                if i_step_prev < i_curr {
                    span_len = i_step_prev + (arr_len - i_curr) + 1;
                } else {
                    span_len = i_step_prev - i_curr + 1;
                }
            } else {
                let mut i_step = i_curr + 1;
                while i_step != arr_len && test_fn(item(i_step)) {
                    i_step_prev = i_step;
                    i_step += 1;
                }
                span_len = i_step_prev - i_curr + 1;
                if !use_delimit_bounds && i_step_prev == arr_len - 1 {
                    return None;
                }
            }
            span_step[0] = i_curr;
            span_step[1] = i_step_prev;
            return Some(span_len);
        }
        test_prev = test_curr;
        i_curr += 1;
    }
    None
}

/// Test elements in expanding square rings around `center` (center
/// first); returns true as soon as `test_fn` passes. `arr_shape` is
/// `[width, height]`, row-major with `elem_size` bytes per element.
/// Byte-offset arithmetic mirrors upstream exactly, including its
/// swapped-component offset convention.
pub fn bli_array_iter_spiral_square<F: FnMut(&[u8]) -> bool>(
    arr: &[u8],
    arr_shape: [i32; 2],
    elem_size: usize,
    center: [i32; 2],
    test_fn: &mut F,
) -> bool {
    assert!(center[0] >= 0 && center[1] >= 0
        && center[0] < arr_shape[0] && center[1] < arr_shape[1]);
    let stride = [arr_shape[0] * elem_size as i32, elem_size as i32];
    let test_at = |test_fn: &mut F, offset: i32| -> bool {
        let start = offset as usize;
        test_fn(&arr[start..start + elem_size])
    };
    let mut ofs = [center[0] * stride[1], center[1] * stride[0]];
    if test_at(test_fn, ofs[0] + ofs[1]) {
        return true;
    }
    let x_minus = center[0];
    let x_plus = arr_shape[0] - center[0] - 1;
    let y_minus = center[1];
    let y_plus = arr_shape[1] - center[1] - 1;
    let steps_in = 2 * [x_minus, x_plus, y_minus, y_plus].into_iter().min().unwrap();
    let steps_out = 2 * [x_minus, x_plus, y_minus, y_plus].into_iter().max().unwrap();
    let limits = [(arr_shape[0] - 1) * stride[0], stride[0] - stride[1]];
    let mut steps = 0;
    while steps < steps_out {
        steps += 2;
        ofs[0] -= stride[0];
        ofs[1] -= stride[1];
        let check_bounds = steps > steps_in;
        for sign in (0..2).rev() {
            for axis in (0..2).rev() {
                let mut ofs_step = stride[axis];
                if sign == 0 {
                    ofs_step *= -1;
                }
                let mut ofs_iter = ofs[axis] + ofs_step;
                let mut ofs_dest = ofs[axis] + steps * ofs_step;
                let ofs_other = ofs[1 - axis];
                ofs[axis] = ofs_dest;
                if check_bounds {
                    if ofs_other < 0 || ofs_other > limits[1 - axis] {
                        continue;
                    }
                    ofs_iter = ofs_iter.clamp(0, limits[axis]);
                    ofs_dest = ofs_dest.clamp(0, limits[axis]);
                }
                loop {
                    if test_at(test_fn, ofs_other + ofs_iter) {
                        return true;
                    }
                    if ofs_iter == ofs_dest {
                        break;
                    }
                    ofs_iter += ofs_step;
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    fn spans(values: &[u8], wrap: bool, delimit: bool) -> Vec<(u32, u32, u32)> {
        let mut result = Vec::new();
        let mut span_step = [values.len() as u32; 2];
        let mut test = |item: &[u8]| item[0] == 1;
        while let Some(len) = bli_array_iter_span(
            values, values.len() as u32, 1, wrap, delimit, &mut test, &mut span_step) {
            result.push((span_step[0], span_step[1], len));
        }
        result
    }
    #[test]
    fn span_iteration() {
        assert_eq!(spans(&[0, 1, 1, 0, 1, 0], false, true), vec![(1, 2, 2), (4, 4, 1)]);
        // Without delimiting bounds, edge spans are skipped.
        assert_eq!(spans(&[1, 1, 0, 1, 0], false, false), vec![(3, 3, 1)]);
        assert_eq!(spans(&[1, 1, 0, 1, 0], false, true), vec![(0, 1, 2), (3, 3, 1)]);
        // Wrapped span crossing the end.
        assert_eq!(spans(&[1, 0, 1, 1], true, true), vec![(2, 0, 3)]);
        assert_eq!(spans(&[0, 0], false, true), vec![]);
        assert_eq!(spans(&[], false, true), vec![]);
    }
    #[test]
    fn spiral_square_search() {
        // 5x5 grid, value = index; search for a value.
        let grid: Vec<u8> = (0..25).collect();
        let mut order = Vec::new();
        let found = bli_array_iter_spiral_square(&grid, [5, 5], 1, [2, 2], &mut |item| {
            order.push(item[0]);
            item[0] == 24
        });
        assert!(found);
        assert_eq!(order[0], 12); // center first
        assert_eq!(*order.last().unwrap(), 24);
        // All cells visited exactly once when nothing matches.
        let mut seen = Vec::new();
        let found = bli_array_iter_spiral_square(&grid, [5, 5], 1, [0, 0], &mut |item| {
            seen.push(item[0]);
            false
        });
        assert!(!found);
        seen.sort_unstable();
        assert_eq!(seen, (0..25).collect::<Vec<u8>>());
    }
}
