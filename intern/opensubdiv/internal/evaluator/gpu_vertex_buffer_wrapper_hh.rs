//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/gpu_vertex_buffer_wrapper.hh` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/gpu_vertex_buffer_wrapper.hh";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written-partial: blender::gpu VertBuf creation/upload (GPU_vertbuf_*, backend query) is a stand-in buffer; format selection and update-sub vs mapped-copy logic ported";

//! GPUVertexBuffer: GLVertexBuffer-compatible API over gpu::VertBuf
//! (owned by the wrapper; VertBuf can wrap SSBOs).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VertAttrType {
    SFloat32, SFloat32x2, SFloat32x3, SFloat32x4,
}
impl VertAttrType {
    pub fn component_count(&self) -> i32 {
        match self {
            Self::SFloat32 => 1, Self::SFloat32x2 => 2,
            Self::SFloat32x3 => 3, Self::SFloat32x4 => 4,
        }
    }
}

/// Format selection in Create(): attribute named "elements".
pub fn vert_attr_type_for_element_count(element_count: i32) -> Option<VertAttrType> {
    match element_count {
        4 => Some(VertAttrType::SFloat32x4),
        3 => Some(VertAttrType::SFloat32x3),
        2 => Some(VertAttrType::SFloat32x2),
        1 => Some(VertAttrType::SFloat32),
        _ => None, // assert(0) upstream
    }
}
pub const ATTR_NAME: &str = "elements";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuBackend { Vulkan, OpenGl, Metal }

#[derive(Clone, Debug)]
pub struct GpuVertexBuffer {
    /// Owned VertBuf stand-in storage.
    pub data: Vec<f32>,
    pub element_count: i32,
    pub vertex_len: i32,
    /// Upload directly (update_sub) vs staging/mapped copy. False only
    /// on Vulkan upstream.
    pub use_update_sub: bool,
    pub dirty: bool,
    pub last_update_sub: Option<(usize, usize)>, // (offset, data_len) bytes
}

impl GpuVertexBuffer {
    pub fn create(element_count: i32, vertex_len: i32, backend: GpuBackend) -> Self {
        assert!(vert_attr_type_for_element_count(element_count).is_some(),
                "unsupported element_count");
        let use_update_sub = backend != GpuBackend::Vulkan;
        Self {
            data: vec![0.0; (element_count.max(0) * vertex_len.max(0)) as usize],
            element_count,
            vertex_len,
            use_update_sub,
            dirty: false,
            last_update_sub: None,
        }
    }

    pub fn update_data(&mut self, src: &[f32], start_vertex: i32, num_vertices: i32) {
        if self.use_update_sub {
            // GPU_vertbuf_use + GPU_vertbuf_update_sub(offset, len, src).
            let offset = (start_vertex * self.element_count) as usize
                * std::mem::size_of::<f32>();
            let data_len = (num_vertices * self.element_count) as usize
                * std::mem::size_of::<f32>();
            self.last_update_sub = Some((offset, data_len));
            self.copy_in(src, start_vertex, num_vertices);
        } else {
            // Mapped span copy + GPU_vertbuf_tag_dirty.
            self.copy_in(src, start_vertex, num_vertices);
            self.dirty = true;
        }
    }
    fn copy_in(&mut self, src: &[f32], start_vertex: i32, num_vertices: i32) {
        let start = (start_vertex * self.element_count) as usize;
        let len = (num_vertices * self.element_count) as usize;
        let n = len.min(src.len()).min(self.data.len().saturating_sub(start));
        if start < self.data.len() {
            self.data[start..start + n].copy_from_slice(&src[..n]);
        }
    }

    pub fn get_num_vertices(&self) -> i32 { self.vertex_len }
    pub fn get_vertex_buffer(&mut self) -> &mut Vec<f32> { &mut self.data }
    // Destructor discards the VertBuf (GPU_vertbuf_discard): Drop here.
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats_and_backends() {
        assert_eq!(vert_attr_type_for_element_count(3), Some(VertAttrType::SFloat32x3));
        assert_eq!(vert_attr_type_for_element_count(5), None);
        let mut gl = GpuVertexBuffer::create(3, 4, GpuBackend::OpenGl);
        assert!(gl.use_update_sub);
        gl.update_data(&[1.0, 2.0, 3.0], 1, 1);
        assert_eq!(gl.last_update_sub, Some((12, 12)));
        assert_eq!(gl.data[3], 1.0);
        let mut vk = GpuVertexBuffer::create(2, 4, GpuBackend::Vulkan);
        assert!(!vk.use_update_sub);
        vk.update_data(&[5.0, 6.0], 0, 1);
        assert!(vk.dirty);
        assert_eq!(vk.get_num_vertices(), 4);
    }
}
