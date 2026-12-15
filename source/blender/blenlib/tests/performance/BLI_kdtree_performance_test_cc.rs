//! Port of upstream Blender file `source/blender/blenlib/tests/performance/BLI_kdtree_performance_test.cc`.
//! Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
//! gtest cases ported to Rust #[test] with same inputs/assertions.
//! Subject is a self-contained minimal local implementation (marked
//! `local subject`) where the real subject is not yet wired across files.
Benchmarks ported as #[ignore] tests with the same workloads; local build is single-threaded so thread-count cells measure the same build.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/performance/BLI_kdtree_performance_test.cc";
pub const ORIGINAL_LINES: u32 = 620;
pub const STATUS: &str = "written";

// ---- local subject: k-d tree (median-split build, nearest / nearest-n /
// radius search, duplicate clustering) plus the benchmark harness.
// The upstream cases are timing benchmarks that print tables and only
// assert that accumulated sums are positive; they are ported as #[ignore]
// tests with the same point counts, distributions and workloads. ----
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearest {
    pub index: i32,
    pub distance_sq: f32,
}

enum Node {
    Leaf(Vec<i32>),
    Inner { axis: usize, split: f32, left: Box<Node>, right: Box<Node> },
}

pub struct KDTree {
    points: Vec<[f32; 3]>,
    root: Option<Node>,
    size: usize,
}

fn dist_sq(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum()
}

impl KDTree {
    pub fn new(points: Vec<[f32; 3]>) -> Self { Self::with_leaf_size(points, 32) }
    pub fn with_leaf_size(points: Vec<[f32; 3]>, leaf_size: usize) -> Self {
        let size = points.len();
        let indices: Vec<i32> = (0..size as i32).collect();
        let root = if indices.is_empty() {
            None
        } else {
            Some(Self::build(&points, indices, leaf_size.max(1)))
        };
        KDTree { points, root, size }
    }
    fn build(points: &[[f32; 3]], mut indices: Vec<i32>, leaf_size: usize) -> Node {
        if indices.len() <= leaf_size {
            return Node::Leaf(indices);
        }
        let mut axis = 0;
        let mut best_spread = f32::MIN;
        for a in 0..3 {
            let mut lo = f32::MAX;
            let mut hi = f32::MIN;
            for &i in &indices {
                lo = lo.min(points[i as usize][a]);
                hi = hi.max(points[i as usize][a]);
            }
            if hi - lo > best_spread { best_spread = hi - lo; axis = a; }
        }
        indices.sort_by(|&a, &b| {
            points[a as usize][axis].partial_cmp(&points[b as usize][axis]).unwrap()
                .then(a.cmp(&b))
        });
        let mid = indices.len() / 2;
        let split = points[indices[mid] as usize][axis];
        let right = indices.split_off(mid);
        Node::Inner {
            axis,
            split,
            left: Box::new(Self::build(points, indices, leaf_size)),
            right: Box::new(Self::build(points, right, leaf_size)),
        }
    }
    pub fn size(&self) -> usize { self.size }

