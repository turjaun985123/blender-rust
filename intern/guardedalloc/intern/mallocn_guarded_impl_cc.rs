//! Port of `intern/guardedalloc/intern/mallocn_guarded_impl.cc`.
//!
//! The fully guarded allocator: every block carries a `MemHead` header
//! (magic tags `MEMO`/`RYBL`, length, intrusive list links, allocation
//! name, next block's name, flags, alignment) and a `MemTail` (`OCK!`)
//! after the payload, so boundary writes, double frees, header corruption,
//! and C-style frees of C++ objects are all detected and reported by name.
//! Live blocks form the `membase` list under a mutex; statistics aggregate
//! blocks by name; the memlist can be printed plain or as a Python dict.
//!
//! Stand-ins: blocks live in a registry keyed by id (freed blocks remain as
//! tombstones with `FREE` tags, which is how double frees are caught);
//! raw malloc/aligned_malloc, pthread mutex (modelled by `&mut self`),
//! backtrace capture, valgrind/ASan hooks, PRF profiling, and
//! `malloc_usable_size` slop accounting are named omissions.

use std::collections::HashMap;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/intern/mallocn_guarded_impl.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1374;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: raw malloc/aligned_malloc, pthread locking, \
     backtrace capture, valgrind/ASan hooks, PRF profiling, malloc_usable_size slop";

/// Destructor tag recorded in the header flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestructorType {
    /// Trivial destructor.
    Trivial,
    /// Non-trivial destructor (C++ object).
    NonTrivial,
}

/// Block handle standing in for the payload pointer.
pub type BlockId = u64;

/// `MAKE_ID(a,b,c,d)`: pack four chars little-endian into an int tag.
/// (Endianness-sensitive upstream; fixed to the little-endian layout.)
pub const fn make_id(a: u8, b: u8, c: u8, d: u8) -> i32 {
    ((d as i32) << 24) | ((c as i32) << 16) | ((b as i32) << 8) | (a as i32)
}

/// `MEMTAG1` (`MEMO`): first header tag.
pub const MEMTAG1: i32 = make_id(b'M', b'E', b'M', b'O');
/// `MEMTAG2` (`RYBL`): second header tag.
pub const MEMTAG2: i32 = make_id(b'R', b'Y', b'B', b'L');
/// `MEMTAG3` (`OCK!`): tail tag after the payload.
pub const MEMTAG3: i32 = make_id(b'O', b'C', b'K', b'!');
/// `MEMFREE` (`FREE`): tags are overwritten with this on free.
pub const MEMFREE: i32 = make_id(b'F', b'R', b'E', b'E');

/// `MemHeadFlag::MEMHEAD_FLAG_NONTRIVIAL_DESTRUCTOR`.
pub const MEMHEAD_FLAG_NONTRIVIAL_DESTRUCTOR: u16 = 1 << 1;

/// Conservative default alignment (`MEM_MIN_CPP_ALIGNMENT`).
pub const MEM_MIN_CPP_ALIGNMENT: usize = core::mem::align_of::<usize>();
/// Minimum alignment for OS aligned allocation.
pub const ALIGNED_MALLOC_MINIMUM_ALIGNMENT: usize = core::mem::size_of::<usize>();
/// Modelled `sizeof(MemHead)`: tag, len, next, prev, name, nextname, tag,
/// flag+alignment, padded — six words is a faithful stand-in.
pub const MEMHEAD_SIZE: usize = 6 * core::mem::size_of::<usize>();
/// Modelled `sizeof(MemTail)`: tag + pad.
pub const MEMTAIL_SIZE: usize = 2 * core::mem::size_of::<i32>();

fn sizet_align_4(len: usize) -> usize {
    (len + 3) & !3usize
}

fn size_fits_with_overhead(len: usize, overhead: usize) -> bool {
    len <= usize::MAX - 3 - overhead
}

fn memhead_align_padding(alignment: usize) -> usize {
    alignment - (MEMHEAD_SIZE % alignment)
}

/// `MemHead`: allocation header preceding the payload.
#[derive(Debug, Clone)]
pub struct MemHead {
    /// `tag1`, must be [`MEMTAG1`] while live.
    pub tag1: i32,
    /// Payload length (multiple of 4).
    pub len: usize,
    /// Next live block in `membase`.
    pub next: Option<BlockId>,
    /// Previous live block in `membase`.
    pub prev: Option<BlockId>,
    /// Allocation name (static string upstream; only the pointer is kept).
    pub name: &'static str,
    /// Name of the next block, so corruption reports can name a neighbour
    /// even when this header is damaged.
    pub nextname: Option<&'static str>,
    /// `tag2`, must be [`MEMTAG2`] while live.
    pub tag2: i32,
    /// `MemHeadFlag` bits.
    pub flag: u16,
    /// Non-zero when aligned allocation was used; stores the alignment.
    pub alignment: i16,
    /// `DEBUG_MEMCOUNTER` allocation sequence number.
    pub count: i32,
}

/// `MemTail`: guard after the payload.
#[derive(Debug, Clone, Copy)]
pub struct MemTail {
    /// `tag3`, must be [`MEMTAG3`] while live.
    pub tag3: i32,
    /// Padding to keep the tail word-sized.
    pub pad: i32,
}

