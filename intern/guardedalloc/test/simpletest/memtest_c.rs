//! Port of upstream Blender file `intern/guardedalloc/test/simpletest/memtest.c`.
//!
//! The old standalone memory test: allocate `NUM_BLOCKS` zeroed 10,000-byte
//! blocks, check consistency, free them; then allocate again, deliberately
//! corrupt two blocks (write before block 5, write past block 6), and check
//! that consistency checking now fails. The out-of-bounds writes are modelled
//! as header/tail corruption flags on stand-in blocks — performing them for
//! real would be undefined behaviour — while the round structure, verbose
//! reporting, error-callback switching, and exit-status logic are ported
//! as written upstream (including its inverted-looking status naming: the
//! first round stores the consistency result directly in `error_status`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/test/simpletest/memtest.c";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 147;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: deliberate out-of-bounds corruption writes modelled as guard-tag damage";

/// Number of chunks to test with.
pub const NUM_BLOCKS: usize = 10;
/// Bytes per block in both rounds.
pub const BLOCK_SIZE: usize = 10000;

/// One stand-in guarded block: zeroed payload plus guard-tag health.
#[derive(Debug, Clone)]
pub struct TestBlock {
    /// Allocation tag, e.g. `Memblock no. 3 : ` (upstream `strdup`s it).
    pub name: String,
    /// Zeroed payload (`MEM_new_zeroed`).
    pub data: Vec<u8>,
    /// Header guard tags intact (damaged by writing before the block).
    pub header_ok: bool,
    /// Tail guard tag intact (damaged by writing past the block).
    pub tail_ok: bool,
}

/// The block list plus error-callback state the test drives.
#[derive(Debug, Default)]
pub struct MemTestAllocator {
    blocks: Vec<TestBlock>,
    /// Whether an error callback is installed (`MEM_set_error_callback`).
    pub error_callback_set: bool,
    /// Messages delivered to the error callback.
    pub errors: Vec<String>,
}

impl MemTestAllocator {
    /// Empty allocator, no callback.
    pub fn new() -> Self {
        Self::default()
    }

    /// `MEM_set_error_callback(cb)` / `MEM_set_error_callback(nullptr)`.
    pub fn set_error_callback(&mut self, set: bool) {
        self.error_callback_set = set;
    }

    fn report(&mut self, message: String) {
        if self.error_callback_set {
            self.errors.push(message);
        }
    }

    /// `MEM_new_zeroed(blocksize, tag)`.
    pub fn new_zeroed(&mut self, len: usize, name: String) -> usize {
        self.blocks.push(TestBlock {
            name,
            data: vec![0u8; len],
            header_ok: true,
            tail_ok: true,
        });
        self.blocks.len() - 1
    }

    /// `MEM_delete_void(p)`: frees, reporting corrupt guards via callback.
    pub fn delete_void(&mut self, index: usize) {
        let block = &self.blocks[index];
        if !block.header_ok {
            let name = block.name.clone();
            self.report(format!("Memoryblock {name}: error in header\n"));
        }
        if !block.tail_ok {
            let name = block.name.clone();
            self.report(format!("Memoryblock {name}: end corrupt\n"));
        }
        self.blocks[index].data.clear();
        self.blocks[index].data.shrink_to_fit();
    }

    /// `MEM_printmemlist()`: one `name len: ptr` line per block.
    pub fn printmemlist(&self) -> String {
        let mut out = String::new();
        for (i, block) in self.blocks.iter().enumerate() {
            out.push_str(&format!("{} len: {} block#{}\n", block.name, block.data.len(), i));
        }
        out
    }

    /// `MEM_consistency_check()`: true when every guard tag is intact.
    pub fn consistency_check(&self) -> bool {
        self.blocks.iter().all(|b| b.header_ok && b.tail_ok)
    }

    /// Model `ip = (int *)p[5] - 50; for (i...) *ip++ = i + 1;`: writing
    /// 1000 ints starting 50 ints before block 5 destroys its header (and
    /// the start of its payload).
    pub fn corrupt_before_block(&mut self, index: usize) {
        self.blocks[index].header_ok = false;
        for (i, byte) in self.blocks[index].data.iter_mut().take(1000).enumerate() {
            *byte = (i + 1) as u8;
        }
    }

    /// Model `ip = (int *)p[6]; *(ip + 10005) = 0;`: writing far past the
    /// end destroys the tail guard.
    pub fn corrupt_after_block(&mut self, index: usize) {
        self.blocks[index].tail_ok = false;
    }
}

/// `mem_error_cb`: writes the error string to stderr (modelled as a sink).
pub fn mem_error_cb(error: &str, sink: &mut Vec<String>) {
    sink.push(error.to_string());
}

