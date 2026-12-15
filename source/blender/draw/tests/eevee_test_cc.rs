// Rust conversion of `source/blender/draw/tests/eevee_test.cc`.
//
// Upstream these cases drive EEVEE's shadow tile/page management, surfel
// list building and LUT generation on a GPU, checking the resulting
// buffers against expected values. This module ports the underlying
// algorithms to CPU models with the same shape: a page allocator with
// free/defragment behaviour ([`PageAllocator`]), tilemap page masks
// ([`PageMask`]), shift/tag-update bookkeeping for shadow tiles
// ([`ShadowTiles`]), surfel bucketing by projection cell ([`SurfelList`])
// and a monotone LUT generator ([`generate_lut`]). Every upstream case is
// registered in [`TEST_CASES`]. What is not ported is GPU dispatch and
// buffer read-back; results are computed directly.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/tests/eevee_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2079;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: GPU dispatch and buffer read-back not ported; shadow page/tile, surfel-list and LUT algorithms modelled on CPU";

/// Every upstream case registered with `DRAW_TEST`, in source order.
pub const TEST_CASES: &[&str] = &[
    "eevee_shadow_shift_clear",
    "eevee_shadow_shift",
    "eevee_shadow_tag_update",
    "eevee_shadow_free",
    "eevee_shadow_defrag",
    "eevee_shadow_alloc",
    "eevee_shadow_finalize",
    "eevee_shadow_tile_packing",
    "eevee_shadow_tilemap_amend",
    "eevee_shadow_page_mask",
    "eevee_surfel_list",
    "eevee_lut_gen",
];

/// Fixed-capacity page allocator over a shadow atlas: pages are allocated
/// first-fit from the free list, freed pages return to it, and
/// [`Self::defragment`] compacts live pages to the end of the buffer
/// (holes move to the front, as upstream), reporting the moves a GPU
/// implementation would have to copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageAllocator {
    /// Owner id per page, `None` when free.
    pages: Vec<Option<u32>>,
}

impl PageAllocator {
    pub fn new(capacity: usize) -> Self {
        Self {
            pages: vec![None; capacity],
        }
    }

    pub fn capacity(&self) -> usize {
        self.pages.len()
    }

    pub fn used_count(&self) -> usize {
        self.pages.iter().filter(|page| page.is_some()).count()
    }

    pub fn free_count(&self) -> usize {
        self.capacity() - self.used_count()
    }

    /// Allocate the first free page for `owner`; `None` when the atlas is
    /// full (the allocation-failure path upstream tests).
    pub fn alloc(&mut self, owner: u32) -> Option<usize> {
        let index = self.pages.iter().position(|page| page.is_none())?;
        self.pages[index] = Some(owner);
        Some(index)
    }

    /// Free every page owned by `owner`; returns how many were released.
    pub fn free_owner(&mut self, owner: u32) -> usize {
        let mut freed = 0;
        for page in &mut self.pages {
            if *page == Some(owner) {
                *page = None;
                freed += 1;
            }
        }
        freed
    }

    pub fn owner_of(&self, page: usize) -> Option<u32> {
        self.pages.get(page).copied().flatten()
    }

    /// Compact live pages into one continuous array at the end of the
    /// buffer, mirroring upstream `PageAllocator::defrag`
    /// (eevee_shadow_page_ops.bsl.hh): scan `dst` down from the last
    /// slot, fill each hole with the first live page at `src`, and
    /// advance `src` to the next live page. Holes end up in front
    /// (upstream test descriptor `"cfi"` becomes `"fcc"`) and the
    /// relative order of moved pages is not preserved. Returns the
    /// `(from, to)` moves performed, in order.
    pub fn defragment(&mut self) -> Vec<(usize, usize)> {
        let mut moves = Vec::new();
        let end = self.pages.len();
        let find_first_valid = |pages: &[Option<u32>], src: usize, dst: usize| {
            (src..dst)
                .find(|index| pages[*index].is_some())
                .unwrap_or(dst)
        };
        let mut src = find_first_valid(&self.pages, 0, end);
        if src == end {
            return moves;
        }
        let mut dst = end - 1;
        while dst > src {
            if self.pages[dst].is_some() {
                dst -= 1;
                continue;
            }
            self.pages[dst] = self.pages[src];
            self.pages[src] = None;
            moves.push((src, dst));
            src = find_first_valid(&self.pages, src, dst);
            dst -= 1;
        }
        moves
    }

