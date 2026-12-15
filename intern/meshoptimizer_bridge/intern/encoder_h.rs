//! Rust counterpart of upstream Blender file
//! `intern/meshoptimizer_bridge/intern/encoder.h`.
//!
//! Exported encoder surface of the meshoptimizer bridge: index /
//! vertex / index-sequence buffer encoding with their size bounds,
//! format-version setters, and the oct/quat/exp vertex filters. All
//! functions are thin forwards to `meshopt_*`; the declarations are
//! expressed here as a signature table plus the exponent-mode enum.
//! The forwards live in the counterpart of `encoder.cpp`.
//! Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/meshoptimizer_bridge/intern/encoder.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 77;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Exponent encoding mode (`encodeExpMode`), values matching the
/// original enum order so the cast to `meshopt_EncodeExpMode` in the
/// implementation stays a plain reinterpretation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum EncodeExpMode {
    /// Separate exponent per component (maximum quality).
    Separate = 0,
    /// Shared exponent for all components of each vector (better
    /// compression).
    SharedVector = 1,
    /// Shared exponent per component across all vectors (best
    /// compression).
    SharedComponent = 2,
    /// Separate exponents clamped to 0 (good quality if very small
    /// values are not important).
    Clamped = 3,
}

impl EncodeExpMode {
    /// All modes in declaration order.
    pub const ALL: [EncodeExpMode; 4] = [
        EncodeExpMode::Separate,
        EncodeExpMode::SharedVector,
        EncodeExpMode::SharedComponent,
        EncodeExpMode::Clamped,
    ];

    /// Original enumerator name.
    pub fn original_name(&self) -> &'static str {
        match self {
            EncodeExpMode::Separate => "EncodeExpSeparate",
            EncodeExpMode::SharedVector => "EncodeExpSharedVector",
            EncodeExpMode::SharedComponent => "EncodeExpSharedComponent",
            EncodeExpMode::Clamped => "EncodeExpClamped",
        }
    }

    /// Mode from its integer value, if valid.
    pub fn from_value(value: i32) -> Option<Self> {
        Self::ALL.iter().copied().find(|m| *m as i32 == value)
    }
}

/// One exported encoder function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncoderFunction {
    pub name: &'static str,
    pub return_type: &'static str,
    /// The `meshopt_*` function it forwards to.
    pub forwards_to: &'static str,
    /// Area: version, bound, encode or filter.
    pub area: &'static str,
}

/// Exported encoder functions in declaration order.
pub const ENCODER_FUNCTIONS: &[EncoderFunction] = &[
    EncoderFunction { name: "encodeIndexVersion", return_type: "void", forwards_to: "meshopt_encodeIndexVersion", area: "version" },
    EncoderFunction { name: "encodeVertexVersion", return_type: "void", forwards_to: "meshopt_encodeVertexVersion", area: "version" },
    EncoderFunction { name: "encodeIndexBufferBound", return_type: "size_t", forwards_to: "meshopt_encodeIndexBufferBound", area: "bound" },
    EncoderFunction { name: "encodeIndexBuffer", return_type: "size_t", forwards_to: "meshopt_encodeIndexBuffer", area: "encode" },
    EncoderFunction { name: "encodeVertexBufferBound", return_type: "size_t", forwards_to: "meshopt_encodeVertexBufferBound", area: "bound" },
    EncoderFunction { name: "encodeVertexBuffer", return_type: "size_t", forwards_to: "meshopt_encodeVertexBuffer", area: "encode" },
    EncoderFunction { name: "encodeIndexSequenceBound", return_type: "size_t", forwards_to: "meshopt_encodeIndexSequenceBound", area: "bound" },
    EncoderFunction { name: "encodeIndexSequence", return_type: "size_t", forwards_to: "meshopt_encodeIndexSequence", area: "encode" },
    EncoderFunction { name: "encodeFilterOct", return_type: "void", forwards_to: "meshopt_encodeFilterOct", area: "filter" },
    EncoderFunction { name: "encodeFilterQuat", return_type: "void", forwards_to: "meshopt_encodeFilterQuat", area: "filter" },
    EncoderFunction { name: "encodeFilterExp", return_type: "void", forwards_to: "meshopt_encodeFilterExp", area: "filter" },
];

/// Look up an exported function by name.
pub fn function(name: &str) -> Option<&'static EncoderFunction> {
    ENCODER_FUNCTIONS.iter().find(|f| f.name == name)
}

/// Functions in one area of the surface.
pub fn functions_in_area(area: &str) -> Vec<&'static str> {
    ENCODER_FUNCTIONS
        .iter()
        .filter(|f| f.area == area)
        .map(|f| f.name)
        .collect()
}

/// The bound function paired with an encode function, if any: every
/// buffer encoder has a `*Bound` sizing companion, filters do not.
pub fn bound_for(encode_name: &str) -> Option<&'static str> {
    ENCODER_FUNCTIONS
        .iter()
        .find(|f| f.area == "bound" && f.name.starts_with(encode_name))
        .map(|f| f.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp_mode_values() {
        assert_eq!(EncodeExpMode::Separate as i32, 0);
        assert_eq!(EncodeExpMode::Clamped as i32, 3);
        assert_eq!(
            EncodeExpMode::from_value(1),
            Some(EncodeExpMode::SharedVector)
        );
        assert_eq!(EncodeExpMode::from_value(4), None);
        assert_eq!(
            EncodeExpMode::SharedComponent.original_name(),
            "EncodeExpSharedComponent"
        );
    }

    #[test]
    fn function_table() {
        assert_eq!(ENCODER_FUNCTIONS.len(), 11);
        assert_eq!(functions_in_area("filter").len(), 3);
        assert_eq!(
            function("encodeVertexBuffer").map(|f| f.forwards_to),
            Some("meshopt_encodeVertexBuffer")
        );
        assert_eq!(
            bound_for("encodeIndexBuffer"),
            Some("encodeIndexBufferBound")
        );
        assert_eq!(bound_for("encodeFilterOct"), None);
    }
}
