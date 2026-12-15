//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_immediate.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_immediate.mm";
pub const ORIGINAL_LINES: u32 = 321;
pub const STATUS: &str = "written-partial: native encoder draw calls and vertex-format pipeline bake recorded as actions; vertex packing and primitive translation are CPU mirrors";

//! Immediate mode: caller fills a CPU vertex buffer between begin/end;
//! end() validates the vertex count for the primitive, uploads through a
//! temporary allocation and records the draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuPrimType { None, Points, Lines, LineStrip, LineLoop, LinesAdj,
    LineStripAdj, Tris, TriStrip, TriFan, TrisAdj }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MtlPrimitiveType { Point, Line, LineStrip, Triangle, TriangleStrip }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MtlPrimitiveTopologyClass { Unspecified, Point, Line, Triangle }

pub fn gpu_prim_type_to_metal(p: GpuPrimType) -> MtlPrimitiveType {
    use GpuPrimType as G; use MtlPrimitiveType as M;
    match p { G::Points | G::None => M::Point, G::Lines | G::LinesAdj => M::Line,
        G::LineStrip | G::LineStripAdj | G::LineLoop => M::LineStrip,
        G::Tris | G::TriFan | G::TrisAdj => M::Triangle, G::TriStrip => M::TriangleStrip }
}
pub fn topology_class(p: MtlPrimitiveType) -> MtlPrimitiveTopologyClass {
    use MtlPrimitiveType as M; use MtlPrimitiveTopologyClass as C;
    match p { M::Point => C::Point, M::Line | M::LineStrip => C::Line,
        M::Triangle | M::TriangleStrip => C::Triangle }
}
pub fn vertex_count_fits(count: u32, p: MtlPrimitiveType) -> bool {
    use MtlPrimitiveType as M;
    if count == 0 { return false; }
    match p { M::Point => true, M::Line => count % 2 == 0, M::LineStrip => count > 1,
        M::Triangle => count % 3 == 0, M::TriangleStrip => count > 2 }
}
/// Line loops and triangle fans have no direct Metal equivalent.
pub fn needs_topology_emulation(p: GpuPrimType) -> bool {
    matches!(p, GpuPrimType::LineLoop | GpuPrimType::TriFan)
}

#[derive(Clone, Debug, PartialEq)]
pub enum MtlImmediateAction {
    AllocateTemporary { size: u64 },
    UploadVertices { bytes: usize },
    BindPipeline { prim: MtlPrimitiveType },
    DrawPrimitives { prim: MtlPrimitiveType, vertex_start: u32, vertex_count: u32 },
    DrawIndexed { prim: MtlPrimitiveType, index_count: u32 },
}

