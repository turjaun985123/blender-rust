//! Rust counterpart of upstream Blender file
//! `intern/draco_bridge/intern/encoder.h`.
//!
//! The encoder half of the Draco bridge C ABI: an opaque `Encoder`
//! handle created for a fixed vertex count, given indices and
//! named attributes as raw glTF-typed buffers, configured with a
//! compression level and per-semantic quantization bits, then
//! encoded into a Draco bitstream the caller copies out. Python
//! (glTF-Blender-IO) drives it through ctypes.
//!
//! The declaration surface is a trait over stand-in buffer types;
//! the implementation is in `encoder.cpp`'s counterpart.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/draco_bridge/intern/encoder.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 62;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The exported encoder functions, in declaration order. All are
/// `API(...)` functions: `extern "C"`, dllexport + `__cdecl` under
/// MSVC (see `common.h`'s counterpart). Note `encoderSetAttribute`
/// is declared after `encoderSetIndices` here although its
/// definition comes last in `encoder.cpp`.
pub const EXPORTED_FUNCTIONS: &[&str] = &[
    "encoderCreate",
    "encoderRelease",
    "encoderSetCompressionLevel",
    "encoderSetQuantizationBits",
    "encoderEncode",
    "encoderGetByteLength",
    "encoderCopy",
    "encoderSetIndices",
    "encoderSetAttribute",
    "encoderGetEncodedVertexCount",
    "encoderGetEncodedIndexCount",
];

/// Quantization bits per attribute semantic, as set by
/// `encoderSetQuantizationBits`. Field order matches the original
/// parameter order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuantizationBits {
    pub position: u32,
    pub normal: u32,
    pub uv: u32,
    pub color: u32,
    pub generic: u32,
}

/// The encoder C ABI as a trait. Creation and release
/// (`encoderCreate` / `encoderRelease`) are the implementing
/// type's constructor (taking the vertex count) and drop; the
/// remaining methods mirror the exported functions one to one.
/// `component_type` arguments are glTF component-type codes and
/// `data_type` a glTF accessor type string, as in `common.h`.
pub trait EncoderApi {
    /// `encoderSetCompressionLevel`: 0 (fastest) to 10 (smallest);
    /// the implementation maps it to Draco speed options.
    fn encoder_set_compression_level(&mut self, compression_level: u32);

    /// `encoderSetQuantizationBits`: per-semantic quantization.
    fn encoder_set_quantization_bits(&mut self, quantization: QuantizationBits);

    /// `encoderEncode`: encode the mesh; `preserve_triangle_order`
    /// is the original's `uint8_t` flag (nonzero selects sequential
    /// encoding). False on failure.
    fn encoder_encode(&mut self, preserve_triangle_order: u8) -> bool;

    /// `encoderGetByteLength`: size of the encoded bitstream.
    fn encoder_get_byte_length(&self) -> u64;

    /// `encoderCopy`: copy the encoded bitstream into `data` (the
    /// original `memcpy`s into a caller buffer sized by
    /// `encoderGetByteLength`).
    fn encoder_copy(&self, data: &mut [u8]);

    /// `encoderSetIndices`: set face indices from a raw buffer of
    /// `index_count` values of the given component type.
    fn encoder_set_indices(
        &mut self,
        index_component_type: usize,
        index_count: u32,
        indices: &[u8],
    );

    /// `encoderSetAttribute`: add a named attribute from a raw
    /// per-vertex buffer; returns the attribute id Draco assigns,
    /// which the Python side records for the glTF accessor's
    /// `bufferView` extension data.
    fn encoder_set_attribute(
        &mut self,
        attribute_name: &str,
        component_type: usize,
        data_type: &str,
        data: &[u8],
        normalized: bool,
    ) -> u32;

    /// `encoderGetEncodedVertexCount`: points after encoding
    /// (deduplication may reduce the count).
    fn encoder_get_encoded_vertex_count(&self) -> u32;

    /// `encoderGetEncodedIndexCount`: indices after encoding
    /// (encoded faces times three).
    fn encoder_get_encoded_index_count(&self) -> u32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_surface() {
        assert_eq!(EXPORTED_FUNCTIONS.len(), 11);
        assert_eq!(EXPORTED_FUNCTIONS[0], "encoderCreate");
        assert_eq!(EXPORTED_FUNCTIONS[10], "encoderGetEncodedIndexCount");
    }

    #[test]
    fn quantization_bits_fields() {
        let bits = QuantizationBits {
            position: 14,
            normal: 10,
            uv: 12,
            color: 10,
            generic: 12,
        };
        assert_eq!(bits.position, 14);
        assert_eq!(bits.generic, 12);
    }
}