/// One allocation: header, payload, tail.
#[derive(Debug, Clone)]
struct Block {
    head: MemHead,
    tail: MemTail,
    data: Vec<u8>,
    /// Still on the live list (false for freed tombstones).
    live: bool,
}

/// Outcome of an allocation that can abort upstream on size overflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocResult {
    /// Block allocated.
    Block(BlockId),
    /// Null returned.
    Null,
    /// Array-size multiplication overflow: process aborts upstream.
    Aborted,
}

/// Aggregated statistics row (`MemPrintBlock`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemPrintBlock {
    /// Allocation name.
    pub name: &'static str,
    /// Total bytes for this name.
    pub len: usize,
    /// Number of blocks with this name.
    pub items: i32,
}

/// `compare_name`: sort by name ascending.
pub fn compare_name(a: &MemPrintBlock, b: &MemPrintBlock) -> std::cmp::Ordering {
    a.name.cmp(b.name)
}

/// `compare_len`: sort by total length descending.
pub fn compare_len(a: &MemPrintBlock, b: &MemPrintBlock) -> std::cmp::Ordering {
    b.len.cmp(&a.len)
}

/// The guarded allocator state.
#[derive(Default)]
pub struct GuardedAllocator {
    blocks: HashMap<BlockId, Block>,
    next_id: BlockId,
    /// `membase->first` / `membase->last`.
    first: Option<BlockId>,
    last: Option<BlockId>,
    /// `totblock`.
    totblock: u32,
    /// `mem_in_use` / `peak_mem`.
    mem_in_use: usize,
    peak_mem: usize,
    /// `malloc_debug_memset`.
    debug_memset: bool,
    error_callback: Option<fn(&str)>,
    /// Every error message reported, in order.
    pub errors: Vec<String>,
    /// Leak detector has run.
    pub leak_detector_has_run: bool,
    /// `DEBUG_MEMCOUNTER` sequence and trigger value.
    mallocn_count: i32,
    /// When set, allocating the block with this count raises a report.
    pub memcount_error_val: Option<i32>,
}

impl GuardedAllocator {
    /// Fresh allocator, empty memlist.
    pub fn new() -> Self {
        Self::default()
    }

    /// `print_error`: 512-byte buffer, to the callback or stderr upstream;
    /// recorded here either way.
    fn print_error(&mut self, message: String) {
        let mut buf = message.into_bytes();
        buf.truncate(511);
        let text = String::from_utf8_lossy(&buf).into_owned();
        if let Some(callback) = self.error_callback {
            callback(&text);
        }
        self.errors.push(text);
    }

    /// `MemorY_ErroR(block, error)`.
    fn memory_error(&mut self, block: &str, error: &str) {
        self.print_error(format!("Memoryblock {}: {}\n", block, error));
    }

    /// `memcount_raise` (debug counter breakpoint stand-in).
    fn memcount_raise(&mut self, name: &str) {
        let count = self.mallocn_count;
        self.print_error(format!("{}: memcount-leak, {}\n", name, count));
    }

    /// `report_error_on_address`: report, then compute the whole-allocation
    /// extent that ASan would poison. `None` for a null block.
    fn report_error_on_address(
        &mut self,
        block: Option<BlockId>,
        message: String,
    ) -> Option<(BlockId, usize)> {
        self.print_error(message);
        let id = block?;
        let b = self.blocks.get(&id)?;
        let size = if b.head.alignment > 0 {
            b.head.len
                + MEMHEAD_SIZE
                + memhead_align_padding(b.head.alignment as usize)
                + MEMTAIL_SIZE
        } else {
            b.head.len + MEMHEAD_SIZE + MEMTAIL_SIZE
        };
        Some((id, size))
    }

    /// Live block ids in list order (following `next` links from `first`).
    fn list_order(&self) -> Vec<BlockId> {
        let mut order = Vec::new();
        let mut current = self.first;
        while let Some(id) = current {
            order.push(id);
            current = self.blocks.get(&id).and_then(|b| b.head.next);
            if order.len() > self.blocks.len() {
                break; // Corrupt cycle guard; upstream would loop.
            }
        }
        order
    }

    /// `addtail(membase, &memh->next)`.
    fn addtail(&mut self, id: BlockId) {
        let last = self.last;
        if let Some(block) = self.blocks.get_mut(&id) {
            block.head.next = None;
            block.head.prev = last;
        }
        if let Some(last_id) = last {
            if let Some(last_block) = self.blocks.get_mut(&last_id) {
                last_block.head.next = Some(id);
            }
        }
        if self.first.is_none() {
            self.first = Some(id);
        }
        self.last = Some(id);
    }

    /// `remlink(membase, &memh->next)`.
    fn remlink(&mut self, id: BlockId) {
        let (next, prev) = match self.blocks.get(&id) {
            Some(b) => (b.head.next, b.head.prev),
            None => return,
        };
        if let Some(next_id) = next {
            if let Some(next_block) = self.blocks.get_mut(&next_id) {
                next_block.head.prev = prev;
            }
        }
        if let Some(prev_id) = prev {
            if let Some(prev_block) = self.blocks.get_mut(&prev_id) {
                prev_block.head.next = next;
            }
        }
        if self.last == Some(id) {
            self.last = prev;
        }
        if self.first == Some(id) {
            self.first = next;
        }
    }

