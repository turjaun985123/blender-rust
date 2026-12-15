//! Rust counterpart of upstream Blender file
//! `intern/eigen/intern/linear_solver.cc`.
//!
//! Sparse linear solver: `Ax = b`, or `AtAx = Atb` in least-squares
//! mode, with lockable variables and up to four right-hand sides.
//! The original assembles an Eigen sparse matrix from triplets and
//! factorizes it with `Eigen::SparseLU`; those external calls are
//! recorded as [`SolverAction`]s and the factorization/solve is
//! computed here with dense Gaussian elimination over stand-in
//! matrices, preserving the state machine and locked-variable
//! semantics exactly:
//!
//! - Variables are locked/unlocked only in the variables-construct
//!   state; the first matrix/right-hand-side add freezes the layout
//!   (unlocked variables get dense indices, locked ones `~0`).
//! - Matrix entries touching a locked column are stored per-variable
//!   and folded into `b` at solve time; entries in a locked row of a
//!   non-least-squares system are dropped.
//! - After solving, `b` is cleared so repeated solves only need the
//!   new right-hand side added. Matrix adds after solving are
//!   ignored.
//!
//! Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/eigen/intern/linear_solver.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 362;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: Eigen SparseMatrix/SparseLU calls recorded as actions, dense stand-in solver used";

/// Maximum right-hand sides (`double value[4]` in the original).
pub const MAX_RIGHT_HAND_SIDES: usize = 4;

/// External Eigen / IO operations the original performs, recorded
/// instead of executed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolverAction {
    /// `M.setFromTriplets(...)` assembly.
    AssembleFromTriplets { triplets: usize },
    /// `MtM = M.transpose() * M` (least-squares mode).
    FormNormalEquations,
    /// `M.makeCompressed()`.
    MakeCompressed,
    /// `SparseLU::compute(M)` factorization.
    SparseLuCompute,
    /// `SparseLU::solve(...)` for one right-hand side.
    SparseLuSolve { rhs: usize },
    /// `std::cout` dump in `EIG_linear_solver_print_matrix`.
    PrintMatrix,
}

/// One stored coefficient of a locked variable (`Coeff`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coeff {
    pub index: usize,
    pub value: f64,
}

/// One variable (`Variable`): per-rhs values, lock flag, dense index
/// once layout is frozen (`usize::MAX` stands in for the original's
/// `~0` locked marker), and coefficients touching it while locked.
#[derive(Debug, Clone, PartialEq)]
pub struct Variable {
    pub value: [f64; MAX_RIGHT_HAND_SIDES],
    pub locked: bool,
    pub index: usize,
    pub a: Vec<Coeff>,
}

impl Default for Variable {
    fn default() -> Self {
        Variable {
            value: [0.0; MAX_RIGHT_HAND_SIDES],
            locked: false,
            index: 0,
            a: Vec::new(),
        }
    }
}

/// Solver construction state (`State` enum).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    VariablesConstruct,
    MatrixConstruct,
    MatrixSolved,
}

/// The solver (`LinearSolver` struct) over stand-in dense matrices.
#[derive(Debug, Clone)]
pub struct LinearSolver {
    pub state: State,
    /// Dense row count `m` / unlocked-variable count `n`, frozen at
    /// the transition to matrix construction.
    pub m: usize,
    pub n: usize,
    /// Pending `(row, col, value)` triplets.
    pub triplets: Vec<(usize, usize, f64)>,
    /// Assembled dense matrix, row-major `m x n` (stand-in for the
    /// Eigen sparse matrix `M`).
    pub matrix: Vec<Vec<f64>>,
    /// Normal-equations matrix `MtM` in least-squares mode.
    pub mtm: Vec<Vec<f64>>,
    /// Right-hand sides `b` and solution vectors `x`, per rhs.
    pub b: Vec<Vec<f64>>,
    pub x: Vec<Vec<f64>>,
    /// Whether the factorization succeeded (stand-in for holding the
    /// `SparseLU` object).
    pub factorized: bool,
    /// LU factors of the system matrix with row permutation.
    lu: Vec<Vec<f64>>,
    perm: Vec<usize>,
    pub num_variables: usize,
    pub variable: Vec<Variable>,
    pub num_rows: usize,
    pub num_rhs: usize,
    pub least_squares: bool,
    /// Recorded external actions, in order.
    pub actions: Vec<SolverAction>,
}

