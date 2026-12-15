//! Port of upstream Blender `source/blender/draw/intern/DRW_gpu_wrapper.hh` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/DRW_gpu_wrapper.hh";
pub const ORIGINAL_LINES: u32 = 1490;
pub const STATUS: &str = "written-partial: GPU buffer/texture/framebuffer objects as stateful stand-ins recording create/ensure/acquire plans; no device allocation";

//! GPU wrapper types: uniform/storage buffers (host data + push_update),
//! textures with ensure/acquire semantics, framebuffers, swap chains.
//! Buffer host-side behavior is real; device objects are recorded plans.

pub const UNIFORM_BUFFER_MAX_BYTES: usize = 16 * 1024;
pub const BUFFER_ALIGNMENT: usize = 16; // float4

/// Upstream static-asserts `(sizeof(T) * len) % 16 == 0`.
pub fn buffer_size_aligned(elem_bytes: usize, len: usize) -> bool {
    (elem_bytes * len) % BUFFER_ALIGNMENT == 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BufferKind { Uniform, Storage }

#[derive(Clone, Debug)]
pub struct GpuBufferPlan {
    pub kind: BufferKind,
    pub name: String,
    pub byte_len: usize,
    pub push_updates: u64,
    pub cleared_to_zero: bool,
    pub async_flush_requested: bool,
    pub read_back: bool,
}

/// Fixed-length host buffer backing a uniform/storage buffer.
#[derive(Clone, Debug)]
pub struct DataBuffer<T: Clone> {
    pub data: Vec<T>,
    pub plan: GpuBufferPlan,
}
impl<T: Clone> DataBuffer<T> {
    pub fn new(kind: BufferKind, name: &str, fill: T, len: usize) -> Self {
        Self { data: vec![fill; len],
               plan: GpuBufferPlan { kind, name: name.to_string(),
                   byte_len: len * std::mem::size_of::<T>(), push_updates: 0,
                   cleared_to_zero: false, async_flush_requested: false, read_back: false } }
    }
    pub fn len(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
    pub fn as_slice(&self) -> &[T] { &self.data }
    pub fn as_mut_slice(&mut self) -> &mut [T] { &mut self.data }
    /// Send host data to the GPU (recorded).
    pub fn push_update(&mut self) { self.plan.push_updates += 1; }
}
impl<T: Clone + Default> DataBuffer<T> {
    pub fn clear_to_zero(&mut self) {
        for v in &mut self.data { *v = T::default(); }
        self.plan.cleared_to_zero = true;
    }
}

/// Uniform array buffer: fixed length, 16KB device limit upstream.
pub type UniformArrayBuffer<T> = DataBuffer<T>;
/// Storage array buffer with resize (discards contents, like upstream).
#[derive(Clone, Debug)]
pub struct StorageArrayBuffer<T: Clone> {
    pub inner: DataBuffer<T>,
    pub device_only: bool,
}
impl<T: Clone + Default> StorageArrayBuffer<T> {
    pub fn new(name: &str, len: usize, device_only: bool) -> Self {
        Self { inner: DataBuffer::new(BufferKind::Storage, name, T::default(), len),
               device_only }
    }
    /// Resize invalidates the whole buffer and discards its data.
    pub fn resize(&mut self, new_size: usize) {
        self.inner.data = vec![T::default(); new_size];
        self.inner.plan.byte_len = new_size * std::mem::size_of::<T>();
    }
    pub fn get_or_resize(&mut self, index: usize) -> &mut T {
        if index >= self.inner.data.len() { self.resize(index + 1); }
        &mut self.inner.data[index]
    }
    pub fn trim_to_next_power_of_2(&mut self, required_size: usize) {
        let target = required_size.max(1).next_power_of_two();
        if self.inner.data.len() != target {
            let old = std::mem::take(&mut self.inner.data);
            self.inner.data = vec![T::default(); target];
            let keep = old.len().min(target);
            self.inner.data[..keep].clone_from_slice(&old[..keep]);
            self.inner.plan.byte_len = target * std::mem::size_of::<T>();
        }
    }
    pub fn size(&self) -> usize { self.inner.data.len() }
    pub fn push_update(&mut self) { self.inner.push_update(); }
    pub fn clear_to_zero(&mut self) { self.inner.clear_to_zero(); }
    pub fn async_flush_to_host(&mut self) { self.inner.plan.async_flush_requested = true; }
    pub fn read(&mut self) { self.inner.plan.read_back = true; }
}

/// Vector-like storage buffer: capacity grows by powers of two on append.
#[derive(Clone, Debug)]
pub struct StorageVectorBuffer<T: Clone> {
    pub inner: StorageArrayBuffer<T>,
    pub item_len: usize,
}
impl<T: Clone + Default> StorageVectorBuffer<T> {
    pub fn new(name: &str, capacity: usize) -> Self {
        Self { inner: StorageArrayBuffer::new(name, capacity, false), item_len: 0 }
    }
    pub fn size(&self) -> usize { self.item_len }
    pub fn is_empty(&self) -> bool { self.item_len == 0 }
    pub fn clear(&mut self) { self.item_len = 0; }
    pub fn clear_and_trim(&mut self) {
        self.item_len = 0;
        // Upstream trims capacity back toward the initial length.
        let cap = self.inner.size();
        if cap > 1 { self.inner.resize(cap / 2); }
    }
    pub fn append(&mut self, value: T) {
        if self.item_len >= self.inner.size() {
            let new_cap = (self.item_len + 1).next_power_of_two();
            let old = std::mem::take(&mut self.inner.inner.data);
            self.inner.inner.data = vec![T::default(); new_cap];
            self.inner.inner.data[..old.len()].clone_from_slice(&old);
        }
        self.inner.inner.data[self.item_len] = value;
        self.item_len += 1;
    }
    pub fn extend(&mut self, values: &[T]) {
        for v in values { self.append(v.clone()); }
    }
    pub fn as_slice(&self) -> &[T] { &self.inner.inner.data[..self.item_len] }
    pub fn push_update(&mut self) { self.inner.push_update(); }
}

/// Single-value uniform/storage buffer (inherits T upstream).
#[derive(Clone, Debug)]
pub struct SingleBuffer<T: Clone> {
    pub value: T,
    pub plan: GpuBufferPlan,
}
impl<T: Clone> SingleBuffer<T> {
    pub fn uniform(name: &str, value: T) -> Self { Self::new(BufferKind::Uniform, name, value) }
    pub fn storage(name: &str, value: T) -> Self { Self::new(BufferKind::Storage, name, value) }
    fn new(kind: BufferKind, name: &str, value: T) -> Self {
        Self { plan: GpuBufferPlan { kind, name: name.to_string(),
                   byte_len: std::mem::size_of::<T>(), push_updates: 0,
                   cleared_to_zero: false, async_flush_requested: false, read_back: false },
               value }
    }
    pub fn assign(&mut self, other: T) { self.value = other; }
    pub fn push_update(&mut self) { self.plan.push_updates += 1; }
}
pub type UniformBuffer<T> = SingleBuffer<T>;
pub type StorageBuffer<T> = SingleBuffer<T>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureKind { Tex1d, Tex1dArray, Tex2d, Tex2dArray, Tex3d, Cube, CubeArray }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureDesc {
    pub kind: TextureKind,
    pub extent: [i32; 3],
    pub layers: i32,
    pub mip_len: i32,
    pub format: &'static str,
    pub usage: u32,
}
impl TextureDesc {
    pub fn width(&self) -> i32 { self.extent[0] }
    pub fn height(&self) -> i32 { self.extent[1] }
    pub fn depth(&self) -> i32 { self.extent[2] }
    pub fn pixel_count(&self) -> i32 { self.extent[0] * self.extent[1] }
    pub fn is_cube(&self) -> bool { matches!(self.kind, TextureKind::Cube | TextureKind::CubeArray) }
    pub fn is_array(&self) -> bool {
        matches!(self.kind, TextureKind::Tex1dArray | TextureKind::Tex2dArray | TextureKind::CubeArray)
    }
    pub fn is_depth(&self) -> bool { self.format.contains("DEPTH") }
    pub fn is_stencil(&self) -> bool { self.format.contains("UINT_8") && self.is_depth() }
    pub fn mip_size(&self, mip: i32) -> [i32; 3] {
        let d = 1 << mip.max(0);
        [(self.extent[0] / d).max(1), (self.extent[1] / d).max(1), (self.extent[2] / d).max(1)]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TextureAction { Created, Recreated, Kept, Freed, Acquired, Released, DebugCleared }

/// Owning texture wrapper: ensure_* recreates only on descriptor change.
#[derive(Clone, Debug)]
pub struct Texture {
    pub name: String,
    pub desc: Option<TextureDesc>,
    pub mip_views: usize,
    pub layer_views: usize,
    pub has_stencil_view: bool,
    pub has_layer_range_view: bool,
    pub filter_mode: Option<bool>,
    pub debug_gpu: bool,
    pub actions: Vec<TextureAction>,
}
impl Texture {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), desc: None, mip_views: 0, layer_views: 0,
               has_stencil_view: false, has_layer_range_view: false,
               filter_mode: None, debug_gpu: false, actions: Vec::new() }
    }
    pub fn is_valid(&self) -> bool { self.desc.is_some() }
    fn free_views(&mut self) {
        self.mip_views = 0; self.layer_views = 0;
        self.has_stencil_view = false; self.has_layer_range_view = false;
    }
    pub fn free(&mut self) {
        if self.desc.take().is_some() { self.actions.push(TextureAction::Freed); }
        self.free_views();
    }
    /// Returns true when a (re)creation happened.
    pub fn ensure(&mut self, desc: TextureDesc, has_data: bool) -> bool {
        if self.desc == Some(desc) {
            self.actions.push(TextureAction::Kept);
            return false;
        }
        let recreated = self.desc.is_some();
        self.free_views();
        self.desc = Some(desc);
        self.actions.push(if recreated { TextureAction::Recreated } else { TextureAction::Created });
        if !has_data && self.debug_gpu { self.actions.push(TextureAction::DebugCleared); }
        true
    }
    pub fn ensure_1d(&mut self, format: &'static str, extent: i32, usage: u32) -> bool {
        self.ensure(TextureDesc { kind: TextureKind::Tex1d, extent: [extent, 0, 0],
            layers: 0, mip_len: 1, format, usage }, false)
    }
    pub fn ensure_1d_array(&mut self, format: &'static str, extent: i32, layers: i32, usage: u32) -> bool {
        debug_assert!(layers > 0);
        self.ensure(TextureDesc { kind: TextureKind::Tex1dArray, extent: [extent, layers, 0],
            layers, mip_len: 1, format, usage }, false)
    }
    pub fn ensure_2d(&mut self, format: &'static str, extent: [i32; 2], usage: u32) -> bool {
        self.ensure(TextureDesc { kind: TextureKind::Tex2d, extent: [extent[0], extent[1], 0],
            layers: 0, mip_len: 1, format, usage }, false)
    }
    pub fn ensure_2d_array(&mut self, format: &'static str, extent: [i32; 2],
                           layers: i32, usage: u32) -> bool {
        debug_assert!(layers > 0);
        self.ensure(TextureDesc { kind: TextureKind::Tex2dArray,
            extent: [extent[0], extent[1], layers], layers, mip_len: 1, format, usage }, false)
    }
    pub fn ensure_3d(&mut self, format: &'static str, extent: [i32; 3], usage: u32) -> bool {
        self.ensure(TextureDesc { kind: TextureKind::Tex3d, extent,
            layers: 0, mip_len: 1, format, usage }, false)
    }
    pub fn ensure_cube(&mut self, format: &'static str, extent: i32, usage: u32) -> bool {
        self.ensure(TextureDesc { kind: TextureKind::Cube, extent: [extent, extent, 0],
            layers: 0, mip_len: 1, format, usage }, false)
    }
    pub fn ensure_cube_array(&mut self, format: &'static str, extent: i32,
                             layers: i32, usage: u32) -> bool {
        self.ensure(TextureDesc { kind: TextureKind::CubeArray,
            extent: [extent, extent, layers], layers, mip_len: 1, format, usage }, false)
    }
    pub fn ensure_mip_views(&mut self, mip_count: usize) -> bool {
        if self.mip_views == mip_count { return false; }
        self.mip_views = mip_count;
        true
    }
    pub fn ensure_layer_views(&mut self, layer_count: usize) -> bool {
        if self.layer_views == layer_count { return false; }
        self.layer_views = layer_count;
        true
    }
    pub fn stencil_view(&mut self) -> bool {
        let created = !self.has_stencil_view;
        self.has_stencil_view = true;
        created
    }
    pub fn clear_value(&self) -> Option<&'static str> {
        self.desc.map(|d| if d.format.contains("UINT") && !d.is_depth() { "uint4" }
                          else if d.format.contains("INT") && !d.is_depth() { "int4" }
                          else { "float4" })
    }
    pub fn set_filter_mode(&mut self, filter: bool) { self.filter_mode = Some(filter); }
    pub fn swap(a: &mut Texture, b: &mut Texture) { std::mem::swap(a, b); }
}

