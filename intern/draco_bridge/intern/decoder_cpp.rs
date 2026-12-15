//! Rust counterpart of upstream Blender file
//! `intern/draco_bridge/intern/decoder.cpp`.
//!
//! Implements the decoder C ABI declared in `decoder.h`: decode a
//! Draco bitstream into a mesh, report its vertex/index counts,
//! stage per-attribute data converted to a requested glTF
//! component type, stage face indices in a requested index type,
//! and copy staged buffers out to the caller. Diagnostics go to
//! stdout in the original, prefixed `DracoDecoder | `; here they
//! are recorded in the decoder's log with the same wording.
//!
//! Omission: the Draco library calls themselves —
//! `draco::Decoder::DecodeMeshFromBuffer` and
//! `PointAttribute::ConvertValue`/`mapped_index` — are behind the
//! [`DracoDecodeBackend`] stand-in trait and a stand-in mesh whose
//! attribute values are stored as `f64` components. Everything
//! around them (count bookkeeping, stride computation, conversion
//! dispatch, index widening/narrowing, buffer staging, log
//! messages) is real logic. Value conversion uses Rust `as` casts,
//! which saturate; the original's C++ conversions are undefined
//! for out-of-range values, so saturation only differs where the
//! original had no defined behavior. Staged bytes are
//! little-endian, matching the platforms the bridge ships on.

use std::collections::BTreeMap;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/draco_bridge/intern/decoder.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 205;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: draco::Decoder::DecodeMeshFromBuffer and PointAttribute::ConvertValue/mapped_index via DracoDecodeBackend stand-in trait over a stand-in mesh; counts, stride/conversion dispatch, index staging and log wording are real";

/// Prefix of every diagnostic the original prints.
pub const LOG_PREFIX: &str = "DracoDecoder | ";

/// glTF component-type codes (from `common.h`), duplicated so this
/// file stands alone.
pub mod component_type {
    pub const BYTE: usize = 5120;
    pub const UNSIGNED_BYTE: usize = 5121;
    pub const SHORT: usize = 5122;
    pub const UNSIGNED_SHORT: usize = 5123;
    pub const UNSIGNED_INT: usize = 5125;
    pub const FLOAT: usize = 5126;
}

/// Components per glTF data type (`getNumberOfComponents` from
/// `common.cpp`); 0 for unknown strings.
pub fn get_number_of_components(data_type: &str) -> usize {
    match data_type {
        "SCALAR" => 1,
        "VEC2" => 2,
        "VEC3" => 3,
        "VEC4" | "MAT2" => 4,
        "MAT3" => 9,
        "MAT4" => 16,
        _ => 0,
    }
}

/// Bytes per component for a glTF component-type code
/// (`getComponentByteLength` from `common.cpp`); 0 if unknown.
pub fn get_component_byte_length(component_type: usize) -> usize {
    match component_type {
        component_type::BYTE | component_type::UNSIGNED_BYTE => 1,
        component_type::SHORT | component_type::UNSIGNED_SHORT => 2,
        component_type::UNSIGNED_INT | component_type::FLOAT => 4,
        _ => 0,
    }
}

/// Bytes per attribute value (`getAttributeStride` from
/// `common.cpp`).
pub fn get_attribute_stride(component_type: usize, data_type: &str) -> usize {
    get_component_byte_length(component_type) * get_number_of_components(data_type)
}

/// One decoded point attribute in the stand-in mesh: whether it is
/// normalized, and its per-point component values. In Draco these
/// are reached through `mapped_index` (attribute values may be
/// deduplicated across points); the stand-in stores them already
/// expanded per point, which is the observable result.
#[derive(Debug, Clone, PartialEq)]
pub struct PointAttribute {
    pub normalized: bool,
    /// `values[point]` is that point's component values.
    pub values: Vec<Vec<f64>>,
}

/// Stand-in for `draco::Mesh`: point count, triangular faces, and
/// attributes keyed by the unique id the glTF side recorded at
/// encode time.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mesh {
    pub num_points: u32,
    pub faces: Vec<[u32; 3]>,
    pub attributes: BTreeMap<u32, PointAttribute>,
}