    fn search_nearest(
        &self, node: &Node, query: &[f32; 3],
        filter: &dyn Fn(i32) -> bool, best: &mut Option<Nearest>,
    ) {
        match node {
            Node::Leaf(indices) => {
                for &i in indices {
                    if !filter(i) { continue; }
                    let d = dist_sq(&self.points[i as usize], query);
                    if best.map_or(true, |b| d < b.distance_sq) {
                        *best = Some(Nearest { index: i, distance_sq: d });
                    }
                }
            }
            Node::Inner { axis, split, left, right } => {
                let diff = query[*axis] - split;
                let (near, far) = if diff <= 0.0 { (left, right) } else { (right, left) };
                self.search_nearest(near, query, filter, best);
                if best.map_or(true, |b| diff * diff <= b.distance_sq) {
                    self.search_nearest(far, query, filter, best);
                }
            }
        }
    }
    pub fn find_nearest(&self, query: [f32; 3]) -> i32 {
        self.find_nearest_filtered(query, &|_| true)
    }
    pub fn find_nearest_filtered(&self, query: [f32; 3], filter: &dyn Fn(i32) -> bool) -> i32 {
        let mut best = None;
        if let Some(root) = &self.root {
            self.search_nearest(root, &query, filter, &mut best);
        }
        best.map_or(-1, |n| n.index)
    }
    fn search_nearest_n(
        &self, node: &Node, query: &[f32; 3], capacity: usize, found: &mut Vec<Nearest>,
    ) {
        match node {
            Node::Leaf(indices) => {
                for &i in indices {
                    let d = dist_sq(&self.points[i as usize], query);
                    if found.len() < capacity
                        || d < found.last().map_or(f32::MAX, |n| n.distance_sq)
                    {
                        let pos = found.partition_point(|n| n.distance_sq <= d);
                        found.insert(pos, Nearest { index: i, distance_sq: d });
                        found.truncate(capacity);
                    }
                }
            }
            Node::Inner { axis, split, left, right } => {
                let diff = query[*axis] - split;
                let (near, far) = if diff <= 0.0 { (left, right) } else { (right, left) };
                self.search_nearest_n(near, query, capacity, found);
                let bound = if found.len() < capacity {
                    f32::MAX
                } else {
                    found.last().map_or(f32::MAX, |n| n.distance_sq)
                };
                if diff * diff <= bound {
                    self.search_nearest_n(far, query, capacity, found);
                }
            }
        }
    }
    pub fn find_nearest_n(&self, query: [f32; 3], out: &mut [Nearest]) -> usize {
        let mut found = Vec::new();
        if let Some(root) = &self.root {
            self.search_nearest_n(root, &query, out.len(), &mut found);
        }
        out[..found.len()].copy_from_slice(&found);
        found.len()
    }
    fn collect_in_radius(
        &self, node: &Node, query: &[f32; 3], radius_sq: f32, out: &mut Vec<Nearest>,
    ) {
        match node {
            Node::Leaf(indices) => {
                for &i in indices {
                    let d = dist_sq(&self.points[i as usize], query);
                    if d <= radius_sq {
                        out.push(Nearest { index: i, distance_sq: d });
                    }
                }
            }
            Node::Inner { axis, split, left, right } => {
                let diff = query[*axis] - split;
                let (near, far) = if diff <= 0.0 { (left, right) } else { (right, left) };
                self.collect_in_radius(near, query, radius_sq, out);
                if diff * diff <= radius_sq {
                    self.collect_in_radius(far, query, radius_sq, out);
                }
            }
        }
    }
    pub fn foreach_in_radius(&self, query: [f32; 3], radius: f32, mut f: impl FnMut(i32, f32)) {
        let mut out = Vec::new();
        if let Some(root) = &self.root {
            self.collect_in_radius(root, &query, radius * radius, &mut out);
        }
        for n in out { f(n.index, n.distance_sq); }
    }
    pub fn find_in_radius(&self, query: [f32; 3], radius: f32) -> Vec<Nearest> {
        let mut out = Vec::new();
        if let Some(root) = &self.root {
            self.collect_in_radius(root, &query, radius * radius, &mut out);
        }
        out
    }
}

pub fn calc_duplicates(tree: &KDTree, range: f32, duplicates: &mut [i32]) -> i32 {
    let mut found = 0;
    for i in 0..tree.size as i32 {
        if duplicates[i as usize] != -1 && duplicates[i as usize] != i {
            continue;
        }
        let query = tree.points[i as usize];
        let mut claimed_any = false;
        for n in tree.find_in_radius(query, range) {
            if n.index != i && duplicates[n.index as usize] == -1 {
                duplicates[n.index as usize] = i;
                found += 1;
                claimed_any = true;
            }
        }
        if claimed_any || duplicates[i as usize] == i {
            duplicates[i as usize] = i;
        }
    }
    found
}

/// Blender's RNG (48-bit LCG).
pub struct Rng { state: u64 }
impl Rng {
    pub fn new() -> Self { Rng { state: 0x330e } }
    fn step(&mut self) -> u64 {
        self.state = (self.state.wrapping_mul(0x5deece66d).wrapping_add(0xb)) & ((1u64 << 48) - 1);
        self.state
    }
    pub fn get_float(&mut self) -> f32 { ((self.step() >> 17) as f32) / 2147483648.0 }
    pub fn get_int32(&mut self, max: i32) -> i32 {
        ((self.step() >> 17) % max as u64) as i32
    }
}

pub const POINT_COUNTS: [usize; 4] = [1000, 10000, 100000, 1000000];
pub const TINY_POINT_COUNTS: [usize; 5] = [4, 16, 64, 256, 1024];
pub const QUERY_COUNT: usize = 100000;
pub const NEAREST_N: usize = 8;
pub const NEIGHBORS_IN_RANGE: f64 = 8.0;

