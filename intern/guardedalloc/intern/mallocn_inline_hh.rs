//! Port of upstream Blender file `intern/guardedalloc/intern/mallocn_inline.hh`.
//!
//! The original provides `MEM_trigger_error_on_memory_block`: with ASan it
//! poisons the block and touches it so the sanitizer reports the corruption
//! in detail; without ASan it only aborts when abort-on-assert is enabled.
//! Here the poison/touch/abort effects are modelled as an explicit outcome
//! value (and a recorded poison region log), since raw ASan FFI is not ported.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/intern/mallocn_inline.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: ASan poison/unpoison FFI and the deliberate poisoned-memory access";

/// What triggering an error on a memory block does, per build flavour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerOutcome {
    /// No ASan and no abort-on-assert: nothing happens.
    NoOp,
    /// Abort-on-assert is set: the process aborts. Modelled, not executed.
    WouldAbort,
    /// ASan build: region poisoned, touched (raising the ASan report), then
    /// unpoisoned because ASan does not terminate and abort-on-assert is off.
    PoisonedAndTouched {
        /// Address of the poisoned region (integer stand-in).
        address: usize,
        /// Size of the poisoned region in bytes.
        size: usize,
    },
}

/// Build-flavour switches for the original's preprocessor conditions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TriggerConfig {
    /// `WITH_ASAN`: sanitizer interface available.
    pub with_asan: bool,
    /// `WITH_ASSERT_ABORT`: abort when an assert/error triggers.
    pub with_assert_abort: bool,
}

/// Model of `MEM_trigger_error_on_memory_block(address, size)`.
///
/// `address` is `None` for a null block. A null address only aborts under
/// abort-on-assert; a real address under ASan is poisoned and touched first,
/// then aborts if abort-on-assert is set, otherwise unpoisoned and returns.
pub fn mem_trigger_error_on_memory_block(
    address: Option<usize>,
    size: usize,
    config: TriggerConfig,
) -> TriggerOutcome {
    if !config.with_asan {
        return if config.with_assert_abort {
            TriggerOutcome::WouldAbort
        } else {
            TriggerOutcome::NoOp
        };
    }
    match address {
        None => {
            if config.with_assert_abort {
                TriggerOutcome::WouldAbort
            } else {
                TriggerOutcome::NoOp
            }
        }
        Some(addr) => {
            if config.with_assert_abort {
                TriggerOutcome::WouldAbort
            } else {
                TriggerOutcome::PoisonedAndTouched { address: addr, size }
            }
        }
    }
}

/// Recorded poison regions: stand-in for the ASan poison/unpoison macros.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PoisonLog {
    regions: Vec<(usize, usize)>,
}

impl PoisonLog {
    /// Empty log (nothing poisoned).
    pub fn new() -> Self {
        Self::default()
    }

    /// Record poisoning; zero-size or null regions are no-ops, matching the
    /// macro fallback's guard.
    pub fn poison(&mut self, address: Option<usize>, size: usize) {
        if let Some(addr) = address {
            if size != 0 {
                self.regions.push((addr, size));
            }
        }
    }

    /// Record unpoisoning: removes a matching region if present.
    pub fn unpoison(&mut self, address: Option<usize>, size: usize) {
        if let Some(addr) = address {
            if let Some(pos) = self.regions.iter().position(|&r| r == (addr, size)) {
                self.regions.remove(pos);
            }
        }
    }

    /// Currently poisoned regions, in poisoning order.
    pub fn regions(&self) -> &[(usize, usize)] {
        &self.regions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: TriggerConfig = TriggerConfig { with_asan: false, with_assert_abort: false };
    const ABORTING: TriggerConfig = TriggerConfig { with_asan: false, with_assert_abort: true };
    const ASAN: TriggerConfig = TriggerConfig { with_asan: true, with_assert_abort: false };
    const ASAN_ABORT: TriggerConfig = TriggerConfig { with_asan: true, with_assert_abort: true };

    #[test]
    fn plain_build_is_noop() {
        assert_eq!(
            mem_trigger_error_on_memory_block(Some(0x1000), 64, PLAIN),
            TriggerOutcome::NoOp
        );
        assert_eq!(mem_trigger_error_on_memory_block(None, 0, PLAIN), TriggerOutcome::NoOp);
    }

    #[test]
    fn abort_build_always_aborts() {
        assert_eq!(
            mem_trigger_error_on_memory_block(Some(0x1000), 64, ABORTING),
            TriggerOutcome::WouldAbort
        );
        assert_eq!(
            mem_trigger_error_on_memory_block(None, 0, ABORTING),
            TriggerOutcome::WouldAbort
        );
    }

    #[test]
    fn asan_poisons_real_blocks_only() {
        assert_eq!(
            mem_trigger_error_on_memory_block(Some(0x1000), 64, ASAN),
            TriggerOutcome::PoisonedAndTouched { address: 0x1000, size: 64 }
        );
        assert_eq!(mem_trigger_error_on_memory_block(None, 0, ASAN), TriggerOutcome::NoOp);
        assert_eq!(
            mem_trigger_error_on_memory_block(Some(0x1000), 64, ASAN_ABORT),
            TriggerOutcome::WouldAbort
        );
    }

    #[test]
    fn poison_log_round_trip() {
        let mut log = PoisonLog::new();
        log.poison(Some(0x1000), 64);
        log.poison(None, 64);
        log.poison(Some(0x2000), 0);
        assert_eq!(log.regions(), &[(0x1000, 64)]);
        log.unpoison(Some(0x1000), 64);
        assert!(log.regions().is_empty());
    }
}
