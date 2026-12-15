//! Rust counterpart of upstream Blender file
//! `intern/draco_bridge/intern/encoder.cpp`.
//!
//! Implements the encoder C ABI declared in `encoder.h`: build a
//! mesh from raw glTF-typed index/attribute buffers, configure
//! compression level and per-semantic quantization, encode to a
//! Draco bitstream, and copy it out. Diagnostics go to stdout in
//! the original, prefixed `DracoEncoder | `; here they are recorded
//! in the encoder's log with the same wording, including the raw
//! size bookkeeping behind the compression-ratio line.
//!
//! Omission: the Draco library calls themselves —
//! `draco::Encoder::EncodeMeshToBuffer` and the `draco::Mesh`
//! attribute storage — are behind the [`DracoEncodeBackend`]
//! stand-in trait and a stand-in mesh. The encode request captures
//! every option the original sets on the Draco encoder (speed from
//! compression level, quantization per semantic, tracked encoded
//! properties, sequential encoding when triangle order is
//! preserved), so the configuration logic is real and observable.
//! Input buffers are read little-endian, matching the platforms the
//! bridge ships on.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/draco_bridge/intern/encoder.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 249;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: draco::Encoder::EncodeMeshToBuffer and draco::Mesh attribute storage via DracoEncodeBackend stand-in trait over a stand-in mesh; option mapping, buffer ingestion, raw-size bookkeeping and log wording are real";

/// Prefix of every diagnostic the original prints.
pub const LOG_PREFIX: &str = "DracoEncoder | ";

/// Default compression level (`compressionLevel = 7`).
pub const DEFAULT_COMPRESSION_LEVEL: u32 = 7;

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

/// Quantization bits per attribute semantic, with the original's
/// defaults: position 14, normal 10, uv 12, color 10, generic 12.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quantization {
    pub position: u32,
    pub normal: u32,
    pub uv: u32,
    pub color: u32,
    pub generic: u32,
}

impl Default for Quantization {
    fn default() -> Self {
        Self {
            position: 14,
            normal: 10,
            uv: 12,
            color: 10,
            generic: 12,
        }
    }
}

/// `draco::GeometryAttribute::Type`: the semantic an attribute name
/// maps to for quantization purposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttributeSemantics {
    Position,
    Normal,
    TexCoord,
    Color,
    Generic,
}

/// Counterpart of `getAttributeSemantics`: exact matches for
/// `POSITION`/`NORMAL`, prefix matches for `TEXCOORD`/`COLOR`
/// (so `TEXCOORD_0` and `COLOR_1` classify correctly), everything
/// else generic. Case-sensitive, like the original.
pub fn get_attribute_semantics(attribute: &str) -> AttributeSemantics {
    if attribute == "POSITION" {
        AttributeSemantics::Position
    } else if attribute == "NORMAL" {
        AttributeSemantics::Normal
    } else if attribute.starts_with("TEXCOORD") {
        AttributeSemantics::TexCoord
    } else if attribute.starts_with("COLOR") {
        AttributeSemantics::Color
    } else {
        AttributeSemantics::Generic
    }
}

/// `draco::DataType` values the bridge maps glTF component types
/// to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataType {
    Invalid,
    Int8,
    UInt8,
    Int16,
    UInt16,
    UInt32,
    Float32,
}

/// Counterpart of `getDataType`.
pub fn get_data_type(component_type: usize) -> DataType {
    match component_type {
        component_type::BYTE => DataType::Int8,
        component_type::UNSIGNED_BYTE => DataType::UInt8,
        component_type::SHORT => DataType::Int16,
        component_type::UNSIGNED_SHORT => DataType::UInt16,
        component_type::UNSIGNED_INT => DataType::UInt32,
        component_type::FLOAT => DataType::Float32,
        _ => DataType::Invalid,
    }
}

/// One attribute added to the stand-in mesh: its semantics, data
/// type, component count, normalized flag, and the raw per-vertex
/// bytes copied in by `encoderSetAttribute`. The original keeps a
/// `draco::DataBuffer` per attribute alive in a vector alongside
/// the mesh; the bytes here play that role.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeshAttribute {
    pub semantics: AttributeSemantics,
    pub data_type: DataType,
    pub num_components: usize,
    pub normalized: bool,
    pub stride: usize,
    pub data: Vec<u8>,
}

