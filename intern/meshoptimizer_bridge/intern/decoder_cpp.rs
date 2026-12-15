//! Rust counterpart of upstream Blender file
//! `intern/meshoptimizer_bridge/intern/decoder.cpp`.
//!
//! Decoder forwards with input validation: because the data comes
//! from potentially corrupt files, invalid vertex/index sizes and
//! filter strides return `DECODE_INVALID_ARGUMENT` (-100) instead of
//! reaching meshoptimizer's asserts. Valid calls forward to the
//! external `meshopt_decode*` functions, recorded here as
//! [`DecodeAction`]s over a stand-in backend. The validation logic —
//! the actual content of this file — is expressed in full.
//! Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/meshoptimizer_bridge/intern/decoder.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 90;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: meshopt_decode* external calls recorded as actions over stand-in backend";

/// Error code for invalid sizes/strides, distinct from meshoptimizer
/// error codes.
pub const DECODE_INVALID_ARGUMENT: i32 = -100;

/// Valid vertex size: non-zero, at most 256, multiple of 4
/// (`valid_vertex_size`).
pub fn valid_vertex_size(size: usize) -> bool {
    size > 0 && size <= 256 && size % 4 == 0
}

/// Valid index size: 2 or 4 bytes (`valid_index_size`).
pub fn valid_index_size(size: usize) -> bool {
    size == 2 || size == 4
}

/// One recorded forward to the external meshoptimizer library.
/// Invalid calls record nothing, matching the original's early
/// return before the forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeAction {
    DecodeVertexBuffer { vertex_count: usize, vertex_size: usize, buffer_size: usize },
    DecodeIndexBuffer { index_count: usize, index_size: usize, buffer_size: usize },
    DecodeIndexSequence { index_count: usize, index_size: usize, buffer_size: usize },
    DecodeFilterOct { count: usize, stride: usize },
    DecodeFilterQuat { count: usize, stride: usize },
    DecodeFilterExp { count: usize, stride: usize },
    DecodeFilterColor { count: usize, stride: usize },
}

impl DecodeAction {
    /// Name of the external `meshopt_*` function this forwards to.
    pub fn external_name(&self) -> &'static str {
        match self {
            DecodeAction::DecodeVertexBuffer { .. } => "meshopt_decodeVertexBuffer",
            DecodeAction::DecodeIndexBuffer { .. } => "meshopt_decodeIndexBuffer",
            DecodeAction::DecodeIndexSequence { .. } => "meshopt_decodeIndexSequence",
            DecodeAction::DecodeFilterOct { .. } => "meshopt_decodeFilterOct",
            DecodeAction::DecodeFilterQuat { .. } => "meshopt_decodeFilterQuat",
            DecodeAction::DecodeFilterExp { .. } => "meshopt_decodeFilterExp",
            DecodeAction::DecodeFilterColor { .. } => "meshopt_decodeFilterColor",
        }
    }
}

/// Stand-in for the external meshoptimizer decoder entry points.
/// Buffer decoders return 0 or a meshoptimizer error code; filter
/// decoders operate in place and return nothing (the bridge returns
/// 0 for them after validation).
pub trait MeshoptDecoder {
    fn decode_vertex_buffer(
        &mut self,
        destination: &mut [u8],
        vertex_count: usize,
        vertex_size: usize,
        buffer: &[u8],
    ) -> i32;
    fn decode_index_buffer(
        &mut self,
        destination: &mut [u8],
        index_count: usize,
        index_size: usize,
        buffer: &[u8],
    ) -> i32;
    fn decode_index_sequence(
        &mut self,
        destination: &mut [u8],
        index_count: usize,
        index_size: usize,
        buffer: &[u8],
    ) -> i32;
    fn decode_filter_oct(&mut self, buffer: &mut [u8], count: usize, stride: usize);
    fn decode_filter_quat(&mut self, buffer: &mut [u8], count: usize, stride: usize);
    fn decode_filter_exp(&mut self, buffer: &mut [u8], count: usize, stride: usize);
    fn decode_filter_color(&mut self, buffer: &mut [u8], count: usize, stride: usize);
}

