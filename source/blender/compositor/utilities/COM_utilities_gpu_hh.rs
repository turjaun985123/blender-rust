// Rust port of upstream Blender file `source/blender/compositor/utilities/COM_utilities_gpu.hh`.
// Upstream commit: 7d892b4e. Written, unverified (no build run).
// RAII GPU-texture reference. Omission: real GPU texture
// refcounting (`GPU_texture_ref`/`GPU_texture_free`) is modelled
// by a local stand-in handle with an explicit reference count.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/utilities/COM_utilities_gpu.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 29;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: real GPU texture refcounting (GPU_texture_ref/free) modelled by a local stand-in handle";

/// Local stand-in for `gpu::Texture`: an opaque GPU texture handle
/// with a reference count, mirroring the upstream ref/free pairing.
#[derive(Debug)]
pub struct GpuTexture {
    pub id: u64,
    ref_count: u32,
}

impl GpuTexture {
    pub fn new(id: u64) -> Self {
        Self { id, ref_count: 1 }
    }
    /// Stand-in for `GPU_texture_ref`.
    pub fn reference(&mut self) {
        self.ref_count += 1;
    }
    /// Stand-in for `GPU_texture_free`; returns true when the last
    /// reference was released and the texture would be destroyed.
    pub fn free(&mut self) -> bool {
        // Upstream deletes only on the 1 -> 0 transition; a further
        // free is an error there and must not report destruction again.
        if self.ref_count == 0 {
            return false;
        }
        self.ref_count -= 1;
        self.ref_count == 0
    }
    pub fn ref_count(&self) -> u32 {
        self.ref_count
    }
}

/// RAII wrapper around a GPU texture: takes a reference on creation
/// and releases it on drop, exactly like the upstream non-copyable,
/// non-movable `GPUTextureReference` (Rust ownership gives both
/// properties; the handle itself is not cloneable).
#[derive(Debug)]
pub struct GpuTextureReference {
    texture: GpuTexture,
}

impl GpuTextureReference {
    pub fn new(mut texture: GpuTexture) -> Self {
        texture.reference();
        Self { texture }
    }
    pub fn texture(&self) -> &GpuTexture {
        &self.texture
    }
    /// Release the held reference early, returning the texture with
    /// its count already decremented (no drop-time double release).
    pub fn into_texture(mut self) -> GpuTexture {
        self.texture.free();
        // Prevent Drop from releasing a second time.
        let texture = std::mem::replace(&mut self.texture, GpuTexture::new(0));
        std::mem::forget(self);
        texture
    }
}

impl Drop for GpuTextureReference {
    fn drop(&mut self) {
        self.texture.free();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_is_taken_and_released() {
        let texture = GpuTexture::new(7);
        assert_eq!(texture.ref_count(), 1);
        let held = GpuTextureReference::new(texture);
        assert_eq!(held.texture().ref_count(), 2);
        let back = held.into_texture();
        assert_eq!(back.id, 7);
        assert_eq!(back.ref_count(), 1);
    }

    #[test]
    fn free_reports_last_reference() {
        let mut texture = GpuTexture::new(1);
        assert!(texture.free());
        assert!(!texture.free());
    }
}
