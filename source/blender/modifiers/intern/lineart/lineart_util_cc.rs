// Line-art arena allocation, pointer lists and projection matrices.
// The C++ bump-pointer pool becomes a safe byte arena: allocations return
// `(pool, offset)` handles instead of raw pointers, preserving the
// "allocate many, free all at once, never free individually" contract.

use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/lineart/lineart_util.cc";
pub const ORIGINAL_LINES: u32 = 233;
pub const STATUS: &str = "written";

/// Minimum pool chunk, verified against MOD_lineart.hh.
pub const LRT_MEMORY_POOL_1MB: usize = 1 << 20;
/// Bytes of bookkeeping charged at the head of every pool chunk,
/// mirroring the node header stored before user memory.
pub const POOL_HEADER_BYTES: usize = 32;

/// Handle to arena memory: chunk index plus byte offset inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PoolPtr {
    pub pool: usize,
    pub offset: usize,
    pub size: usize,
}

#[derive(Clone, Debug)]
pub struct LineartStaticMemPoolNode {
    pub size: usize,
    pub used_byte: usize,
    storage: Vec<u8>,
}

#[derive(Debug, Default)]
pub struct LineartStaticMemPool {
    /// Newest chunk first, as in the original head-inserted list.
    pub pools: Vec<LineartStaticMemPoolNode>,
    lock_mem: Mutex<()>,
}

impl LineartStaticMemPool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pool_count(&self) -> usize {
        self.pools.len()
    }

    pub fn total_reserved(&self) -> usize {
        self.pools.iter().map(|p| p.size).sum()
    }

    pub fn read(&self, ptr: PoolPtr) -> Option<&[u8]> {
        let node = self.pools.get(ptr.pool)?;
        node.storage.get(ptr.offset..ptr.offset + ptr.size)
    }

    pub fn write(&mut self, ptr: PoolPtr, bytes: &[u8]) -> bool {
        if bytes.len() > ptr.size {
            return false;
        }
        match self.pools.get_mut(ptr.pool) {
            Some(node) => {
                node.storage[ptr.offset..ptr.offset + bytes.len()].copy_from_slice(bytes);
                true
            }
            None => false,
        }
    }
}

/// Allocate a fresh chunk of at least 1 MiB and push it to the head.
/// Pools-only core so the thread variant can hold `lock_mem` while
/// mutating `pools` (disjoint fields of the same struct).
fn mem_new_static_pool_pools(pools: &mut Vec<LineartStaticMemPoolNode>, size: usize) -> usize {
    let set_size = size.max(LRT_MEMORY_POOL_1MB);
    let total_size = set_size + POOL_HEADER_BYTES;
    pools.insert(
        0,
        LineartStaticMemPoolNode {
            size: total_size,
            used_byte: POOL_HEADER_BYTES,
            storage: vec![0u8; total_size],
        },
    );
    0
}

pub fn lineart_mem_new_static_pool(smp: &mut LineartStaticMemPool, size: usize) -> usize {
    mem_new_static_pool_pools(&mut smp.pools, size)
}

/// Bump-allocate `size` zeroed bytes from the newest chunk.
fn mem_acquire_pools(pools: &mut Vec<LineartStaticMemPoolNode>, size: usize) -> PoolPtr {
    let need_new = match pools.first() {
        None => true,
        Some(node) => node.used_byte + size > node.size,
    };
    if need_new {
        mem_new_static_pool_pools(pools, size);
    }
    let node = &mut pools[0];
    let offset = node.used_byte;
    node.used_byte += size;
    PoolPtr { pool: 0, offset, size }
}

pub fn lineart_mem_acquire(smp: &mut LineartStaticMemPool, size: usize) -> PoolPtr {
    mem_acquire_pools(&mut smp.pools, size)
}

/// Thread-safe variant; the spin lock becomes a mutex around the bump.
pub fn lineart_mem_acquire_thread(smp: &mut LineartStaticMemPool, size: usize) -> PoolPtr {
    let _guard = smp.lock_mem.lock().unwrap_or_else(|e| e.into_inner());
    mem_acquire_pools(&mut smp.pools, size)
}

/// Free every chunk at once.
pub fn lineart_mem_destroy(smp: &mut LineartStaticMemPool) {
    smp.pools.clear();
}

/// Intrusive-list node stand-in holding one opaque payload id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkData<T> {
    pub data: T,
    pub pool_ptr: PoolPtr,
}