/// Default stand-in backend: copies the encoded bytes verbatim when
/// they fit the destination, otherwise reports a generic error.
#[derive(Debug, Default, Clone, Copy)]
pub struct StandInDecoder;

impl StandInDecoder {
    fn copy_through(destination: &mut [u8], needed: usize, buffer: &[u8]) -> i32 {
        if destination.len() < needed || buffer.len() < needed {
            return -1;
        }
        destination[..needed].copy_from_slice(&buffer[..needed]);
        0
    }
}

impl MeshoptDecoder for StandInDecoder {
    fn decode_vertex_buffer(
        &mut self,
        destination: &mut [u8],
        vertex_count: usize,
        vertex_size: usize,
        buffer: &[u8],
    ) -> i32 {
        Self::copy_through(destination, vertex_count * vertex_size, buffer)
    }
    fn decode_index_buffer(
        &mut self,
        destination: &mut [u8],
        index_count: usize,
        index_size: usize,
        buffer: &[u8],
    ) -> i32 {
        Self::copy_through(destination, index_count * index_size, buffer)
    }
    fn decode_index_sequence(
        &mut self,
        destination: &mut [u8],
        index_count: usize,
        index_size: usize,
        buffer: &[u8],
    ) -> i32 {
        Self::copy_through(destination, index_count * index_size, buffer)
    }
    fn decode_filter_oct(&mut self, _b: &mut [u8], _c: usize, _s: usize) {}
    fn decode_filter_quat(&mut self, _b: &mut [u8], _c: usize, _s: usize) {}
    fn decode_filter_exp(&mut self, _b: &mut [u8], _c: usize, _s: usize) {}
    fn decode_filter_color(&mut self, _b: &mut [u8], _c: usize, _s: usize) {}
}

/// The bridge: exported functions validate, record, then forward.
#[derive(Debug)]
pub struct DecoderBridge<B: MeshoptDecoder> {
    pub backend: B,
    pub actions: Vec<DecodeAction>,
}

impl<B: MeshoptDecoder> DecoderBridge<B> {
    pub fn new(backend: B) -> Self {
        DecoderBridge {
            backend,
            actions: Vec::new(),
        }
    }

    /// `decodeVertexBuffer`.
    pub fn decode_vertex_buffer(
        &mut self,
        destination: &mut [u8],
        vertex_count: usize,
        vertex_size: usize,
        buffer: &[u8],
    ) -> i32 {
        if !valid_vertex_size(vertex_size) {
            return DECODE_INVALID_ARGUMENT;
        }
        self.actions.push(DecodeAction::DecodeVertexBuffer {
            vertex_count,
            vertex_size,
            buffer_size: buffer.len(),
        });
        self.backend
            .decode_vertex_buffer(destination, vertex_count, vertex_size, buffer)
    }

    /// `decodeIndexBuffer`: index count must be a multiple of 3
    /// (triangles), unlike the sequence variant.
    pub fn decode_index_buffer(
        &mut self,
        destination: &mut [u8],
        index_count: usize,
        index_size: usize,
        buffer: &[u8],
    ) -> i32 {
        if !valid_index_size(index_size) || index_count % 3 != 0 {
            return DECODE_INVALID_ARGUMENT;
        }
        self.actions.push(DecodeAction::DecodeIndexBuffer {
            index_count,
            index_size,
            buffer_size: buffer.len(),
        });
        self.backend
            .decode_index_buffer(destination, index_count, index_size, buffer)
    }

    /// `decodeIndexSequence`.
    pub fn decode_index_sequence(
        &mut self,
        destination: &mut [u8],
        index_count: usize,
        index_size: usize,
        buffer: &[u8],
    ) -> i32 {
        if !valid_index_size(index_size) {
            return DECODE_INVALID_ARGUMENT;
        }
        self.actions.push(DecodeAction::DecodeIndexSequence {
            index_count,
            index_size,
            buffer_size: buffer.len(),
        });
        self.backend
            .decode_index_sequence(destination, index_count, index_size, buffer)
    }

