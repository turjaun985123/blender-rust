//! Rust mirror of `source/blender/gpu/opengl/gl_texture_pool.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_texture_pool.hh";
pub const ORIGINAL_LINES: u32 = 85;
pub const STATUS: &str = "written";

pub type GlUint = u32;
/// Cycles an unused allocation survives before deallocation; deferral
/// avoids alloc/free churn between interleaved viewport renders (#113024).
pub const MAX_UNUSED_CYCLES: i32 = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AllocationHandle {
    pub texture_id: GlUint,
    pub unused_cycles_count: i32,
}
/// Acquired texture: view + backing allocation. Identity is the view id
/// (a texture cannot be acquired twice), mirroring pointer hash/eq.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureHandle {
    pub view_id: GlUint,
    pub texture_id: GlUint,
    /// Acquire/retain mismatch counter.
    pub users_count: i32,
}
impl TextureHandle {
    pub fn new(view_id: GlUint, texture_id: GlUint) -> Self {
        Self { view_id, texture_id, users_count: 1 }
    }
    pub fn hash_key(&self) -> u64 { self.view_id as u64 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LogUsageData {
    pub usage_count: i64,
    pub usage_count_max: i64,
}

/// Declaration mirror of `GLTexturePool`; behaviour in the `.cc` mirror.
#[derive(Clone, Debug, Default)]
pub struct GlTexturePoolDecl {
    pub pool: Vec<AllocationHandle>,
    pub acquired: Vec<TextureHandle>,
    pub previous_usage_data: LogUsageData,
    pub current_usage_data: LogUsageData,
}
impl GlTexturePoolDecl {
    pub fn total_textures(&self) -> usize { self.acquired.len() + self.pool.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handle_identity_is_view() {
        let h = TextureHandle::new(7, 9);
        assert_eq!(h.hash_key(), 7);
        assert_eq!(h.users_count, 1);
        assert_eq!(MAX_UNUSED_CYCLES, 8);
    }
}