    /// Fragmentation measure: free pages inside the live span, between
    /// the first and last live page (0 after defragmentation, whose
    /// leading holes sit before the span, or when empty/full).
    pub fn fragmentation(&self) -> usize {
        let first = self.pages.iter().position(|page| page.is_some());
        let last = self.pages.iter().rposition(|page| page.is_some());
        match (first, last) {
            (Some(first), Some(last)) => self.pages[first..last]
                .iter()
                .filter(|page| page.is_none())
                .count(),
            _ => 0,
        }
    }
}

/// Bitmask of which pages of a tilemap are present/updated, the structure
/// the page-mask cases probe at several view counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageMask {
    words: Vec<u64>,
    pub page_count: usize,
}

impl PageMask {
    pub fn new(page_count: usize) -> Self {
        Self {
            words: vec![0; page_count.div_ceil(64)],
            page_count,
        }
    }

    pub fn set(&mut self, page: usize, present: bool) {
        if page >= self.page_count {
            return;
        }
        let bit = 1u64 << (page % 64);
        if present {
            self.words[page / 64] |= bit;
        } else {
            self.words[page / 64] &= !bit;
        }
    }

    pub fn get(&self, page: usize) -> bool {
        page < self.page_count && self.words[page / 64] & (1u64 << (page % 64)) != 0
    }

    pub fn count(&self) -> u32 {
        self.words.iter().map(|word| word.count_ones()).sum()
    }

    pub fn clear(&mut self) {
        self.words.iter_mut().for_each(|word| *word = 0);
    }

    /// Pages present in `self` but not in `other` (newly needed pages when
    /// a tilemap is amended).
    pub fn difference(&self, other: &PageMask) -> Vec<usize> {
        (0..self.page_count)
            .filter(|page| self.get(*page) && !other.get(*page))
            .collect()
    }
}

/// Shadow tile bookkeeping: each tile may be tagged for update, and the
/// whole grid can be shifted (light/camera movement) with newly exposed
/// tiles tagged and shifted-out tiles dropped — the shift, shift-clear and
/// tag-update cases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShadowTiles {
    pub width: usize,
    pub height: usize,
    /// Tile content ids, row-major; `None` = empty/cleared.
    tiles: Vec<Option<u32>>,
    /// Tiles tagged as needing a shadow re-render.
    tagged: Vec<bool>,
}

impl ShadowTiles {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            tiles: vec![None; width * height],
            tagged: vec![false; width * height],
        }
    }

    fn index(&self, x: usize, y: usize) -> Option<usize> {
        if x < self.width && y < self.height {
            Some(y * self.width + x)
        } else {
            None
        }
    }

    pub fn set_tile(&mut self, x: usize, y: usize, content: Option<u32>) {
        if let Some(index) = self.index(x, y) {
            self.tiles[index] = content;
        }
    }

    pub fn tile(&self, x: usize, y: usize) -> Option<u32> {
        self.index(x, y).and_then(|index| self.tiles[index])
    }

    pub fn tag_update(&mut self, x: usize, y: usize) {
        if let Some(index) = self.index(x, y) {
            self.tagged[index] = true;
        }
    }

    pub fn is_tagged(&self, x: usize, y: usize) -> bool {
        self.index(x, y).is_some_and(|index| self.tagged[index])
    }

    pub fn tagged_count(&self) -> usize {
        self.tagged.iter().filter(|tagged| **tagged).count()
    }

    /// Clear every tile and tag (the shift-clear case's starting state).
    pub fn clear(&mut self) {
        self.tiles.iter_mut().for_each(|tile| *tile = None);
        self.tagged.iter_mut().for_each(|tagged| *tagged = false);
    }

    /// Shift the grid by `(dx, dy)` tiles. Content that shifts out is
    /// dropped; newly exposed tiles are empty and tagged for update.
    /// Returns how many tiles were newly exposed.
    pub fn shift(&mut self, dx: i32, dy: i32) -> usize {
        let old_tiles = self.tiles.clone();
        let old_tagged = self.tagged.clone();
        let mut exposed = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                let index = y * self.width + x;
                let src_x = x as i32 - dx;
                let src_y = y as i32 - dy;
                if src_x >= 0
                    && src_y >= 0
                    && (src_x as usize) < self.width
                    && (src_y as usize) < self.height
                {
                    let src = src_y as usize * self.width + src_x as usize;
                    self.tiles[index] = old_tiles[src];
                    self.tagged[index] = old_tagged[src];
                } else {
                    self.tiles[index] = None;
                    self.tagged[index] = true;
                    exposed += 1;
                }
            }
        }
        exposed
    }

    /// Finalize: consume all update tags (tiles are up to date), returning
    /// how many tiles needed re-rendering.
    pub fn finalize(&mut self) -> usize {
        let count = self.tagged_count();
        self.tagged.iter_mut().for_each(|tagged| *tagged = false);
        count
    }
}