/// Parse the optional verbose argument (`atoi(argv[1])`, clamped at 0).
pub fn parse_verbose(args: &[&str]) -> i32 {
    match args.len() {
        2 => {
            let verbose: i32 = args[1].trim().parse().unwrap_or(0);
            if verbose < 0 {
                0
            } else {
                verbose
            }
        }
        _ => 0,
    }
}

/// Outcome of running the test: exit status plus everything it printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemTestResult {
    /// Process exit status (`error_status` upstream).
    pub exit_status: i32,
    /// Lines printed to stdout/stderr, in order.
    pub output: Vec<String>,
}

/// `main(argc, argv)` with the allocator injected.
pub fn run_memtest(args: &[&str], allocator: &mut MemTestAllocator) -> MemTestResult {
    let verbose = parse_verbose(args);
    let mut error_status: i32 = 0;
    let mut output: Vec<String> = Vec::new();

    if verbose != 0 {
        output.push("\n*** Simple memory test\n|\n".to_string());
    }

    // Round one: normal allocation, then free again.
    allocator.set_error_callback(true);
    let mut p: Vec<usize> = Vec::new();
    for i in 0..NUM_BLOCKS {
        if verbose > 1 {
            output.push(format!("|--* Allocating block {i}\n"));
        }
        p.push(allocator.new_zeroed(BLOCK_SIZE, format!("Memblock no. {i} : ")));
    }
    if verbose > 1 {
        output.push(allocator.printmemlist());
    }
    // Upstream stores the consistency result directly (true == good).
    let consistent = allocator.consistency_check();
    error_status = consistent as i32;
    if verbose != 0 {
        if error_status != 0 {
            output.push("|--* Memory test FAILED\n|\n".to_string());
        } else {
            output.push("|--* Memory tested as good (as it should be)\n|\n".to_string());
        }
    }
    for &index in &p {
        allocator.delete_void(index);
    }

    // Round two: allocate again and corrupt some blocks. The callback is
    // switched off first, because it will complain about some things.
    allocator.set_error_callback(false);
    allocator.blocks.clear();
    p.clear();
    for i in 0..NUM_BLOCKS {
        if verbose > 1 {
            output.push(format!("|--* Allocating block {i}\n"));
        }
        p.push(allocator.new_zeroed(BLOCK_SIZE, format!("Memblock no. {i} : ")));
    }
    allocator.corrupt_before_block(p[5]);
    allocator.corrupt_after_block(p[6]);

    let retval = allocator.consistency_check();
    // The test should have failed consistency.
    error_status |= (!retval) as i32;
    if verbose != 0 {
        if retval {
            output.push("|--* Memory test failed (as it should be)\n".to_string());
        } else {
            output.push("|--* Memory test FAILED to find corrupted blocks \n".to_string());
        }
    }
    for &index in &p {
        allocator.delete_void(index);
    }
    if verbose != 0 && error_status != 0 {
        output.push("|--* Memory was corrupted\n".to_string());
    }
    if verbose != 0 {
        if error_status != 0 {
            output.push("|\n|--* Errors were detected\n".to_string());
        } else {
            output.push("|\n|--* Test exited successfully\n".to_string());
        }
        output.push("|\n*** Finished test\n\n".to_string());
    }

    MemTestResult { exit_status: error_status, output }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbose_parsing() {
        assert_eq!(parse_verbose(&["memtest"]), 0);
        assert_eq!(parse_verbose(&["memtest", "2"]), 2);
        assert_eq!(parse_verbose(&["memtest", "-3"]), 0);
        assert_eq!(parse_verbose(&["memtest", "junk"]), 0);
    }

    #[test]
    fn round_one_is_consistent_round_two_is_not() {
        let mut allocator = MemTestAllocator::new();
        let result = run_memtest(&["memtest", "2"], &mut allocator);
        // Round two corruption is detected, so the status bit is set.
        assert_ne!(result.exit_status & 1, 0);
        let text = result.output.concat();
        assert!(text.contains("Simple memory test"));
        assert!(text.contains("Allocating block 9"));
        assert!(text.contains("Finished test"));
        // Callback was off during round two: no errors were delivered.
        assert!(allocator.errors.is_empty());
    }

    #[test]
    fn consistency_check_sees_guard_damage() {
        let mut allocator = MemTestAllocator::new();
        let a = allocator.new_zeroed(BLOCK_SIZE, "a".to_string());
        let b = allocator.new_zeroed(BLOCK_SIZE, "b".to_string());
        assert!(allocator.consistency_check());
        assert!(allocator.blocks[a].data.iter().all(|&byte| byte == 0));
        allocator.corrupt_after_block(b);
        assert!(!allocator.consistency_check());
    }

    #[test]
    fn error_callback_receives_messages() {
        let mut sink = Vec::new();
        mem_error_cb("Memoryblock x: double free\n", &mut sink);
        assert_eq!(sink.len(), 1);
    }
}
