//! Rust counterpart of upstream Blender file
//! `intern/meshoptimizer_bridge/intern/encoder.cpp`.
//!
//! Every exported encoder function is a one-line forward to the
//! matching `meshopt_*` function. Those external calls are recorded
//! as [`EncodeAction`]s on a bridge stand-in and dispatched to a
//! [`MeshoptEncoder`] backend; the default stand-in backend reports
//! conservative size bounds and writes nothing, so the forwarding
//! logic (argument order, the exponent-mode cast, return values) is
//! fully expressed without the external library. Self-contained
//! (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/meshoptimizer_bridge/intern/encoder.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 78;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: meshopt_encode* external calls recorded as actions over stand-in backend";

/// Exponent encoding mode, mirroring `encodeExpMode` in the header;
/// the original casts it straight to `meshopt_EncodeExpMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum EncodeExpMode {
    Separate = 0,
    SharedVector = 1,
    SharedComponent = 2,
    Clamped = 3,
}

/// One recorded forward to the external meshoptimizer library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeAction {
    EncodeIndexVersion { version: i32 },
    EncodeVertexVersion { version: i32 },
    EncodeIndexBufferBound { index_count: usize, vertex_count: usize },
    EncodeIndexBuffer { buffer_size: usize, index_count: usize },
    EncodeVertexBufferBound { vertex_count: usize, vertex_size: usize },
    EncodeVertexBuffer { buffer_size: usize, vertex_count: usize, vertex_size: usize },
    EncodeIndexSequenceBound { index_count: usize, vertex_count: usize },
    EncodeIndexSequence { buffer_size: usize, index_count: usize },
    EncodeFilterOct { count: usize, stride: usize, bits: i32 },
    EncodeFilterQuat { count: usize, stride: usize, bits: i32 },
    EncodeFilterExp { count: usize, stride: usize, bits: i32, mode: EncodeExpMode },
}

impl EncodeAction {
    /// Name of the external `meshopt_*` function this forwards to.
    pub fn external_name(&self) -> &'static str {
        match self {
            EncodeAction::EncodeIndexVersion { .. } => "meshopt_encodeIndexVersion",
            EncodeAction::EncodeVertexVersion { .. } => "meshopt_encodeVertexVersion",
            EncodeAction::EncodeIndexBufferBound { .. } => "meshopt_encodeIndexBufferBound",
            EncodeAction::EncodeIndexBuffer { .. } => "meshopt_encodeIndexBuffer",
            EncodeAction::EncodeVertexBufferBound { .. } => "meshopt_encodeVertexBufferBound",
            EncodeAction::EncodeVertexBuffer { .. } => "meshopt_encodeVertexBuffer",
            EncodeAction::EncodeIndexSequenceBound { .. } => "meshopt_encodeIndexSequenceBound",
            EncodeAction::EncodeIndexSequence { .. } => "meshopt_encodeIndexSequence",
            EncodeAction::EncodeFilterOct { .. } => "meshopt_encodeFilterOct",
            EncodeAction::EncodeFilterQuat { .. } => "meshopt_encodeFilterQuat",
            EncodeAction::EncodeFilterExp { .. } => "meshopt_encodeFilterExp",
        }
    }
}

/// Stand-in for the external meshoptimizer encoder entry points.
/// Buffers are slices; encode functions return bytes written (0 on
/// failure), bounds return the worst-case encoded size.
pub trait MeshoptEncoder {
    fn encode_index_version(&mut self, version: i32);
    fn encode_vertex_version(&mut self, version: i32);
    fn encode_index_buffer_bound(&mut self, index_count: usize, vertex_count: usize) -> usize;
    fn encode_index_buffer(
        &mut self,
        buffer: &mut [u8],
        indices: &[u32],
    ) -> usize;
    fn encode_vertex_buffer_bound(&mut self, vertex_count: usize, vertex_size: usize) -> usize;
    fn encode_vertex_buffer(
        &mut self,
        buffer: &mut [u8],
        vertices: &[u8],
        vertex_count: usize,
        vertex_size: usize,
    ) -> usize;
    fn encode_index_sequence_bound(&mut self, index_count: usize, vertex_count: usize) -> usize;
    fn encode_index_sequence(&mut self, buffer: &mut [u8], indices: &[u32]) -> usize;
    fn encode_filter_oct(&mut self, destination: &mut [u8], count: usize, stride: usize, bits: i32, data: &[f32]);
    fn encode_filter_quat(&mut self, destination: &mut [u8], count: usize, stride: usize, bits: i32, data: &[f32]);
    fn encode_filter_exp(
        &mut self,
        destination: &mut [u8],
        count: usize,
        stride: usize,
        bits: i32,
        data: &[f32],
        mode: EncodeExpMode,
    );
}

