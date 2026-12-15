//! Rust port of upstream Blender file `source/blender/gpu/GPU_vertex_buffer.hh`.
//! Upstream commit: 7d892b4e. Vertex buffer state, allocation/resize, attribute writes and copy ranges.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_vertex_buffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 414;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend buffer upload, SSBO/texture binding and handle wrapping omitted";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VertBufStatus(pub u32);
impl VertBufStatus {
    pub const INVALID: Self = Self(0);
    pub const INIT: Self = Self(1 << 0);
    pub const DATA_DIRTY: Self = Self(1 << 1);
    pub const DATA_UPLOADED: Self = Self(1 << 2);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn insert(&mut self, other: Self) { self.0 |= other.0; }
    pub fn remove(&mut self, other: Self) { self.0 &= !other.0; }
}
impl std::ops::BitOr for VertBufStatus {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UsageType(pub u32);
impl UsageType {
    pub const STREAM: Self = Self(0);
    pub const STATIC: Self = Self(1);
    pub const DYNAMIC: Self = Self(2);
    pub const DEVICE_ONLY: Self = Self(3);
    pub const FLAG_BUFFER_TEXTURE_ONLY: Self = Self(1 << 3);
    pub fn base(self) -> Self { Self(self.0 & 0x7) }
    pub fn is_buffer_texture_only(self) -> bool {
        self.0 & Self::FLAG_BUFFER_TEXTURE_ONLY.0 != 0
    }
}
impl std::ops::BitOr for UsageType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

/// Minimal format description needed by the buffer mirror.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VertFormat {
    pub stride: u32,
    pub packed: bool,
    /// (name, offset, byte size) per attribute.
    pub attrs: Vec<(String, u32, u32)>,
}
impl VertFormat {
    pub fn attr_offset(&self, index: usize) -> Option<(u32, u32)> {
        self.attrs.get(index).map(|(_, offset, size)| (*offset, *size))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VertBufCopyRange {
    pub source_first_vertex: u32,
    pub dest_first_vertex: u32,
    pub vertex_len: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VertBufAction {
    Init { usage: UsageType },
    Clear,
    Allocate { vertex_len: u32 },
    Resize { vertex_len: u32 },
    Upload { bytes: usize },
    BindAsSsbo { binding: u32 },
    BindAsTexture { binding: u32 },
    WrapHandle { handle: u64 },
    UpdateSub { start: u32, len: u32 },
    CopySub { ranges: Vec<VertBufCopyRange> },
    Read,
    AcquireData,
    ReleaseData,
    TagDirty,
    Use,
}

#[derive(Clone, Debug, Default)]
pub struct VertBuf {
    pub format: VertFormat,
    pub vertex_len: u32,
    pub vertex_alloc: u32,
    pub flag: VertBufStatus,
    pub usage: UsageType,
    pub data: Vec<u8>,
    pub handle_refcount: i32,
    pub actions: Vec<VertBufAction>,
}
impl VertBuf {
    pub fn new() -> Self {
        Self { handle_refcount: 1, usage: UsageType::STATIC,
               ..Self::default() }
    }
    pub fn create_with_format(format: VertFormat, usage: UsageType) -> Self {
        let mut buf = Self::new();
        buf.init(format, usage);
        buf
    }
    pub fn create_with_format_static(format: VertFormat) -> Self {
        Self::create_with_format(format, UsageType::STATIC)
    }
    /// Buffer sized for `size` elements of a generic single-attribute
    /// format, allocation rounded up to a multiple of 4 bytes.
    pub fn from_size(element_bytes: usize, size: usize, usage: UsageType) -> Self {
        let format = VertFormat {
            stride: element_bytes as u32, packed: true,
            attrs: vec![("attr".to_string(), 0, element_bytes as u32)],
        };
        let mut buf = Self::create_with_format(format, usage);
        let alloc_bytes = (size * element_bytes).div_ceil(4) * 4;
        let alloc = if element_bytes == 0 { 0 }
                    else { alloc_bytes / element_bytes };
        buf.allocate(alloc as u32);
        buf.vertex_len = size as u32;
        buf
    }
    pub fn from_span_bytes(data: &[u8], element_bytes: usize) -> Self {
        let size = if element_bytes == 0 { 0 } else { data.len() / element_bytes };
        let mut buf = Self::from_size(element_bytes, size,
            UsageType::STATIC | UsageType::FLAG_BUFFER_TEXTURE_ONLY);
        let n = data.len().min(buf.data.len());
        buf.data[..n].copy_from_slice(&data[..n]);
        buf
    }
    pub fn device_only(element_bytes: usize, size: u32) -> Self {
        let format = VertFormat {
            stride: element_bytes as u32, packed: true,
            attrs: vec![("attr".to_string(), 0, element_bytes as u32)],
        };
        let mut buf = Self::create_with_format(format,
            UsageType::DEVICE_ONLY | UsageType::FLAG_BUFFER_TEXTURE_ONLY);
        buf.allocate(size);
        buf
    }
    pub fn init(&mut self, format: VertFormat, usage: UsageType) {
        self.format = format;
        self.usage = usage;
        self.flag = VertBufStatus::INIT;
        self.actions.push(VertBufAction::Init { usage });
    }
    pub fn init_build_on_device(&mut self, format: VertFormat, vertex_len: u32) {
        self.init(format, UsageType::DEVICE_ONLY);
        self.allocate(vertex_len);
    }
    pub fn clear(&mut self) {
        self.vertex_len = 0;
        self.vertex_alloc = 0;
        self.data.clear();
        self.flag = VertBufStatus::INIT;
        self.actions.push(VertBufAction::Clear);
    }
    pub fn allocate(&mut self, vertex_len: u32) {
        self.vertex_alloc = vertex_len;
        self.vertex_len = vertex_len;
        self.data = vec![0u8; self.size_alloc_get()];
        self.flag.insert(VertBufStatus::DATA_DIRTY);
        self.actions.push(VertBufAction::Allocate { vertex_len });
    }
    pub fn resize(&mut self, vertex_len: u32) {
        if vertex_len > self.vertex_alloc {
            self.data.resize(vertex_len as usize * self.format.stride as usize, 0);
            self.vertex_alloc = vertex_len;
        }
        self.vertex_len = vertex_len;
        self.flag.insert(VertBufStatus::DATA_DIRTY);
        self.actions.push(VertBufAction::Resize { vertex_len });
    }
    pub fn data_len_set(&mut self, vertex_len: u32) {
        self.vertex_len = vertex_len.min(self.vertex_alloc);
    }
    pub fn upload(&mut self) -> bool {
        if !self.flag.contains(VertBufStatus::DATA_DIRTY)
            && self.flag.contains(VertBufStatus::DATA_UPLOADED) {
            return false;
        }
        self.flag.remove(VertBufStatus::DATA_DIRTY);
        self.flag.insert(VertBufStatus::DATA_UPLOADED);
        self.actions.push(VertBufAction::Upload { bytes: self.size_used_get() });
        true
    }
    pub fn bind_as_ssbo(&mut self, binding: u32) {
        self.actions.push(VertBufAction::BindAsSsbo { binding });
    }
    pub fn bind_as_texture(&mut self, binding: u32) {
        self.actions.push(VertBufAction::BindAsTexture { binding });
    }
    pub fn wrap_handle(&mut self, handle: u64) {
        self.actions.push(VertBufAction::WrapHandle { handle });
    }
    pub fn size_alloc_get(&self) -> usize {
        self.vertex_alloc as usize * self.format.stride as usize
    }
    pub fn size_used_get(&self) -> usize {
        self.vertex_len as usize * self.format.stride as usize
    }
    pub fn reference_add(&mut self) { self.handle_refcount += 1; }
    /// Returns true when the count reaches zero (caller frees).
    pub fn reference_remove(&mut self) -> bool {
        self.handle_refcount -= 1;
        self.handle_refcount == 0
    }
    pub fn get_usage_type(&self) -> UsageType { self.usage }
    pub fn data_mut(&mut self) -> &mut [u8] { &mut self.data }
    pub fn update_sub(&mut self, start: u32, data: &[u8]) -> bool {
        let offset = start as usize * self.format.stride as usize;
        if offset + data.len() > self.data.len() { return false; }
        self.data[offset..offset + data.len()].copy_from_slice(data);
        self.flag.insert(VertBufStatus::DATA_DIRTY);
        self.actions.push(VertBufAction::UpdateSub {
            start, len: (data.len() / self.format.stride.max(1) as usize) as u32 });
        true
    }
    pub fn copy_sub_ranges(&mut self, source: &VertBuf,
                           ranges: &[VertBufCopyRange]) {
        let stride = self.format.stride as usize;
        for range in ranges {
            for i in 0..range.vertex_len as usize {
                let src = (range.source_first_vertex as usize + i) * stride;
                let dst = (range.dest_first_vertex as usize + i) * stride;
                if src + stride <= source.data.len()
                    && dst + stride <= self.data.len() {
                    let chunk: Vec<u8> = source.data[src..src + stride].to_vec();
                    self.data[dst..dst + stride].copy_from_slice(&chunk);
                }
            }
        }
        self.flag.insert(VertBufStatus::DATA_DIRTY);
        self.actions.push(VertBufAction::CopySub { ranges: ranges.to_vec() });
    }
    pub fn copy_sub(&mut self, source: &VertBuf, source_first: u32,
                    dest_first: u32, vertex_len: u32) {
        self.copy_sub_ranges(source, &[VertBufCopyRange {
            source_first_vertex: source_first,
            dest_first_vertex: dest_first, vertex_len }]);
    }
    pub fn read(&mut self) -> Vec<u8> {
        self.actions.push(VertBufAction::Read);
        self.data[..self.size_used_get()].to_vec()
    }
    pub fn attr_set(&mut self, attr_index: u32, vertex_index: u32, data: &[u8]) {
        if let Some((offset, size)) = self.format.attr_offset(attr_index as usize) {
            let base = vertex_index as usize * self.format.stride as usize
                + offset as usize;
            let n = data.len().min(size as usize);
            if base + n <= self.data.len() {
                self.data[base..base + n].copy_from_slice(&data[..n]);
                self.flag.insert(VertBufStatus::DATA_DIRTY);
            }
        }
    }
    pub fn vert_set(&mut self, vertex_index: u32, data: &[u8]) {
        let base = vertex_index as usize * self.format.stride as usize;
        let n = data.len().min(self.format.stride as usize);
        if base + n <= self.data.len() {
            self.data[base..base + n].copy_from_slice(&data[..n]);
            self.flag.insert(VertBufStatus::DATA_DIRTY);
        }
    }
    pub fn attr_fill(&mut self, attr_index: u32, data: &[u8]) {
        self.attr_fill_stride(attr_index, 1, data);
    }
    pub fn attr_fill_stride(&mut self, attr_index: u32, stride: u32,
                            data: &[u8]) {
        let step = stride.max(1);
        let mut v = 0;
        while v < self.vertex_len {
            self.attr_set(attr_index, v, data);
            v += step;
        }
    }
    pub fn tag_dirty(&mut self) {
        self.flag.insert(VertBufStatus::DATA_DIRTY);
        self.actions.push(VertBufAction::TagDirty);
    }
    pub fn use_buffer(&mut self) -> bool {
        self.actions.push(VertBufAction::Use);
        self.flag.contains(VertBufStatus::INIT)
    }
    pub fn discard(&mut self) {
        self.clear();
        self.flag = VertBufStatus::INVALID;
    }
    pub fn discard_safe(slot: &mut Option<VertBuf>) {
        if let Some(mut buf) = slot.take() { buf.discard(); }
    }
}

/// Raw stepping cursor over one attribute (upstream GPUVertBufRaw).
#[derive(Clone, Debug)]
pub struct VertBufRaw {
    pub size: u32,
    pub stride: u32,
    pub offset: usize,
    pub start_offset: usize,
    pub end_offset: usize,
}
impl VertBufRaw {
    pub fn for_attr(buf: &VertBuf, attr_index: u32) -> Option<Self> {
        let (offset, size) = buf.format.attr_offset(attr_index as usize)?;
        Some(Self {
            size, stride: buf.format.stride,
            offset: offset as usize, start_offset: offset as usize,
            end_offset: buf.size_alloc_get(),
        })
    }
    /// Current attribute byte range, then advance one vertex.
    pub fn step(&mut self) -> Option<(usize, usize)> {
        if self.offset >= self.end_offset { return None; }
        let range = (self.offset, self.offset + self.size as usize);
        self.offset += self.stride as usize;
        Some(range)
    }
    pub fn used(&self) -> u32 {
        if self.stride == 0 { return 0; }
        ((self.offset - self.start_offset) / self.stride as usize) as u32
    }
}

/// Sum of allocated bytes across buffers (memory-usage query mirror).
pub fn total_memory_usage(buffers: &[VertBuf]) -> u32 {
    buffers.iter().map(|b| b.size_alloc_get()).sum::<usize>() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    fn format() -> VertFormat {
        VertFormat { stride: 16, packed: true, attrs: vec![
            ("pos".to_string(), 0, 12), ("color".to_string(), 12, 4)] }
    }
    #[test]
    fn buffer_ops() {
        let mut buf = VertBuf::create_with_format_static(format());
        buf.allocate(4);
        assert_eq!(buf.size_used_get(), 64);
        buf.attr_fill(1, &[255, 0, 0, 255]);
        assert_eq!(&buf.data[12..16], &[255, 0, 0, 255]);
        assert_eq!(&buf.data[28..32], &[255, 0, 0, 255]);
        assert!(buf.upload());
        assert!(!buf.upload());
        buf.tag_dirty();
        assert!(buf.upload());
        let mut raw = VertBufRaw::for_attr(&buf, 0).unwrap();
        assert_eq!(raw.step(), Some((0, 12)));
        assert_eq!(raw.used(), 1);
        buf.resize(2);
        assert_eq!(buf.vertex_len, 2);
        assert_eq!(buf.vertex_alloc, 4);
    }
}
