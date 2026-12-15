//! Shader lint translation unit: every BSL header compiled as C++ for syntax checking.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/bsl_shader_linting.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 139;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: include list for this batch mirrored; the full upstream header list continues beyond this batch";

/// Why this unit exists: shader headers are normally only seen by the
/// GPU compiler at runtime, so a syntax error surfaces late. Pulling
/// them into one C++ translation unit lets the regular build (and
/// IDEs) check them. Nothing here is linked into the engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LintPurpose { SyntaxCheck, IdeIntegration }

/// Headers pulled into the lint unit, grouped by subsystem. This
/// mirror lists the headers covered by the current conversion batch;
/// the upstream unit includes every Eevee BSL header.
pub const LINTED_HEADERS: &[&str] = &[
    "eevee_attributes_curves_lib.bsl.hh",
    "eevee_attributes_mesh_lib.bsl.hh",
    "eevee_attributes_pointcloud_lib.bsl.hh",
    "eevee_attributes_volume_lib.bsl.hh",
    "eevee_attributes_world_lib.bsl.hh",
    "eevee_bxdf.bsl.hh",
    "eevee_bxdf_diffuse.bsl.hh",
    "eevee_bxdf_lut_gen.bsl.hh",
    "eevee_bxdf_lut_lib.bsl.hh",
    "eevee_bxdf_microfacet.bsl.hh",
    "eevee_bxdf_sheen.bsl.hh",
    "eevee_bxdf_types.bsl.hh",
    "eevee_camera_lib.bsl.hh",
    "eevee_closure.bsl.hh",
    "eevee_colorspace_lib.bsl.hh",
    "eevee_cryptomatte.bsl.hh",
];

/// Each header must compile standalone: it may not rely on another
/// header having been included first. The lint unit therefore
/// includes them in alphabetical order, not dependency order.
pub fn headers_sorted() -> bool {
    LINTED_HEADERS.windows(2).all(|w| w[0] < w[1])
}
pub fn is_linted(header: &str) -> bool { LINTED_HEADERS.contains(&header) }
pub fn linted_count() -> usize { LINTED_HEADERS.len() }

/// A header is a BSL shader header when it carries the double suffix.
pub fn is_bsl_header(name: &str) -> bool { name.ends_with(".bsl.hh") }

/// Headers from a directory listing that are missing from the lint
/// unit: the check that keeps the list from going stale.
pub fn missing_from_lint<'a>(directory_listing: &[&'a str]) -> Vec<&'a str> {
    directory_listing.iter().copied()
        .filter(|n| is_bsl_header(n) && !is_linted(n))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn list_is_sorted_and_bsl_only() {
        assert!(headers_sorted());
        assert!(LINTED_HEADERS.iter().all(|h| is_bsl_header(h)));
        assert!(is_linted("eevee_bxdf.bsl.hh"));
    }
    #[test]
    fn missing_detection() {
        let listing = ["eevee_bxdf.bsl.hh", "eevee_new_lib.bsl.hh", "notes.txt"];
        assert_eq!(missing_from_lint(&listing), vec!["eevee_new_lib.bsl.hh"]);
    }
}
