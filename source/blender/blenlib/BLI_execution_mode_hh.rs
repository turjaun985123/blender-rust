//! Rust port of upstream Blender file `source/blender/blenlib/BLI_execution_mode.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_execution_mode.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 84;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Execution-mode tags controlling whether a function may run in
//! parallel: compile-time tags (`Parallel`, `Serial`,
//! `ParallelGrainSize`) plus the runtime [`Mode`] for non-generic code.

/// Potentially use multiple threads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Parallel;
impl Parallel {
    pub const IS_PARALLEL: bool = true;
    pub fn grain_size(&self, fallback: i32) -> i32 {
        fallback
    }
}

/// Execute in the current thread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Serial;
impl Serial {
    pub const IS_PARALLEL: bool = false;
}

/// Parallel with a configurable grain size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ParallelGrainSize {
    pub grain_size_override: i32,
}
impl Default for ParallelGrainSize {
    fn default() -> Self {
        Self { grain_size_override: 1 }
    }
}
impl ParallelGrainSize {
    pub const IS_PARALLEL: bool = true;
    pub fn grain_size(&self, _fallback: i32) -> i32 {
        self.grain_size_override
    }
}

/// Tag concept: parallel tags must provide `grain_size(fallback)`.
pub trait Tag {
    const IS_PARALLEL: bool;
    fn grain_size(&self, fallback: i32) -> i32 {
        fallback
    }
}
impl Tag for Parallel {
    const IS_PARALLEL: bool = true;
}
impl Tag for Serial {
    const IS_PARALLEL: bool = false;
}
impl Tag for ParallelGrainSize {
    const IS_PARALLEL: bool = true;
    fn grain_size(&self, _fallback: i32) -> i32 {
        self.grain_size_override
    }
}

/// Runtime execution mode for non-template functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Mode {
    pub is_parallel: bool,
    pub grain_size_override: Option<i32>,
}

impl Mode {
    pub const fn from_parallel(_tag: Parallel) -> Self {
        Self { is_parallel: true, grain_size_override: None }
    }
    pub const fn from_serial(_tag: Serial) -> Self {
        Self { is_parallel: false, grain_size_override: None }
    }
    pub const fn from_grain_size(tag: ParallelGrainSize) -> Self {
        Self { is_parallel: true, grain_size_override: Some(tag.grain_size_override) }
    }
    pub const fn grain_size(&self, fallback: i32) -> i32 {
        match self.grain_size_override {
            Some(v) => v,
            None => fallback,
        }
    }
}
impl From<Parallel> for Mode {
    fn from(tag: Parallel) -> Self {
        Self::from_parallel(tag)
    }
}
impl From<Serial> for Mode {
    fn from(tag: Serial) -> Self {
        Self::from_serial(tag)
    }
}
impl From<ParallelGrainSize> for Mode {
    fn from(tag: ParallelGrainSize) -> Self {
        Self::from_grain_size(tag)
    }
}

/// Main access points (`exec_mode::parallel` / `serial` / `grain_size(n)`).
pub const PARALLEL: Parallel = Parallel;
pub const SERIAL: Serial = Serial;
pub const fn grain_size(grain_size: i32) -> ParallelGrainSize {
    ParallelGrainSize { grain_size_override: grain_size }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn describe<T: Tag>(tag: T) -> (bool, i32) {
        (T::IS_PARALLEL, tag.grain_size(512))
    }
    #[test]
    fn tags_and_mode() {
        assert_eq!(describe(PARALLEL), (true, 512));
        assert_eq!(describe(SERIAL), (false, 512));
        assert_eq!(describe(grain_size(64)), (true, 64));
        assert_eq!(ParallelGrainSize::default().grain_size_override, 1);
        let mode: Mode = grain_size(32).into();
        assert!(mode.is_parallel);
        assert_eq!(mode.grain_size(512), 32);
        let serial: Mode = SERIAL.into();
        assert!(!serial.is_parallel);
        assert_eq!(serial.grain_size(512), 512);
    }
}