    /// `decodeFilterOct`: stride must be 4 or 8.
    pub fn decode_filter_oct(&mut self, buffer: &mut [u8], count: usize, stride: usize) -> i32 {
        if stride != 4 && stride != 8 {
            return DECODE_INVALID_ARGUMENT;
        }
        self.actions
            .push(DecodeAction::DecodeFilterOct { count, stride });
        self.backend.decode_filter_oct(buffer, count, stride);
        0
    }

    /// `decodeFilterQuat`: stride must be exactly 8.
    pub fn decode_filter_quat(&mut self, buffer: &mut [u8], count: usize, stride: usize) -> i32 {
        if stride != 8 {
            return DECODE_INVALID_ARGUMENT;
        }
        self.actions
            .push(DecodeAction::DecodeFilterQuat { count, stride });
        self.backend.decode_filter_quat(buffer, count, stride);
        0
    }

    /// `decodeFilterExp`: stride must be a non-zero multiple of 4.
    pub fn decode_filter_exp(&mut self, buffer: &mut [u8], count: usize, stride: usize) -> i32 {
        if stride == 0 || stride % 4 != 0 {
            return DECODE_INVALID_ARGUMENT;
        }
        self.actions
            .push(DecodeAction::DecodeFilterExp { count, stride });
        self.backend.decode_filter_exp(buffer, count, stride);
        0
    }

    /// `decodeFilterColor`: stride must be 4 or 8.
    pub fn decode_filter_color(&mut self, buffer: &mut [u8], count: usize, stride: usize) -> i32 {
        if stride != 4 && stride != 8 {
            return DECODE_INVALID_ARGUMENT;
        }
        self.actions
            .push(DecodeAction::DecodeFilterColor { count, stride });
        self.backend.decode_filter_color(buffer, count, stride);
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_validation() {
        assert!(valid_vertex_size(4));
        assert!(valid_vertex_size(256));
        assert!(!valid_vertex_size(0));
        assert!(!valid_vertex_size(6));
        assert!(!valid_vertex_size(260));
        assert!(valid_index_size(2) && valid_index_size(4));
        assert!(!valid_index_size(1) && !valid_index_size(8));
    }

    #[test]
    fn invalid_calls_never_forward() {
        let mut bridge = DecoderBridge::new(StandInDecoder);
        let mut dest = [0u8; 64];
        assert_eq!(
            bridge.decode_vertex_buffer(&mut dest, 2, 6, &[0u8; 12]),
            DECODE_INVALID_ARGUMENT
        );
        assert_eq!(
            bridge.decode_index_buffer(&mut dest, 4, 4, &[0u8; 16]),
            DECODE_INVALID_ARGUMENT
        );
        assert_eq!(
            bridge.decode_filter_quat(&mut dest, 1, 4),
            DECODE_INVALID_ARGUMENT
        );
        assert_eq!(
            bridge.decode_filter_exp(&mut dest, 1, 0),
            DECODE_INVALID_ARGUMENT
        );
        assert!(bridge.actions.is_empty());
    }

    #[test]
    fn valid_calls_forward() {
        let mut bridge = DecoderBridge::new(StandInDecoder);
        let mut dest = [0u8; 64];
        assert_eq!(bridge.decode_vertex_buffer(&mut dest, 2, 12, &[9u8; 24]), 0);
        assert_eq!(bridge.decode_index_buffer(&mut dest, 3, 4, &[1u8; 12]), 0);
        assert_eq!(bridge.decode_index_sequence(&mut dest, 5, 2, &[1u8; 10]), 0);
        assert_eq!(bridge.decode_filter_oct(&mut dest, 2, 8), 0);
        assert_eq!(bridge.decode_filter_color(&mut dest, 2, 4), 0);
        assert_eq!(bridge.actions.len(), 5);
        assert_eq!(
            bridge.actions[0].external_name(),
            "meshopt_decodeVertexBuffer"
        );
    }
}
