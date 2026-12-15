// vk_batch port over local stand-ins (see STATUS).

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_batch.cc";
pub const ORIGINAL_LINES: u32 = 191;
pub const STATUS: &str = "written-partial: render-graph draw nodes recorded as plain structs instead of context node allocation; upload/VAO/stride logic ported";

pub const GPU_BATCH_VBO_MAX_LEN: usize = 16;
pub const GPU_BATCH_DIRTY: u32 = 1 << 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuPrimType {
    None, Points, Lines, Tris, LineStrip, LineLoop, TriStrip, TriFan,
    LinesAdj, TrisAdj, LineStripAdj,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexType { U16, U32 }

#[derive(Clone, Debug, Default)]
pub struct VertexBuffer {
    pub resource: u64,
    pub uploaded: bool,
    pub upload_count: u32,
}
impl VertexBuffer {
    pub fn ensure_uploaded(&mut self) {
        if !self.uploaded {
            self.uploaded = true;
            self.upload_count += 1;
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct IndexBuffer {
    pub resource: u64,
    pub index_type: Option<IndexType>,
    pub uploaded: bool,
}
impl IndexBuffer {
    pub fn ensure_uploaded(&mut self) { self.uploaded = true; }
}
#[derive(Clone, Debug, Default)]
pub struct StorageBuffer {
    pub resource: u64,
}

/// Vertex attribute object: bound vertex buffers for one shader interface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VertexAttributeObject {
    pub shader_interface_uid: u64,
    pub vertex_buffers: Vec<u64>,
}
#[derive(Clone, Debug, Default)]
pub struct VaoCache {
    entries: Vec<VertexAttributeObject>,
}
impl VaoCache {
    pub fn clear(&mut self) { self.entries.clear(); }
    pub fn get_or_create(
        &mut self,
        shader_interface_uid: u64,
        vertex_buffers: &[u64],
    ) -> VertexAttributeObject {
        if let Some(found) = self.entries.iter().find(|e| {
            e.shader_interface_uid == shader_interface_uid
                && e.vertex_buffers == vertex_buffers
        }) {
            return found.clone();
        }
        let vao = VertexAttributeObject {
            shader_interface_uid,
            vertex_buffers: vertex_buffers.to_vec(),
        };
        self.entries.push(vao.clone());
        vao
    }
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrawNode {
    Draw {
        vertex_count: u32,
        instance_count: u32,
        first_vertex: u32,
        first_instance: u32,
        vertex_buffers: Vec<u64>,
        prim_type: GpuPrimType,
        vao_uid: u64,
    },
    DrawIndexed {
        index_count: u32,
        instance_count: u32,
        first_index: u32,
        vertex_offset: i32,
        first_instance: u32,
        index_buffer: u64,
        index_type: IndexType,
        vertex_buffers: Vec<u64>,
        prim_type: GpuPrimType,
        vao_uid: u64,
    },
    DrawIndirect {
        indirect_buffer: u64,
        offset: u64,
        draw_count: u32,
        stride: u32,
        vertex_buffers: Vec<u64>,
        prim_type: GpuPrimType,
        vao_uid: u64,
    },
    DrawIndexedIndirect {
        indirect_buffer: u64,
        offset: u64,
        draw_count: u32,
        stride: u32,
        index_buffer: u64,
        index_type: IndexType,
        vertex_buffers: Vec<u64>,
        prim_type: GpuPrimType,
        vao_uid: u64,
    },
}

/// Indirect command sizes: indexed = 5 u32, plain = 4 u32.
pub const VK_DRAW_INDEXED_INDIRECT_COMMAND_SIZE: u32 = 20;
pub const VK_DRAW_INDIRECT_COMMAND_SIZE: u32 = 16;

#[derive(Default)]
pub struct VkBatch {
    pub prim_type: GpuPrimType,
    pub flags: u32,
    pub vertex_buffers: Vec<VertexBuffer>,
    pub index_buffer: Option<IndexBuffer>,
    pub vao_cache: VaoCache,
    pub shader_interface_uid: u64,
    pub rendering_ensured: u32,
    pub nodes: Vec<DrawNode>,
}
impl Default for GpuPrimType {
    fn default() -> Self { Self::None }
}

impl VkBatch {
    pub fn new(prim_type: GpuPrimType) -> Self {
        Self { prim_type, ..Default::default() }
    }
    pub fn vertex_buffer_get(&self, index: usize) -> &VertexBuffer {
        &self.vertex_buffers[index]
    }
    pub fn index_buffer_get(&self) -> Option<&IndexBuffer> {
        self.index_buffer.as_ref()
    }
    pub fn ensure_data_uploaded(&mut self) {
        for buffer in &mut self.vertex_buffers {
            buffer.ensure_uploaded();
        }
        if let Some(index_buffer) = &mut self.index_buffer {
            index_buffer.ensure_uploaded();
        }
    }
    fn get_vertex_attribute_object(&mut self) -> VertexAttributeObject {
        if self.flags & GPU_BATCH_DIRTY != 0 {
            self.flags &= !GPU_BATCH_DIRTY;
            self.vao_cache.clear();
        }
        let resources: Vec<u64> = self.vertex_buffers.iter().map(|b| b.resource).collect();
        self.vao_cache.get_or_create(self.shader_interface_uid, &resources)
    }
    pub fn draw(
        &mut self,
        vertex_first: u32,
        vertex_count: u32,
        instance_first: u32,
        instance_count: u32,
    ) {
        self.ensure_data_uploaded();
        let vao = self.get_vertex_attribute_object();
        self.rendering_ensured += 1;
        if let Some(index_buffer) = &self.index_buffer {
            // Index start/base are folded into first_index/vertex_offset.
            self.nodes.push(DrawNode::DrawIndexed {
                index_count: vertex_count,
                instance_count,
                first_index: vertex_first,
                vertex_offset: 0,
                first_instance: instance_first,
                index_buffer: index_buffer.resource,
                index_type: index_buffer.index_type.unwrap_or(IndexType::U32),
                vertex_buffers: vao.vertex_buffers.clone(),
                prim_type: self.prim_type,
                vao_uid: vao.shader_interface_uid,
            });
        } else {
            self.nodes.push(DrawNode::Draw {
                vertex_count,
                instance_count,
                first_vertex: vertex_first,
                first_instance: instance_first,
                vertex_buffers: vao.vertex_buffers.clone(),
                prim_type: self.prim_type,
                vao_uid: vao.shader_interface_uid,
            });
        }
    }
    pub fn draw_indirect(&mut self, buffer: &StorageBuffer, offset: u64) {
        self.multi_draw_indirect(buffer, offset, 1, 0);
    }
    pub fn multi_draw_indirect(
        &mut self,
        buffer: &StorageBuffer,
        offset: u64,
        draw_count: u32,
        stride: u32,
    ) {
        self.ensure_data_uploaded();
        let vao = self.get_vertex_attribute_object();
        self.rendering_ensured += 1;
        if let Some(index_buffer) = &self.index_buffer {
            self.nodes.push(DrawNode::DrawIndexedIndirect {
                indirect_buffer: buffer.resource,
                offset,
                draw_count,
                stride: if stride == 0 {
                    VK_DRAW_INDEXED_INDIRECT_COMMAND_SIZE
                } else {
                    stride
                },
                index_buffer: index_buffer.resource,
                index_type: index_buffer.index_type.unwrap_or(IndexType::U32),
                vertex_buffers: vao.vertex_buffers.clone(),
                prim_type: self.prim_type,
                vao_uid: vao.shader_interface_uid,
            });
        } else {
            self.nodes.push(DrawNode::DrawIndirect {
                indirect_buffer: buffer.resource,
                offset,
                draw_count,
                stride: if stride == 0 { VK_DRAW_INDIRECT_COMMAND_SIZE } else { stride },
                vertex_buffers: vao.vertex_buffers.clone(),
                prim_type: self.prim_type,
                vao_uid: vao.shader_interface_uid,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_batch(indexed: bool) -> VkBatch {
        let mut batch = VkBatch::new(GpuPrimType::Tris);
        batch.vertex_buffers = vec![VertexBuffer { resource: 10, ..Default::default() }];
        if indexed {
            batch.index_buffer = Some(IndexBuffer {
                resource: 11,
                index_type: Some(IndexType::U16),
                uploaded: false,
            });
        }
        batch.shader_interface_uid = 7;
        batch
    }

    #[test]
    fn draw_uploads_and_records() {
        let mut batch = make_batch(false);
        batch.draw(0, 3, 0, 1);
        assert!(batch.vertex_buffers[0].uploaded);
        assert!(matches!(batch.nodes[0], DrawNode::Draw { vertex_count: 3, .. }));
        let mut indexed = make_batch(true);
        indexed.draw(2, 6, 0, 2);
        assert!(matches!(
            indexed.nodes[0],
            DrawNode::DrawIndexed { index_count: 6, first_index: 2, .. }
        ));
    }

    #[test]
    fn indirect_stride_defaults() {
        let mut batch = make_batch(true);
        batch.draw_indirect(&StorageBuffer { resource: 20 }, 0);
        assert!(matches!(
            batch.nodes[0],
            DrawNode::DrawIndexedIndirect { stride: 20, draw_count: 1, .. }
        ));
        let mut plain = make_batch(false);
        plain.multi_draw_indirect(&StorageBuffer { resource: 20 }, 16, 4, 0);
        assert!(matches!(
            plain.nodes[0],
            DrawNode::DrawIndirect { stride: 16, draw_count: 4, .. }
        ));
    }

    #[test]
    fn dirty_clears_vao_cache() {
        let mut batch = make_batch(false);
        batch.draw(0, 3, 0, 1);
        assert_eq!(batch.vao_cache.len(), 1);
        batch.flags |= GPU_BATCH_DIRTY;
        batch.draw(0, 3, 0, 1);
        assert_eq!(batch.flags & GPU_BATCH_DIRTY, 0);
        assert_eq!(batch.vao_cache.len(), 1);
    }
}