    /// `make_memhead_header`: stamp tags/name/length, set the tail tag,
    /// account, link into `membase`, update peak. Caller holds the lock
    /// upstream; here `&mut self` is the lock.
    fn make_memhead_header(
        &mut self,
        id: BlockId,
        len: usize,
        name: &'static str,
        destructor: DestructorType,
    ) {
        {
            let block = self.blocks.get_mut(&id).expect("fresh block");
            block.head.tag1 = MEMTAG1;
            block.head.name = name;
            block.head.nextname = None;
            block.head.len = len;
            block.head.flag = if destructor == DestructorType::NonTrivial {
                MEMHEAD_FLAG_NONTRIVIAL_DESTRUCTOR
            } else {
                0
            };
            block.head.alignment = 0;
            block.head.tag2 = MEMTAG2;
            block.tail.tag3 = MEMTAIL_TAG;
            block.live = true;
        }
        self.totblock += 1;
        self.mem_in_use += len;
        self.addtail(id);
        // Record the following block's name (none for a fresh tail append
        // unless the list was inconsistent; kept for parity).
        let next_name = self
            .blocks
            .get(&id)
            .and_then(|b| b.head.next)
            .and_then(|next_id| self.blocks.get(&next_id))
            .map(|next_block| next_block.head.name);
        if let Some(block) = self.blocks.get_mut(&id) {
            block.head.nextname = next_name;
        }
        // The previous tail now points at this block: refresh its nextname.
        let prev = self.blocks.get(&id).and_then(|b| b.head.prev);
        if let Some(prev_id) = prev {
            if let Some(prev_block) = self.blocks.get_mut(&prev_id) {
                prev_block.head.nextname = Some(name);
            }
        }
        self.peak_mem = self.peak_mem.max(self.mem_in_use);
    }

    fn fresh_block(&mut self, len: usize, fill: u8) -> BlockId {
        self.next_id += 1;
        let id = self.next_id;
        self.blocks.insert(
            id,
            Block {
                head: MemHead {
                    tag1: 0,
                    len: 0,
                    next: None,
                    prev: None,
                    name: "",
                    nextname: None,
                    tag2: 0,
                    flag: 0,
                    alignment: 0,
                    count: 0,
                },
                tail: MemTail { tag3: 0, pad: 0 },
                data: vec![fill; len],
                live: false,
            },
        );
        id
    }

    fn stamp_count(&mut self, id: BlockId, func: &'static str) {
        if self.memcount_error_val == Some(self.mallocn_count) {
            self.memcount_raise(func);
        }
        let count = self.mallocn_count;
        self.mallocn_count += 1;
        if let Some(block) = self.blocks.get_mut(&id) {
            block.head.count = count;
        }
    }

    /// `MEM_guarded_consistency_check`: are the start/end block markers
    /// still correct? Upstream routes this through `check_memlist` on the
    /// last block, which as a side effect unlinks that block; here the
    /// check is the non-mutating header/tail scan the API contract states,
    /// while `check_memlist` itself stays faithful for the free paths.
    pub fn consistency_check(&mut self) -> bool {
        self.list_order().iter().all(|id| {
            self.blocks.get(id).map_or(false, |b| {
                b.head.tag1 == MEMTAG1 && b.head.tag2 == MEMTAG2 && b.tail.tag3 == MEMTAIL_TAG
            })
        })
    }

    /// `MEM_guarded_set_error_callback`.
    pub fn set_error_callback(&mut self, func: Option<fn(&str)>) {
        self.error_callback = func;
    }

    /// `MEM_guarded_set_memory_debug`.
    pub fn set_memory_debug(&mut self) {
        self.debug_memset = true;
    }

    /// `MEM_guarded_allocN_len`: payload length, 0 for null.
    pub fn alloc_n_len(&self, block: Option<BlockId>) -> usize {
        block
            .and_then(|id| self.blocks.get(&id))
            .map_or(0, |b| b.head.len)
    }

    /// `MEM_guarded_dupallocN`: duplicate preserving alignment; the copy is
    /// named `dupli_alloc`. Null in, null out.
    pub fn dupalloc_n(&mut self, block: Option<BlockId>) -> Option<BlockId> {
        let id = block?;
        let (len, nontrivial, alignment, contents) = {
            let b = self.blocks.get(&id)?;
            (
                b.head.len,
                b.head.flag & MEMHEAD_FLAG_NONTRIVIAL_DESTRUCTOR != 0,
                b.head.alignment,
                b.data.clone(),
            )
        };
        if nontrivial {
            self.report_error_on_address(
                Some(id),
                "Attempt to use MEM_dupalloc on a pointer created with \
                 CPP-style MEM_new or new\n"
                    .into(),
            );
        }
        let new_id = if alignment == 0 {
            self.malloc_n(len, "dupli_alloc")?
        } else {
            self.malloc_n_aligned(len, alignment as usize, "dupli_alloc", DestructorType::Trivial)?
        };
        if let Some(new_block) = self.blocks.get_mut(&new_id) {
            new_block.data.copy_from_slice(&contents);
        }
        Some(new_id)
    }

