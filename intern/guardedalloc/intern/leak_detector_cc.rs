//! Port of upstream Blender file `intern/guardedalloc/intern/leak_detector.cc`.
//!
//! Leak detection at process exit: `MEM_init_memleak_detection` (called as
//! early as possible) constructs a static `MemLeakPrinter` whose destructor
//! runs at exit, reports any blocks still in use, clears the guarded block
//! list (so LSAN can see the leaks), and aborts when fail-on-memleak was
//! enabled. Static-destructor ordering and the final `abort()` are modelled
//! as an explicit report value; the counting/printing logic is ported.

use std::any::Any;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/intern/leak_detector.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 93;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: static-destructor exit ordering and abort() on fail-on-memleak";

/// `leak_detector_has_run`: set once the printer has run; frees after that
/// point are reported by both allocators.
pub static LEAK_DETECTOR_HAS_RUN: AtomicBool = AtomicBool::new(false);

/// Message printed when memory is freed after leak detection ran.
pub const FREE_AFTER_LEAK_DETECTION_MESSAGE: &str =
    "Freeing memory after the leak detector has run. This can happen when using \
     static variables in C++ that are defined outside of functions. To fix this \
     error, use the 'construct on first use' idiom.";

/// `fail_on_memleak`: when set, detected leaks fail the process.
static FAIL_ON_MEMLEAK: AtomicBool = AtomicBool::new(false);

/// Opaque data kept alive past leak detection (`add_memleak_data` storage).
fn memleak_data() -> &'static Mutex<Vec<Box<dyn Any + Send>>> {
    static DATA: OnceLock<Mutex<Vec<Box<dyn Any + Send>>>> = OnceLock::new();
    DATA.get_or_init(|| Mutex::new(Vec::new()))
}

/// `mem_guarded::internal::add_memleak_data`: store opaque data in static
/// storage so it is destructed only after leak detection. Thread-safe.
pub fn add_memleak_data(data: Box<dyn Any + Send>) {
    memleak_data().lock().expect("memleak data mutex poisoned").push(data);
}

/// How many opaque values are being kept alive.
pub fn memleak_data_len() -> usize {
    memleak_data().lock().expect("memleak data mutex poisoned").len()
}

/// Result of running the leak printer at exit.
#[derive(Debug, Clone, PartialEq)]
pub struct LeakReport {
    /// Blocks still in use when the printer ran.
    pub leaked_blocks: u32,
    /// Bytes still in use when the printer ran.
    pub mem_in_use: usize,
    /// The printed error line, `None` when nothing leaked.
    pub message: Option<String>,
    /// Whether the guarded block list should be cleared (LSAN visibility).
    pub clear_memlist: bool,
    /// Whether the process should abort (fail-on-memleak with leaks).
    pub abort: bool,
}

/// `MemLeakPrinter` destructor logic, with allocator counters injected.
///
/// Marks the detector as run, and when blocks remain: formats the error
/// line (blocks and MiB), requests the memlist print + clear, and aborts if
/// fail-on-memleak is enabled.
pub fn run_memleak_printer(leaked_blocks: u32, mem_in_use: usize) -> LeakReport {
    LEAK_DETECTOR_HAS_RUN.store(true, Ordering::Relaxed);
    if leaked_blocks == 0 {
        return LeakReport {
            leaked_blocks,
            mem_in_use,
            message: None,
            clear_memlist: false,
            abort: false,
        };
    }
    let message = format!(
        "Error: Not freed memory blocks: {}, total unfreed memory {} MB\n",
        leaked_blocks,
        (mem_in_use as f64) / 1024.0 / 1024.0
    );
    LeakReport {
        leaked_blocks,
        mem_in_use,
        message: Some(message),
        clear_memlist: true,
        abort: FAIL_ON_MEMLEAK.load(Ordering::Relaxed),
    }
}

/// Whether `MEM_init_memleak_detection` has been called.
static INITIALIZED: AtomicBool = AtomicBool::new(false);

/// `MEM_init_memleak_detection`: call as early as possible.
///
/// Ensures the memory-usage counters and the memleak-data storage are
/// initialized before the printer, so both outlive leak detection; the
/// printer itself is the static whose exit-time run is modelled by
/// [`run_memleak_printer`]. `init_memory_usage` stands in for
/// `memory_usage_init()`. Returns `true` on the first call only.
pub fn mem_init_memleak_detection(init_memory_usage: impl FnOnce()) -> bool {
    if INITIALIZED.swap(true, Ordering::Relaxed) {
        return false;
    }
    init_memory_usage();
    // Seed the storage before the printer exists, as the original does.
    add_memleak_data(Box::new(0i32));
    true
}

/// `MEM_enable_fail_on_memleak`: leaks at exit become a process failure
/// (for automated leak-checking tests).
pub fn mem_enable_fail_on_memleak() {
    FAIL_ON_MEMLEAK.store(true, Ordering::Relaxed);
}

/// Whether fail-on-memleak is enabled.
pub fn fail_on_memleak_enabled() -> bool {
    FAIL_ON_MEMLEAK.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_leaks_no_report() {
        let report = run_memleak_printer(0, 0);
        assert_eq!(report.message, None);
        assert!(!report.clear_memlist);
        assert!(!report.abort);
        assert!(LEAK_DETECTOR_HAS_RUN.load(Ordering::Relaxed));
    }

    #[test]
    fn leaks_are_reported_in_mib() {
        let report = run_memleak_printer(3, 2 * 1024 * 1024);
        let message = report.message.expect("leak message");
        assert!(message.contains("Not freed memory blocks: 3"));
        assert!(message.contains("total unfreed memory 2 MB"));
        assert!(report.clear_memlist);
    }

    #[test]
    fn init_seeds_memleak_data_once() {
        let before = memleak_data_len();
        let mut usage_inited = false;
        let first = mem_init_memleak_detection(|| usage_inited = true);
        if first {
            assert!(usage_inited);
            assert_eq!(memleak_data_len(), before + 1);
        }
        // Second call is a no-op regardless of test order.
        assert!(!mem_init_memleak_detection(|| panic!("must not re-init")));
    }

    #[test]
    fn free_after_detection_message_names_the_fix() {
        assert!(FREE_AFTER_LEAK_DETECTION_MESSAGE.contains("construct on first use"));
    }
}