/// Pooled texture: acquire/release; content undefined on acquire.
#[derive(Clone, Debug)]
pub struct TextureFromPool {
    pub texture: Texture,
    pub pool_users: i32,
}
impl TextureFromPool {
    pub fn new(name: &str) -> Self { Self { texture: Texture::new(name), pool_users: 0 } }
    pub fn acquire(&mut self, desc: TextureDesc) -> bool {
        if self.texture.desc == Some(desc) {
            self.pool_users += 1; // re-acquire same texture
            return false;
        }
        self.release();
        self.texture.desc = Some(desc);
        self.texture.actions.push(TextureAction::Acquired);
        if self.texture.debug_gpu { self.texture.actions.push(TextureAction::DebugCleared); }
        true
    }
    pub fn acquire_2d(&mut self, extent: [i32; 2], format: &'static str, usage: u32) -> bool {
        self.acquire(TextureDesc { kind: TextureKind::Tex2d, extent: [extent[0], extent[1], 0],
            layers: 0, mip_len: 1, format, usage })
    }
    pub fn acquire_3d(&mut self, extent: [i32; 3], format: &'static str, usage: u32) -> bool {
        self.acquire(TextureDesc { kind: TextureKind::Tex3d, extent,
            layers: 0, mip_len: 1, format, usage })
    }
    pub fn release(&mut self) {
        if self.texture.desc.take().is_some() {
            self.texture.free_views();
            self.texture.actions.push(TextureAction::Released);
        }
    }
    /// Offset the pool user count so the texture survives release.
    pub fn retain(&mut self) { self.pool_users -= 1; }
    pub fn is_valid(&self) -> bool { self.texture.is_valid() }
}

