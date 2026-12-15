//! Rust counterpart of upstream Blender file
//! `intern/ktx_bridge/intern/common.cpp`.
//!
//! The original translation unit contains only its includes:
//! `common.h` (the `API` macro and `VkFormat` values) and
//! `<ktx.h>`. It exists so the shared library always has the
//! common declarations compiled in, mirroring the Draco bridge
//! layout where `common.cpp` holds the stride helpers.
//!
//! Omission: the `<ktx.h>` include is not bound; the KTX library
//! surface the bridge uses is modeled as stand-in traits in the
//! decoder/encoder counterparts. The `VkFormat` values from
//! `common.h` are repeated here so this file stands alone.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ktx_bridge/intern/common.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 7;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: <ktx.h> include not bound; translation unit is includes-only upstream, VkFormat values repeated from common.h";

/// Headers the original includes, in order.
pub const INCLUDED_HEADERS: &[&str] = &["common.h", "<ktx.h>"];

/// `VK_FORMAT_R8G8B8_UNORM` from `common.h`.
pub const VK_FORMAT_R8G8B8_UNORM: u32 = 23;

/// `VK_FORMAT_R8G8B8_SRGB` from `common.h`.
pub const VK_FORMAT_R8G8B8_SRGB: u32 = 29;

/// `VK_FORMAT_R8G8B8A8_UNORM` from `common.h`.
pub const VK_FORMAT_R8G8B8A8_UNORM: u32 = 37;

/// `VK_FORMAT_R8G8B8A8_SRGB` from `common.h`.
pub const VK_FORMAT_R8G8B8A8_SRGB: u32 = 43;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_only() {
        assert_eq!(INCLUDED_HEADERS, &["common.h", "<ktx.h>"]);
        assert_eq!(VK_FORMAT_R8G8B8_UNORM, 23);
        assert_eq!(VK_FORMAT_R8G8B8_SRGB, 29);
        assert_eq!(VK_FORMAT_R8G8B8A8_UNORM, 37);
        assert_eq!(VK_FORMAT_R8G8B8A8_SRGB, 43);
    }
}