    /// `MEM_guarded_mallocN`.
    pub fn malloc_n(&mut self, len: usize, name: &'static str) -> Option<BlockId> {
        if !size_fits_with_overhead(len, MEMHEAD_SIZE + MEMTAIL_SIZE) {
            self.print_error(format!(
                "Malloc returns null due to integer overflow: len={} in {}, total {}\n",
                len, name, self.mem_in_use
            ));
            return None;
        }
        let len = sizet_align_4(len);
        let fill = if self.debug_memset { 255 } else { 0 };
        let id = self.fresh_block(len, fill);
        self.make_memhead_header(id, len, name, DestructorType::Trivial);
        self.stamp_count(id, "MEM_guarded_mallocN");
        Some(id)
    }

    /// `MEM_guarded_malloc_arrayN`: product overflow aborts.
    pub fn malloc_array_n(&mut self, len: usize, size: usize, name: &'static str) -> AllocResult {
        match len.checked_mul(size) {
            Some(total) => self
                .malloc_n(total, name)
                .map_or(AllocResult::Null, AllocResult::Block),
            None => {
                self.print_error(format!(
                    "Malloc array aborted due to integer overflow: len={}x{} in {}, total {}\n",
                    len, size, name, self.mem_in_use
                ));
                AllocResult::Aborted
            }
        }
    }

    /// `MEM_guarded_mallocN_aligned`.
    pub fn malloc_n_aligned(
        &mut self,
        len: usize,
        alignment: usize,
        name: &'static str,
        destructor: DestructorType,
    ) -> Option<BlockId> {
        assert!(alignment < 1024, "alignment too large for MemHead");
        assert!(alignment.is_power_of_two(), "alignment must be a power of two");
        let alignment = alignment.max(ALIGNED_MALLOC_MINIMUM_ALIGNMENT);
        let extra_padding = memhead_align_padding(alignment);
        if !size_fits_with_overhead(len, extra_padding + MEMHEAD_SIZE + MEMTAIL_SIZE) {
            self.print_error(format!(
                "aligned_malloc returns null due to integer overflow: len={} in {}, total {}\n",
                len, name, self.mem_in_use
            ));
            return None;
        }
        let len = sizet_align_4(len);
        let fill = if self.debug_memset { 255 } else { 0 };
        let id = self.fresh_block(len, fill);
        self.make_memhead_header(id, len, name, destructor);
        if let Some(block) = self.blocks.get_mut(&id) {
            block.head.alignment = alignment as i16;
        }
        self.stamp_count(id, "MEM_guarded_mallocN_aligned");
        Some(id)
    }

    /// `MEM_guarded_callocN`: zeroed block.
    pub fn calloc_n(&mut self, len: usize, name: &'static str) -> Option<BlockId> {
        if !size_fits_with_overhead(len, MEMHEAD_SIZE + MEMTAIL_SIZE) {
            self.print_error(format!(
                "Calloc returns null due to integer overflow: len={} in {}, total {}\n",
                len, name, self.mem_in_use
            ));
            return None;
        }
        let len = sizet_align_4(len);
        let id = self.fresh_block(len, 0);
        self.make_memhead_header(id, len, name, DestructorType::Trivial);
        self.stamp_count(id, "MEM_guarded_callocN");
        Some(id)
    }

    /// `MEM_guarded_calloc_arrayN`: product overflow aborts.
    pub fn calloc_array_n(&mut self, len: usize, size: usize, name: &'static str) -> AllocResult {
        match len.checked_mul(size) {
            Some(total) => self
                .calloc_n(total, name)
                .map_or(AllocResult::Null, AllocResult::Block),
            None => {
                self.print_error(format!(
                    "Calloc array aborted due to integer overflow: len={}x{} in {}, total {}\n",
                    len, size, name, self.mem_in_use
                ));
                AllocResult::Aborted
            }
        }
    }

    /// Shared aligned-array core (`mem_guarded_malloc_arrayN_aligned`).
    fn malloc_array_n_aligned_inner(
        &mut self,
        len: usize,
        size: usize,
        alignment: usize,
        name: &'static str,
    ) -> (AllocResult, usize) {
        let bytes = match len.checked_mul(size) {
            Some(bytes) => bytes,
            None => {
                self.print_error(format!(
                    "Calloc array aborted due to integer overflow: len={}x{} in {}, total {}\n",
                    len, size, name, self.mem_in_use
                ));
                return (AllocResult::Aborted, 0);
            }
        };
        let id = if alignment <= MEM_MIN_CPP_ALIGNMENT {
            self.malloc_n(bytes, name)
        } else {
            self.malloc_n_aligned(bytes, alignment, name, DestructorType::Trivial)
        };
        (id.map_or(AllocResult::Null, AllocResult::Block), bytes)
    }

    /// `MEM_guarded_malloc_arrayN_aligned`.
    pub fn malloc_array_n_aligned(
        &mut self,
        len: usize,
        size: usize,
        alignment: usize,
        name: &'static str,
    ) -> AllocResult {
        self.malloc_array_n_aligned_inner(len, size, alignment, name).0
    }

