//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolverMt.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolverMt.h";
pub const ORIGINAL_LINES: u32 = 150;
pub const STATUS: &str = "written-partial: btTaskScheduler parallel-for bodies replaced by chunk descriptors; batching data structures and solver configuration implemented, execution in .cpp port";

/// btContactManifoldCachedInfo: per-manifold data collected before the
/// parallel contact setup so allocation is single-threaded.
#[derive(Clone, Copy, Debug)]
pub struct BtContactManifoldCachedInfo {
    pub num_touching_contacts: i32,
    pub solver_body_ids: [i32;2],
    pub contact_index: i32,
    pub rolling_friction_index: i32,
    pub contact_has_rolling_friction: [bool; 4], // MAX_NUM_CONTACT_POINTS
}
impl Default for BtContactManifoldCachedInfo {
    fn default() -> Self {
        Self { num_touching_contacts: 0, solver_body_ids: [-1,-1],
               contact_index: -1, rolling_friction_index: -1,
               contact_has_rolling_friction: [false;4] } }
}
pub const MAX_NUM_CONTACT_POINTS: usize = 4;

/// JointParams: pre-allocated joint row range for parallel conversion.
#[derive(Clone, Copy, Debug, Default)]
pub struct JointParams {
    pub solver_constraint: i32, // first row index
    pub solver_body_a: i32,
    pub solver_body_b: i32,
}

/// A batch of constraint indices that touch disjoint bodies and can be
/// resolved in parallel (btBatchedConstraints entry).
#[derive(Clone, Debug, Default)]
pub struct ConstraintBatch {
    pub indices: Vec<usize>,
}

/// Chunk descriptor for a parallel-for over [begin, end).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParallelChunk { pub begin: usize, pub end: usize }

/// Split [0,count) into at most num_threads contiguous chunks
/// (btIParallelForBody grain-size behaviour).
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

/// btSequentialImpulseConstraintSolverMt configuration/state.
#[derive(Clone, Debug)]
pub struct BtSequentialImpulseConstraintSolverMt {
    pub num_threads: usize,
    pub num_friction_directions: i32,
    pub use_batching: bool,
    pub use_obsolete_joint_constraints: bool,
    pub contact_batches: Vec<ConstraintBatch>,
    pub friction_batches: Vec<ConstraintBatch>,
    pub joint_batches: Vec<ConstraintBatch>,
    pub rand_seed: u64,
}
impl Default for BtSequentialImpulseConstraintSolverMt {
    fn default() -> Self {
        Self { num_threads: 4, num_friction_directions: 2,
               use_batching: true, use_obsolete_joint_constraints: false,
               contact_batches: Vec::new(), friction_batches: Vec::new(),
               joint_batches: Vec::new(), rand_seed: 0 } }
}
impl BtSequentialImpulseConstraintSolverMt {
    pub fn new(num_threads: usize) -> Self {
        Self { num_threads: num_threads.max(1), ..Self::default() } }
    pub fn solver_type(&self) -> i32 { 1 }
    pub fn reset(&mut self) {
        self.contact_batches.clear();
        self.friction_batches.clear();
        self.joint_batches.clear();
    }
    /// randomizeBatchedConstraintOrdering: shuffle batch order and indices
    /// within batches using the solver RNG.
    pub fn randomize_batched_ordering(&mut self, batches: &mut [ConstraintBatch]) {
        let mut rand = |n: usize, seed: &mut u64| {
            *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            if n == 0 { 0 } else { ((*seed >> 16) % n as u64) as usize }
        };
        for batch in batches.iter_mut() {
            let n = batch.indices.len();
            for i in (1..n).rev() {
                let j = rand(i + 1, &mut self.rand_seed);
                batch.indices.swap(i, j);
            }
        }
        let n = batches.len();
        for i in (1..n).rev() {
            let j = rand(i + 1, &mut self.rand_seed);
            batches.swap(i, j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chunks_cover_range() {
        let chunks = parallel_chunks(100, 4, 8);
        assert_eq!(chunks.first().unwrap().begin, 0);
        assert_eq!(chunks.last().unwrap().end, 100);
        for w in chunks.windows(2) { assert_eq!(w[0].end, w[1].begin); }
        assert!(parallel_chunks(0, 4, 8).is_empty());
        assert_eq!(parallel_chunks(3, 8, 1).len(), 3);
    }
    #[test]
    fn randomize_keeps_all_indices() {
        let mut s = BtSequentialImpulseConstraintSolverMt::new(4);
        s.rand_seed = 99;
        let mut batches = vec![
            ConstraintBatch { indices: vec![0,1,2,3] },
            ConstraintBatch { indices: vec![4,5] }];
        s.randomize_batched_ordering(&mut batches);
        let mut all: Vec<usize> = batches.iter()
            .flat_map(|b| b.indices.iter().copied()).collect();
        all.sort_unstable();
        assert_eq!(all, vec![0,1,2,3,4,5]);
    }
}
