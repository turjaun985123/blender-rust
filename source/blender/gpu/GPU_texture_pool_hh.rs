//! Rust port of upstream Blender file `source/blender/gpu/GPU_texture_pool.hh`.
//! Upstream commit: 7d892b4e. Texture pool acquire/release with reuse matching and user counts.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_texture_pool.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 81;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend texture allocation/reuse omitted; pooling logic is CPU";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum TextureKind { #[default] Tex1d = 1, Tex2d = 2, Tex3d = 3, Cube = 4 }

/// Identity of a pooled texture: everything that must match for reuse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoolKey {
    pub kind: TextureKind,
    pub extent: [i32; 3],
    pub layer_len: i32,
    pub mip_len: i32,
    pub format: u8,
    pub usage: u32,
    pub array: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PooledTexture {
    pub id: u32,
    pub key: PoolKey,
    pub name: String,
    pub users: i32,
    pub in_use: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PoolAction {
    Acquire { id: u32, reused: bool },
    Release { id: u32 },
    Reset { force_free: bool, freed: usize },
    OffsetUsers { id: u32, offset: i32 },
}

/// Pool that hands out matching idle textures before allocating new
/// descriptors, mirroring the upstream reuse contract.
#[derive(Clone, Debug, Default)]
pub struct TexturePool {
    pub textures: Vec<PooledTexture>,
    next_id: u32,
    pub actions: Vec<PoolAction>,
}
impl TexturePool {
    pub fn new() -> Self { Self { next_id: 1, ..Self::default() } }
    fn acquire(&mut self, key: PoolKey, name: Option<&str>) -> u32 {
        if let Some(tex) = self.textures.iter_mut()
            .find(|t| !t.in_use && t.key == key) {
            tex.in_use = true;
            tex.users += 1;
            if let Some(name) = name { tex.name = name.to_string(); }
            let id = tex.id;
            self.actions.push(PoolAction::Acquire { id, reused: true });
            return id;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.textures.push(PooledTexture {
            id, key, name: name.unwrap_or("").to_string(),
            users: 1, in_use: true,
        });
        self.actions.push(PoolAction::Acquire { id, reused: false });
        id
    }
    pub fn acquire_texture_1d(&mut self, extent: i32, mip_len: i32,
                              format: u8, usage: u32, name: Option<&str>) -> u32 {
        self.acquire(PoolKey { kind: TextureKind::Tex1d,
            extent: [extent, 1, 1], layer_len: 1, mip_len, format, usage,
            array: false }, name)
    }
    pub fn acquire_texture_1d_array(&mut self, extent: i32, layer_len: i32,
                                    mip_len: i32, format: u8, usage: u32,
                                    name: Option<&str>) -> u32 {
        self.acquire(PoolKey { kind: TextureKind::Tex1d,
            extent: [extent, 1, 1], layer_len, mip_len, format, usage,
            array: true }, name)
    }
    pub fn acquire_texture_2d(&mut self, extent: [i32; 2], mip_len: i32,
                              format: u8, usage: u32, name: Option<&str>) -> u32 {
        self.acquire(PoolKey { kind: TextureKind::Tex2d,
            extent: [extent[0], extent[1], 1], layer_len: 1, mip_len,
            format, usage, array: false }, name)
    }
    pub fn acquire_texture_2d_array(&mut self, extent: [i32; 2],
                                    layer_len: i32, mip_len: i32,
                                    format: u8, usage: u32,
                                    name: Option<&str>) -> u32 {
        self.acquire(PoolKey { kind: TextureKind::Tex2d,
            extent: [extent[0], extent[1], 1], layer_len, mip_len,
            format, usage, array: true }, name)
    }
    pub fn acquire_texture_3d(&mut self, extent: [i32; 3], mip_len: i32,
                              format: u8, usage: u32, name: Option<&str>) -> u32 {
        self.acquire(PoolKey { kind: TextureKind::Tex3d, extent,
            layer_len: 1, mip_len, format, usage, array: false }, name)
    }
    pub fn acquire_texture_cube(&mut self, extent: i32, mip_len: i32,
                                format: u8, usage: u32,
                                name: Option<&str>) -> u32 {
        self.acquire(PoolKey { kind: TextureKind::Cube,
            extent: [extent, extent, 1], layer_len: 6, mip_len, format,
            usage, array: false }, name)
    }
    pub fn acquire_texture_cube_array(&mut self, extent: i32, layer_len: i32,
                                      mip_len: i32, format: u8, usage: u32,
                                      name: Option<&str>) -> u32 {
        self.acquire(PoolKey { kind: TextureKind::Cube,
            extent: [extent, extent, 1], layer_len: layer_len * 6,
            mip_len, format, usage, array: true }, name)
    }
    pub fn release_texture(&mut self, id: u32) {
        if let Some(tex) = self.textures.iter_mut().find(|t| t.id == id) {
            tex.in_use = false;
            tex.users = (tex.users - 1).max(0);
        }
        self.actions.push(PoolAction::Release { id });
    }
    /// Drop idle textures; `force_free` also drops in-use ones.
    pub fn reset(&mut self, force_free: bool) {
        let before = self.textures.len();
        if force_free {
            self.textures.clear();
        } else {
            self.textures.retain(|t| t.in_use);
        }
        let freed = before - self.textures.len();
        self.actions.push(PoolAction::Reset { force_free, freed });
    }
    pub fn offset_users_count(&mut self, id: u32, offset: i32) {
        if let Some(tex) = self.textures.iter_mut().find(|t| t.id == id) {
            tex.users = (tex.users + offset).max(0);
        }
        self.actions.push(PoolAction::OffsetUsers { id, offset });
    }
    pub fn idle_count(&self) -> usize {
        self.textures.iter().filter(|t| !t.in_use).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reuse_and_reset() {
        let mut pool = TexturePool::new();
        let a = pool.acquire_texture_2d([64, 64], 1, 12, 1, Some("a"));
        let b = pool.acquire_texture_2d([64, 64], 1, 12, 1, Some("b"));
        assert_ne!(a, b);
        pool.release_texture(a);
        let c = pool.acquire_texture_2d([64, 64], 1, 12, 1, Some("c"));
        assert_eq!(a, c);
        pool.release_texture(b);
        pool.release_texture(c);
        assert_eq!(pool.idle_count(), 2);
        pool.reset(false);
        assert!(pool.textures.is_empty());
    }
}
