//! Rust counterpart of upstream Blender file
//! `intern/meshoptimizer_bridge/intern/decoder.h`.
//!
//! Exported decoder surface of the meshoptimizer bridge. Functions
//! return 0 on success or an error code; unlike meshoptimizer
//! itself, invalid sizes/strides are an error rather than an assert,
//! because input comes from untrusted files — that validation lives
//! in the counterpart of `decoder.cpp`, the declarations and the
//! distinct error code live here. Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/meshoptimizer_bridge/intern/decoder.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 50;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Error code for invalid sizes and strides (`DECODE_INVALID_ARGUMENT`),
/// distinct from meshoptimizer's own error codes.
pub const DECODE_INVALID_ARGUMENT: i32 = -100;

/// Success return value shared by all decoder functions.
pub const DECODE_SUCCESS: i32 = 0;

/// Whether a decoder return code means success.
pub fn decode_succeeded(code: i32) -> bool {
    code == DECODE_SUCCESS
}

/// Whether a return code is the bridge's own invalid-argument error
/// (as opposed to a meshoptimizer error passed through).
pub fn is_invalid_argument(code: i32) -> bool {
    code == DECODE_INVALID_ARGUMENT
}

/// One exported decoder function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecoderFunction {
    pub name: &'static str,
    /// The `meshopt_*` function it forwards to after validation.
    pub forwards_to: &'static str,
    /// Area: buffer, sequence or filter.
    pub area: &'static str,
}

/// Exported decoder functions in declaration order. All return
/// `int` (0 or an error code).
pub const DECODER_FUNCTIONS: &[DecoderFunction] = &[
    DecoderFunction { name: "decodeVertexBuffer", forwards_to: "meshopt_decodeVertexBuffer", area: "buffer" },
    DecoderFunction { name: "decodeIndexBuffer", forwards_to: "meshopt_decodeIndexBuffer", area: "buffer" },
    DecoderFunction { name: "decodeIndexSequence", forwards_to: "meshopt_decodeIndexSequence", area: "sequence" },
    DecoderFunction { name: "decodeFilterOct", forwards_to: "meshopt_decodeFilterOct", area: "filter" },
    DecoderFunction { name: "decodeFilterQuat", forwards_to: "meshopt_decodeFilterQuat", area: "filter" },
    DecoderFunction { name: "decodeFilterExp", forwards_to: "meshopt_decodeFilterExp", area: "filter" },
    DecoderFunction { name: "decodeFilterColor", forwards_to: "meshopt_decodeFilterColor", area: "filter" },
];

/// Look up an exported function by name.
pub fn function(name: &str) -> Option<&'static DecoderFunction> {
    DECODER_FUNCTIONS.iter().find(|f| f.name == name)
}

/// Functions in one area of the surface.
pub fn functions_in_area(area: &str) -> Vec<&'static str> {
    DECODER_FUNCTIONS
        .iter()
        .filter(|f| f.area == area)
        .map(|f| f.name)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_code_contract() {
        assert_eq!(DECODE_INVALID_ARGUMENT, -100);
        assert!(decode_succeeded(0));
        assert!(!decode_succeeded(-100));
        assert!(is_invalid_argument(-100));
        assert!(!is_invalid_argument(-1));
    }

    #[test]
    fn function_table() {
        assert_eq!(DECODER_FUNCTIONS.len(), 7);
        assert_eq!(functions_in_area("filter").len(), 4);
        assert_eq!(
            function("decodeIndexSequence").map(|f| f.forwards_to),
            Some("meshopt_decodeIndexSequence")
        );
        assert!(function("decodeFilterColor").is_some());
        assert!(function("encodeFilterColor").is_none());
    }
}