impl Mesh {
    /// `mesh->num_faces()`.
    pub fn num_faces(&self) -> usize {
        self.faces.len()
    }

    /// `mesh->GetAttributeByUniqueId(id)`.
    pub fn attribute_by_unique_id(&self, id: u32) -> Option<&PointAttribute> {
        self.attributes.get(&id)
    }
}

/// An external call the original makes into the Draco library,
/// recorded instead of executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// `draco::DecoderBuffer::Init(data, byte_length)` followed by
    /// `draco::Decoder::DecodeMeshFromBuffer`.
    DecodeMeshFromBuffer { byte_length: usize },
}

/// The Draco decoding entry point, as a stand-in trait. `Err`
/// carries the Draco status error message the original prints.
pub trait DracoDecodeBackend {
    fn decode_mesh_from_buffer(&mut self, data: &[u8]) -> Result<Mesh, String>;
}

/// Counterpart of the original's `struct Decoder`: the decoded
/// mesh, staged attribute buffers by id, the staged index buffer,
/// cached counts, plus the recorded log and backend actions. (The
/// original also holds a `draco::DecoderBuffer` member that the
/// decode path does not actually use — it builds a local one — so
/// there is nothing to model for it.)
#[derive(Debug, Clone, Default)]
pub struct Decoder {
    pub mesh: Option<Mesh>,
    pub index_buffer: Vec<u8>,
    pub buffers: BTreeMap<u32, Vec<u8>>,
    pub vertex_count: u32,
    pub index_count: u32,
    /// Diagnostics the original prints to stdout, prefix included.
    pub log: Vec<String>,
    /// Recorded Draco library calls.
    pub actions: Vec<Action>,
}

impl Decoder {
    /// `decoderCreate`: a fresh, empty decoder.
    /// (`decoderRelease` is dropping it.)
    pub fn new() -> Self {
        Self::default()
    }

    /// `decoderDecode`: decode `data` as a Draco mesh bitstream.
    /// On success the mesh and its counts are stored and logged; on
    /// failure the error is logged and false returned, leaving any
    /// previously decoded mesh untouched, as in the original.
    pub fn decoder_decode(
        &mut self,
        backend: &mut impl DracoDecodeBackend,
        data: &[u8],
    ) -> bool {
        self.actions.push(Action::DecodeMeshFromBuffer {
            byte_length: data.len(),
        });
        match backend.decode_mesh_from_buffer(data) {
            Ok(mesh) => {
                self.vertex_count = mesh.num_points;
                self.index_count = (mesh.num_faces() * 3) as u32;
                self.mesh = Some(mesh);
                self.log.push(format!(
                    "{LOG_PREFIX}Decoded {} vertices, {} indices\n",
                    self.vertex_count, self.index_count
                ));
                true
            }
            Err(error_msg) => {
                self.log.push(format!(
                    "{LOG_PREFIX}Error during Draco decoding: {error_msg}\n"
                ));
                false
            }
        }
    }

    /// `decoderGetVertexCount`.
    pub fn decoder_get_vertex_count(&self) -> u32 {
        self.vertex_count
    }

    /// `decoderGetIndexCount`.
    pub fn decoder_get_index_count(&self) -> u32 {
        self.index_count
    }

    /// `decoderAttributeIsNormalized`: false when the attribute
    /// does not exist (the original null-checks), otherwise its
    /// normalized flag. With no mesh decoded the original would
    /// dereference null; here it returns false.
    pub fn decoder_attribute_is_normalized(&self, id: u32) -> bool {
        self.mesh
            .as_ref()
            .and_then(|mesh| mesh.attribute_by_unique_id(id))
            .is_some_and(|attribute| attribute.normalized)
    }

