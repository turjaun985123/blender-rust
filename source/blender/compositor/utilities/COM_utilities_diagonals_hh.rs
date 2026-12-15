//! Rust port of upstream Blender file `source/blender/compositor/utilities/COM_utilities_diagonals.hh`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Diagonal/anti-diagonal indexing arithmetic for summed-area-table
//! style passes, reimplemented directly from the original formulas.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/utilities/COM_utilities_diagonals.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 180;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Matrix size as `(width, height)`; the local stand-in for `int2`.
pub type Int2 = [i32; 2];

/// Number of diagonals of a `size` matrix, indexed from the upper-left
/// corner towards the lower-right: values on the left plus bottom
/// edges, sharing the corner, i.e. `width + height - 1`.
pub fn compute_number_of_diagonals(size: Int2) -> i32 {
    size[0] + size[1] - 1
}

/// Number of values in diagonal `diagonal_index` of a `size` matrix.
/// Lengths grow by one up to the longest diagonal (`min(width,
/// height)`), stay constant, then shrink by one.
pub fn compute_diagonal_length(size: Int2, diagonal_index: i32) -> i32 {
    let longest = size[0].min(size[1]);
    let start_sequence = diagonal_index + 1;
    let end_sequence = compute_number_of_diagonals(size) - diagonal_index;
    longest.min(start_sequence).min(end_sequence)
}

/// Position of the start of diagonal `diagonal_index`: on the left
/// edge (x = 0) while the index is below the height, then along the
/// bottom edge (y = 0).
pub fn compute_diagonal_start(size: Int2, index: i32) -> Int2 {
    [
        0.max(index - (size[1] - 1)),
        0.max((size[1] - 1) - index),
    ]
}

/// Step from one value of a diagonal to the next: right and up.
pub fn get_diagonal_direction() -> Int2 {
    [1, 1]
}

/// Number of values in anti-diagonal `diagonal_index`; identical to
/// the diagonal length, the anti-diagonals being flipped diagonals.
pub fn compute_anti_diagonal_length(size: Int2, diagonal_index: i32) -> i32 {
    compute_diagonal_length(size, diagonal_index)
}

/// Position of the start of anti-diagonal `diagonal_index`: along the
/// bottom edge while the index is below the width, then up the right
/// edge (x = width - 1).
pub fn compute_anti_diagonal_start(size: Int2, index: i32) -> Int2 {
    [
        (size[0] - 1).min(index),
        0.max(index - (size[0] - 1)),
    ]
}

/// Step from one value of an anti-diagonal to the next: left and up.
pub fn get_anti_diagonal_direction() -> Int2 {
    [-1, 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_by_three_matrix() {
        // The worked example from the original: 6 wide, 3 high.
        let size = [6, 3];
        assert_eq!(compute_number_of_diagonals(size), 8);
        let lengths: Vec<i32> = (0..8).map(|i| compute_diagonal_length(size, i)).collect();
        assert_eq!(lengths, [1, 2, 3, 3, 3, 3, 2, 1]);
        let anti: Vec<i32> = (0..8).map(|i| compute_anti_diagonal_length(size, i)).collect();
        assert_eq!(anti, lengths);
        assert_eq!(compute_diagonal_start(size, 0), [0, 2]);
        assert_eq!(compute_diagonal_start(size, 2), [0, 0]);
        assert_eq!(compute_diagonal_start(size, 7), [5, 0]);
        assert_eq!(compute_anti_diagonal_start(size, 0), [0, 0]);
        assert_eq!(compute_anti_diagonal_start(size, 5), [5, 0]);
        assert_eq!(compute_anti_diagonal_start(size, 7), [5, 2]);
        assert_eq!(get_diagonal_direction(), [1, 1]);
        assert_eq!(get_anti_diagonal_direction(), [-1, 1]);
    }

    #[test]
    fn diagonal_walk_stays_in_bounds() {
        let size = [4, 5];
        for index in 0..compute_number_of_diagonals(size) {
            let start = compute_diagonal_start(size, index);
            let dir = get_diagonal_direction();
            for step in 0..compute_diagonal_length(size, index) {
                let p = [start[0] + dir[0] * step, start[1] + dir[1] * step];
                assert!(p[0] >= 0 && p[0] < size[0] && p[1] >= 0 && p[1] < size[1]);
            }
        }
    }
}