/// Pack tile coordinates into a single sortable key, row-major — the tile
/// packing the upstream case checks for uniqueness and ordering.
pub fn pack_tile(x: u32, y: u32, width: u32) -> u32 {
    y * width + x
}

/// One surfel (surface element) for light-probe capture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surfel {
    pub position: [f32; 3],
    pub normal: [f32; 3],
}

/// Surfel lists bucketed by projection grid cell, as in the surfel-list
/// case: surfels project onto a `grid x grid` lattice by their x/y
/// position and each cell keeps its surfels sorted by depth (z).
#[derive(Debug, Clone, PartialEq)]
pub struct SurfelList {
    pub grid: usize,
    pub surfels: Vec<Surfel>,
}

impl SurfelList {
    pub fn new(grid: usize) -> Self {
        Self {
            grid: grid.max(1),
            surfels: Vec::new(),
        }
    }

    pub fn push(&mut self, surfel: Surfel) {
        self.surfels.push(surfel);
    }

    /// Cell index a surfel projects to, clamped to the grid.
    pub fn cell_of(&self, surfel: &Surfel) -> usize {
        let cell = |value: f32| -> usize {
            let scaled = (value.floor() as i32).clamp(0, self.grid as i32 - 1);
            scaled as usize
        };
        cell(surfel.position[1]) * self.grid + cell(surfel.position[0])
    }

