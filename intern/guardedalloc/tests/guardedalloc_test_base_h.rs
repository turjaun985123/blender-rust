//! Port of upstream Blender file `intern/guardedalloc/tests/guardedalloc_test_base.h`.
//!
//! Two gtest fixtures whose `SetUp()` selects the allocator under test:
//! `LockFreeAllocatorTest` switches to the lock-free allocator and
//! `GuardedAllocatorTest` to the fully guarded one. Switching is only legal
//! while no blocks are in use (asserted by the allocator switch itself).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/tests/guardedalloc_test_base.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 28;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Which allocator a fixture selects in `SetUp()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocatorKind {
    /// `MEM_use_lockfree_allocator()`: counted, names untracked.
    LockFree,
    /// `MEM_use_guarded_allocator()`: named blocks with guard tags.
    Guarded,
}

/// Shared fixture state: selected allocator and setup bookkeeping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllocatorTestBase {
    kind: AllocatorKind,
    set_up_done: bool,
}

impl AllocatorTestBase {
    fn new(kind: AllocatorKind) -> Self {
        Self { kind, set_up_done: false }
    }

    /// The allocator this fixture selects.
    pub fn kind(&self) -> AllocatorKind {
        self.kind
    }

    /// Whether `set_up` has run for this test instance.
    pub fn is_set_up(&self) -> bool {
        self.set_up_done
    }

    /// Model of fixture `SetUp()`: select the allocator. Panics if
    /// `blocks_in_use` is non-zero, mirroring the allocator-switch assert.
    pub fn set_up(&mut self, blocks_in_use: u32) {
        assert_eq!(blocks_in_use, 0, "allocator switch requires zero blocks in use");
        self.set_up_done = true;
    }
}

/// `LockFreeAllocatorTest`: `SetUp()` calls `MEM_use_lockfree_allocator()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LockFreeAllocatorTest {
    base: AllocatorTestBase,
}

impl LockFreeAllocatorTest {
    /// Fresh fixture instance, as gtest creates one per test.
    pub fn new() -> Self {
        Self { base: AllocatorTestBase::new(AllocatorKind::LockFree) }
    }
    /// Run fixture setup against the live block count.
    pub fn set_up(&mut self, blocks_in_use: u32) {
        self.base.set_up(blocks_in_use);
    }
    /// The shared fixture state.
    pub fn base(&self) -> &AllocatorTestBase {
        &self.base
    }
}

impl Default for LockFreeAllocatorTest {
    fn default() -> Self {
        Self::new()
    }
}

/// `GuardedAllocatorTest`: `SetUp()` calls `MEM_use_guarded_allocator()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardedAllocatorTest {
    base: AllocatorTestBase,
}

impl GuardedAllocatorTest {
    /// Fresh fixture instance, as gtest creates one per test.
    pub fn new() -> Self {
        Self { base: AllocatorTestBase::new(AllocatorKind::Guarded) }
    }
    /// Run fixture setup against the live block count.
    pub fn set_up(&mut self, blocks_in_use: u32) {
        self.base.set_up(blocks_in_use);
    }
    /// The shared fixture state.
    pub fn base(&self) -> &AllocatorTestBase {
        &self.base
    }
}

impl Default for GuardedAllocatorTest {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixtures_select_their_allocator() {
        let mut lockfree = LockFreeAllocatorTest::new();
        assert_eq!(lockfree.base().kind(), AllocatorKind::LockFree);
        assert!(!lockfree.base().is_set_up());
        lockfree.set_up(0);
        assert!(lockfree.base().is_set_up());

        let mut guarded = GuardedAllocatorTest::new();
        assert_eq!(guarded.base().kind(), AllocatorKind::Guarded);
        guarded.set_up(0);
        assert!(guarded.base().is_set_up());
    }

    #[test]
    #[should_panic(expected = "zero blocks in use")]
    fn setup_with_live_blocks_panics() {
        GuardedAllocatorTest::new().set_up(1);
    }
}