    /// `decoderReadAttribute`: convert attribute `id` to the
    /// requested glTF component/data type and stage the bytes.
    /// Fails (with the original's log messages) when the attribute
    /// is missing or a value cannot be converted — which here
    /// means an unknown component type, or a point whose component
    /// count differs from the requested data type.
    pub fn decoder_read_attribute(
        &mut self,
        id: u32,
        component_type: usize,
        data_type: &str,
    ) -> bool {
        let Some(mesh) = self.mesh.as_ref() else {
            self.log.push(format!(
                "{LOG_PREFIX}Attribute with id={id} does not exist in Draco data\n"
            ));
            return false;
        };
        let Some(attribute) = mesh.attribute_by_unique_id(id) else {
            self.log.push(format!(
                "{LOG_PREFIX}Attribute with id={id} does not exist in Draco data\n"
            ));
            return false;
        };

        let stride = get_attribute_stride(component_type, data_type);
        let components = get_number_of_components(data_type);
        if components == 0 || get_component_byte_length(component_type) == 0 {
            return self.conversion_failed(id);
        }
        let mut decoded = vec![0u8; stride * self.vertex_count as usize];

        for point in 0..self.vertex_count as usize {
            let Some(value) = attribute.values.get(point) else {
                return self.conversion_failed(id);
            };
            if value.len() != components {
                return self.conversion_failed(id);
            }
            let out = &mut decoded[point * stride..(point + 1) * stride];
            for (component, slot) in value.iter().zip(out.chunks_exact_mut(
                get_component_byte_length(component_type).max(1),
            )) {
                if !convert_component(*component, component_type, slot) {
                    return self.conversion_failed(id);
                }
            }
        }

        self.buffers.insert(id, decoded);
        true
    }

    fn conversion_failed(&mut self, id: u32) -> bool {
        self.log.push(format!(
            "{LOG_PREFIX}Failed to convert Draco attribute type to glTF accessor type \
             for attribute with id={id}\n"
        ));
        false
    }

    /// `decoderGetAttributeByteLength`: staged length for `id`, or
    /// 0 when that attribute was never read.
    pub fn decoder_get_attribute_byte_length(&self, id: usize) -> usize {
        self.buffers
            .get(&(id as u32))
            .map_or(0, |buffer| buffer.len())
    }

    /// `decoderCopyAttribute`: copy staged bytes into `output`.
    /// A missing id copies nothing, as in the original; a short
    /// `output` gets a truncated copy instead of the original's
    /// buffer overrun.
    pub fn decoder_copy_attribute(&self, id: usize, output: &mut [u8]) {
        if let Some(buffer) = self.buffers.get(&(id as u32)) {
            let count = buffer.len().min(output.len());
            output[..count].copy_from_slice(&buffer[..count]);
        }
    }

    /// `decoderReadIndices`: stage face indices converted to the
    /// requested component type. `Float` and unknown types are
    /// rejected with the original's message.
    pub fn decoder_read_indices(&mut self, index_component_type: usize) -> bool {
        let Some(mesh) = self.mesh.as_ref() else {
            return false;
        };
        let faces = mesh.faces.clone();
        match index_component_type {
            component_type::BYTE => {
                self.index_buffer = decode_indices::<i8>(&faces, self.index_count)
            }
            component_type::UNSIGNED_BYTE => {
                self.index_buffer = decode_indices::<u8>(&faces, self.index_count)
            }
            component_type::SHORT => {
                self.index_buffer = decode_indices::<i16>(&faces, self.index_count)
            }
            component_type::UNSIGNED_SHORT => {
                self.index_buffer = decode_indices::<u16>(&faces, self.index_count)
            }
            component_type::UNSIGNED_INT => {
                self.index_buffer = decode_indices::<u32>(&faces, self.index_count)
            }
            _ => {
                self.log.push(format!(
                    "{LOG_PREFIX}Index component type {index_component_type} not supported\n"
                ));
                return false;
            }
        }
        true
    }

    /// `decoderGetIndicesByteLength`.
    pub fn decoder_get_indices_byte_length(&self) -> usize {
        self.index_buffer.len()
    }

    /// `decoderCopyIndices`: copy staged index bytes into `output`
    /// (truncated to fit, where the original trusts the size).
    pub fn decoder_copy_indices(&self, output: &mut [u8]) {
        let count = self.index_buffer.len().min(output.len());
        output[..count].copy_from_slice(&self.index_buffer[..count]);
    }
}