/// Stand-in for `draco::Mesh` on the encode side.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Mesh {
    pub num_points: u32,
    pub faces: Vec<[u32; 3]>,
    pub attributes: Vec<MeshAttribute>,
}

/// Encoding method: Draco's default (edge-breaker) or sequential,
/// selected when triangle order must be preserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EncodingMethod {
    Default,
    /// `draco::MESH_SEQUENTIAL_ENCODING`
    Sequential,
}

/// Everything the original configures on `draco::Encoder` before
/// `EncodeMeshToBuffer`, captured as one request for the backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodeRequest {
    /// `SetSpeedOptions(speed, speed)` with
    /// `speed = 10 - compression_level`.
    pub speed: i32,
    /// `SetAttributeQuantization` per semantic, in the original's
    /// call order: position, normal, tex-coord, color, generic.
    pub quantization: [(AttributeSemantics, u32); 5],
    /// `SetTrackEncodedProperties(true)`, always set so the encoded
    /// counts can be reported afterwards.
    pub track_encoded_properties: bool,
    pub encoding_method: EncodingMethod,
    /// The mesh to encode.
    pub mesh: Mesh,
}

/// What a successful encode produces: the bitstream plus the
/// tracked encoded point/face counts
/// (`num_encoded_points` / `num_encoded_faces`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodeOutcome {
    pub buffer: Vec<u8>,
    pub encoded_points: u32,
    pub encoded_faces: u32,
}

/// The Draco encoding entry point, as a stand-in trait. `Err`
/// carries the Draco status error message the original prints.
pub trait DracoEncodeBackend {
    fn encode_mesh_to_buffer(
        &mut self,
        request: &EncodeRequest,
    ) -> Result<EncodeOutcome, String>;
}

/// An external call the original makes into the Draco library,
/// recorded instead of executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// `draco::Encoder::EncodeMeshToBuffer(mesh, &encoderBuffer)`
    /// with the options captured in the request.
    EncodeMeshToBuffer { speed: i32, method: EncodingMethod },
}

/// Counterpart of the original's `struct Encoder`.
#[derive(Debug, Clone)]
pub struct Encoder {
    pub mesh: Mesh,
    pub encoded_vertices: u32,
    pub encoded_indices: u32,
    /// The encoded bitstream (`encoderBuffer`).
    pub encoder_buffer: Vec<u8>,
    pub compression_level: u32,
    /// Sum of raw index/attribute bytes fed in, for the
    /// compression-ratio log line.
    pub raw_size: usize,
    pub quantization: Quantization,
    /// Diagnostics the original prints to stdout, prefix included.
    pub log: Vec<String>,
    /// Recorded Draco library calls.
    pub actions: Vec<Action>,
}

impl Encoder {
    /// `encoderCreate`: an encoder for a mesh of `vertex_count`
    /// points, with default compression level and quantization.
    /// (`encoderRelease` is dropping it.)
    pub fn new(vertex_count: u32) -> Self {
        Self {
            mesh: Mesh {
                num_points: vertex_count,
                faces: Vec::new(),
                attributes: Vec::new(),
            },
            encoded_vertices: 0,
            encoded_indices: 0,
            encoder_buffer: Vec::new(),
            compression_level: DEFAULT_COMPRESSION_LEVEL,
            raw_size: 0,
            quantization: Quantization::default(),
            log: Vec::new(),
            actions: Vec::new(),
        }
    }

    /// `encoderSetCompressionLevel`.
    pub fn encoder_set_compression_level(&mut self, compression_level: u32) {
        self.compression_level = compression_level;
    }

    /// `encoderSetQuantizationBits`.
    pub fn encoder_set_quantization_bits(
        &mut self,
        position: u32,
        normal: u32,
        uv: u32,
        color: u32,
        generic: u32,
    ) {
        self.quantization = Quantization {
            position,
            normal,
            uv,
            color,
            generic,
        };
    }