impl LinearSolver {
    /// Constructor shared by both `*_new` entry points. Mirrors the
    /// original asserts as a validity check: `num_variables > 0`,
    /// `num_rhs <= 4`.
    pub fn new(
        num_rows: usize,
        num_variables: usize,
        num_rhs: usize,
        least_squares: bool,
    ) -> Option<Self> {
        if num_variables == 0 || num_rhs > MAX_RIGHT_HAND_SIDES {
            return None;
        }
        Some(LinearSolver {
            state: State::VariablesConstruct,
            m: 0,
            n: 0,
            triplets: Vec::new(),
            matrix: Vec::new(),
            mtm: Vec::new(),
            b: Vec::new(),
            x: Vec::new(),
            factorized: false,
            lu: Vec::new(),
            perm: Vec::new(),
            num_variables,
            variable: vec![Variable::default(); num_variables],
            num_rows,
            num_rhs,
            least_squares,
            actions: Vec::new(),
        })
    }

    /// `EIG_linear_solver_variable_set`.
    pub fn variable_set(&mut self, rhs: usize, index: usize, value: f64) {
        self.variable[index].value[rhs] = value;
    }

    /// `EIG_linear_solver_variable_get`.
    pub fn variable_get(&self, rhs: usize, index: usize) -> f64 {
        self.variable[index].value[rhs]
    }

    /// `EIG_linear_solver_variable_lock`: locking must happen before
    /// matrix construction (asserted in the original when the state
    /// actually changes).
    pub fn variable_lock(&mut self, index: usize) {
        if !self.variable[index].locked {
            debug_assert_eq!(self.state, State::VariablesConstruct);
            self.variable[index].locked = true;
        }
    }

    /// `EIG_linear_solver_variable_unlock`.
    pub fn variable_unlock(&mut self, index: usize) {
        if self.variable[index].locked {
            debug_assert_eq!(self.state, State::VariablesConstruct);
            self.variable[index].locked = false;
        }
    }

    /// Copy unlocked variable values into the solution vectors
    /// (`linear_solver_variables_to_vector`).
    fn variables_to_vector(&mut self) {
        for i in 0..self.num_variables {
            if !self.variable[i].locked {
                let index = self.variable[i].index;
                for rhs in 0..self.num_rhs {
                    self.x[rhs][index] = self.variable[i].value[rhs];
                }
            }
        }
    }

    /// Copy solution vectors back into unlocked variables
    /// (`linear_solver_vector_to_variables`).
    fn vector_to_variables(&mut self) {
        for i in 0..self.num_variables {
            if !self.variable[i].locked {
                let index = self.variable[i].index;
                for rhs in 0..self.num_rhs {
                    self.variable[i].value[rhs] = self.x[rhs][index];
                }
            }
        }
    }

    /// Freeze the variable layout and allocate `b`/`x`
    /// (`linear_solver_ensure_matrix_construct`).
    fn ensure_matrix_construct(&mut self) {
        if self.state != State::VariablesConstruct {
            return;
        }
        let mut n = 0;
        for i in 0..self.num_variables {
            if self.variable[i].locked {
                self.variable[i].index = usize::MAX; // original: ~0
            } else {
                self.variable[i].index = n;
                n += 1;
            }
        }
        let m = if self.num_rows == 0 { n } else { self.num_rows };
        self.m = m;
        self.n = n;
        debug_assert!(self.least_squares || m == n);
        self.triplets.clear();
        self.triplets.reserve(m.max(n) * 3);
        self.b = vec![vec![0.0; m]; self.num_rhs];
        self.x = vec![vec![0.0; n]; self.num_rhs];
        self.variables_to_vector();
        self.state = State::MatrixConstruct;
    }

    /// `EIG_linear_solver_matrix_add`. Adds after solving are
    /// ignored, as in the original.
    pub fn matrix_add(&mut self, row: usize, col: usize, value: f64) {
        if self.state == State::MatrixSolved {
            return;
        }
        self.ensure_matrix_construct();
        if !self.least_squares && self.variable[row].locked {
            // Locked row of a square system: entry dropped.
        } else if self.variable[col].locked {
            let row = if self.least_squares {
                row
            } else {
                self.variable[row].index
            };
            self.variable[col].a.push(Coeff { index: row, value });
        } else {
            let row = if self.least_squares {
                row
            } else {
                self.variable[row].index
            };
            let col = self.variable[col].index;
            self.triplets.push((row, col, value));
        }
    }

