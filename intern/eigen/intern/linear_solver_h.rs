//! Rust counterpart of upstream Blender file
//! `intern/eigen/intern/linear_solver.h`.
//!
//! Sparse linear solver C API: solves `Ax = b`, or `AtAx = Atb` for
//! the least-squares variant. Variables may be locked (held at a
//! fixed value) before matrix construction; repeated solves are
//! supported by changing `b` between solves. The original exposes an
//! opaque `LinearSolver*`; here the handle is a stand-in struct and
//! the entry points are declared as a signature table plus the
//! contract constants. The stateful implementation lives in the
//! counterpart of `linear_solver.cc`. Self-contained (not
//! module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/eigen/intern/linear_solver.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 51;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Maximum number of right-hand sides: variable values are stored in
/// a fixed `double value[4]` in the implementation, and the
/// constructor asserts `num_rhs <= 4`.
pub const MAX_RIGHT_HAND_SIDES: usize = 4;

/// Which system the solver was created for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SolverKind {
    /// `EIG_linear_solver_new`: solve `Ax = b` (square system).
    Linear,
    /// `EIG_linear_least_squares_solver_new`: solve `AtAx = Atb`.
    LeastSquares,
}

impl SolverKind {
    /// Constructor entry point for this kind.
    pub fn constructor_name(&self) -> &'static str {
        match self {
            SolverKind::Linear => "EIG_linear_solver_new",
            SolverKind::LeastSquares => "EIG_linear_least_squares_solver_new",
        }
    }

    /// Whether the row count may differ from the variable count.
    /// The implementation asserts `least_squares || m == n`.
    pub fn allows_rectangular(&self) -> bool {
        matches!(self, SolverKind::LeastSquares)
    }
}

/// Creation parameters shared by both constructors. A `num_rows` of
/// 0 means "as many rows as there are unlocked variables".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolverParams {
    pub kind: SolverKind,
    pub num_rows: usize,
    pub num_columns: usize,
    pub num_right_hand_sides: usize,
}

impl SolverParams {
    /// Contract checks mirroring the constructor asserts:
    /// at least one variable, at most [`MAX_RIGHT_HAND_SIDES`]
    /// right-hand sides.
    pub fn is_valid(&self) -> bool {
        self.num_columns > 0 && self.num_right_hand_sides <= MAX_RIGHT_HAND_SIDES
    }
}

/// One declared entry point of the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryPoint {
    pub name: &'static str,
    /// Area of the API: lifecycle, variables, matrix, solve, debug.
    pub area: &'static str,
}

/// All entry points declared by the header, in declaration order.
pub const ENTRY_POINTS: &[EntryPoint] = &[
    EntryPoint { name: "EIG_linear_solver_new", area: "lifecycle" },
    EntryPoint { name: "EIG_linear_least_squares_solver_new", area: "lifecycle" },
    EntryPoint { name: "EIG_linear_solver_delete", area: "lifecycle" },
    EntryPoint { name: "EIG_linear_solver_variable_set", area: "variables" },
    EntryPoint { name: "EIG_linear_solver_variable_get", area: "variables" },
    EntryPoint { name: "EIG_linear_solver_variable_lock", area: "variables" },
    EntryPoint { name: "EIG_linear_solver_variable_unlock", area: "variables" },
    EntryPoint { name: "EIG_linear_solver_matrix_add", area: "matrix" },
    EntryPoint { name: "EIG_linear_solver_right_hand_side_add", area: "matrix" },
    EntryPoint { name: "EIG_linear_solver_solve", area: "solve" },
    EntryPoint { name: "EIG_linear_solver_print_matrix", area: "debug" },
];

/// Entry points in one area of the API.
pub fn entry_points_in_area(area: &str) -> Vec<&'static str> {
    ENTRY_POINTS
        .iter()
        .filter(|e| e.area == area)
        .map(|e| e.name)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn params_contract() {
        let ok = SolverParams {
            kind: SolverKind::Linear,
            num_rows: 0,
            num_columns: 8,
            num_right_hand_sides: 4,
        };
        assert!(ok.is_valid());
        let too_many_rhs = SolverParams {
            num_right_hand_sides: 5,
            ..ok
        };
        assert!(!too_many_rhs.is_valid());
        let no_vars = SolverParams {
            num_columns: 0,
            ..ok
        };
        assert!(!no_vars.is_valid());
    }

    #[test]
    fn kind_properties() {
        assert_eq!(
            SolverKind::LeastSquares.constructor_name(),
            "EIG_linear_least_squares_solver_new"
        );
        assert!(SolverKind::LeastSquares.allows_rectangular());
        assert!(!SolverKind::Linear.allows_rectangular());
    }

    #[test]
    fn entry_point_table() {
        assert_eq!(ENTRY_POINTS.len(), 11);
        assert_eq!(entry_points_in_area("variables").len(), 4);
        assert_eq!(
            entry_points_in_area("solve"),
            vec!["EIG_linear_solver_solve"]
        );
    }
}