    /// `encoderEncode`: log the triangle-order choice, configure
    /// the Draco encoder from the current settings, and encode.
    /// On success the encoded counts are cached and the summary
    /// line (including compression ratio) logged; on failure the
    /// error is logged and false returned.
    pub fn encoder_encode(
        &mut self,
        backend: &mut impl DracoEncodeBackend,
        preserve_triangle_order: u8,
    ) -> bool {
        self.log.push(format!(
            "{LOG_PREFIX}Preserve triangle order: {}\n",
            if preserve_triangle_order != 0 {
                "yes"
            } else {
                "no"
            }
        ));

        let speed = 10 - self.compression_level as i32;
        let request = EncodeRequest {
            speed,
            quantization: [
                (AttributeSemantics::Position, self.quantization.position),
                (AttributeSemantics::Normal, self.quantization.normal),
                (AttributeSemantics::TexCoord, self.quantization.uv),
                (AttributeSemantics::Color, self.quantization.color),
                (AttributeSemantics::Generic, self.quantization.generic),
            ],
            track_encoded_properties: true,
            encoding_method: if preserve_triangle_order != 0 {
                EncodingMethod::Sequential
            } else {
                EncodingMethod::Default
            },
            mesh: self.mesh.clone(),
        };
        self.actions.push(Action::EncodeMeshToBuffer {
            speed,
            method: request.encoding_method,
        });

        match backend.encode_mesh_to_buffer(&request) {
            Ok(outcome) => {
                self.encoded_vertices = outcome.encoded_points;
                self.encoded_indices = outcome.encoded_faces * 3;
                self.encoder_buffer = outcome.buffer;
                let encoded_size = self.encoder_buffer.len();
                let compression_ratio =
                    self.raw_size as f32 / encoded_size as f32;
                self.log.push(format!(
                    "{LOG_PREFIX}Encoded {} vertices, {} indices, raw size: {}, \
                     encoded size: {}, compression ratio: {:.2}\n",
                    self.encoded_vertices,
                    self.encoded_indices,
                    self.raw_size,
                    encoded_size,
                    compression_ratio
                ));
                true
            }
            Err(error_msg) => {
                self.log.push(format!(
                    "{LOG_PREFIX}Error during Draco encoding: {error_msg}\n"
                ));
                false
            }
        }
    }

    /// `encoderGetEncodedVertexCount`.
    pub fn encoder_get_encoded_vertex_count(&self) -> u32 {
        self.encoded_vertices
    }

    /// `encoderGetEncodedIndexCount`.
    pub fn encoder_get_encoded_index_count(&self) -> u32 {
        self.encoded_indices
    }

    /// `encoderGetByteLength`.
    pub fn encoder_get_byte_length(&self) -> u64 {
        self.encoder_buffer.len() as u64
    }

    /// `encoderCopy`: copy the bitstream into `data` (truncated to
    /// fit, where the original trusts the size).
    pub fn encoder_copy(&self, data: &mut [u8]) {
        let count = self.encoder_buffer.len().min(data.len());
        data[..count].copy_from_slice(&self.encoder_buffer[..count]);
    }

    /// `encoderSetIndices`: read `index_count` indices of the given
    /// component type from the raw buffer and set the mesh faces
    /// (`index_count / 3` faces; a remainder is dropped, as in the
    /// original). Unsupported types log the original's message and
    /// change nothing. A short buffer reads missing values as 0
    /// where the original would read out of bounds.
    pub fn encoder_set_indices(
        &mut self,
        index_component_type: usize,
        index_count: u32,
        indices: &[u8],
    ) {
        match index_component_type {
            component_type::BYTE => self.encode_indices::<i8>(index_count, indices),
            component_type::UNSIGNED_BYTE => {
                self.encode_indices::<u8>(index_count, indices)
            }
            component_type::SHORT => self.encode_indices::<i16>(index_count, indices),
            component_type::UNSIGNED_SHORT => {
                self.encode_indices::<u16>(index_count, indices)
            }
            component_type::UNSIGNED_INT => {
                self.encode_indices::<u32>(index_count, indices)
            }
            _ => {
                self.log.push(format!(
                    "{LOG_PREFIX}Index component type {index_component_type} not supported\n"
                ));
            }
        }
    }

    /// Counterpart of the `encodeIndices<T>` template.
    fn encode_indices<T: IndexValue>(&mut self, index_count: u32, indices: &[u8]) {
        let face_count = (index_count / 3) as usize;
        self.mesh.faces = vec![[0; 3]; face_count];
        self.raw_size += index_count as usize * std::mem::size_of::<T>();
        for face in 0..face_count {
            for corner in 0..3 {
                self.mesh.faces[face][corner] =
                    T::read_le(indices, face * 3 + corner).to_point_index();
            }
        }
    }