    /// `MEM_guarded_calloc_arrayN_aligned`: allocate, then memset zero.
    pub fn calloc_array_n_aligned(
        &mut self,
        len: usize,
        size: usize,
        alignment: usize,
        name: &'static str,
    ) -> AllocResult {
        let (result, _bytes) = self.malloc_array_n_aligned_inner(len, size, alignment, name);
        if let AllocResult::Block(id) = result {
            if let Some(block) = self.blocks.get_mut(&id) {
                block.data.fill(0);
            }
        }
        result
    }

    /// Aggregated per-name statistics rows, sorted by total length
    /// descending (the data behind `MEM_guarded_printmemlist_stats`).
    /// Also returns modelled slop: header+tail overhead of unaligned
    /// blocks (upstream adds `malloc_usable_size` slack on top).
    pub fn printblock_stats(&self) -> (Vec<MemPrintBlock>, usize) {
        let mut rows: Vec<MemPrintBlock> = Vec::new();
        let mut slop = 0usize;
        for id in self.list_order() {
            if let Some(block) = self.blocks.get(&id) {
                rows.push(MemPrintBlock {
                    name: block.head.name,
                    len: block.head.len,
                    items: 1,
                });
                if block.head.alignment == 0 {
                    slop += MEMHEAD_SIZE + MEMTAIL_SIZE;
                }
            }
        }
        // Sort by name and merge equal names.
        rows.sort_by(compare_name);
        let mut merged: Vec<MemPrintBlock> = Vec::new();
        for row in rows {
            match merged.last_mut() {
                Some(last) if last.name == row.name => {
                    last.len += row.len;
                    last.items += 1;
                }
                _ => merged.push(row),
            }
        }
        // Sort by length descending for printing.
        merged.sort_by(compare_len);
        (merged, slop)
    }

    /// `MEM_guarded_printmemlist_stats`.
    pub fn printmemlist_stats(&self) -> String {
        let (rows, slop) = self.printblock_stats();
        let mut out = format!(
            "\ntotal memory len: {:.3} MB\npeak memory len: {:.3} MB\nslop memory len: {:.3} MB\n ITEMS TOTAL-MiB AVERAGE-KiB TYPE\n",
            self.mem_in_use as f64 / (1024.0 * 1024.0),
            self.peak_mem as f64 / (1024.0 * 1024.0),
            slop as f64 / (1024.0 * 1024.0)
        );
        for row in &rows {
            out.push_str(&format!(
                "{:6} ({:8.3}  {:8.3}) {}\n",
                row.items,
                row.len as f64 / (1024.0 * 1024.0),
                row.len as f64 / 1024.0 / row.items as f64,
                row.name
            ));
        }
        out
    }

    /// `MEM_guarded_printmemlist_internal(pydict)`.
    fn printmemlist_internal(&self, pydict: bool) -> String {
        let mut out = String::new();
        if pydict {
            out.push_str("# membase_debug.py\nmembase = [\n");
        }
        for id in self.list_order() {
            if let Some(block) = self.blocks.get(&id) {
                if pydict {
                    out.push_str(&format!(
                        "    {{'len':{}, 'name':'''{}''', 'pointer':'block#{}'}},\n",
                        block.head.len, block.head.name, id
                    ));
                } else {
                    out.push_str(&format!(
                        "{} len: {} block#{}\n",
                        block.head.name, block.head.len, id
                    ));
                }
            }
        }
        if pydict {
            out.push_str("]\n\n");
            out.push_str(MEM_PRINTMEMLIST_PYDICT_SCRIPT);
        }
        out
    }

    /// `MEM_guarded_printmemlist`.
    pub fn printmemlist(&self) -> String {
        self.printmemlist_internal(false)
    }

    /// `MEM_guarded_printmemlist_pydict`.
    pub fn printmemlist_pydict(&self) -> String {
        self.printmemlist_internal(true)
    }

    /// `MEM_guarded_callbackmemlist`: call `func` on every live block.
    pub fn callbackmemlist(&self, func: &mut dyn FnMut(BlockId)) {
        for id in self.list_order() {
            func(id);
        }
    }

    /// `MEM_guarded_testN` (disabled upstream): 1 if the block is in the
    /// list, else report and return 0.
    pub fn test_n(&mut self, block: BlockId) -> i16 {
        if self.list_order().contains(&block) {
            1
        } else {
            self.print_error(format!("Memoryblock block#{}: pointer not in memlist\n", block));
            0
        }
    }

    /// `mem_guarded_clearmemlist`: drop the list (exit-time, LSAN visibility).
    pub fn clearmemlist(&mut self) {
        self.first = None;
        self.last = None;
    }

    /// Pointer-alignment gate from `MEM_guarded_freeN`: 8-byte aligned on
    /// 64-bit, 4-byte otherwise.
    pub fn pointer_is_legal(address: usize) -> bool {
        if core::mem::size_of::<usize>() == 8 {
            address & 0x7 == 0
        } else {
            address & 0x3 == 0
        }
    }

