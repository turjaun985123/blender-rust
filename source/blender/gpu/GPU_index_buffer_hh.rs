//! Rust port of upstream Blender file `source/blender/gpu/GPU_index_buffer.hh`.
//! Upstream commit: 7d892b4e. Index buffer state, builder, subranges, restart handling and copy ranges.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_index_buffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 325;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend buffer upload, SSBO binding and device-side build omitted";

pub const RESTART_INDEX: u32 = 0xFFFF_FFFF;
pub const TRACK_INDEX_RANGE: bool = true;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum PrimType {
    #[default]
    Points = 0, Lines, Tris, LineStrip, LineLoop, TriStrip, TriFan,
    LinesAdj, TrisAdj, LineStripAdj, None,
}
/// Indices per primitive, -1 where the count is not fixed.
pub fn indices_per_primitive(prim: PrimType) -> i32 {
    match prim {
        PrimType::Points => 1,
        PrimType::Lines => 2,
        PrimType::Tris => 3,
        PrimType::LinesAdj => 4,
        PrimType::TrisAdj => 6,
        PrimType::LineStrip | PrimType::LineLoop => 1,
        _ => -1,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum IndexBufType { #[default] U16 = 0, U32 = 1 }
impl IndexBufType {
    pub fn byte_size(self) -> usize {
        match self { Self::U16 => 2, Self::U32 => 4 }
    }
    /// Narrowest type holding `max_index` (restart forces 32-bit use
    /// only when indices themselves exceed the 16-bit range upstream
    /// squeezes around the restart value; see `IndexBuf::init`).
    pub fn for_max_index(max_index: u32) -> Self {
        if max_index <= u32::from(u16::MAX) { Self::U16 } else { Self::U32 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexBufCopyRange {
    pub source_first_index: u32,
    pub dest_first_index: u32,
    pub index_len: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexBufAction {
    Upload { index_len: u32 },
    BindAsSsbo { binding: u32 },
    Read,
    UpdateSub { start: u32, len: u32 },
    CopySub { ranges: Vec<IndexBufCopyRange> },
    StripRestartIndices,
}

/// CPU index buffer. Data is kept as u32 values; the storage type
/// records whether a backend would squeeze to 16 bits.
#[derive(Clone, Debug, Default)]
pub struct IndexBuf {
    pub index_type: IndexBufType,
    pub index_start: u32,
    pub index_len: u32,
    pub index_base: u32,
    pub is_init: bool,
    pub is_subrange: bool,
    pub is_empty: bool,
    pub data: Vec<u32>,
    pub build_on_device: bool,
    pub actions: Vec<IndexBufAction>,
}
impl IndexBuf {
    pub fn new() -> Self { Self::default() }
    pub fn init(&mut self, indices: &[u32], min_index: u32, max_index: u32,
                prim_type: PrimType, uses_restart_indices: bool) {
        let _ = prim_type;
        self.data = indices.to_vec();
        self.index_len = indices.len() as u32;
        self.index_start = 0;
        self.index_base = min_index;
        self.is_init = true;
        self.is_subrange = false;
        self.is_empty = indices.is_empty();
        self.build_on_device = false;
        self.squeeze_indices_short(min_index, max_index, uses_restart_indices);
    }
    /// Choose 16-bit storage when the index range fits after rebasing
    /// to `index_base`; restart markers are preserved as the all-ones
    /// value of the chosen width conceptually.
    fn squeeze_indices_short(&mut self, min_index: u32, max_index: u32,
                             _uses_restart: bool) {
        let span = max_index.saturating_sub(min_index);
        self.index_type = if span <= u32::from(u16::MAX) {
            IndexBufType::U16
        } else {
            IndexBufType::U32
        };
    }
    pub fn init_subrange(&mut self, source: &IndexBuf, start: u32, length: u32) {
        self.index_type = source.index_type;
        self.index_start = source.index_start + start;
        self.index_len = length;
        self.index_base = source.index_base;
        self.is_init = true;
        self.is_subrange = true;
        self.is_empty = length == 0;
        let begin = start as usize;
        let end = (start + length) as usize;
        self.data = source.data.get(begin..end.min(source.data.len()))
            .map(|s| s.to_vec()).unwrap_or_default();
    }
    pub fn init_build_on_device(&mut self, index_len: u32) {
        self.data = vec![0; index_len as usize];
        self.index_len = index_len;
        self.index_start = 0;
        self.index_base = 0;
        self.index_type = IndexBufType::U32;
        self.is_init = true;
        self.is_subrange = false;
        self.is_empty = index_len == 0;
        self.build_on_device = true;
    }
    pub fn index_len_get(&self) -> u32 { if self.is_empty { 0 } else { self.index_len } }
    pub fn index_start_get(&self) -> u32 { self.index_start }
    pub fn index_base_get(&self) -> u32 { self.index_base }
    pub fn is_32bit(&self) -> bool { self.index_type == IndexBufType::U32 }
    pub fn index_type(&self) -> IndexBufType { self.index_type }
    pub fn size_get(&self) -> usize {
        self.index_len as usize * self.index_type.byte_size()
    }
    pub fn is_init(&self) -> bool { self.is_init }
    pub fn upload_data(&mut self) {
        self.actions.push(IndexBufAction::Upload { index_len: self.index_len });
    }
    pub fn bind_as_ssbo(&mut self, binding: u32) {
        self.actions.push(IndexBufAction::BindAsSsbo { binding });
    }
    pub fn read(&mut self) -> Vec<u32> {
        self.actions.push(IndexBufAction::Read);
        self.data.clone()
    }
    pub fn update_sub(&mut self, start: u32, data: &[u32]) {
        for (i, v) in data.iter().enumerate() {
            if let Some(slot) = self.data.get_mut(start as usize + i) { *slot = *v; }
        }
        self.actions.push(IndexBufAction::UpdateSub {
            start, len: data.len() as u32 });
    }
    pub fn copy_sub_ranges(&mut self, source: &IndexBuf, ranges: &[IndexBufCopyRange]) {
        for range in ranges {
            for i in 0..range.index_len {
                let src = (range.source_first_index + i) as usize;
                let dst = (range.dest_first_index + i) as usize;
                if let (Some(v), Some(slot)) = (source.data.get(src), self.data.get_mut(dst)) {
                    *slot = *v;
                }
            }
        }
        self.actions.push(IndexBufAction::CopySub { ranges: ranges.to_vec() });
    }
    pub fn copy_sub(&mut self, source: &IndexBuf, source_first: u32,
                    dest_first: u32, index_len: u32) {
        self.copy_sub_ranges(source, &[IndexBufCopyRange {
            source_first_index: source_first,
            dest_first_index: dest_first,
            index_len,
        }]);
    }
    /// Remove restart markers (backends without restart support).
    pub fn strip_restart_indices(&mut self) {
        self.data.retain(|v| *v != RESTART_INDEX);
        self.index_len = self.data.len() as u32;
        self.actions.push(IndexBufAction::StripRestartIndices);
    }
    pub fn min_max(&self) -> Option<(u32, u32)> {
        let mut iter = self.data.iter().copied().filter(|v| *v != RESTART_INDEX);
        let first = iter.next()?;
        Some(iter.fold((first, first), |(lo, hi), v| (lo.min(v), hi.max(v))))
    }
}

/// Builder accumulating indices with range tracking.
#[derive(Clone, Debug)]
pub struct IndexBufBuilder {
    pub max_allowed_index: u32,
    pub max_index_len: u32,
    pub index_len: u32,
    pub index_min: u32,
    pub index_max: u32,
    pub restart_index_value: u32,
    pub uses_restart_indices: bool,
    pub prim_type: PrimType,
    pub data: Vec<u32>,
}
impl Default for IndexBufBuilder {
    fn default() -> Self {
        Self {
            max_allowed_index: 0, max_index_len: 0, index_len: 0,
            index_min: u32::MAX, index_max: 0,
            restart_index_value: RESTART_INDEX,
            uses_restart_indices: false, prim_type: PrimType::Tris,
            data: Vec::new(),
        }
    }
}
impl IndexBufBuilder {
    /// Reserve for an exact index count.
    pub fn init_ex(prim_type: PrimType, index_len: u32, vertex_len: u32) -> Self {
        Self {
            max_allowed_index: vertex_len.saturating_sub(1),
            max_index_len: index_len,
            prim_type,
            data: Vec::with_capacity(index_len as usize),
            ..Self::default()
        }
    }
    /// Reserve for `prim_len` primitives of the given type.
    pub fn init(prim_type: PrimType, prim_len: u32, vertex_len: u32) -> Self {
        let per = indices_per_primitive(prim_type).max(1) as u32;
        Self::init_ex(prim_type, prim_len * per, vertex_len)
    }
    pub fn data_mut(&mut self) -> &mut [u32] { &mut self.data }
    fn push(&mut self, v: u32) {
        if v != self.restart_index_value {
            self.index_min = self.index_min.min(v);
            self.index_max = self.index_max.max(v);
        }
        self.data.push(v);
        self.index_len = self.data.len() as u32;
    }
    pub fn add_generic_vert(&mut self, v: u32) { self.push(v); }
    pub fn add_primitive_restart(&mut self) {
        self.uses_restart_indices = true;
        self.push(self.restart_index_value);
    }
    pub fn add_point_vert(&mut self, v: u32) { self.push(v); }
    pub fn add_line_verts(&mut self, v1: u32, v2: u32) { self.push(v1); self.push(v2); }
    pub fn add_tri_verts(&mut self, v1: u32, v2: u32, v3: u32) {
        self.push(v1); self.push(v2); self.push(v3);
    }
    pub fn add_line_adj_verts(&mut self, v1: u32, v2: u32, v3: u32, v4: u32) {
        self.push(v1); self.push(v2); self.push(v3); self.push(v4);
    }
    fn finish_range(&self) -> (u32, u32) {
        if self.data.is_empty() { (0, 0) } else { (self.index_min, self.index_max) }
    }
    pub fn build(&self) -> IndexBuf {
        let (lo, hi) = self.finish_range();
        self.build_ex(lo, hi, self.uses_restart_indices)
    }
    pub fn build_ex(&self, index_min: u32, index_max: u32,
                    uses_restart_indices: bool) -> IndexBuf {
        let mut buf = IndexBuf::new();
        buf.init(&self.data, index_min, index_max, self.prim_type, uses_restart_indices);
        buf
    }
    pub fn build_in_place(&self, elem: &mut IndexBuf) {
        *elem = self.build();
    }
    pub fn build_in_place_ex(&self, index_min: u32, index_max: u32,
                             uses_restart_indices: bool, elem: &mut IndexBuf) {
        *elem = self.build_ex(index_min, index_max, uses_restart_indices);
    }
}

/// Build directly from existing index memory.
pub fn build_from_memory(prim_type: PrimType, data: &[u32],
                         index_min: i32, index_max: i32,
                         uses_restart_indices: bool) -> IndexBuf {
    let mut buf = IndexBuf::new();
    buf.init(data, index_min.max(0) as u32, index_max.max(0) as u32,
             prim_type, uses_restart_indices);
    buf
}
pub fn build_on_device(index_len: u32) -> IndexBuf {
    let mut buf = IndexBuf::new();
    buf.init_build_on_device(index_len);
    buf
}
pub fn create_subrange(source: &IndexBuf, start: u32, length: u32) -> IndexBuf {
    let mut buf = IndexBuf::new();
    buf.init_subrange(source, start, length);
    buf
}
pub fn primitive_len(prim_type: PrimType) -> i32 { indices_per_primitive(prim_type) }

/// Owning handle with discard-on-drop bookkeeping (recorded, since the
/// mirror owns plain data).
#[derive(Clone, Debug, Default)]
pub struct IndexBufPtr {
    pub buf: Option<IndexBuf>,
    pub discarded: bool,
}
impl IndexBufPtr {
    pub fn new(buf: IndexBuf) -> Self { Self { buf: Some(buf), discarded: false } }
    pub fn discard(&mut self) {
        self.buf = None;
        self.discarded = true;
    }
    pub fn discard_safe(slot: &mut Option<IndexBuf>) {
        *slot = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builder_and_squeeze() {
        let mut b = IndexBufBuilder::init(PrimType::Tris, 2, 4);
        b.add_tri_verts(0, 1, 2);
        b.add_tri_verts(2, 1, 3);
        let buf = b.build();
        assert_eq!(buf.index_len_get(), 6);
        assert_eq!(buf.index_type(), IndexBufType::U16);
        assert_eq!(buf.size_get(), 12);
        let sub = create_subrange(&buf, 3, 3);
        assert_eq!(sub.data, vec![2, 1, 3]);
        assert!(sub.is_subrange);
    }
    #[test]
    fn restart_strip() {
        let mut b = IndexBufBuilder::init_ex(PrimType::TriStrip, 7, 10);
        for v in [0, 1, 2] { b.add_generic_vert(v); }
        b.add_primitive_restart();
        for v in [3, 4, 5] { b.add_generic_vert(v); }
        let mut buf = b.build();
        buf.strip_restart_indices();
        assert_eq!(buf.data, vec![0, 1, 2, 3, 4, 5]);
    }
}