    /// `encoderSetAttribute`: add a named attribute from a raw
    /// per-vertex buffer and return its id (sequential from 0, as
    /// Draco assigns). The buffer is copied value by value
    /// (`SetAttributeValue` per point) and kept alive with the
    /// mesh; `raw_size` grows by `vertex_count * stride`.
    pub fn encoder_set_attribute(
        &mut self,
        attribute_name: &str,
        component_type: usize,
        data_type: &str,
        data: &[u8],
        normalized: bool,
    ) -> u32 {
        let count = self.mesh.num_points as usize;
        let component_count = get_number_of_components(data_type);
        let stride = get_attribute_stride(component_type, data_type);

        let mut copied = vec![0u8; count * stride];
        for point in 0..count {
            // A short buffer reads as zeros where the original
            // would read out of bounds.
            let start = point * stride;
            if start < data.len() {
                let take = stride.min(data.len() - start);
                copied[start..start + take].copy_from_slice(&data[start..start + take]);
            }
        }

        let id = self.mesh.attributes.len() as u32;
        self.mesh.attributes.push(MeshAttribute {
            semantics: get_attribute_semantics(attribute_name),
            data_type: get_data_type(component_type),
            num_components: component_count,
            normalized,
            stride,
            data: copied,
        });
        self.raw_size += count * stride;
        id
    }
}

/// Index element types `encodeIndices<T>` is instantiated with.
trait IndexValue: Copy {
    fn read_le(bytes: &[u8], index: usize) -> Self;
    fn to_point_index(self) -> u32;
}