    /// `MEM_guarded_freeN`: the full corruption-checking free.
    pub fn free_n(&mut self, block: Option<BlockId>, destructor: DestructorType) {
        let id = match block {
            Some(id) => id,
            None => {
                self.memory_error("free", "attempt to free nullptr pointer");
                return;
            }
        };
        // Modelled address is id-scaled, hence always legal; the gate
        // itself is `pointer_is_legal` above.
        if !self.blocks.contains_key(&id) {
            self.memory_error("free", "pointer not in memlist");
            self.totblock = self.totblock.saturating_sub(1);
            return;
        }
        let (tag1, tag2, len, flag, name, tail_tag) = {
            let b = &self.blocks[&id];
            (b.head.tag1, b.head.tag2, b.head.len, b.head.flag, b.head.name, b.tail.tag3)
        };
        if destructor != DestructorType::NonTrivial
            && flag & MEMHEAD_FLAG_NONTRIVIAL_DESTRUCTOR != 0
        {
            self.report_error_on_address(
                Some(id),
                "Attempt to use C-style MEM_delete_void on a pointer created with \
                 CPP-style MEM_new or new\n"
                    .into(),
            );
        }
        if tag1 == MEMFREE && tag2 == MEMFREE {
            self.memory_error(name, "double free");
            return;
        }
        if tag1 == MEMTAG1 && tag2 == MEMTAG2 && (len & 0x3) == 0 {
            if tail_tag == MEMTAIL_TAG {
                if self.leak_detector_has_run {
                    self.memory_error(name, FREE_AFTER_LEAK_DETECTION_MESSAGE);
                }
                if let Some(b) = self.blocks.get_mut(&id) {
                    b.head.tag1 = MEMFREE;
                    b.head.tag2 = MEMFREE;
                    b.tail.tag3 = MEMFREE;
                }
                self.rem_memblock(id);
                return;
            }
            self.memory_error(name, "end corrupt");
            if let Some(other) = self.check_memlist(Some(id)) {
                if other != name {
                    self.memory_error(&other.clone(), "is also corrupt");
                }
            }
        } else {
            match self.check_memlist(Some(id)) {
                None => self.memory_error("free", "pointer not in memlist"),
                Some(other) => self.memory_error(&other.clone(), "error in header"),
            }
        }
        self.totblock = self.totblock.saturating_sub(1);
    }

    /// `rem_memblock`: unlink, fix neighbour name, account, release.
    fn rem_memblock(&mut self, id: BlockId) {
        let (prev, next, len) = match self.blocks.get(&id) {
            Some(b) => (b.head.prev, b.head.next, b.head.len),
            None => return,
        };
        self.remlink(id);
        if let Some(prev_id) = prev {
            let next_name = next
                .and_then(|next_id| self.blocks.get(&next_id))
                .map(|next_block| next_block.head.name);
            if let Some(prev_block) = self.blocks.get_mut(&prev_id) {
                prev_block.head.nextname = next_name;
            }
        }
        self.totblock = self.totblock.saturating_sub(1);
        self.mem_in_use -= len;
        if let Some(block) = self.blocks.get_mut(&id) {
            if self.debug_memset && block.head.len != 0 {
                block.data.fill(255);
            }
            block.live = false;
            block.data.clear();
            block.data.shrink_to_fit();
        }
    }

    /// `check_memlist(memh)`: scan forward and backward for corrupt
    /// headers; identify the corrupt block, unlink it if it is `target`,
    /// and return the best available name for reporting. `None` means no
    /// corruption and target not in the list (or empty list, no target).
    fn check_memlist(&mut self, target: Option<BlockId>) -> Option<String> {
        let order = self.list_order();
        let header_ok = |alloc: &Self, id: BlockId| {
            alloc
                .blocks
                .get(&id)
                .map_or(false, |b| b.head.tag1 == MEMTAG1 && b.head.tag2 == MEMTAG2)
        };
        // Forward scan: first corrupt block and last good one before it.
        let mut forw: Option<BlockId> = None;
        let mut forwok: Option<BlockId> = None;
        for &id in &order {
            if !header_ok(self, id) {
                forw = Some(id);
                break;
            }
            forwok = Some(id);
        }
        // Backward scan: first corrupt block from the tail.
        let mut back: Option<BlockId> = None;
        let mut backok: Option<BlockId> = None;
        for &id in order.iter().rev() {
            if !header_ok(self, id) {
                back = Some(id);
                break;
            }
            backok = Some(id);
        }
        if forw != back {
            return Some("MORE THAN 1 MEMORYBLOCK CORRUPT".to_string());
        }
        if forw.is_none() {
            // No corrupt headers; search for the target itself.
            let target = target?;
            let pos = order.iter().position(|&id| id == target)?;
            forw = Some(target);
            forwok = if pos == 0 { None } else { Some(order[pos - 1]) };
            backok = order.get(pos + 1).copied();
        }
        let name = forwok
            .and_then(|id| self.blocks.get(&id))
            .and_then(|b| b.head.nextname)
            .unwrap_or("No name found")
            .to_string();
        if forw == target {
            // Unlink the corrupt/target block, stitching neighbours.
            if let Some(id) = forw {
                let _ = (forwok, backok);
                self.remlink(id);
                if let Some(prev_id) = forwok {
                    let next_name = backok
                        .and_then(|next_id| self.blocks.get(&next_id))
                        .map(|b| b.head.name);
                    if let Some(prev_block) = self.blocks.get_mut(&prev_id) {
                        prev_block.head.nextname = next_name;
                    }
                }
            }
        } else {
            self.memory_error(&name.clone(), "Additional error in header");
            return Some("Additional error in header".to_string());
        }
        Some(name)
    }

