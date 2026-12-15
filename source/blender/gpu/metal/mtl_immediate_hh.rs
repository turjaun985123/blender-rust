//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_immediate.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_immediate.hh";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";

//! Immediate-mode drawing state: a context handle, the current temporary
//! allocation, translated primitive mode/type and a recording flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MtlPrimitiveType { Point, Line, LineStrip, Triangle, TriangleStrip }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MtlPrimitiveTopologyClass { Unspecified, Point, Line, Triangle }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MtlTemporaryBuffer { pub buffer: u64, pub offset: u64, pub size: u64 }
impl MtlTemporaryBuffer {
    pub fn is_valid(&self) -> bool { self.buffer != 0 && self.size > 0 }
}

#[derive(Clone, Debug)]
pub struct MtlImmediate {
    pub context: u64,
    pub current_allocation: MtlTemporaryBuffer,
    pub metal_primitive_mode: MtlPrimitiveTopologyClass,
    pub metal_primitive_type: MtlPrimitiveType,
    pub has_begun: bool,
}
impl MtlImmediate {
    pub fn new(context: u64) -> Self { Self { context,
        current_allocation: MtlTemporaryBuffer::default(),
        metal_primitive_mode: MtlPrimitiveTopologyClass::Unspecified,
        metal_primitive_type: MtlPrimitiveType::Point, has_begun: false } }
    pub fn imm_is_recording(&self) -> bool { self.has_begun }
}
impl Default for MtlImmediate { fn default() -> Self { Self::new(0) } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn fresh_state_not_recording() {
        let i = MtlImmediate::new(7);
        assert_eq!(i.context, 7); assert!(!i.imm_is_recording());
        assert!(!i.current_allocation.is_valid());
    }
}