/// Append `data` to the tail of `list`, allocating its node from the pool.
/// Returns `None` when the list itself is absent (null in the original).
pub fn lineart_list_append_pointer_pool<T>(
    list: Option<&mut Vec<LinkData<T>>>,
    smp: &mut LineartStaticMemPool,
    data: T,
) -> Option<PoolPtr> {
    lineart_list_append_pointer_pool_sized(list, smp, data, std::mem::size_of::<usize>() * 3)
}

pub fn lineart_list_append_pointer_pool_sized<T>(
    list: Option<&mut Vec<LinkData<T>>>,
    smp: &mut LineartStaticMemPool,
    data: T,
    size: usize,
) -> Option<PoolPtr> {
    let list = list?;
    let ptr = lineart_mem_acquire(smp, size.max(1));
    list.push(LinkData { data, pool_ptr: ptr });
    Some(ptr)
}

pub fn lineart_list_append_pointer_pool_thread<T>(
    list: Option<&mut Vec<LinkData<T>>>,
    smp: &mut LineartStaticMemPool,
    data: T,
) -> Option<PoolPtr> {
    lineart_list_append_pointer_pool_sized_thread(
        list,
        smp,
        data,
        std::mem::size_of::<usize>() * 3,
    )
}

pub fn lineart_list_append_pointer_pool_sized_thread<T>(
    list: Option<&mut Vec<LinkData<T>>>,
    smp: &mut LineartStaticMemPool,
    data: T,
    size: usize,
) -> Option<PoolPtr> {
    let list = list?;
    let ptr = lineart_mem_acquire_thread(smp, size.max(1));
    list.push(LinkData { data, pool_ptr: ptr });
    Some(ptr)
}

/// Unlink the node at `index` without freeing pool memory.
pub fn lineart_list_remove_pointer_item_no_free<T>(list: &mut Vec<LinkData<T>>, index: usize) {
    if index < list.len() {
        list.remove(index);
    }
}

/// Singly-linked node used by `lineart_prepend_pool`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkNode<T> {
    pub link: T,
    pub pool_ptr: PoolPtr,
}

/// Prepend `link` to a singly-linked list, node allocated from the pool.
pub fn lineart_prepend_pool<T>(
    first: &mut Vec<LinkNode<T>>,
    smp: &mut LineartStaticMemPool,
    link: T,
) {
    let ptr = lineart_mem_acquire_thread(smp, std::mem::size_of::<usize>() * 2);
    first.insert(0, LinkNode { link, pool_ptr: ptr });
}

fn unit_m4_db() -> [[f64; 4]; 4] {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

/// Perspective projection, column-major `m[col][row]` as in Blender.
/// The narrower dimension is driven by `fov_rad`, the other by aspect.
pub fn lineart_matrix_perspective_44d(
    fov_rad: f64,
    aspect: f64,
    z_min: f64,
    z_max: f64,
) -> [[f64; 4]; 4] {
    let (x_min, x_max, y_min, y_max);
    if aspect < 1.0 {
        y_max = z_min * (fov_rad * 0.5).tan();
        y_min = -y_max;
        x_min = y_min * aspect;
        x_max = -x_min;
    } else {
        x_max = z_min * (fov_rad * 0.5).tan();
        x_min = -x_max;
        y_min = x_min / aspect;
        y_max = -y_min;
    }
    let mut m = unit_m4_db();
    m[0][0] = (2.0 * z_min) / (x_max - x_min);
    m[1][1] = (2.0 * z_min) / (y_max - y_min);
    m[2][0] = (x_max + x_min) / (x_max - x_min);
    m[2][1] = (y_max + y_min) / (y_max - y_min);
    m[2][2] = -((z_max + z_min) / (z_max - z_min));
    m[2][3] = -1.0;
    m[3][2] = -((2.0 * (z_max * z_min)) / (z_max - z_min));
    m[3][3] = 0.0;
    m
}

/// Orthographic projection, column-major.
pub fn lineart_matrix_ortho_44d(
    x_min: f64,
    x_max: f64,
    y_min: f64,
    y_max: f64,
    z_min: f64,
    z_max: f64,
) -> [[f64; 4]; 4] {
    let mut m = unit_m4_db();
    m[0][0] = 2.0 / (x_max - x_min);
    m[1][1] = 2.0 / (y_max - y_min);
    m[2][2] = -2.0 / (z_max - z_min);
    m[3][0] = -((x_max + x_min) / (x_max - x_min));
    m[3][1] = -((y_max + y_min) / (y_max - y_min));
    m[3][2] = -((z_max + z_min) / (z_max - z_min));
    m[3][3] = 1.0;
    m
}

/// Summary returned instead of the original's printf report.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderBufferMemory {
    pub pool_nodes: usize,
    pub pool_bytes: usize,
    pub edge_blocks: usize,
    pub edge_bytes: usize,
    pub triangle_blocks: usize,
    pub triangle_bytes: usize,
}