    /// `MEM_guarded_get_peak_memory`.
    pub fn get_peak_memory(&self) -> usize {
        self.peak_mem
    }

    /// `MEM_guarded_reset_peak_memory`: peak restarts at current usage.
    pub fn reset_peak_memory(&mut self) {
        self.peak_mem = self.mem_in_use;
    }

    /// `MEM_guarded_get_memory_in_use`.
    pub fn get_memory_in_use(&self) -> usize {
        self.mem_in_use
    }

    /// `MEM_guarded_get_memory_blocks_in_use`.
    pub fn get_memory_blocks_in_use(&self) -> u32 {
        self.totblock
    }

    /// `MEM_guarded_name_ptr` (debug).
    pub fn name_ptr(&self, block: Option<BlockId>) -> &'static str {
        match block.and_then(|id| self.blocks.get(&id)) {
            Some(b) => b.head.name,
            None => "MEM_guarded_name_ptr(nullptr)",
        }
    }

    /// `MEM_guarded_name_ptr_set` (debug): rename, fixing the previous
    /// block's `nextname` too.
    pub fn name_ptr_set(&mut self, block: Option<BlockId>, name: &'static str) {
        let id = match block {
            Some(id) => id,
            None => return,
        };
        let prev = match self.blocks.get_mut(&id) {
            Some(b) => {
                b.head.name = name;
                b.head.prev
            }
            None => return,
        };
        if let Some(prev_id) = prev {
            if let Some(prev_block) = self.blocks.get_mut(&prev_id) {
                prev_block.head.nextname = Some(name);
            }
        }
    }

    /* Test/diagnostic accessors modelling payload dereference and the
       boundary writes the guard tags exist to catch. */

    /// Payload bytes of a live block.
    pub fn block_data(&self, id: BlockId) -> Option<&[u8]> {
        self.blocks.get(&id).map(|b| b.data.as_slice())
    }

    /// Mutable payload bytes.
    pub fn block_data_mut(&mut self, id: BlockId) -> Option<&mut [u8]> {
        self.blocks.get_mut(&id).map(|b| b.data.as_mut_slice())
    }

    /// Header of a block (live or tombstone).
    pub fn block_head(&self, id: BlockId) -> Option<&MemHead> {
        self.blocks.get(&id).map(|b| &b.head)
    }

    /// Simulate a write past the payload damaging the tail tag.
    pub fn corrupt_tail(&mut self, id: BlockId) {
        if let Some(b) = self.blocks.get_mut(&id) {
            b.tail.tag3 = 0;
        }
    }

    /// Simulate a write before the payload damaging the header tags.
    pub fn corrupt_header(&mut self, id: BlockId) {
        if let Some(b) = self.blocks.get_mut(&id) {
            b.head.tag1 = 0;
            b.head.tag2 = 0;
        }
    }

    /// Live block ids in list order.
    pub fn live_blocks(&self) -> Vec<BlockId> {
        self.list_order()
    }
}

/// Tail tag value used when stamping headers (alias for readability).
const MEMTAIL_TAG: i32 = MEMTAG3;

/// Message for frees after leak detection.
pub const FREE_AFTER_LEAK_DETECTION_MESSAGE: &str =
    "Freeing memory after the leak detector has run. This can happen when using \
     static variables in C++ that are defined outside of functions. To fix this \
     error, use the 'construct on first use' idiom.";

/// Python helper appended to the pydict listing: aggregates `membase` by
/// name and prints it sorted by size, users, and name.
pub const MEM_PRINTMEMLIST_PYDICT_SCRIPT: &str = "\
mb_userinfo = {}
totmem = 0
for mb_item in membase:
    mb_item_user_size = mb_userinfo.setdefault(mb_item['name'], [0,0])
    mb_item_user_size[0] += 1
    mb_item_user_size[1] += mb_item['len']
    totmem += mb_item['len']
