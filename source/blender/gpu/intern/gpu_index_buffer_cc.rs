//! Index buffers: builder with primitive-aware appends, restart indices,
//! 16-bit squeezing, subranges, device-built buffers, readback and SSBO
//! binding. CPU index data is fully mirrored; upload is an action.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_index_buffer.cc";
pub const ORIGINAL_LINES: u32 = 415;
pub const STATUS: &str = "written-partial: backend buffer upload/bind is recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimType { Points, Lines, LineStrip, LineLoop, Tris, TriStrip, TriFan,
    LineAdj, TriAdj }
pub fn primitive_len(prim: PrimType) -> usize {
    match prim { PrimType::Points => 1, PrimType::Lines => 2, PrimType::Tris => 3,
        PrimType::LineAdj => 4, PrimType::TriAdj => 6, _ => 1 }
}
pub const RESTART_INDEX: u32 = u32::MAX;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Upload { index_len: usize, index_type_bytes: usize },
    BuildOnDevice { index_len: usize },
    Use,
    BindAsSsbo { binding: i32 },
    UpdateSub { start: usize, len: usize },
    CopySub { src_start: usize, dst_start: usize, len: usize },
    Discard,
}

#[derive(Debug, Default)]
pub struct IndexBufBuilder {
    pub prim: Option<PrimType>,
    pub data: Vec<u32>,
    pub vertex_len: u32,
    pub uses_restart: bool,
}
impl IndexBufBuilder {
    pub fn init_ex(&mut self, prim: PrimType, index_len: usize, vertex_len: u32) {
        self.prim = Some(prim);
        self.data = Vec::with_capacity(index_len);
        self.vertex_len = vertex_len;
        self.uses_restart = false;
    }
    pub fn init(&mut self, prim: PrimType, prim_len: usize, vertex_len: u32) {
        self.init_ex(prim, prim_len * primitive_len(prim), vertex_len);
    }
    pub fn get_data_mut(&mut self) -> &mut [u32] { &mut self.data }
    pub fn add_generic_vert(&mut self, v: u32) { self.data.push(v); }
    pub fn add_primitive_restart(&mut self) {
        self.data.push(RESTART_INDEX);
        self.uses_restart = true;
    }
    pub fn add_point_vert(&mut self, v: u32) { self.add_generic_vert(v); }
    pub fn add_line_verts(&mut self, v1: u32, v2: u32) {
        self.data.extend([v1, v2]);
    }
    pub fn add_tri_verts(&mut self, v1: u32, v2: u32, v3: u32) {
        self.data.extend([v1, v2, v3]);
    }
    pub fn add_line_adj_verts(&mut self, v1: u32, v2: u32, v3: u32, v4: u32) {
        self.data.extend([v1, v2, v3, v4]);
    }
    pub fn index_range(&self) -> (u32, u32) {
        let mut min = u32::MAX;
        let mut max = 0;
        for &index in &self.data {
            if index != RESTART_INDEX {
                min = min.min(index);
                max = max.max(index);
            }
        }
        if min == u32::MAX { (0, 0) } else { (min, max) }
    }
}

