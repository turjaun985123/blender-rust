//! Rust counterpart of upstream Blender file
//! `intern/meshoptimizer_bridge/intern/common.cpp`.
//!
//! The translation unit contains only two includes: the bridge's own
//! `common.h` and the external `<meshoptimizer.h>`. It exists so the
//! shared library always has the common header compiled in and the
//! meshoptimizer dependency is exercised even if encoder/decoder
//! change. The external include is recorded as an action; there is
//! no code of its own. Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/meshoptimizer_bridge/intern/common.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 7;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: external meshoptimizer.h include recorded as action";

/// Includes of the translation unit, in order: `(path, is_system)`.
pub const INCLUDES: &[(&str, bool)] = &[("common.h", false), ("meshoptimizer.h", true)];

/// External operations the original performs, recorded instead of
/// executed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommonAction {
    /// `#include "common.h"` — the bridge export macro.
    IncludeCommonHeader,
    /// `#include <meshoptimizer.h>` — the external library header.
    IncludeMeshoptimizerHeader,
}

/// The actions this translation unit performs when compiled.
pub fn compile_actions() -> Vec<CommonAction> {
    vec![
        CommonAction::IncludeCommonHeader,
        CommonAction::IncludeMeshoptimizerHeader,
    ]
}

/// Whether the unit declares or defines any symbols of its own (it
/// does not; encoder/decoder carry the whole exported surface).
pub fn defines_symbols() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_includes() {
        assert_eq!(INCLUDES.len(), 2);
        assert_eq!(INCLUDES[0], ("common.h", false));
        assert_eq!(INCLUDES[1], ("meshoptimizer.h", true));
        assert_eq!(compile_actions().len(), 2);
        assert!(!defines_symbols());
    }
}
