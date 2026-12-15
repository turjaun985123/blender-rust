//! Rust counterpart of upstream Blender file
//! `intern/draco_bridge/intern/decoder.h`.
//!
//! The decoder half of the Draco bridge C ABI: an opaque `Decoder`
//! handle created and released by the bridge, fed a Draco bitstream
//! buffer, then queried for vertex/index counts and per-attribute
//! data converted to glTF component types. Python (glTF-Blender-IO)
//! drives it through ctypes; attribute buffers are staged inside
//! the decoder (`decoderReadAttribute` / `decoderReadIndices`) and
//! copied out (`decoderCopyAttribute` / `decoderCopyIndices`) once
//! their byte lengths are known.
//!
//! The declaration surface is a trait over stand-in buffer types;
//! the implementation is in `decoder.cpp`'s counterpart.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/draco_bridge/intern/decoder.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The exported decoder functions, in declaration order. All are
/// `API(...)` functions: `extern "C"`, dllexport + `__cdecl` under
/// MSVC (see `common.h`'s counterpart).
pub const EXPORTED_FUNCTIONS: &[&str] = &[
    "decoderCreate",
    "decoderRelease",
    "decoderDecode",
    "decoderGetVertexCount",
    "decoderGetIndexCount",
    "decoderAttributeIsNormalized",
    "decoderReadAttribute",
    "decoderGetAttributeByteLength",
    "decoderCopyAttribute",
    "decoderReadIndices",
    "decoderGetIndicesByteLength",
    "decoderCopyIndices",
];

/// The decoder C ABI as a trait. Creation and release
/// (`decoderCreate` / `decoderRelease`) are the implementing
/// type's constructor and drop; the remaining methods mirror the
/// exported functions one to one. `component_type` arguments are
/// glTF component-type codes and `data_type` a glTF accessor type
/// string, as in `common.h`.
pub trait DecoderApi {
    /// `decoderDecode`: decode a Draco bitstream of `data.len()`
    /// bytes; false on failure.
    fn decoder_decode(&mut self, data: &[u8]) -> bool;

    /// `decoderGetVertexCount`: points in the decoded mesh.
    fn decoder_get_vertex_count(&self) -> u32;

    /// `decoderGetIndexCount`: indices in the decoded mesh
    /// (faces times three).
    fn decoder_get_index_count(&self) -> u32;

    /// `decoderAttributeIsNormalized`: whether attribute `id`
    /// exists and is normalized.
    fn decoder_attribute_is_normalized(&self, id: u32) -> bool;

    /// `decoderReadAttribute`: stage attribute `id` converted to
    /// the requested glTF component/data type; false when the
    /// attribute is missing or conversion fails.
    fn decoder_read_attribute(
        &mut self,
        id: u32,
        component_type: usize,
        data_type: &str,
    ) -> bool;

    /// `decoderGetAttributeByteLength`: staged byte length for
    /// attribute `id`, 0 if it was not read.
    fn decoder_get_attribute_byte_length(&self, id: usize) -> usize;

    /// `decoderCopyAttribute`: copy the staged attribute bytes into
    /// `output` (the original `memcpy`s into a caller buffer sized
    /// by `decoderGetAttributeByteLength`).
    fn decoder_copy_attribute(&self, id: usize, output: &mut [u8]);

    /// `decoderReadIndices`: stage the face indices converted to
    /// the requested component type; false for unsupported types.
    fn decoder_read_indices(&mut self, index_component_type: usize) -> bool;

    /// `decoderGetIndicesByteLength`: staged index byte length.
    fn decoder_get_indices_byte_length(&self) -> usize;

    /// `decoderCopyIndices`: copy the staged index bytes into
    /// `output`.
    fn decoder_copy_indices(&self, output: &mut [u8]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_surface() {
        assert_eq!(EXPORTED_FUNCTIONS.len(), 12);
        assert_eq!(EXPORTED_FUNCTIONS[0], "decoderCreate");
        assert_eq!(EXPORTED_FUNCTIONS[11], "decoderCopyIndices");
    }
}
