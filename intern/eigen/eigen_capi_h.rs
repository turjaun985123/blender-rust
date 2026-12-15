//! Rust counterpart of upstream Blender file `intern/eigen/eigen_capi.h`.
//!
//! Umbrella header: it only re-exports the four internal C API headers
//! (eigenvalues, linear solver, matrix, SVD). Expressed here as the
//! export table plus the aggregated entry-point index. The declarations
//! themselves live in the counterparts of the internal headers; this
//! file is self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/eigen/eigen_capi.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 17;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Include guard of the original header.
pub const INCLUDE_GUARD: &str = "__EIGEN_C_API_H__";

/// One re-exported internal header (`#include ... // IWYU pragma: export`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportedHeader {
    pub include_path: &'static str,
    pub area: &'static str,
    pub entry_points: &'static [&'static str],
}

/// Headers re-exported by the umbrella header, in include order.
pub const EXPORTED_HEADERS: &[ExportedHeader] = &[
    ExportedHeader {
        include_path: "intern/eigenvalues.h",
        area: "self-adjoint eigen decomposition",
        entry_points: &["EIG_self_adjoint_eigen_solve"],
    },
    ExportedHeader {
        include_path: "intern/linear_solver.h",
        area: "sparse linear / least-squares solver",
        entry_points: &[
            "EIG_linear_solver_new",
            "EIG_linear_least_squares_solver_new",
            "EIG_linear_solver_delete",
            "EIG_linear_solver_variable_set",
            "EIG_linear_solver_variable_get",
            "EIG_linear_solver_variable_lock",
            "EIG_linear_solver_variable_unlock",
            "EIG_linear_solver_matrix_add",
            "EIG_linear_solver_right_hand_side_add",
            "EIG_linear_solver_solve",
            "EIG_linear_solver_print_matrix",
        ],
    },
    ExportedHeader {
        include_path: "intern/matrix.h",
        area: "4x4 matrix inversion",
        entry_points: &["EIG_invert_m4_m4"],
    },
    ExportedHeader {
        include_path: "intern/svd.h",
        area: "square-matrix SVD",
        entry_points: &["EIG_svd_square_matrix"],
    },
];

/// Total number of entry points reachable through the umbrella header.
pub fn entry_point_count() -> usize {
    EXPORTED_HEADERS.iter().map(|h| h.entry_points.len()).sum()
}

/// The exported header declaring `entry_point`, if any.
pub fn header_for(entry_point: &str) -> Option<&'static ExportedHeader> {
    EXPORTED_HEADERS
        .iter()
        .find(|h| h.entry_points.contains(&entry_point))
}

/// Whether `entry_point` is part of the public Eigen C API surface.
pub fn is_entry_point(entry_point: &str) -> bool {
    header_for(entry_point).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umbrella_exports_four_headers() {
        assert_eq!(EXPORTED_HEADERS.len(), 4);
        assert_eq!(EXPORTED_HEADERS[0].include_path, "intern/eigenvalues.h");
        assert_eq!(EXPORTED_HEADERS[3].include_path, "intern/svd.h");
    }

    #[test]
    fn entry_point_index() {
        assert_eq!(entry_point_count(), 14);
        assert!(is_entry_point("EIG_invert_m4_m4"));
        assert!(is_entry_point("EIG_linear_solver_solve"));
        assert!(!is_entry_point("EIG_linear_solver_free"));
        assert_eq!(
            header_for("EIG_svd_square_matrix").map(|h| h.area),
            Some("square-matrix SVD")
        );
        assert!(header_for("nope").is_none());
    }
}
