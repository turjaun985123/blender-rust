//! Rust port of `intern/cycles/hydra/render_buffer.h`: declaration of the
//! Hydra render buffer holding one AOV image plus an optional GPU resource.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/render_buffer.h";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written-partial: HdRenderBuffer base, HdFormat/VtValue resource are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HdFormat {
    Invalid,
    UNorm8, UNorm8Vec2, UNorm8Vec3, UNorm8Vec4,
    SNorm8, SNorm8Vec2, SNorm8Vec3, SNorm8Vec4,
    Float16, Float16Vec2, Float16Vec3, Float16Vec4,
    Float32, Float32Vec2, Float32Vec3, Float32Vec4,
    Int32, Int32Vec2, Int32Vec3, Int32Vec4,
}
impl HdFormat {
    pub fn components(&self) -> usize {
        use HdFormat::*;
        match self {
            Invalid => 0,
            UNorm8 | SNorm8 | Float16 | Float32 | Int32 => 1,
            UNorm8Vec2 | SNorm8Vec2 | Float16Vec2 | Float32Vec2 | Int32Vec2 => 2,
            UNorm8Vec3 | SNorm8Vec3 | Float16Vec3 | Float32Vec3 | Int32Vec3 => 3,
            UNorm8Vec4 | SNorm8Vec4 | Float16Vec4 | Float32Vec4 | Int32Vec4 => 4,
        }
    }
    pub fn component_bytes(&self) -> usize {
        use HdFormat::*;
        match self {
            Invalid => 0,
            UNorm8 | UNorm8Vec2 | UNorm8Vec3 | UNorm8Vec4
            | SNorm8 | SNorm8Vec2 | SNorm8Vec3 | SNorm8Vec4 => 1,
            Float16 | Float16Vec2 | Float16Vec3 | Float16Vec4 => 2,
            _ => 4,
        }
    }
    pub fn data_size(&self) -> usize { self.components() * self.component_bytes() }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HdCyclesRenderBuffer {
    pub id: String,
    pub width: u32,
    pub height: u32,
    pub format: HdFormat,
    pub data_size: usize,
    pub mapped_count: i32,
    pub converged: bool,
    pub resource: Option<String>,
    pub resource_used: bool,
}
impl HdCyclesRenderBuffer {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), width: 0, height: 0, format: HdFormat::Invalid,
               data_size: 0, mapped_count: 0, converged: false,
               resource: None, resource_used: false }
    }
    pub fn depth(&self) -> u32 { 1 } // always 2D
    pub fn is_multi_sampled(&self) -> bool { false }
    pub fn is_mapped(&self) -> bool { self.mapped_count != 0 }
    pub fn interface() -> &'static [&'static str] {
        &["Finalize", "Allocate", "Map", "Unmap", "IsMapped", "Resolve",
          "IsConverged", "SetConverged", "IsResourceUsed", "GetResource",
          "SetResource", "WritePixels"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn format_sizes() {
        assert_eq!(HdFormat::Float32Vec4.data_size(), 16);
        assert_eq!(HdFormat::Float16Vec4.data_size(), 8);
        assert_eq!(HdFormat::UNorm8Vec3.components(), 3);
        assert_eq!(HdFormat::Invalid.data_size(), 0);
        let b = HdCyclesRenderBuffer::new("/color");
        assert_eq!(b.depth(), 1);
        assert!(!b.is_multi_sampled());
    }
}