/// Convert one component value into `slot` as the requested glTF
/// component type, little-endian. False for unknown types — the
/// original's `default:` leaves `converted` false.
fn convert_component(value: f64, component_type: usize, slot: &mut [u8]) -> bool {
    match component_type {
        component_type::BYTE => slot.copy_from_slice(&(value as i8).to_le_bytes()),
        component_type::UNSIGNED_BYTE => slot.copy_from_slice(&(value as u8).to_le_bytes()),
        component_type::SHORT => slot.copy_from_slice(&(value as i16).to_le_bytes()),
        component_type::UNSIGNED_SHORT => {
            slot.copy_from_slice(&(value as u16).to_le_bytes())
        }
        component_type::UNSIGNED_INT => slot.copy_from_slice(&(value as u32).to_le_bytes()),
        component_type::FLOAT => slot.copy_from_slice(&(value as f32).to_le_bytes()),
        _ => return false,
    }
    true
}

/// Index element types `decodeIndices<T>` is instantiated with.
trait IndexValue: Copy {
    fn from_point_index(value: u32) -> Self;
    fn write_le(self, slot: &mut [u8]);
}

macro_rules! index_value {
    ($($t:ty),+) => {$(
        impl IndexValue for $t {
            fn from_point_index(value: u32) -> Self {
                value as $t
            }
            fn write_le(self, slot: &mut [u8]) {
                slot.copy_from_slice(&self.to_le_bytes());
            }
        }
    )+};
}
index_value!(i8, u8, i16, u16, u32);