macro_rules! index_value {
    ($($t:ty),+) => {$(
        impl IndexValue for $t {
            fn read_le(bytes: &[u8], index: usize) -> Self {
                let size = std::mem::size_of::<$t>();
                let start = index * size;
                let mut buffer = [0u8; 4];
                if start < bytes.len() {
                    let take = size.min(bytes.len() - start);
                    buffer[..take].copy_from_slice(&bytes[start..start + take]);
                }
                <$t>::from_le_bytes(buffer[..size].try_into().unwrap())
            }
            fn to_point_index(self) -> u32 {
                self as u32
            }
        }
    )+};
}
index_value!(i8, u8, i16, u16, u32);

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeBackend {
        result: Result<EncodeOutcome, String>,
        last_request: Option<EncodeRequest>,
    }

    impl DracoEncodeBackend for FakeBackend {
        fn encode_mesh_to_buffer(
            &mut self,
            request: &EncodeRequest,
        ) -> Result<EncodeOutcome, String> {
            self.last_request = Some(request.clone());
            self.result.clone()
        }
    }

    fn ok_backend() -> FakeBackend {
        FakeBackend {
            result: Ok(EncodeOutcome {
                buffer: vec![0x44, 0x52, 0x41, 0x43, 0x4f],
                encoded_points: 3,
                encoded_faces: 1,
            }),
            last_request: None,
        }
    }

    #[test]
    fn defaults() {
        let encoder = Encoder::new(3);
        assert_eq!(encoder.compression_level, 7);
        assert_eq!(
            encoder.quantization,
            Quantization {
                position: 14,
                normal: 10,
                uv: 12,
                color: 10,
                generic: 12
            }
        );
        assert_eq!(encoder.encoder_get_byte_length(), 0);
        assert_eq!(encoder.encoder_get_encoded_vertex_count(), 0);
        assert_eq!(encoder.encoder_get_encoded_index_count(), 0);
    }

    #[test]
    fn semantics_and_data_types() {
        assert_eq!(get_attribute_semantics("POSITION"), AttributeSemantics::Position);
        assert_eq!(get_attribute_semantics("NORMAL"), AttributeSemantics::Normal);
        assert_eq!(
            get_attribute_semantics("TEXCOORD_0"),
            AttributeSemantics::TexCoord
        );
        assert_eq!(get_attribute_semantics("COLOR_1"), AttributeSemantics::Color);
        assert_eq!(
            get_attribute_semantics("JOINTS_0"),
            AttributeSemantics::Generic
        );
        assert_eq!(
            get_attribute_semantics("position"),
            AttributeSemantics::Generic
        );
        assert_eq!(get_data_type(5120), DataType::Int8);
        assert_eq!(get_data_type(5126), DataType::Float32);
        assert_eq!(get_data_type(5124), DataType::Invalid);
    }

    #[test]
    fn set_indices_and_attribute_raw_size() {
        let mut encoder = Encoder::new(3);
        let indices: Vec<u8> = [0u32, 1, 2]
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        encoder.encoder_set_indices(component_type::UNSIGNED_INT, 3, &indices);
        assert_eq!(encoder.mesh.faces, vec![[0, 1, 2]]);
        assert_eq!(encoder.raw_size, 12);

        let positions = [0u8; 36];
        let id = encoder.encoder_set_attribute(
            "POSITION",
            component_type::FLOAT,
            "VEC3",
            &positions,
            false,
        );
        assert_eq!(id, 0);
        assert_eq!(encoder.raw_size, 12 + 36);
        assert_eq!(
            encoder.mesh.attributes[0].semantics,
            AttributeSemantics::Position
        );
        assert_eq!(encoder.mesh.attributes[0].stride, 12);
        assert_eq!(encoder.mesh.attributes[0].num_components, 3);
    }

    #[test]
    fn set_indices_drops_remainder_and_rejects_float() {
        let mut encoder = Encoder::new(4);
        encoder.encoder_set_indices(component_type::UNSIGNED_BYTE, 4, &[0, 1, 2, 3]);
        assert_eq!(encoder.mesh.faces, vec![[0, 1, 2]]);
        assert_eq!(encoder.raw_size, 4);
        encoder.encoder_set_indices(component_type::FLOAT, 3, &[0; 12]);
        assert_eq!(
            encoder.log.last().unwrap(),
            "DracoEncoder | Index component type 5126 not supported\n"
        );
        assert_eq!(encoder.mesh.faces, vec![[0, 1, 2]]);
    }

    #[test]
    fn encode_success_request_and_log() {
        let mut encoder = Encoder::new(3);
        encoder.encoder_set_indices(component_type::UNSIGNED_BYTE, 3, &[0, 1, 2]);
        encoder.encoder_set_attribute(
            "POSITION",
            component_type::FLOAT,
            "VEC3",
            &[0u8; 36],
            false,
        );
        let mut backend = ok_backend();
        assert!(encoder.encoder_encode(&mut backend, 1));
        let request = backend.last_request.unwrap();
        assert_eq!(request.speed, 3);
        assert_eq!(request.encoding_method, EncodingMethod::Sequential);
        assert!(request.track_encoded_properties);
        assert_eq!(
            request.quantization[0],
            (AttributeSemantics::Position, 14)
        );
        assert_eq!(request.quantization[2], (AttributeSemantics::TexCoord, 12));
        assert_eq!(encoder.encoder_get_encoded_vertex_count(), 3);
        assert_eq!(encoder.encoder_get_encoded_index_count(), 3);
        assert_eq!(encoder.encoder_get_byte_length(), 5);
        let mut out = [0u8; 5];
        encoder.encoder_copy(&mut out);
        assert_eq!(out, [0x44, 0x52, 0x41, 0x43, 0x4f]);
        assert_eq!(
            encoder.log[0],
            "DracoEncoder | Preserve triangle order: yes\n"
        );
        // Raw size 3 + 36 = 39, encoded 5, ratio 7.80.
        assert_eq!(
            encoder.log[1],
            "DracoEncoder | Encoded 3 vertices, 3 indices, raw size: 39, \
             encoded size: 5, compression ratio: 7.80\n"
        );
    }

    #[test]
    fn encode_options_follow_settings() {
        let mut encoder = Encoder::new(3);
        encoder.encoder_set_compression_level(10);
        encoder.encoder_set_quantization_bits(16, 12, 14, 8, 10);
        let mut backend = ok_backend();
        assert!(encoder.encoder_encode(&mut backend, 0));
        let request = backend.last_request.unwrap();
        assert_eq!(request.speed, 0);
        assert_eq!(request.encoding_method, EncodingMethod::Default);
        assert_eq!(
            request.quantization,
            [
                (AttributeSemantics::Position, 16),
                (AttributeSemantics::Normal, 12),
                (AttributeSemantics::TexCoord, 14),
                (AttributeSemantics::Color, 8),
                (AttributeSemantics::Generic, 10),
            ]
        );
        assert_eq!(
            encoder.log[0],
            "DracoEncoder | Preserve triangle order: no\n"
        );
    }

    #[test]
    fn encode_failure_logs_error() {
        let mut encoder = Encoder::new(3);
        let mut backend = FakeBackend {
            result: Err("no faces".to_string()),
            last_request: None,
        };
        assert!(!encoder.encoder_encode(&mut backend, 0));
        assert_eq!(
            encoder.log.last().unwrap(),
            "DracoEncoder | Error during Draco encoding: no faces\n"
        );
        assert_eq!(encoder.encoder_get_byte_length(), 0);
    }
}