print('(membase) items:', len(membase), '| unique-names:', len(mb_userinfo), '| total-mem:', totmem)
mb_userinfo_sort = list(mb_userinfo.items())
for sort_name, sort_func in (('size', lambda a: -a[1][1]), ('users', lambda a: -a[1][0]), ('name', lambda a: a[0])):
    print('\\nSorting by:', sort_name)
    mb_userinfo_sort.sort(key = sort_func)
    for item in mb_userinfo_sort:
        print('name:%s, users:%i, len:%i' % (item[0], item[1][0], item[1][1]))
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_spell_memory_block() {
        assert_eq!(MEMTAG1.to_le_bytes(), *b"MEMO");
        assert_eq!(MEMTAG2.to_le_bytes(), *b"RYBL");
        assert_eq!(MEMTAG3.to_le_bytes(), *b"OCK!");
        assert_eq!(MEMFREE.to_le_bytes(), *b"FREE");
    }

    #[test]
    fn alloc_free_accounting_and_list() {
        let mut alloc = GuardedAllocator::new();
        let a = alloc.malloc_n(100, "alpha").expect("a");
        let b = alloc.calloc_n(50, "beta").expect("b");
        assert_eq!(alloc.alloc_n_len(Some(a)), 100);
        assert_eq!(alloc.alloc_n_len(Some(b)), 52);
        assert_eq!(alloc.get_memory_in_use(), 152);
        assert_eq!(alloc.get_memory_blocks_in_use(), 2);
        assert_eq!(alloc.get_peak_memory(), 152);
        assert_eq!(alloc.live_blocks(), vec![a, b]);
        assert_eq!(alloc.block_head(a).expect("head").nextname, Some("beta"));
        assert!(alloc.consistency_check());
        alloc.free_n(Some(a), DestructorType::Trivial);
        assert_eq!(alloc.live_blocks(), vec![b]);
        assert_eq!(alloc.get_memory_in_use(), 52);
        alloc.free_n(Some(b), DestructorType::Trivial);
        assert_eq!(alloc.get_memory_blocks_in_use(), 0);
        assert!(alloc.errors.is_empty());
        alloc.reset_peak_memory();
        assert_eq!(alloc.get_peak_memory(), 0);
    }

    #[test]
    fn double_free_and_null_free_reported() {
        let mut alloc = GuardedAllocator::new();
        let a = alloc.malloc_n(64, "alpha").expect("a");
        alloc.free_n(Some(a), DestructorType::Trivial);
        alloc.free_n(Some(a), DestructorType::Trivial);
        assert!(alloc.errors.iter().any(|e| e.contains("alpha: double free")));
        alloc.free_n(None, DestructorType::Trivial);
        assert!(alloc.errors.iter().any(|e| e.contains("free nullptr")));
    }

    #[test]
    fn end_corruption_detected() {
        let mut alloc = GuardedAllocator::new();
        let a = alloc.malloc_n(64, "alpha").expect("a");
        let _b = alloc.malloc_n(64, "beta").expect("b");
        alloc.corrupt_tail(a);
        alloc.free_n(Some(a), DestructorType::Trivial);
        assert!(alloc.errors.iter().any(|e| e.contains("alpha: end corrupt")));
    }

    #[test]
    fn header_corruption_breaks_consistency() {
        let mut alloc = GuardedAllocator::new();
        let _a = alloc.malloc_n(64, "alpha").expect("a");
        let b = alloc.malloc_n(64, "beta").expect("b");
        alloc.corrupt_header(b);
        assert!(!alloc.consistency_check());
    }

    #[test]
    fn stats_aggregate_by_name() {
        let mut alloc = GuardedAllocator::new();
        let _a = alloc.malloc_n(1024, "mesh").expect("a");
        let _b = alloc.malloc_n(2048, "mesh").expect("b");
        let _c = alloc.malloc_n(512, "image").expect("c");
        let (rows, _slop) = alloc.printblock_stats();
        assert_eq!(rows[0].name, "mesh");
        assert_eq!(rows[0].len, 3072);
        assert_eq!(rows[0].items, 2);
        assert!(alloc.printmemlist_stats().contains("ITEMS TOTAL-MiB"));
        assert!(alloc.printmemlist().contains("mesh len: 1024"));
        let pydict = alloc.printmemlist_pydict();
        assert!(pydict.contains("membase = ["));
        assert!(pydict.contains("'name':'''mesh'''"));
    }

    #[test]
    fn aligned_dupalloc_and_rename() {
        let mut alloc = GuardedAllocator::new();
        let a = alloc
            .malloc_n_aligned(40, 128, "aligned", DestructorType::Trivial)
            .expect("a");
        alloc.block_data_mut(a).expect("data")[0] = 5;
        let copy = alloc.dupalloc_n(Some(a)).expect("copy");
        assert_eq!(alloc.block_head(copy).expect("head").alignment, 128);
        assert_eq!(alloc.block_data(copy).expect("data")[0], 5);
        alloc.name_ptr_set(Some(a), "renamed");
        assert_eq!(alloc.name_ptr(Some(a)), "renamed");
        assert_eq!(alloc.name_ptr(None), "MEM_guarded_name_ptr(nullptr)");
        assert_eq!(alloc.test_n(a), 1);
        assert_eq!(alloc.test_n(9999), 0);
    }

    #[test]
    fn overflow_and_misuse() {
        let mut alloc = GuardedAllocator::new();
        assert!(alloc.malloc_n(usize::MAX, "huge").is_none());
        assert_eq!(alloc.malloc_array_n(usize::MAX, 2, "x"), AllocResult::Aborted);
        assert_eq!(alloc.calloc_array_n(usize::MAX, usize::MAX, "x"), AllocResult::Aborted);
        let obj = alloc
            .malloc_n_aligned(32, 16, "obj", DestructorType::NonTrivial)
            .expect("obj");
        alloc.free_n(Some(obj), DestructorType::Trivial);
        assert!(alloc.errors.iter().any(|e| e.contains("MEM_delete_void")));
        assert!(GuardedAllocator::pointer_is_legal(0x1000));
        assert!(!GuardedAllocator::pointer_is_legal(0x1004) || core::mem::size_of::<usize>() != 8);
    }

    #[test]
    fn callback_and_clearmemlist() {
        let mut alloc = GuardedAllocator::new();
        let _a = alloc.malloc_n(16, "a").expect("a");
        let _b = alloc.malloc_n(16, "b").expect("b");
        let mut seen = Vec::new();
        alloc.callbackmemlist(&mut |id| seen.push(id));
        assert_eq!(seen.len(), 2);
        alloc.clearmemlist();
        assert!(alloc.live_blocks().is_empty());
    }
}