#[derive(Debug, Default)]
pub struct IndexBuf {
    pub prim: Option<PrimType>,
    data32: Vec<u32>,
    data16: Vec<u16>,
    pub index_len: usize,
    pub index_min: u32,
    pub index_max: u32,
    pub uses_restart: bool,
    pub built_on_device: bool,
    initialized: bool,
    pub actions: Vec<Action>,
}
impl IndexBuf {
    pub fn new() -> Self { Self::default() }
    pub fn is_init(&self) -> bool { self.initialized }
    pub fn index_type_bytes(&self) -> usize {
        if self.data16.is_empty() { 4 } else { 2 }
    }
    fn squeeze_indices_short(&mut self) -> bool {
        if self.index_max > u16::MAX as u32 || self.uses_restart { return false; }
        self.data16 = self.data32.iter().map(|i| *i as u16).collect();
        self.data32.clear();
        true
    }
    pub fn init(&mut self, prim: PrimType, data: Vec<u32>, index_min: u32,
                index_max: u32, uses_restart: bool) {
        self.prim = Some(prim);
        self.index_len = data.len();
        self.data32 = data;
        self.data16.clear();
        self.index_min = index_min;
        self.index_max = index_max;
        self.uses_restart = uses_restart;
        self.built_on_device = false;
        self.initialized = true;
        self.squeeze_indices_short();
        self.actions.push(Action::Upload {
            index_len: self.index_len, index_type_bytes: self.index_type_bytes() });
    }
    pub fn init_build_on_device(&mut self, index_len: usize) {
        self.index_len = index_len;
        self.data32.clear();
        self.data16.clear();
        self.built_on_device = true;
        self.initialized = true;
        self.actions.push(Action::BuildOnDevice { index_len });
    }
    pub fn init_subrange(&mut self, src: &IndexBuf, start: usize, length: usize) {
        let data = src.read_range(start, length);
        let (min, max) = data.iter().filter(|i| **i != RESTART_INDEX)
            .fold((u32::MAX, 0), |(min, max), i| (min.min(*i), max.max(*i)));
        self.init(src.prim.unwrap_or(PrimType::Tris), data,
                  if min == u32::MAX { 0 } else { min }, max, src.uses_restart);
    }
    pub fn read(&self) -> Vec<u32> { self.read_range(0, self.index_len) }
    fn read_range(&self, start: usize, length: usize) -> Vec<u32> {
        if !self.data16.is_empty() {
            return self.data16.iter().skip(start).take(length)
                .map(|i| *i as u32).collect();
        }
        self.data32.iter().skip(start).take(length).copied().collect()
    }
    pub fn discard(&mut self) {
        *self = Self::default();
        self.actions.push(Action::Discard);
    }
    pub fn use_buffer(&mut self) { self.actions.push(Action::Use); }
    pub fn bind_as_ssbo(&mut self, binding: i32) {
        self.actions.push(Action::BindAsSsbo { binding });
    }
    pub fn update_sub(&mut self, start: usize, data: &[u32]) {
        if !self.data16.is_empty()
            && data.iter().all(|i| *i <= u16::MAX as u32) {
            for (dst, src) in self.data16.iter_mut().skip(start).zip(data.iter()) {
                *dst = *src as u16;
            }
        } else {
            if !self.data16.is_empty() {
                self.data32 = self.data16.iter().map(|i| *i as u32).collect();
                self.data16.clear();
            }
            for (dst, src) in self.data32.iter_mut().skip(start).zip(data.iter()) {
                *dst = *src;
            }
        }
        self.actions.push(Action::UpdateSub { start, len: data.len() });
    }
    pub fn copy_sub(&mut self, src: &IndexBuf, src_start: usize,
                    dst_start: usize, len: usize) {
        let data = src.read_range(src_start, len);
        self.update_sub(dst_start, &data);
        self.actions.push(Action::CopySub { src_start, dst_start, len });
    }
}

pub fn build(builder: &IndexBufBuilder) -> IndexBuf {
    let mut buf = IndexBuf::new();
    build_in_place(builder, &mut buf);
    buf
}
pub fn build_in_place(builder: &IndexBufBuilder, elem: &mut IndexBuf) {
    let (min, max) = builder.index_range();
    build_in_place_ex(builder, min, max, builder.uses_restart, elem);
}
pub fn build_in_place_ex(builder: &IndexBufBuilder, index_min: u32, index_max: u32,
                         uses_restart: bool, elem: &mut IndexBuf) {
    elem.init(builder.prim.unwrap_or(PrimType::Tris), builder.data.clone(),
              index_min, index_max, uses_restart);
}
pub fn build_ex(builder: &IndexBufBuilder, index_min: u32, index_max: u32,
                uses_restart: bool) -> IndexBuf {
    let mut buf = IndexBuf::new();
    build_in_place_ex(builder, index_min, index_max, uses_restart, &mut buf);
    buf
}
pub fn build_from_memory(prim: PrimType, data: &[u32]) -> IndexBuf {
    let mut builder = IndexBufBuilder::default();
    builder.init_ex(prim, data.len(), 0);
    builder.data = data.to_vec();
    builder.uses_restart = data.contains(&RESTART_INDEX);
    build(&builder)
}
pub fn build_on_device(index_len: usize) -> IndexBuf {
    let mut buf = IndexBuf::new();
    buf.init_build_on_device(index_len);
    buf
}
pub fn create_subrange(src: &IndexBuf, start: usize, length: usize) -> IndexBuf {
    let mut buf = IndexBuf::new();
    create_subrange_in_place(&mut buf, src, start, length);
    buf
}
pub fn create_subrange_in_place(elem: &mut IndexBuf, src: &IndexBuf,
                               start: usize, length: usize) {
    elem.init_subrange(src, start, length);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builder_and_squeeze() {
        let mut builder = IndexBufBuilder::default();
        builder.init(PrimType::Tris, 2, 4);
        builder.add_tri_verts(0, 1, 2);
        builder.add_tri_verts(2, 1, 3);
        let buf = build(&builder);
        assert!(buf.is_init());
        assert_eq!(buf.index_type_bytes(), 2);
        assert_eq!(buf.read(), vec![0, 1, 2, 2, 1, 3]);
        let sub = create_subrange(&buf, 3, 3);
        assert_eq!(sub.read(), vec![2, 1, 3]);
    }
    #[test]
    fn restart_prevents_squeeze() {
        let mut builder = IndexBufBuilder::default();
        builder.init_ex(PrimType::TriStrip, 4, 3);
        builder.add_generic_vert(0);
        builder.add_primitive_restart();
        builder.add_generic_vert(1);
        let buf = build(&builder);
        assert_eq!(buf.index_type_bytes(), 4);
        assert_eq!(primitive_len(PrimType::TriAdj), 6);
    }
}
