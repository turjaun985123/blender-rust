//! Rust mirror of `source/blender/gpu/opengl/gl_texture_pool.cc`.
//! Pool acquire/release/reset logic over stand-in textures; allocation,
//! view creation and barriers recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_texture_pool.cc";
pub const ORIGINAL_LINES: u32 = 289;
pub const STATUS: &str =
    "written-partial: real texture allocation/view/barrier calls replaced by recorded actions over stand-in textures";

pub type GlUint = u32;
pub const MAX_UNUSED_CYCLES: i32 = 8;
// Texture usage bits (stand-in values, only relative identity matters).
pub const USAGE_GENERAL: u32 = 0;
pub const USAGE_SHADER_READ: u32 = 1 << 0;
pub const USAGE_SHADER_WRITE: u32 = 1 << 1;
pub const USAGE_ATTACHMENT: u32 = 1 << 2;
pub const USAGE_FORMAT_VIEW: u32 = 1 << 3;
// Barrier bits as in gl_state mirror.
pub const BARRIER_FRAMEBUFFER: u32 = 1 << 0;
pub const BARRIER_SHADER_IMAGE_ACCESS: u32 = 1 << 1;
pub const BARRIER_TEXTURE_FETCH: u32 = 1 << 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextureFormat {
    #[default] Invalid,
    SFloat32x4, SFloat32x2, SFloat32, SFloat16, Uint8,
    /// Any other format, identified by byte size / flags.
    Other { bytes: u32, depth_stencil: bool, compressed: bool, integer: bool },
}
impl TextureFormat {
    pub fn byte_size(self) -> u32 {
        match self {
            Self::SFloat32x4 => 16, Self::SFloat32x2 => 8, Self::SFloat32 => 4,
            Self::SFloat16 => 2, Self::Uint8 => 1,
            Self::Other { bytes, .. } => bytes, Self::Invalid => 0,
        }
    }
    pub fn is_integer(self) -> bool {
        matches!(self, Self::Uint8 | Self::Other { integer: true, .. })
    }
}
/// `get_compatible_texture_format`: aliasable default format by byte
/// size; depth/stencil/compressed formats alias only to themselves.
pub fn compatible_format(format: TextureFormat) -> TextureFormat {
    if let TextureFormat::Other { depth_stencil: true, .. }
        | TextureFormat::Other { compressed: true, .. } = format {
        return format;
    }
    match format.byte_size() {
        16 => TextureFormat::SFloat32x4,
        8 => TextureFormat::SFloat32x2,
        4 => TextureFormat::SFloat32,
        2 => TextureFormat::SFloat16,
        1 => TextureFormat::Uint8,
        _ => TextureFormat::Invalid,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextureType { #[default] Tex1D, Tex1DArray, Tex2D, Tex2DArray, Tex3D, Cube, CubeArray }

#[derive(Clone, Debug)]
pub struct PoolTexture {
    pub id: GlUint,
    pub format: TextureFormat,
    pub extent: [i32; 3],
    pub mip_count: i32,
    pub usage: u32,
    pub name: String,
    /// Sampler filtering flags (linear/mipmap/aniso bits) for views.
    pub filtering: u32,
}
pub const FILTER_LINEAR: u32 = 1 << 0;
pub const FILTER_MIPMAP: u32 = 1 << 1;
pub const FILTER_ANISOTROPIC_MASK: u32 = 0b1111 << 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PoolAction {
    AllocTexture { name: String },
    Init1D { w: i32, layers: i32, mips: i32, format: TextureFormat },
    Init2D { w: i32, h: i32, layers: i32, mips: i32, format: TextureFormat },
    Init3D { extent: [i32; 3], mips: i32, format: TextureFormat },
    InitCubemap { size: i32, layers: i32, mips: i32, format: TextureFormat },
    InitView { src: GlUint, format: TextureFormat, ty: TextureType,
               mip_start: i32, mip_len: i32, layer_start: i32, layer_len: i32 },
    MemoryBarrier { bits: u32 },
    FreeTexture { id: GlUint },
    LogUsage { total: i64, max_consecutive: i64 },
}

#[derive(Clone, Copy, Debug)]
struct Allocation { texture: usize, unused_cycles: i32 }
#[derive(Clone, Copy, Debug)]
struct Acquired { view: usize, texture: usize, users_count: i32 }

/// `GLTexturePool`. Textures live in an arena; handles are indices.
#[derive(Debug, Default)]
pub struct GlTexturePool {
    arena: Vec<Option<PoolTexture>>,
    pool: Vec<Allocation>,
    acquired: Vec<Acquired>,
    previous_usage: (i64, i64),
    current_usage: (i64, i64),
    pub debug_gpu: bool,
    pub actions: Vec<PoolAction>,
}
impl GlTexturePool {
    pub fn new() -> Self { Self::default() }
    fn alloc(&mut self, tex: PoolTexture) -> usize {
        self.arena.push(Some(tex));
        self.arena.len() - 1
    }
    pub fn texture(&self, idx: usize) -> Option<&PoolTexture> {
        self.arena.get(idx).and_then(|t| t.as_ref())
    }
    fn free(&mut self, idx: usize) {
        if let Some(tex) = self.arena[idx].take() {
            self.actions.push(PoolAction::FreeTexture { id: tex.id });
        }
    }
    /// Destructor: release acquired, free pooled.
    pub fn destroy(&mut self) {
        let views: Vec<usize> = self.acquired.iter().map(|a| a.view).collect();
        for view in views { self.release_texture(view); }
        let pooled: Vec<usize> = self.pool.iter().map(|a| a.texture).collect();
        self.pool.clear();
        for idx in pooled { self.free(idx); }
    }

    /// `acquire_texture_impl`. Returns the view arena index.
    pub fn acquire(&mut self, extent: [i32; 3], mip_len_in: i32, ty: TextureType,
                   format: TextureFormat, usage: u32, name: Option<&str>,
                   next_id: &mut dyn FnMut() -> GlUint) -> usize {
        let compatible = compatible_format(format);
        debug_assert!(compatible != TextureFormat::Invalid);
        let max_extent = extent.iter().copied().max().unwrap_or(1).max(1);
        let mip_len_max = 1 + (31 - max_extent.leading_zeros() as i32);
        let mip_len = mip_len_in.min(mip_len_max);

        let match_index = self.pool.iter().position(|alloc| {
            let tex = self.arena[alloc.texture].as_ref().unwrap();
            tex.format == compatible && tex.extent == extent && tex.mip_count == mip_len
        });
        let texture_idx = if let Some(i) = match_index {
            let alloc = self.pool.swap_remove(i); // remove_and_reorder
            let tex = self.arena[alloc.texture].as_mut().unwrap();
            tex.usage = usage | USAGE_FORMAT_VIEW;
            alloc.texture
        } else {
            let tex_name = if self.debug_gpu {
                format!("TexFromPool_{}", self.pool.len())
            } else { String::new() };
            self.actions.push(PoolAction::AllocTexture { name: tex_name.clone() });
            match ty {
                TextureType::Tex1D | TextureType::Tex1DArray =>
                    self.actions.push(PoolAction::Init1D {
                        w: extent[0], layers: extent[1], mips: mip_len, format: compatible }),
                TextureType::Tex2D | TextureType::Tex2DArray =>
                    self.actions.push(PoolAction::Init2D { w: extent[0], h: extent[1],
                        layers: extent[2], mips: mip_len, format: compatible }),
                TextureType::Tex3D =>
                    self.actions.push(PoolAction::Init3D {
                        extent, mips: mip_len, format: compatible }),
                TextureType::Cube | TextureType::CubeArray =>
                    self.actions.push(PoolAction::InitCubemap {
                        size: extent[0], layers: extent[1], mips: mip_len, format: compatible }),
            }
            self.alloc(PoolTexture { id: next_id(), format: compatible, extent,
                mip_count: mip_len, usage: usage | USAGE_FORMAT_VIEW,
                name: tex_name, filtering: FILTER_LINEAR | FILTER_MIPMAP })
        };

        // Barriers: backing texture/view may still be in flight.
        let mut barrier = 0;
        if usage & USAGE_SHADER_READ != 0 {
            barrier |= BARRIER_SHADER_IMAGE_ACCESS | BARRIER_TEXTURE_FETCH;
        }
        if usage & USAGE_SHADER_WRITE != 0 { barrier |= BARRIER_SHADER_IMAGE_ACCESS; }
        if usage & USAGE_ATTACHMENT != 0 { barrier |= BARRIER_FRAMEBUFFER; }
        self.actions.push(PoolAction::MemoryBarrier { bits: barrier });

        let view_name = if self.debug_gpu {
            name.map(str::to_string)
                .unwrap_or_else(|| self.arena[texture_idx].as_ref().unwrap().name.clone())
        } else { String::new() };
        self.actions.push(PoolAction::AllocTexture { name: view_name.clone() });
        let layer_len = match ty {
            TextureType::Tex1DArray => extent[1],
            TextureType::Tex2DArray | TextureType::CubeArray => extent[2],
            _ => 1,
        };
        let src_id = self.arena[texture_idx].as_ref().unwrap().id;
        self.actions.push(PoolAction::InitView { src: src_id, format, ty,
            mip_start: 0, mip_len, layer_start: 0, layer_len });
        let mut filtering = FILTER_LINEAR | FILTER_MIPMAP | (2 << 2);
        if format.is_integer() {
            // Integer textures: filtering off by default.
            filtering &= !(FILTER_LINEAR | FILTER_MIPMAP | FILTER_ANISOTROPIC_MASK);
        }
        let view_idx = self.alloc(PoolTexture { id: next_id(), format, extent,
            mip_count: mip_len, usage, name: view_name, filtering });
        if self.debug_gpu {
            self.current_usage.0 += 1;
            self.current_usage.1 = self.current_usage.1.max(self.current_usage.0);
        }
        self.acquired.push(Acquired { view: view_idx, texture: texture_idx, users_count: 1 });
        view_idx
    }

    /// `release_texture`: allocation returns to the pool, view freed.
    pub fn release_texture(&mut self, view: usize) {
        let pos = self.acquired.iter().position(|a| a.view == view)
            .expect("unacquired texture passed to release_texture");
        let handle = self.acquired.swap_remove(pos);
        if self.debug_gpu { self.current_usage.0 -= 1; }
        self.pool.push(Allocation { texture: handle.texture, unused_cycles: 0 });
        self.free(handle.view);
    }
    pub fn offset_users_count(&mut self, view: usize, offset: i32) {
        let handle = self.acquired.iter_mut().find(|a| a.view == view)
            .expect("unacquired texture passed to offset_users_count");
        handle.users_count += offset;
    }
    pub fn users_count(&self, view: usize) -> Option<i32> {
        self.acquired.iter().find(|a| a.view == view).map(|a| a.users_count)
    }
    pub fn pooled_len(&self) -> usize { self.pool.len() }
    pub fn acquired_len(&self) -> usize { self.acquired.len() }

    /// `reset`: age pooled allocations, free those past the grace
    /// cycles (or all when forced); debug usage logging on change.
    pub fn reset(&mut self, force_free: bool) {
        debug_assert!(self.acquired.iter().all(|a| a.users_count == 0),
            "missing texture release/retain");
        let mut i = self.pool.len();
        while i > 0 {
            i -= 1;
            if self.pool[i].unused_cycles >= MAX_UNUSED_CYCLES || force_free {
                let alloc = self.pool.swap_remove(i);
                self.free(alloc.texture);
            } else {
                self.pool[i].unused_cycles += 1;
            }
        }
        if self.debug_gpu {
            if self.previous_usage != self.current_usage {
                self.actions.push(PoolAction::LogUsage {
                    total: (self.acquired.len() + self.pool.len()) as i64,
                    max_consecutive: self.current_usage.1 });
            }
            self.previous_usage = self.current_usage;
            self.current_usage = (self.acquired.len() as i64, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compatible_format_rules() {
        assert_eq!(compatible_format(TextureFormat::Other {
            bytes: 4, depth_stencil: false, compressed: false, integer: true }),
            TextureFormat::SFloat32);
        let depth = TextureFormat::Other { bytes: 8, depth_stencil: true,
                                           compressed: false, integer: false };
        assert_eq!(compatible_format(depth), depth);
        assert_eq!(compatible_format(TextureFormat::Other {
            bytes: 3, depth_stencil: false, compressed: false, integer: false }),
            TextureFormat::Invalid);
    }
    #[test]
    fn acquire_reuse_and_age_out() {
        let mut pool = GlTexturePool::new();
        let mut id = 0;
        let mut next = || { id += 1; id };
        let fmt = TextureFormat::Other { bytes: 4, depth_stencil: false,
                                         compressed: false, integer: false };
        let view = pool.acquire([64, 64, 1], 10, TextureType::Tex2D, fmt,
                                USAGE_SHADER_READ, Some("v"), &mut next);
        // Mip length clamped to 1+log2(64) = 7.
        assert_eq!(pool.texture(view).unwrap().mip_count, 7);
        pool.offset_users_count(view, -1);
        pool.release_texture(view);
        assert_eq!(pool.pooled_len(), 1);
        // Re-acquire reuses the allocation (no new Init2D).
        let inits = pool.actions.iter()
            .filter(|a| matches!(a, PoolAction::Init2D { .. })).count();
        let view2 = pool.acquire([64, 64, 1], 7, TextureType::Tex2D, fmt,
                                 USAGE_GENERAL, None, &mut next);
        assert_eq!(pool.actions.iter()
            .filter(|a| matches!(a, PoolAction::Init2D { .. })).count(), inits);
        pool.offset_users_count(view2, -1);
        pool.release_texture(view2);
        for _ in 0..MAX_UNUSED_CYCLES { pool.reset(false); }
        assert_eq!(pool.pooled_len(), 1); // still in grace period
        pool.reset(false);
        assert_eq!(pool.pooled_len(), 0); // aged out
    }
    #[test]
    fn integer_view_disables_filtering() {
        let mut pool = GlTexturePool::new();
        let view = pool.acquire([8, 8, 1], 1, TextureType::Tex2D, TextureFormat::Uint8,
                                USAGE_GENERAL, None, &mut || 1);
        assert_eq!(pool.texture(view).unwrap().filtering, 0);
    }
}