/// Non-owning texture reference; wrap() swaps the target, freeing views.
#[derive(Clone, Debug, Default)]
pub struct TextureRef {
    pub wrapped_id: Option<u64>,
    pub views_freed: u64,
}
impl TextureRef {
    pub fn wrap(&mut self, tex_id: Option<u64>) {
        if self.wrapped_id != tex_id {
            self.wrapped_id = tex_id;
            self.views_freed += 1;
        }
    }
    pub fn is_valid(&self) -> bool { self.wrapped_id.is_some() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attachment { None, Texture(u64), TextureMip(u64, i32) }

/// Framebuffer wrapper: depth + up to 8 color attachments.
#[derive(Clone, Debug)]
pub struct Framebuffer {
    pub name: String,
    pub created: bool,
    pub config: [Attachment; 9],
    pub default_size: Option<[i32; 2]>,
    pub binds: u64,
}
impl Framebuffer {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), created: false,
               config: [Attachment::None; 9], default_size: None, binds: 0 }
    }
    pub fn ensure(&mut self, depth: Attachment, colors: &[Attachment]) {
        self.created = true;
        self.config = [Attachment::None; 9];
        self.config[0] = depth;
        for (i, c) in colors.iter().take(8).enumerate() { self.config[i + 1] = *c; }
    }
    pub fn ensure_size(&mut self, target_size: [i32; 2]) {
        self.created = true;
        self.default_size = Some(target_size);
    }
    pub fn bind(&mut self) { self.binds += 1; }
    pub fn swap(a: &mut Framebuffer, b: &mut Framebuffer) { std::mem::swap(a, b); }
}