#[derive(Clone, Debug)]
pub struct MtlImmediate {
    pub context: u64,
    pub prim_type: GpuPrimType,
    pub metal_primitive_type: MtlPrimitiveType,
    pub metal_primitive_mode: MtlPrimitiveTopologyClass,
    pub vertex_stride: usize,
    pub vertex_count: u32,
    pub has_begun: bool,
    pub data: Vec<u8>,
    pub actions: Vec<MtlImmediateAction>,
}
impl MtlImmediate {
    pub fn new(context: u64) -> Self { Self { context, prim_type: GpuPrimType::None,
        metal_primitive_type: MtlPrimitiveType::Point,
        metal_primitive_mode: MtlPrimitiveTopologyClass::Unspecified,
        vertex_stride: 0, vertex_count: 0, has_begun: false,
        data: Vec::new(), actions: Vec::new() } }
    pub fn imm_is_recording(&self) -> bool { self.has_begun }
    /// Begin recording; returns the writable byte slice sized for
    /// `vertex_count * vertex_stride` (upstream returns a raw pointer).
    pub fn begin(&mut self, prim: GpuPrimType, vertex_count: u32, vertex_stride: usize)
        -> Option<&mut [u8]> {
        if self.has_begun || vertex_stride == 0 { return None; }
        self.prim_type = prim;
        self.metal_primitive_type = gpu_prim_type_to_metal(prim);
        self.metal_primitive_mode = topology_class(self.metal_primitive_type);
        self.vertex_count = vertex_count; self.vertex_stride = vertex_stride;
        self.data.clear();
        self.data.resize(vertex_count as usize * vertex_stride, 0);
        self.has_begun = true;
        self.actions.push(MtlImmediateAction::AllocateTemporary {
            size: self.data.len() as u64 });
        Some(&mut self.data)
    }
    /// Write one vertex; false when out of range or not recording.
    pub fn write_vertex(&mut self, index: u32, bytes: &[u8]) -> bool {
        if !self.has_begun || index >= self.vertex_count { return false; }
        let start = index as usize * self.vertex_stride;
        let n = bytes.len().min(self.vertex_stride);
        self.data[start..start + n].copy_from_slice(&bytes[..n]);
        true
    }
    /// End recording and emit the draw. Emulated topologies expand to an
    /// indexed draw: a loop closes back to vertex 0, a fan pivots on it.
    pub fn end(&mut self) -> bool {
        if !self.has_begun { return false; }
        self.has_begun = false;
        if !vertex_count_fits(self.vertex_count, self.metal_primitive_type)
            && !needs_topology_emulation(self.prim_type) { return false; }
        self.actions.push(MtlImmediateAction::UploadVertices { bytes: self.data.len() });
        self.actions.push(MtlImmediateAction::BindPipeline { prim: self.metal_primitive_type });
        match self.prim_type {
            GpuPrimType::LineLoop if self.vertex_count > 1 =>
                self.actions.push(MtlImmediateAction::DrawIndexed {
                    prim: MtlPrimitiveType::Line, index_count: self.vertex_count * 2 }),
            GpuPrimType::TriFan if self.vertex_count > 2 =>
                self.actions.push(MtlImmediateAction::DrawIndexed {
                    prim: MtlPrimitiveType::Triangle,
                    index_count: (self.vertex_count - 2) * 3 }),
            _ => self.actions.push(MtlImmediateAction::DrawPrimitives {
                prim: self.metal_primitive_type, vertex_start: 0,
                vertex_count: self.vertex_count }),
        }
        true
    }
    /// Index expansion used by the emulated paths (CPU mirror).
    pub fn emulated_indices(&self) -> Vec<u32> {
        match self.prim_type {
            GpuPrimType::LineLoop => (0..self.vertex_count)
                .flat_map(|i| [i, (i + 1) % self.vertex_count.max(1)]).collect(),
            GpuPrimType::TriFan => (1..self.vertex_count.saturating_sub(1))
                .flat_map(|i| [0, i, i + 1]).collect(),
            _ => (0..self.vertex_count).collect(),
        }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn begin_write_end_draws() {
        let mut i = MtlImmediate::new(1);
        assert!(i.begin(GpuPrimType::Tris, 3, 4).is_some());
        assert!(i.imm_is_recording());
        assert!(i.write_vertex(2, &[1, 2, 3, 4]));
        assert!(!i.write_vertex(3, &[0; 4]));
        assert!(i.end()); assert!(!i.end());
        assert!(matches!(i.actions.last(),
            Some(MtlImmediateAction::DrawPrimitives { vertex_count: 3, .. })));
    }
    #[test] fn bad_count_and_emulation() {
        let mut i = MtlImmediate::new(1);
        i.begin(GpuPrimType::Tris, 4, 4); assert!(!i.end());
        i.begin(GpuPrimType::TriFan, 5, 4);
        assert_eq!(i.emulated_indices(), vec![0,1,2, 0,2,3, 0,3,4]);
        assert!(i.end());
        i.begin(GpuPrimType::LineLoop, 4, 4);
        assert_eq!(i.emulated_indices(), vec![0,1, 1,2, 2,3, 3,0]);
    }
}
