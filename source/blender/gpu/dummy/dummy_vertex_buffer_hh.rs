//! Rust port of upstream Blender file `source/blender/gpu/dummy/dummy_vertex_buffer.hh`.
//! Upstream commit: 7d892b4e. CPU-backed dummy vertex buffer: data kept, upload/read always fail.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/dummy/dummy_vertex_buffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 50;
/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DummyVertBufAction {
    BindAsSsbo { binding: u32 },
    BindAsTexture { binding: u32 },
    WrapHandle { handle: u64 },
    UpdateSub { start: u32, len: u32 },
    CopySub { range_count: usize },
    Read,
    AcquireData { bytes: usize },
    ReleaseData,
    UploadData,
}

/// Vertex buffer that allocates CPU data but never uploads: update,
/// read and upload all report failure, as upstream.
#[derive(Clone, Debug, Default)]
pub struct DummyVertexBuffer {
    pub stride: u32,
    pub vertex_alloc: u32,
    pub data: Vec<u8>,
    pub actions: Vec<DummyVertBufAction>,
}
impl DummyVertexBuffer {
    pub fn new(stride: u32, vertex_alloc: u32) -> Self {
        Self { stride, vertex_alloc, data: Vec::new(), actions: Vec::new() }
    }
    pub fn size_alloc_get(&self) -> usize {
        self.vertex_alloc as usize * self.stride as usize
    }
    pub fn bind_as_ssbo(&mut self, binding: u32) {
        self.actions.push(DummyVertBufAction::BindAsSsbo { binding });
    }
    pub fn bind_as_texture(&mut self, binding: u32) {
        self.actions.push(DummyVertBufAction::BindAsTexture { binding });
    }
    pub fn wrap_handle(&mut self, handle: u64) {
        self.actions.push(DummyVertBufAction::WrapHandle { handle });
    }
    pub fn update_sub(&mut self, start: u32, _data: &[u8]) -> bool {
        self.actions.push(DummyVertBufAction::UpdateSub {
            start, len: 0 });
        false
    }
    pub fn copy_sub(&mut self, range_count: usize) {
        self.actions.push(DummyVertBufAction::CopySub { range_count });
    }
    pub fn read(&mut self) -> bool {
        self.actions.push(DummyVertBufAction::Read);
        false
    }
    pub fn acquire_data(&mut self) {
        self.data = vec![0u8; self.size_alloc_get()];
        self.actions.push(DummyVertBufAction::AcquireData {
            bytes: self.data.len() });
    }
    pub fn release_data(&mut self) {
        self.data.clear();
        self.data.shrink_to_fit();
        self.actions.push(DummyVertBufAction::ReleaseData);
    }
    pub fn upload_data(&mut self) -> bool {
        self.actions.push(DummyVertBufAction::UploadData);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dummy_contract() {
        let mut buf = DummyVertexBuffer::new(12, 10);
        buf.acquire_data();
        assert_eq!(buf.data.len(), 120);
        assert!(!buf.update_sub(0, &[1, 2, 3]));
        assert!(!buf.read());
        assert!(!buf.upload_data());
        buf.release_data();
        assert!(buf.data.is_empty());
    }
}