    /// `EIG_linear_solver_right_hand_side_add`.
    pub fn right_hand_side_add(&mut self, rhs: usize, index: usize, value: f64) {
        self.ensure_matrix_construct();
        if self.least_squares {
            self.b[rhs][index] += value;
        } else if !self.variable[index].locked {
            let index = self.variable[index].index;
            self.b[rhs][index] += value;
        }
    }

    /// Assemble the dense matrix from triplets (duplicate entries
    /// sum, matching `setFromTriplets`).
    fn assemble(&mut self) {
        self.actions.push(SolverAction::AssembleFromTriplets {
            triplets: self.triplets.len(),
        });
        self.matrix = vec![vec![0.0; self.n]; self.m];
        for &(row, col, value) in &self.triplets {
            self.matrix[row][col] += value;
        }
        self.triplets.clear();
        if self.least_squares {
            self.actions.push(SolverAction::FormNormalEquations);
            self.mtm = vec![vec![0.0; self.n]; self.n];
            for i in 0..self.n {
                for j in 0..self.n {
                    self.mtm[i][j] = (0..self.m)
                        .map(|k| self.matrix[k][i] * self.matrix[k][j])
                        .sum();
                }
            }
        }
        self.actions.push(SolverAction::MakeCompressed);
    }

    /// Dense LU factorization with partial pivoting (stand-in for
    /// `SparseLU::compute`); returns success like the `info()` check.
    fn factorize(&mut self) -> bool {
        self.actions.push(SolverAction::SparseLuCompute);
        let system = if self.least_squares {
            self.mtm.clone()
        } else {
            self.matrix.clone()
        };
        let n = self.n;
        self.lu = system;
        self.perm = (0..n).collect();
        for col in 0..n {
            let mut pivot = col;
            for row in (col + 1)..n {
                if self.lu[row][col].abs() > self.lu[pivot][col].abs() {
                    pivot = row;
                }
            }
            if self.lu[pivot][col].abs() < 1e-12 {
                self.factorized = false;
                return false;
            }
            self.lu.swap(col, pivot);
            self.perm.swap(col, pivot);
            for row in (col + 1)..n {
                let factor = self.lu[row][col] / self.lu[col][col];
                self.lu[row][col] = factor;
                for j in (col + 1)..n {
                    self.lu[row][j] -= factor * self.lu[col][j];
                }
            }
        }
        self.factorized = true;
        true
    }

    /// Solve with the stored LU factors (stand-in for
    /// `SparseLU::solve`).
    fn lu_solve(&self, rhs: &[f64]) -> Vec<f64> {
        let n = self.n;
        let mut y: Vec<f64> = self.perm.iter().map(|&p| rhs[p]).collect();
        for i in 0..n {
            for j in 0..i {
                y[i] -= self.lu[i][j] * y[j];
            }
        }
        let mut x = y;
        for i in (0..n).rev() {
            for j in (i + 1)..n {
                x[i] -= self.lu[i][j] * x[j];
            }
            x[i] /= self.lu[i][i];
        }
        x
    }

    /// `EIG_linear_solver_solve`. Repeated solves are supported by
    /// changing `b` between solves; `b` is cleared afterwards.
    pub fn solve(&mut self) -> bool {
        if self.m == 0 || self.n == 0 {
            return true; // nothing to solve, perhaps all locked
        }
        debug_assert_ne!(self.state, State::VariablesConstruct);
        let mut result = true;
        if self.state == State::MatrixConstruct {
            self.assemble();
            result = self.factorize();
            self.state = State::MatrixSolved;
        }
        if result {
            for rhs in 0..self.num_rhs {
                // Fold locked-variable contributions into b.
                for i in 0..self.num_variables {
                    if self.variable[i].locked {
                        let coeffs = self.variable[i].a.clone();
                        let locked_value = self.variable[i].value[rhs];
                        for coeff in coeffs {
                            self.b[rhs][coeff.index] -= coeff.value * locked_value;
                        }
                    }
                }
                self.actions.push(SolverAction::SparseLuSolve { rhs });
                let b = self.b[rhs].clone();
                let effective = if self.least_squares {
                    // Mtb = M.transpose() * b
                    (0..self.n)
                        .map(|i| (0..self.m).map(|k| self.matrix[k][i] * b[k]).sum())
                        .collect::<Vec<f64>>()
                } else {
                    b
                };
                self.x[rhs] = self.lu_solve(&effective);
                if !self.factorized {
                    result = false;
                }
            }
            if result {
                self.vector_to_variables();
            }
        }
        // Clear for next solve.
        for rhs in 0..self.num_rhs {
            self.b[rhs] = vec![0.0; self.m];
        }
        result
    }