impl RenderBufferMemory {
    pub fn total(&self) -> usize {
        self.pool_bytes + self.edge_bytes + self.triangle_bytes
    }
    pub fn format_report(&self) -> String {
        format!(
            "LANPR Memory allocated {} Standalone nodes, total {} Bytes.\n             allocated {} edge blocks, total {} Bytes.\n             allocated {} triangle blocks, total {} Bytes.\n",
            self.pool_nodes,
            self.pool_bytes,
            self.edge_blocks,
            self.edge_bytes,
            self.triangle_blocks,
            self.triangle_bytes
        )
    }
}

/// `edge_block_counts` / `triangle_block_counts` are element counts per
/// buffer block; sizes are the caller's element sizes.
pub fn lineart_count_and_print_render_buffer_memory(
    render_data_pool: &LineartStaticMemPool,
    edge_block_counts: &[usize],
    edge_size: usize,
    triangle_block_counts: &[usize],
    sizeof_triangle: usize,
) -> RenderBufferMemory {
    RenderBufferMemory {
        pool_nodes: render_data_pool.pool_count(),
        pool_bytes: LRT_MEMORY_POOL_1MB * render_data_pool.pool_count(),
        edge_blocks: edge_block_counts.len(),
        edge_bytes: edge_block_counts.iter().sum::<usize>() * edge_size,
        triangle_blocks: triangle_block_counts.len(),
        triangle_bytes: triangle_block_counts.iter().sum::<usize>() * sizeof_triangle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_bump_and_grow() {
        let mut smp = LineartStaticMemPool::new();
        let a = lineart_mem_acquire(&mut smp, 16);
        let b = lineart_mem_acquire(&mut smp, 16);
        assert_eq!(b.offset, a.offset + 16);
        assert_eq!(smp.pool_count(), 1);
        let big = lineart_mem_acquire(&mut smp, LRT_MEMORY_POOL_1MB + 8);
        assert_eq!(smp.pool_count(), 2);
        assert!(smp.write(big, &[7, 8, 9]));
        assert_eq!(smp.read(PoolPtr { size: 3, ..big }), Some(&[7, 8, 9][..]));
        lineart_mem_destroy(&mut smp);
        assert_eq!(smp.pool_count(), 0);
    }

    #[test]
    fn list_append_and_remove() {
        let mut smp = LineartStaticMemPool::new();
        let mut list: Vec<LinkData<i32>> = Vec::new();
        assert!(lineart_list_append_pointer_pool(None::<&mut Vec<LinkData<i32>>>, &mut smp, 1).is_none());
        lineart_list_append_pointer_pool(Some(&mut list), &mut smp, 10);
        lineart_list_append_pointer_pool_thread(Some(&mut list), &mut smp, 20);
        lineart_prepend_pool(&mut Vec::new(), &mut smp, 0);
        assert_eq!(list.iter().map(|n| n.data).collect::<Vec<_>>(), vec![10, 20]);
        lineart_list_remove_pointer_item_no_free(&mut list, 0);
        assert_eq!(list[0].data, 20);
    }

    #[test]
    fn ortho_maps_corners() {
        let m = lineart_matrix_ortho_44d(-1.0, 1.0, -1.0, 1.0, 0.1, 10.0);
        assert!((m[0][0] - 1.0).abs() < 1e-12);
        assert!((m[3][3] - 1.0).abs() < 1e-12);
        assert!(m[2][2] < 0.0);
    }

    #[test]
    fn perspective_w_row() {
        let m = lineart_matrix_perspective_44d(1.0, 16.0 / 9.0, 0.1, 100.0);
        assert_eq!(m[2][3], -1.0);
        assert_eq!(m[3][3], 0.0);
        assert!(m[0][0] > 0.0 && m[1][1] > m[0][0]);
    }

    #[test]
    fn memory_report() {
        let mut smp = LineartStaticMemPool::new();
        lineart_mem_acquire(&mut smp, 4);
        let r = lineart_count_and_print_render_buffer_memory(&smp, &[3, 5], 64, &[2], 128);
        assert_eq!(r.pool_bytes, LRT_MEMORY_POOL_1MB);
        assert_eq!(r.edge_bytes, 512);
        assert_eq!(r.triangle_bytes, 256);
    }
}
