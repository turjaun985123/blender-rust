//! Rust port of `intern/cycles/hydra/node_util.h`: the two functions
//! converting values between Hydra VtValue and Cycles node sockets.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/node_util.h";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial: Node/SocketType/VtValue types are stand-ins";

/// Socket families the conversion layer understands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind {
    Undefined, Boolean, Float, Int, Uint, Color, Vector, Point, Normal,
    Point2, Closure, String, Enum, Transform, Node,
    BooleanArray, FloatArray, IntArray, ColorArray, VectorArray,
    PointArray, NormalArray, Point2Array, StringArray, TransformArray, NodeArray,
}
impl SocketKind {
    pub fn is_array(&self) -> bool {
        matches!(self, Self::BooleanArray | Self::FloatArray | Self::IntArray
            | Self::ColorArray | Self::VectorArray | Self::PointArray
            | Self::NormalArray | Self::Point2Array | Self::StringArray
            | Self::TransformArray | Self::NodeArray)
    }
    /// Closure/node sockets carry no convertible value.
    pub fn is_convertible(&self) -> bool {
        !matches!(self, Self::Undefined | Self::Closure | Self::Node | Self::NodeArray)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SocketType { pub name: String, pub kind: SocketKind }
impl SocketType {
    pub fn new(name: impl Into<String>, kind: SocketKind) -> Self {
        Self { name: name.into(), kind }
    }
}

/// The declared interface, as descriptors.
pub const FUNCTIONS: &[&str] = &["SetNodeValue", "GetNodeValue"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn socket_classification() {
        assert!(SocketKind::FloatArray.is_array());
        assert!(!SocketKind::Float.is_array());
        assert!(!SocketKind::Closure.is_convertible());
        assert!(SocketKind::Enum.is_convertible());
    }
}