/// Default stand-in backend: records nothing itself, reports
/// uncompressed-size bounds (a safe over-estimate) and encodes as a
/// plain copy truncated to the destination, so callers exercising
/// the bridge get deterministic sizes without the real codec.
#[derive(Debug, Default, Clone, Copy)]
pub struct StandInEncoder {
    pub index_version: i32,
    pub vertex_version: i32,
}

impl MeshoptEncoder for StandInEncoder {
    fn encode_index_version(&mut self, version: i32) {
        self.index_version = version;
    }
    fn encode_vertex_version(&mut self, version: i32) {
        self.vertex_version = version;
    }
    fn encode_index_buffer_bound(&mut self, index_count: usize, _vertex_count: usize) -> usize {
        index_count * 4
    }
    fn encode_index_buffer(&mut self, buffer: &mut [u8], indices: &[u32]) -> usize {
        let needed = indices.len() * 4;
        if buffer.len() < needed {
            return 0;
        }
        for (i, index) in indices.iter().enumerate() {
            buffer[i * 4..i * 4 + 4].copy_from_slice(&index.to_le_bytes());
        }
        needed
    }
    fn encode_vertex_buffer_bound(&mut self, vertex_count: usize, vertex_size: usize) -> usize {
        vertex_count * vertex_size
    }
    fn encode_vertex_buffer(
        &mut self,
        buffer: &mut [u8],
        vertices: &[u8],
        vertex_count: usize,
        vertex_size: usize,
    ) -> usize {
        let needed = vertex_count * vertex_size;
        if buffer.len() < needed || vertices.len() < needed {
            return 0;
        }
        buffer[..needed].copy_from_slice(&vertices[..needed]);
        needed
    }
    fn encode_index_sequence_bound(&mut self, index_count: usize, _vertex_count: usize) -> usize {
        index_count * 4
    }
    fn encode_index_sequence(&mut self, buffer: &mut [u8], indices: &[u32]) -> usize {
        self.encode_index_buffer(buffer, indices)
    }
    fn encode_filter_oct(&mut self, _d: &mut [u8], _c: usize, _s: usize, _b: i32, _data: &[f32]) {}
    fn encode_filter_quat(&mut self, _d: &mut [u8], _c: usize, _s: usize, _b: i32, _data: &[f32]) {}
    fn encode_filter_exp(
        &mut self,
        _d: &mut [u8],
        _c: usize,
        _s: usize,
        _b: i32,
        _data: &[f32],
        _mode: EncodeExpMode,
    ) {
    }
}

/// The bridge: exported functions record an action, then forward to
/// the backend exactly as the original forwards to `meshopt_*`.
#[derive(Debug)]
pub struct EncoderBridge<B: MeshoptEncoder> {
    pub backend: B,
    pub actions: Vec<EncodeAction>,
}

impl<B: MeshoptEncoder> EncoderBridge<B> {
    pub fn new(backend: B) -> Self {
        EncoderBridge {
            backend,
            actions: Vec::new(),
        }
    }

    /// `encodeIndexVersion`.
    pub fn encode_index_version(&mut self, version: i32) {
        self.actions.push(EncodeAction::EncodeIndexVersion { version });
        self.backend.encode_index_version(version);
    }

    /// `encodeVertexVersion`.
    pub fn encode_vertex_version(&mut self, version: i32) {
        self.actions.push(EncodeAction::EncodeVertexVersion { version });
        self.backend.encode_vertex_version(version);
    }

    /// `encodeIndexBufferBound`.
    pub fn encode_index_buffer_bound(&mut self, index_count: usize, vertex_count: usize) -> usize {
        self.actions.push(EncodeAction::EncodeIndexBufferBound {
            index_count,
            vertex_count,
        });
        self.backend
            .encode_index_buffer_bound(index_count, vertex_count)
    }

    /// `encodeIndexBuffer`: returns bytes written.
    pub fn encode_index_buffer(&mut self, buffer: &mut [u8], indices: &[u32]) -> usize {
        self.actions.push(EncodeAction::EncodeIndexBuffer {
            buffer_size: buffer.len(),
            index_count: indices.len(),
        });
        self.backend.encode_index_buffer(buffer, indices)
    }

