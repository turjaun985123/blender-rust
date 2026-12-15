//! Rust model of upstream `tests/gtests/CMakeLists.txt`: gating for the
//! GoogleTest build — strict flags removed (warnings in external projects
//! we cannot fix), the single-binary runner subdirectory when requested,
//! and always the testing utility library.

pub const ORIGINAL_PATH: &str = "tests/gtests/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written";

/// Build options this file reads.
#[derive(Clone, Copy, Debug, Default)]
pub struct GtestsConfig {
    pub with_gtests: bool,
    pub with_tests_single_binary: bool,
}

/// What the CMake file does, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GtestsStep {
    /// `remove_strict_flags()`.
    RemoveStrictFlags,
    /// `add_subdirectory(<name>)`.
    AddSubdirectory(&'static str),
}

pub fn gtests_steps(cfg: &GtestsConfig) -> Vec<GtestsStep> {
    if !cfg.with_gtests {
        return Vec::new();
    }
    let mut steps = vec![GtestsStep::RemoveStrictFlags];
    // Build common test executable used by most tests.
    if cfg.with_tests_single_binary {
        steps.push(GtestsStep::AddSubdirectory("runner"));
    }
    // Build utility library used by test executables.
    steps.push(GtestsStep::AddSubdirectory("testing"));
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_gtests_does_nothing() {
        assert!(gtests_steps(&GtestsConfig::default()).is_empty());
    }

    #[test]
    fn single_binary_adds_runner_before_testing() {
        let steps = gtests_steps(&GtestsConfig {
            with_gtests: true,
            with_tests_single_binary: true,
        });
        assert_eq!(
            steps,
            vec![
                GtestsStep::RemoveStrictFlags,
                GtestsStep::AddSubdirectory("runner"),
                GtestsStep::AddSubdirectory("testing"),
            ]
        );
    }

    #[test]
    fn without_single_binary_only_testing() {
        let steps = gtests_steps(&GtestsConfig {
            with_gtests: true,
            with_tests_single_binary: false,
        });
        assert_eq!(
            steps,
            vec![
                GtestsStep::RemoveStrictFlags,
                GtestsStep::AddSubdirectory("testing"),
            ]
        );
    }
}
