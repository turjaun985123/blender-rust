// Rust port of upstream Blender file `source/blender/blenlib/intern/implicit_sharing.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/implicit_sharing.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 120;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

// Implicit sharing for trivial data: shared arrays are copied only when
// made mutable or resized while shared (copy-on-write). Upstream uses a
// ref-counted `ImplicitSharingInfo` with a MEM-allocator deleter; here
// the sharing info is an `Arc` with an atomic user count and a
// "mutable ensured" flag, and data is an owned byte buffer.
//
// Omission: raw pointer/alignment API (`make_trivial_data_mutable_impl`
// over `void *`) becomes a safe [`SharedBytes`] value type; alignment
// beyond `u8` is not preserved.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

/// Sharing state (`ImplicitSharingInfo` subset used by this file).
pub struct ImplicitSharingInfo {
    users: AtomicUsize,
    /// Set once mutability has been ensured for the sole user.
    ensured_mutable: AtomicBool,
}

impl ImplicitSharingInfo {
    pub fn new() -> Arc<Self> {
        Arc::new(Self { users: AtomicUsize::new(1), ensured_mutable: AtomicBool::new(false) })
    }
    pub fn add_user(&self) {
        self.users.fetch_add(1, Ordering::Relaxed);
    }
    /// Returns true when this was the last user.
    pub fn remove_user(&self) -> bool {
        self.users.fetch_sub(1, Ordering::AcqRel) == 1
    }
    pub fn user_count(&self) -> usize {
        self.users.load(Ordering::Relaxed)
    }
    /// Mutable when there is a single user.
    pub fn is_mutable(&self) -> bool {
        self.user_count() == 1
    }
    pub fn tag_ensured_mutable(&self) {
        self.ensured_mutable.store(true, Ordering::Relaxed);
    }
    pub fn is_ensured_mutable(&self) -> bool {
        self.ensured_mutable.load(Ordering::Relaxed)
    }
}

/// Byte array with implicit sharing (the data + info pair upstream
/// passes around as `void *` + `const ImplicitSharingInfo *`).
pub struct SharedBytes {
    data: Option<Arc<Vec<u8>>>,
    info: Option<Arc<ImplicitSharingInfo>>,
}

impl Default for SharedBytes {
    fn default() -> Self {
        Self::new()
    }
}

impl SharedBytes {
    pub fn new() -> Self {
        Self { data: None, info: None }
    }
    /// Wrap freshly allocated data (`info_for_mem_free_impl`).
    pub fn from_vec(data: Vec<u8>) -> Self {
        if data.is_empty() {
            return Self::new();
        }
        Self { data: Some(Arc::new(data)), info: Some(ImplicitSharingInfo::new()) }
    }
    pub fn as_slice(&self) -> &[u8] {
        self.data.as_deref().map(|v| v.as_slice()).unwrap_or(&[])
    }
    pub fn len(&self) -> usize {
        self.as_slice().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn user_count(&self) -> usize {
        self.info.as_ref().map(|i| i.user_count()).unwrap_or(0)
    }
    /// Share this data with another user (adds a user).
    pub fn share(&self) -> Self {
        if let Some(info) = &self.info {
            info.add_user();
        }
        Self { data: self.data.clone(), info: self.info.clone() }
    }
    /// Ensure the data can be mutated (`make_trivial_data_mutable_impl`):
    /// in place when sole user, otherwise copy and drop the old share.
    pub fn make_mutable(&mut self) -> &mut [u8] {
        if self.data.is_none() {
            // Empty slice from a dangling pointer (length 0, never read).
            return unsafe { std::slice::from_raw_parts_mut(std::ptr::NonNull::dangling().as_ptr(), 0) };
        }
        let info = self.info.as_ref().expect("data implies sharing info");
        if info.is_mutable() {
            info.tag_ensured_mutable();
        } else {
            let copied = self.as_slice().to_vec();
            // No manual remove_user: assigning over `*self` drops the
            // old value, whose Drop decrements the shared count once.
            *self = Self::from_vec(copied);
            self.info.as_ref().unwrap().tag_ensured_mutable();
        }
        // Sole owner now: Arc::get_mut must succeed.
        Arc::get_mut(self.data.as_mut().unwrap())
            .expect("sole user after make_mutable")
            .as_mut_slice()
    }
    /// Resize, preserving the common prefix (`resize_trivial_array_impl`).
    /// Reuses the sharing info when sole user (upstream reuses the MEM
    /// info); otherwise copies and starts a fresh share.
    pub fn resize(&mut self, new_size: usize) {
        if new_size == 0 {
            if let Some(info) = self.info.take() {
                info.remove_user();
            }
            self.data = None;
            return;
        }
        if self.data.is_none() {
            *self = Self::from_vec(vec![0u8; new_size]);
            return;
        }
        let info = self.info.as_ref().unwrap();
        if info.is_mutable() {
            let data = Arc::get_mut(self.data.as_mut().unwrap()).expect("sole user");
            data.resize(new_size, 0);
            info.tag_ensured_mutable();
        } else {
            let mut copied = vec![0u8; new_size];
            let keep = self.len().min(new_size);
            copied[..keep].copy_from_slice(&self.as_slice()[..keep]);
            // Drop of the overwritten value decrements the count once.
            *self = Self::from_vec(copied);
        }
    }
}

impl Drop for SharedBytes {
    fn drop(&mut self) {
        if let Some(info) = &self.info {
            info.remove_user();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_on_write() {
        let mut a = SharedBytes::from_vec(vec![1, 2, 3]);
        let b = a.share();
        assert_eq!(a.user_count(), 2);
        a.make_mutable()[0] = 99;
        assert_eq!(a.as_slice(), &[99, 2, 3]);
        assert_eq!(b.as_slice(), &[1, 2, 3]); // shared copy untouched
        assert_eq!(a.user_count(), 1);
        assert_eq!(b.user_count(), 1);
    }
    #[test]
    fn resize_paths() {
        let mut a = SharedBytes::new();
        a.resize(4);
        assert_eq!(a.as_slice(), &[0, 0, 0, 0]);
        a.make_mutable().copy_from_slice(&[1, 2, 3, 4]);
        let b = a.share();
        a.resize(2);
        assert_eq!(a.as_slice(), &[1, 2]);
        assert_eq!(b.as_slice(), &[1, 2, 3, 4]);
        a.resize(0);
        assert!(a.is_empty());
        assert_eq!(b.user_count(), 1);
    }
}