    /// `EIG_linear_solver_print_matrix`: renders the same dump the
    /// original streams to `std::cout` (`A:`, `b <rhs>:`, and `AtA:`
    /// when present), returned as text and recorded as an action.
    pub fn print_matrix(&mut self) -> String {
        self.actions.push(SolverAction::PrintMatrix);
        let mut out = String::from("A:");
        for row in &self.matrix {
            out.push('\n');
            out.push_str(
                &row.iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        for rhs in 0..self.num_rhs {
            out.push_str(&format!(
                "\nb {}:{}",
                rhs,
                self.b[rhs]
                    .iter()
                    .map(|v| format!(" {}", v))
                    .collect::<String>()
            ));
        }
        if !self.mtm.is_empty() && !self.mtm[0].is_empty() {
            out.push_str("\nAtA:");
            for row in &self.mtm {
                out.push('\n');
                out.push_str(
                    &row.iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
        }
        out
    }
}

/// `EIG_linear_solver_new`.
pub fn eig_linear_solver_new(
    num_rows: usize,
    num_columns: usize,
    num_right_hand_sides: usize,
) -> Option<LinearSolver> {
    LinearSolver::new(num_rows, num_columns, num_right_hand_sides, false)
}

/// `EIG_linear_least_squares_solver_new`.
pub fn eig_linear_least_squares_solver_new(
    num_rows: usize,
    num_columns: usize,
    num_right_hand_sides: usize,
) -> Option<LinearSolver> {
    LinearSolver::new(num_rows, num_columns, num_right_hand_sides, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_solve() {
        // 2x + y = 5, x + 3y = 6  =>  x = 1.8, y = 1.4
        let mut solver = eig_linear_solver_new(0, 2, 1).unwrap();
        solver.matrix_add(0, 0, 2.0);
        solver.matrix_add(0, 1, 1.0);
        solver.matrix_add(1, 0, 1.0);
        solver.matrix_add(1, 1, 3.0);
        solver.right_hand_side_add(0, 0, 5.0);
        solver.right_hand_side_add(0, 1, 6.0);
        assert!(solver.solve());
        assert!((solver.variable_get(0, 0) - 1.8).abs() < 1e-9);
        assert!((solver.variable_get(0, 1) - 1.4).abs() < 1e-9);
        assert_eq!(solver.state, State::MatrixSolved);
    }

    #[test]
    fn locked_variable_folds_into_rhs() {
        // x + y = 10 with y locked at 4  =>  x = 6; second solve
        // with b = 20 (b was cleared) => x = 16.
        let mut solver = eig_linear_solver_new(0, 2, 1).unwrap();
        solver.variable_set(0, 1, 4.0);
        solver.variable_lock(1);
        solver.matrix_add(0, 0, 1.0);
        solver.matrix_add(0, 1, 1.0);
        solver.right_hand_side_add(0, 0, 10.0);
        assert!(solver.solve());
        assert!((solver.variable_get(0, 0) - 6.0).abs() < 1e-9);
        assert_eq!(solver.variable_get(0, 1), 4.0);
        solver.right_hand_side_add(0, 0, 20.0);
        assert!(solver.solve());
        assert!((solver.variable_get(0, 0) - 16.0).abs() < 1e-9);
    }

    #[test]
    fn least_squares_solve() {
        // Rows: x = 1, x = 3  =>  least-squares x = 2.
        let mut solver = eig_linear_least_squares_solver_new(2, 1, 1).unwrap();
        solver.matrix_add(0, 0, 1.0);
        solver.matrix_add(1, 0, 1.0);
        solver.right_hand_side_add(0, 0, 1.0);
        solver.right_hand_side_add(0, 1, 3.0);
        assert!(solver.solve());
        assert!((solver.variable_get(0, 0) - 2.0).abs() < 1e-9);
        assert!(solver
            .actions
            .contains(&SolverAction::FormNormalEquations));
    }

    #[test]
    fn invalid_params_and_all_locked() {
        assert!(eig_linear_solver_new(0, 0, 1).is_none());
        assert!(eig_linear_solver_new(0, 2, 5).is_none());
        let mut solver = eig_linear_solver_new(0, 1, 1).unwrap();
        solver.variable_lock(0);
        solver.matrix_add(0, 0, 1.0);
        assert!(solver.solve()); // m/n collapse: nothing to solve
    }
}