pub fn radius_for_neighbor_count(points_num: usize) -> f32 {
    (NEIGHBORS_IN_RANGE * 3.0 / (4.0 * std::f64::consts::PI * points_num as f64)).cbrt() as f32
}

pub fn make_random_points(points_num: usize) -> Vec<[f32; 3]> {
    let mut random = Rng::new();
    (0..points_num)
        .map(|_| [random.get_float(), random.get_float(), random.get_float()])
        .collect()
}
pub fn make_contiguous_points(points_num: usize) -> Vec<[f32; 3]> {
    let mut random = Rng::new();
    let side = ((points_num as f64).cbrt().ceil() as usize).max(1);
    let step = 1.0 / side as f32;
    (0..points_num).map(|i| {
        let x = i % side;
        let y = (i / side) % side;
        let z = i / (side * side);
        [
            x as f32 * step + random.get_float() * step,
            y as f32 * step + random.get_float() * step,
            z as f32 * step + random.get_float() * step,
        ]
    }).collect()
}
pub fn make_duplicate_points(points_num: usize) -> Vec<[f32; 3]> {
    const HOTSPOTS_NUM: usize = 16;
    let mut random = Rng::new();
    let hotspots: Vec<[f32; 3]> = (0..HOTSPOTS_NUM)
        .map(|_| [random.get_float(), random.get_float(), random.get_float()])
        .collect();
    (0..points_num).map(|i| {
        if i % 2 == 0 {
            hotspots[random.get_int32(HOTSPOTS_NUM as i32) as usize]
        } else {
            [random.get_float(), random.get_float(), random.get_float()]
        }
    }).collect()
}

pub struct Distribution {
    pub name: &'static str,
    pub make_points: fn(usize) -> Vec<[f32; 3]>,
}
pub const DISTRIBUTIONS: [Distribution; 3] = [
    Distribution { name: "random", make_points: make_random_points },
    Distribution { name: "contiguous", make_points: make_contiguous_points },
    Distribution { name: "duplicates", make_points: make_duplicate_points },
];

pub fn make_query_points(positions: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let queries_num = QUERY_COUNT.min(positions.len());
    let stride = positions.len() / queries_num;
    let mut random = Rng::new();
    (0..queries_num).map(|i| {
        let base = positions[i * stride];
        [
            base[0] + (random.get_float() - 0.5) * 0.01,
            base[1] + (random.get_float() - 0.5) * 0.01,
            base[2] + (random.get_float() - 0.5) * 0.01,
        ]
    }).collect()
}

pub fn run_iterations(points_num: usize, mut function: impl FnMut()) -> f64 {
    let iterations = (2000000 / points_num.max(1)).clamp(3, 1000);
    let mut min_time = 1e30f64;
    for _ in 0..iterations {
        let start = Instant::now();
        function();
        min_time = min_time.min(start.elapsed().as_secs_f64());
    }
    min_time
}
pub fn run_batched(points_num: usize, mut function: impl FnMut()) -> f64 {
    let batch_size = (20000 / points_num.max(1)).max(1);
    let mut min_time = 1e30f64;
    for _ in 0..20 {
        let start = Instant::now();
        for _ in 0..batch_size {
            function();
        }
        min_time = min_time.min(start.elapsed().as_secs_f64() / batch_size as f64);
    }
    min_time
}
pub fn run_queries(queries: &[[f32; 3]], mut query_fn: impl FnMut([f32; 3])) -> f64 {
    const BATCH_SIZE: usize = 256;
    const TIME_BUDGET: f64 = 0.25;
    const MIN_QUERIES: usize = 2000;
    let mut total_time = 0.0;
    let mut queries_num = 0usize;
    while total_time < TIME_BUDGET || queries_num < MIN_QUERIES {
        let start = queries_num % queries.len();
        let size = BATCH_SIZE.min(queries.len() - start);
        let time_before = Instant::now();
        for &query in &queries[start..start + size] {
            query_fn(query);
        }
        total_time += time_before.elapsed().as_secs_f64();
        queries_num += size;
    }
    total_time / queries_num as f64
}