    /// `encodeVertexBufferBound`.
    pub fn encode_vertex_buffer_bound(&mut self, vertex_count: usize, vertex_size: usize) -> usize {
        self.actions.push(EncodeAction::EncodeVertexBufferBound {
            vertex_count,
            vertex_size,
        });
        self.backend
            .encode_vertex_buffer_bound(vertex_count, vertex_size)
    }

    /// `encodeVertexBuffer`: returns bytes written.
    pub fn encode_vertex_buffer(
        &mut self,
        buffer: &mut [u8],
        vertices: &[u8],
        vertex_count: usize,
        vertex_size: usize,
    ) -> usize {
        self.actions.push(EncodeAction::EncodeVertexBuffer {
            buffer_size: buffer.len(),
            vertex_count,
            vertex_size,
        });
        self.backend
            .encode_vertex_buffer(buffer, vertices, vertex_count, vertex_size)
    }

    /// `encodeIndexSequenceBound`.
    pub fn encode_index_sequence_bound(&mut self, index_count: usize, vertex_count: usize) -> usize {
        self.actions.push(EncodeAction::EncodeIndexSequenceBound {
            index_count,
            vertex_count,
        });
        self.backend
            .encode_index_sequence_bound(index_count, vertex_count)
    }

    /// `encodeIndexSequence`: returns bytes written.
    pub fn encode_index_sequence(&mut self, buffer: &mut [u8], indices: &[u32]) -> usize {
        self.actions.push(EncodeAction::EncodeIndexSequence {
            buffer_size: buffer.len(),
            index_count: indices.len(),
        });
        self.backend.encode_index_sequence(buffer, indices)
    }

    /// `encodeFilterOct`.
    pub fn encode_filter_oct(
        &mut self,
        destination: &mut [u8],
        count: usize,
        stride: usize,
        bits: i32,
        data: &[f32],
    ) {
        self.actions.push(EncodeAction::EncodeFilterOct { count, stride, bits });
        self.backend
            .encode_filter_oct(destination, count, stride, bits, data);
    }

    /// `encodeFilterQuat`.
    pub fn encode_filter_quat(
        &mut self,
        destination: &mut [u8],
        count: usize,
        stride: usize,
        bits: i32,
        data: &[f32],
    ) {
        self.actions
            .push(EncodeAction::EncodeFilterQuat { count, stride, bits });
        self.backend
            .encode_filter_quat(destination, count, stride, bits, data);
    }

    /// `encodeFilterExp`: the mode is cast to the external enum,
    /// which the shared `#[repr(i32)]` values make a no-op here.
    pub fn encode_filter_exp(
        &mut self,
        destination: &mut [u8],
        count: usize,
        stride: usize,
        bits: i32,
        data: &[f32],
        mode: EncodeExpMode,
    ) {
        self.actions.push(EncodeAction::EncodeFilterExp {
            count,
            stride,
            bits,
            mode,
        });
        self.backend
            .encode_filter_exp(destination, count, stride, bits, data, mode);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwards_and_records() {
        let mut bridge = EncoderBridge::new(StandInEncoder::default());
        bridge.encode_index_version(1);
        assert_eq!(bridge.backend.index_version, 1);
        assert_eq!(bridge.encode_index_buffer_bound(3, 3), 12);
        let mut buffer = [0u8; 12];
        assert_eq!(bridge.encode_index_buffer(&mut buffer, &[0, 1, 2]), 12);
        assert_eq!(&buffer[4..8], &1u32.to_le_bytes());
        assert_eq!(bridge.actions.len(), 3);
        assert_eq!(
            bridge.actions[2].external_name(),
            "meshopt_encodeIndexBuffer"
        );
    }

    #[test]
    fn vertex_buffer_and_filter_exp() {
        let mut bridge = EncoderBridge::new(StandInEncoder::default());
        assert_eq!(bridge.encode_vertex_buffer_bound(2, 12), 24);
        let mut buffer = [0u8; 24];
        let vertices = [7u8; 24];
        assert_eq!(bridge.encode_vertex_buffer(&mut buffer, &vertices, 2, 12), 24);
        let mut dest = [0u8; 8];
        bridge.encode_filter_exp(&mut dest, 2, 4, 12, &[1.0, 2.0], EncodeExpMode::Clamped);
        assert_eq!(
            bridge.actions.last().unwrap().external_name(),
            "meshopt_encodeFilterExp"
        );
    }

    #[test]
    fn undersized_buffer_writes_nothing() {
        let mut bridge = EncoderBridge::new(StandInEncoder::default());
        let mut buffer = [0u8; 4];
        assert_eq!(bridge.encode_index_buffer(&mut buffer, &[0, 1, 2]), 0);
    }
}