/// Counterpart of the `decodeIndices<T>` template: flatten faces
/// into `index_count` values of `T`, little-endian. Narrowing
/// casts wrap, as the original's assignments do.
fn decode_indices<T: IndexValue>(faces: &[[u32; 3]], index_count: u32) -> Vec<u8> {
    let element = std::mem::size_of::<T>();
    let mut decoded = vec![0u8; index_count as usize * element];
    for (face_index, face) in faces.iter().enumerate() {
        for corner in 0..3 {
            let offset = (face_index * 3 + corner) * element;
            T::from_point_index(face[corner])
                .write_le(&mut decoded[offset..offset + element]);
        }
    }
    decoded
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeBackend {
        result: Result<Mesh, String>,
    }

    impl DracoDecodeBackend for FakeBackend {
        fn decode_mesh_from_buffer(&mut self, _data: &[u8]) -> Result<Mesh, String> {
            self.result.clone()
        }
    }

    fn sample_mesh() -> Mesh {
        let mut attributes = BTreeMap::new();
        attributes.insert(
            0,
            PointAttribute {
                normalized: false,
                values: vec![
                    vec![0.0, 0.0, 0.0],
                    vec![1.0, 0.0, 0.0],
                    vec![0.0, 1.0, 0.0],
                ],
            },
        );
        attributes.insert(
            5,
            PointAttribute {
                normalized: true,
                values: vec![vec![255.0, 0.0], vec![0.0, 128.0], vec![64.0, 64.0]],
            },
        );
        Mesh {
            num_points: 3,
            faces: vec![[0, 1, 2]],
            attributes,
        }
    }

    fn decoded() -> Decoder {
        let mut decoder = Decoder::new();
        let mut backend = FakeBackend {
            result: Ok(sample_mesh()),
        };
        assert!(decoder.decoder_decode(&mut backend, &[1, 2, 3, 4]));
        decoder
    }

    #[test]
    fn decode_success_counts_and_log() {
        let decoder = decoded();
        assert_eq!(decoder.decoder_get_vertex_count(), 3);
        assert_eq!(decoder.decoder_get_index_count(), 3);
        assert_eq!(
            decoder.log,
            vec!["DracoDecoder | Decoded 3 vertices, 3 indices\n".to_string()]
        );
        assert_eq!(
            decoder.actions,
            vec![Action::DecodeMeshFromBuffer { byte_length: 4 }]
        );
    }

    #[test]
    fn decode_failure_keeps_previous_state() {
        let mut decoder = decoded();
        let mut backend = FakeBackend {
            result: Err("bad bitstream".to_string()),
        };
        assert!(!decoder.decoder_decode(&mut backend, &[]));
        assert_eq!(decoder.decoder_get_vertex_count(), 3);
        assert_eq!(
            decoder.log.last().unwrap(),
            "DracoDecoder | Error during Draco decoding: bad bitstream\n"
        );
    }

    #[test]
    fn attribute_normalized_lookup() {
        let decoder = decoded();
        assert!(!decoder.decoder_attribute_is_normalized(0));
        assert!(decoder.decoder_attribute_is_normalized(5));
        assert!(!decoder.decoder_attribute_is_normalized(99));
        assert!(!Decoder::new().decoder_attribute_is_normalized(0));
    }

    #[test]
    fn read_and_copy_float_attribute() {
        let mut decoder = decoded();
        assert!(decoder.decoder_read_attribute(0, component_type::FLOAT, "VEC3"));
        assert_eq!(decoder.decoder_get_attribute_byte_length(0), 3 * 12);
        let mut out = vec![0u8; 36];
        decoder.decoder_copy_attribute(0, &mut out);
        let floats: Vec<f32> = out
            .chunks_exact(4)
            .map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap()))
            .collect();
        assert_eq!(floats, vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
        // Unread attribute: length 0, copy is a no-op.
        assert_eq!(decoder.decoder_get_attribute_byte_length(7), 0);
        let mut untouched = [9u8; 4];
        decoder.decoder_copy_attribute(7, &mut untouched);
        assert_eq!(untouched, [9u8; 4]);
    }

    #[test]
    fn read_attribute_converts_to_byte() {
        let mut decoder = decoded();
        assert!(decoder.decoder_read_attribute(5, component_type::UNSIGNED_BYTE, "VEC2"));
        assert_eq!(decoder.decoder_get_attribute_byte_length(5), 6);
        let mut out = [0u8; 6];
        decoder.decoder_copy_attribute(5, &mut out);
        assert_eq!(out, [255, 0, 0, 128, 64, 64]);
    }

    #[test]
    fn read_missing_attribute_logs_and_fails() {
        let mut decoder = decoded();
        assert!(!decoder.decoder_read_attribute(42, component_type::FLOAT, "VEC3"));
        assert_eq!(
            decoder.log.last().unwrap(),
            "DracoDecoder | Attribute with id=42 does not exist in Draco data\n"
        );
        assert_eq!(decoder.decoder_get_attribute_byte_length(42), 0);
    }

    #[test]
    fn read_attribute_bad_component_type_fails_conversion() {
        let mut decoder = decoded();
        assert!(!decoder.decoder_read_attribute(0, 5124, "VEC3"));
        assert!(decoder.log.last().unwrap().contains(
            "Failed to convert Draco attribute type to glTF accessor type \
             for attribute with id=0"
        ));
    }

    #[test]
    fn read_indices_each_width() {
        let mut decoder = decoded();
        assert!(decoder.decoder_read_indices(component_type::UNSIGNED_SHORT));
        assert_eq!(decoder.decoder_get_indices_byte_length(), 6);
        let mut out = [0u8; 6];
        decoder.decoder_copy_indices(&mut out);
        assert_eq!(out, [0, 0, 1, 0, 2, 0]);

        assert!(decoder.decoder_read_indices(component_type::UNSIGNED_INT));
        assert_eq!(decoder.decoder_get_indices_byte_length(), 12);
        let mut out32 = [0u8; 12];
        decoder.decoder_copy_indices(&mut out32);
        assert_eq!(&out32[4..8], &1u32.to_le_bytes());

        assert!(decoder.decoder_read_indices(component_type::BYTE));
        assert_eq!(decoder.decoder_get_indices_byte_length(), 3);
    }

    #[test]
    fn read_indices_float_rejected() {
        let mut decoder = decoded();
        assert!(!decoder.decoder_read_indices(component_type::FLOAT));
        assert_eq!(
            decoder.log.last().unwrap(),
            "DracoDecoder | Index component type 5126 not supported\n"
        );
    }
}