pub fn print_time(seconds: f64) {
    if seconds < 0.000001 {
        print!(" {:8.1} ns |", seconds * 1000000000.0);
    } else if seconds < 0.001 {
        print!(" {:8.2} µs |", seconds * 1000000.0);
    } else {
        print!(" {:8.2} ms |", seconds * 1000.0);
    }
}
pub fn print_table_header(title: &str, value_description: &str, point_counts: &[usize]) {
    print!("\n#### {title}\n\n({value_description})\n\n| distribution | implementation |");
    for points_num in point_counts {
        print!(" {points_num} points |");
    }
    print!("\n|---:|---:|");
    for _ in point_counts {
        print!("---:|");
    }
    println!();
}
pub fn run_table(
    title: &str, value_description: &str, point_counts: &[usize],
    mut run_cell: impl FnMut(&[[f32; 3]], usize) -> f64,
) {
    print_table_header(title, value_description, point_counts);
    for distribution in &DISTRIBUTIONS {
        print!("| {} | New |", distribution.name);
        for &points_num in point_counts {
            let positions = (distribution.make_points)(points_num);
            print_time(run_cell(&positions, points_num));
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "performance benchmark"]
    fn build() {
        run_table("Building the tree",
                  "`kdtree_insert` and `kdtree_balance` vs. the `KDTree` constructor",
                  &POINT_COUNTS,
                  |positions, points_num| {
                      run_iterations(points_num, || {
                          let _tree = KDTree::new(positions.to_vec());
                      })
                  });
    }

    #[test]
    #[ignore = "performance benchmark"]
    fn find_nearest() {
        run_table("Find the nearest point", "time per query", &POINT_COUNTS,
                  |positions, _| {
                      let queries = make_query_points(positions);
                      let tree = KDTree::new(positions.to_vec());
                      let mut index_sum = 0i64;
                      let time = run_queries(&queries, |query| {
                          index_sum += tree.find_nearest(query) as i64;
                      });
                      assert!(index_sum > 0);
                      time
                  });
    }

    #[test]
    #[ignore = "performance benchmark"]
    fn find_nearest_skip_self() {
        run_table("Find the nearest point, skipping the search point itself",
                  "time per query, this is what the Index of Nearest node does",
                  &POINT_COUNTS,
                  |positions, _| {
                      let queries = &positions[..QUERY_COUNT.min(positions.len())];
                      let tree = KDTree::new(positions.to_vec());
                      let mut index_sum = 0i64;
                      // Queries are the points themselves; track the index by
                      // position, wrapping like run_queries does.
                      let mut call = 0usize;
                      let time = run_queries(queries, |query| {
                          let i = (call % queries.len()) as i32;
                          call += 1;
                          index_sum += tree.find_nearest_filtered(
                              query, &|other| other != i) as i64;
                      });
                      assert!(index_sum > 0);
                      time
                  });
    }

    #[test]
    #[ignore = "performance benchmark"]
    fn find_nearest_n() {
        run_table("Find the 8 nearest points", "time per query", &POINT_COUNTS,
                  |positions, _| {
                      let queries = make_query_points(positions);
                      let tree = KDTree::new(positions.to_vec());
                      let mut nearest = [Nearest { index: -1, distance_sq: 0.0 }; NEAREST_N];
                      let mut found_sum = 0i64;
                      let time = run_queries(&queries, |query| {
                          found_sum += tree.find_nearest_n(query, &mut nearest) as i64;
                      });
                      assert!(found_sum > 0);
                      time
                  });
    }

    #[test]
    #[ignore = "performance benchmark"]
    fn range_search() {
        run_table("Visit every point in a radius",
                  "time per query, radius scaled for ~8 points in range",
                  &POINT_COUNTS,
                  |positions, points_num| {
                      let queries = make_query_points(positions);
                      let radius = radius_for_neighbor_count(points_num);
                      let tree = KDTree::new(positions.to_vec());
                      let mut found_sum = 0i64;
                      let time = run_queries(&queries, |query| {
                          tree.foreach_in_radius(query, radius, |_, _| found_sum += 1);
                      });
                      assert!(found_sum > 0);
                      time
                  });
    }

    #[test]
    #[ignore = "performance benchmark"]
    fn calc_duplicates_bench() {
        run_table("Merging points by distance",
                  "time for the whole tree, radius scaled for ~8 points in range, this is what the Cluster by Distance node does",
                  &POINT_COUNTS,
                  |positions, points_num| {
                      let radius = radius_for_neighbor_count(points_num);
                      let tree = KDTree::new(positions.to_vec());
                      let mut duplicates = vec![-1; points_num];
                      run_iterations(points_num, || {
                          duplicates.fill(-1);
                          calc_duplicates(&tree, radius, &mut duplicates);
                      })
                  });
    }

    #[test]
    #[ignore = "performance benchmark"]
    fn threaded_build() {
        // The local build is single-threaded; thread counts are reported but
        // do not change the build (upstream limits threads by tree size too).
        let thread_counts = [1, 2, 4, 8, 16, 32];
        println!("\n#### Threaded build\n");
        print!("| points |");
        for threads_num in thread_counts {
            print!(" {threads_num} threads |");
        }
        println!(" speedup |");
        for &points_num in &POINT_COUNTS {
            let positions = make_random_points(points_num);
            print!("| {points_num} |");
            let mut single_thread_time = 0.0;
            let mut best_time = 1e30f64;
            for threads_num in thread_counts {
                let time = run_iterations(points_num, || {
                    let _tree = KDTree::new(positions.clone());
                });
                if threads_num == 1 {
                    single_thread_time = time;
                }
                best_time = best_time.min(time);
                print_time(time);
            }
            println!(" {:.1}x |", single_thread_time / best_time);
        }
    }

    #[test]
    #[ignore = "performance benchmark"]
    fn tiny_trees_build() {
        run_table("Building a tiny tree", "time to build and free one tree",
                  &TINY_POINT_COUNTS,
                  |positions, points_num| {
                      let mut sum = 0i64;
                      let time = run_batched(points_num, || {
                          let tree = KDTree::new(positions.to_vec());
                          sum += tree.size() as i64;
                      });
                      assert!(sum > 0);
                      time
                  });
    }

    #[test]
    #[ignore = "performance benchmark"]
    fn tiny_trees_find_nearest_other() {
        run_table("Building a tiny tree and finding the nearest other point for every point",
                  "time for the whole group, this is what the Index of Nearest node does per group",
                  &TINY_POINT_COUNTS,
                  |positions, points_num| {
                      let mut sum = 0i64;
                      let time = run_batched(points_num, || {
                          let tree = KDTree::new(positions.to_vec());
                          for i in 0..points_num {
                              sum += tree.find_nearest_filtered(
                                  positions[i], &|other| other != i as i32) as i64;
                          }
                      });
                      assert!(sum > 0);
                      time
                  });
    }

    #[test]
    #[ignore = "performance benchmark"]
    fn tiny_trees_calc_duplicates() {
        run_table("Building a tiny tree and merging its points by distance",
                  "time for the whole group, this is what the Cluster by Distance node does per group",
                  &TINY_POINT_COUNTS,
                  |positions, points_num| {
                      let radius = radius_for_neighbor_count(points_num);
                      let mut duplicates = vec![-1; points_num];
                      run_batched(points_num, || {
                          let tree = KDTree::new(positions.to_vec());
                          duplicates.fill(-1);
                          calc_duplicates(&tree, radius, &mut duplicates);
                      })
                  });
    }

    #[test]
    #[ignore = "performance benchmark"]
    fn kdtree_new_leaf_size() {
        let leaf_sizes = [4usize, 8, 10, 16, 32, 64, 128];
        for &points_num in &[10000usize, 1000000] {
            println!("\n#### KDTree leaf size\n\n({points_num} points)\n");
            println!("| distribution | leaf size | build | find nearest | 8 nearest | radius |");
            println!("|---:|---:|---:|---:|---:|---:|");
            let radius = radius_for_neighbor_count(points_num);
            for distribution in &DISTRIBUTIONS {
                let positions = (distribution.make_points)(points_num);
                let queries = make_query_points(&positions);
                for leaf_size in leaf_sizes {
                    print!("| {} | {leaf_size} |", distribution.name);
                    print_time(run_iterations(points_num, || {
                        let _tree = KDTree::with_leaf_size(positions.clone(), leaf_size);
                    }));
                    let tree = KDTree::with_leaf_size(positions.clone(), leaf_size);
                    let mut sum = 0i64;
                    print_time(run_queries(&queries, |query| {
                        sum += tree.find_nearest(query) as i64;
                    }));
                    let mut nearest = [Nearest { index: -1, distance_sq: 0.0 }; NEAREST_N];
                    print_time(run_queries(&queries, |query| {
                        sum += tree.find_nearest_n(query, &mut nearest) as i64;
                    }));
                    print_time(run_queries(&queries, |query| {
                        tree.foreach_in_radius(query, radius, |_, _| sum += 1);
                    }));
                    assert!(sum > 0);
                    println!();
                }
            }
        }
    }
}
