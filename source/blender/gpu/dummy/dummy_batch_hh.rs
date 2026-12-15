//! Rust port of upstream Blender file `source/blender/gpu/dummy/dummy_batch.hh`.
//! Upstream commit: 7d892b4e. No-op batch draw calls.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/dummy/dummy_batch.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 32;
/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DummyBatchAction {
    Draw { vertex_first: i32, vertex_count: i32,
           instance_first: i32, instance_count: i32 },
    DrawIndirect { offset: i64 },
    MultiDrawIndirect { count: i32, offset: i64, stride: i64 },
}

#[derive(Clone, Debug, Default)]
pub struct DummyBatch {
    pub actions: Vec<DummyBatchAction>,
}
impl DummyBatch {
    pub fn new() -> Self { Self::default() }
    pub fn draw(&mut self, vertex_first: i32, vertex_count: i32,
                instance_first: i32, instance_count: i32) {
        self.actions.push(DummyBatchAction::Draw {
            vertex_first, vertex_count, instance_first, instance_count });
    }
    pub fn draw_indirect(&mut self, offset: i64) {
        self.actions.push(DummyBatchAction::DrawIndirect { offset });
    }
    pub fn multi_draw_indirect(&mut self, count: i32, offset: i64, stride: i64) {
        self.actions.push(DummyBatchAction::MultiDrawIndirect {
            count, offset, stride });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn draws_recorded() {
        let mut batch = DummyBatch::new();
        batch.draw(0, 3, 0, 1);
        batch.draw_indirect(16);
        batch.multi_draw_indirect(4, 0, 20);
        assert_eq!(batch.actions.len(), 3);
    }
}
