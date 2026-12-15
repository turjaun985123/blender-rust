//! Rust port of `extern/bullet2/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorldMt.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorldMt.h";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written-partial: btIParallelForBody task bodies replaced by chunk descriptors, solver pointers replaced by solver-pool indices; pool/world configuration implemented, execution in .cpp port";

/// btConstraintSolverPoolMt::ThreadSolver entry.
#[derive(Clone, Copy, Debug)]
pub struct ThreadSolver {
    pub solver_index: usize,
    pub island_id: i32,
    pub num_bodies: i32,
}

/// btConstraintSolverPoolMt: pool of solvers, one per thread, dispatched
/// per island. solveGroup picks a free solver; reset clears all.
#[derive(Clone, Debug)]
pub struct BtConstraintSolverPoolMt {
    pub solvers: Vec<ThreadSolver>,
    pub solver_type: i32,
    next_solver: usize,
}
impl BtConstraintSolverPoolMt {
    /// init(solvers, numSolvers).
    pub fn new(num_solvers: usize, solver_type: i32) -> Self {
        Self { solvers: (0..num_solvers.max(1)).map(|i| ThreadSolver {
                   solver_index: i, island_id: -1, num_bodies: 0 }).collect(),
               solver_type, next_solver: 0 }
    }
    pub fn num_solvers(&self) -> usize { self.solvers.len() }
    pub fn solver_type(&self) -> i32 { self.solver_type }
    /// Pick the next solver round-robin for an island (upstream grabs a
    /// free ThreadSolver under lock; deterministic here).
    pub fn acquire(&mut self, island_id: i32, num_bodies: i32) -> usize {
        let idx = self.next_solver % self.solvers.len();
        self.next_solver += 1;
        self.solvers[idx].island_id = island_id;
        self.solvers[idx].num_bodies = num_bodies;
        idx
    }
    pub fn reset(&mut self) {
        for s in &mut self.solvers { s.island_id = -1; s.num_bodies = 0; }
        self.next_solver = 0;
    }
}

/// Parallel-for chunk descriptor (UpdaterCreatePredictiveContacts /
/// UpdaterIntegrateTransforms bodies).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParallelChunk { pub begin: usize, pub end: usize }

pub fn parallel_chunks(count: usize, num_threads: usize,
                       min_grain: usize) -> Vec<ParallelChunk> {
    if count == 0 { return Vec::new(); }
    let threads = num_threads.max(1);
    let grain = min_grain.max(1);
    let num_chunks = threads.min(count.div_ceil(grain)).max(1);
    let chunk_size = count.div_ceil(num_chunks);
    let mut chunks = Vec::new();
    let mut begin = 0;
    while begin < count {
        let end = (begin + chunk_size).min(count);
        chunks.push(ParallelChunk { begin, end });
        begin = end;
    }
    chunks
}

/// btDiscreteDynamicsWorldMt configuration: thread count + solver pool.
/// The world itself (bodies, islands) is the btDiscreteDynamicsWorld port.
#[derive(Clone, Debug)]
pub struct BtDiscreteDynamicsWorldMt {
    pub num_threads: usize,
    pub solver_pool: BtConstraintSolverPoolMt,
    /// Grain size for predictive-contact / integrate parallel-fors.
    pub parallel_grain_size: usize,
}
impl BtDiscreteDynamicsWorldMt {
    pub fn new(num_threads: usize) -> Self {
        let threads = num_threads.max(1);
        Self { num_threads: threads,
               solver_pool: BtConstraintSolverPoolMt::new(threads, 1),
               parallel_grain_size: 32 }
    }
    /// Chunks for createPredictiveContacts over rigid bodies.
    pub fn predictive_contact_chunks(&self, num_bodies: usize)
        -> Vec<ParallelChunk> {
        parallel_chunks(num_bodies, self.num_threads,
                        self.parallel_grain_size)
    }
    /// Chunks for integrateTransforms over rigid bodies.
    pub fn integrate_chunks(&self, num_bodies: usize) -> Vec<ParallelChunk> {
        parallel_chunks(num_bodies, self.num_threads,
                        self.parallel_grain_size)
    }
    /// Chunks for predictUnconstraintMotion.
    pub fn predict_chunks(&self, num_bodies: usize) -> Vec<ParallelChunk> {
        parallel_chunks(num_bodies, self.num_threads,
                        self.parallel_grain_size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pool_round_robin_and_reset() {
        let mut pool = BtConstraintSolverPoolMt::new(2, 1);
        assert_eq!(pool.acquire(0, 10), 0);
        assert_eq!(pool.acquire(1, 5), 1);
        assert_eq!(pool.acquire(2, 3), 0);
        pool.reset();
        assert_eq!(pool.acquire(3, 1), 0);
        assert_eq!(pool.solver_type(), 1);
    }
    #[test]
    fn world_chunks_cover_bodies() {
        let w = BtDiscreteDynamicsWorldMt::new(4);
        let chunks = w.integrate_chunks(1000);
        assert_eq!(chunks.first().unwrap().begin, 0);
        assert_eq!(chunks.last().unwrap().end, 1000);
        assert!(chunks.len() <= 4);
        assert!(w.predictive_contact_chunks(0).is_empty());
    }
}