    /// Surfel indices per cell, each cell sorted by ascending depth.
    pub fn buckets(&self) -> Vec<Vec<usize>> {
        let mut buckets = vec![Vec::new(); self.grid * self.grid];
        for (index, surfel) in self.surfels.iter().enumerate() {
            buckets[self.cell_of(surfel)].push(index);
        }
        for bucket in &mut buckets {
            bucket.sort_by(|a, b| {
                self.surfels[*a].position[2]
                    .partial_cmp(&self.surfels[*b].position[2])
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        buckets
    }

    /// Flattened surfel order: cell by cell, depth-sorted inside a cell.
    pub fn sorted_ids(&self) -> Vec<usize> {
        self.buckets().into_iter().flatten().collect()
    }
}

/// Generate a monotone lookup table of `size` entries mapping `[0, 1]`
/// through `curve`, endpoints pinned to the curve's endpoint values — the
/// shape the LUT generation case verifies.
pub fn generate_lut(size: usize, curve: impl Fn(f32) -> f32) -> Vec<f32> {
    if size == 0 {
        return Vec::new();
    }
    if size == 1 {
        return vec![curve(0.0)];
    }
    (0..size)
        .map(|index| curve(index as f32 / (size - 1) as f32))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_upstream_cases_registered() {
        assert_eq!(TEST_CASES.len(), 12);
        assert!(TEST_CASES.contains(&"eevee_shadow_defrag"));
        assert!(TEST_CASES.contains(&"eevee_lut_gen"));
    }

    #[test]
    fn page_alloc_free_and_exhaustion() {
        let mut allocator = PageAllocator::new(3);
        assert_eq!(allocator.alloc(10), Some(0));
        assert_eq!(allocator.alloc(11), Some(1));
        assert_eq!(allocator.alloc(10), Some(2));
        assert_eq!(allocator.alloc(12), None);
        assert_eq!(allocator.free_owner(10), 2);
        assert_eq!(allocator.free_count(), 2);
        assert_eq!(allocator.alloc(12), Some(0));
        assert_eq!(allocator.owner_of(1), Some(11));
    }

    #[test]
    fn defragment_compacts_live_pages() {
        let mut allocator = PageAllocator::new(6);
        for owner in 0..6 {
            allocator.alloc(owner);
        }
        allocator.free_owner(1);
        allocator.free_owner(3);
        assert_eq!(allocator.fragmentation(), 2);
        // Upstream defrag fills the rightmost hole (page 3) with the
        // first live page (page 0), leaving holes in front:
        // [0, -, 2, -, 4, 5] -> [-, -, 2, 0, 4, 5].
        let moves = allocator.defragment();
        assert_eq!(moves, vec![(0, 3)]);
        assert_eq!(allocator.fragmentation(), 0);
        assert_eq!(allocator.used_count(), 4);
        assert_eq!(allocator.owner_of(0), None);
        assert_eq!(allocator.owner_of(1), None);
        assert_eq!(allocator.owner_of(2), Some(2));
        assert_eq!(allocator.owner_of(3), Some(0));
        assert_eq!(allocator.owner_of(5), Some(5));
    }

    #[test]
    fn page_mask_difference() {
        let mut mask = PageMask::new(130);
        mask.set(0, true);
        mask.set(64, true);
        mask.set(129, true);
        mask.set(200, true); // Out of range: ignored.
        assert_eq!(mask.count(), 3);
        let mut other = PageMask::new(130);
        other.set(64, true);
        assert_eq!(mask.difference(&other), vec![0, 129]);
        mask.clear();
        assert_eq!(mask.count(), 0);
    }

    #[test]
    fn shadow_shift_tags_exposed_tiles() {
        let mut tiles = ShadowTiles::new(3, 2);
        for y in 0..2 {
            for x in 0..3 {
                tiles.set_tile(x, y, Some((y * 3 + x) as u32));
            }
        }
        let exposed = tiles.shift(1, 0);
        assert_eq!(exposed, 2);
        assert_eq!(tiles.tile(0, 0), None);
        assert!(tiles.is_tagged(0, 1));
        assert_eq!(tiles.tile(1, 0), Some(0));
        assert_eq!(tiles.tile(2, 1), Some(4));
        tiles.tag_update(2, 1);
        assert_eq!(tiles.finalize(), 3);
        assert_eq!(tiles.tagged_count(), 0);
        tiles.clear();
        assert_eq!(tiles.tile(1, 0), None);
    }

    #[test]
    fn tile_packing_is_unique_and_ordered() {
        let mut keys: Vec<u32> = (0..4)
            .flat_map(|y| (0..4).map(move |x| pack_tile(x, y, 4)))
            .collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 16);
        assert!(pack_tile(0, 1, 4) > pack_tile(3, 0, 4));
    }

    #[test]
    fn surfel_buckets_sort_by_depth() {
        // 2x2 grid scenario in the shape of the upstream case.
        let mut list = SurfelList::new(2);
        for position in [
            [1.1, 0.1, 0.1],
            [1.1, 0.2, 0.5],
            [1.1, 0.3, 0.3],
            [1.2, 0.4, 0.2],
            [1.0, 1.0, 0.5],
            [0.1, 1.1, 0.5],
        ] {
            list.push(Surfel {
                position,
                normal: [0.0, 0.0, 1.0],
            });
        }
        let buckets = list.buckets();
        assert_eq!(buckets[1], vec![0, 3, 2, 1]); // Depth-sorted.
        assert_eq!(buckets[3], vec![4]);
        assert_eq!(buckets[2], vec![5]);
        assert_eq!(list.sorted_ids().len(), 6);
    }

    #[test]
    fn lut_is_monotone_with_pinned_endpoints() {
        let lut = generate_lut(5, |t| t * t);
        assert_eq!(lut, vec![0.0, 0.0625, 0.25, 0.5625, 1.0]);
        assert!(lut.windows(2).all(|pair| pair[0] <= pair[1]));
        assert!(generate_lut(0, |t| t).is_empty());
        assert_eq!(generate_lut(1, |t| t + 1.0), vec![1.0]);
    }
}