/// Double/triple buffering ring; current is index 0.
#[derive(Clone, Debug)]
pub struct SwapChain<T> { pub chain: Vec<T> }
impl<T> SwapChain<T> {
    pub fn new(chain: Vec<T>) -> Self {
        debug_assert!(chain.len() > 1, "A swap-chain needs more than 1 unit in length.");
        Self { chain }
    }
    pub fn swap(&mut self) {
        let len = self.chain.len();
        for i in 0..len - 1 { self.chain.swap(i, (i + 1) % len); }
    }
    pub fn size(&self) -> usize { self.chain.len() }
    pub fn current(&self) -> &T { &self.chain[0] }
    pub fn previous(&self) -> &T { &self.chain[(self.chain.len() - 1) % self.chain.len()] }
    pub fn next(&self) -> &T { &self.chain[1 % self.chain.len()] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn buffers() {
        assert!(buffer_size_aligned(16, 4));
        assert!(!buffer_size_aligned(12, 1));
        let mut v = StorageVectorBuffer::<i32>::new("material_buf", 1);
        v.extend(&[1, 2, 3]);
        assert_eq!(v.as_slice(), &[1, 2, 3]);
        assert!(v.inner.size() >= 4);
        v.clear();
        assert!(v.is_empty());
        let mut s = StorageArrayBuffer::<f32>::new("s", 3, false);
        s.trim_to_next_power_of_2(5);
        assert_eq!(s.size(), 8);
    }
    #[test] fn texture_ensure() {
        let mut t = Texture::new("tx");
        assert!(t.ensure_2d("SFLOAT_16_16_16_16", [64, 64], 1));
        assert!(!t.ensure_2d("SFLOAT_16_16_16_16", [64, 64], 1));
        assert!(t.ensure_2d("SFLOAT_16_16_16_16", [32, 64], 1));
        assert_eq!(t.desc.unwrap().pixel_count(), 2048);
        let mut pool = TextureFromPool::new("pool");
        assert!(pool.acquire_2d([8, 8], "UNORM_8_8", 1));
        pool.release();
        assert!(!pool.is_valid());
    }
    #[test] fn framebuffer_and_chain() {
        let mut fb = Framebuffer::new("fb");
        fb.ensure(Attachment::Texture(1), &[Attachment::Texture(2), Attachment::None]);
        assert_eq!(fb.config[1], Attachment::Texture(2));
        let mut chain = SwapChain::new(vec!["a", "b", "c"]);
        assert_eq!(*chain.previous(), "c");
        chain.swap();
        assert_eq!(*chain.current(), "b");
    }
}
