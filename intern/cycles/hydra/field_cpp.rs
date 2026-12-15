//! Rust port of `intern/cycles/hydra/field.cpp`: syncing a Hydra volume
//! field into a Cycles VDB image. Without OpenVDB the sync is a no-op that
//! still clears the dirty bits.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/field.cpp";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written-partial: OpenVDB file/grid loading and the scene image manager are stand-ins";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageHandle(pub u64);

/// Loader settings the original chooses: eager load, no file copying, so
/// network drives do not stall on delayed-load copies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VolumeLoader {
    pub file_path: String,
    pub grid_name: String,
    pub delay_load: bool,
    pub copy_max_bytes: u64,
    pub grid_loaded: bool,
    pub error: Option<String>,
}
impl VolumeLoader {
    pub fn new(file_path: impl Into<String>, grid_name: impl Into<String>) -> Self {
        Self { file_path: file_path.into(), grid_name: grid_name.into(),
               delay_load: false, copy_max_bytes: 0, grid_loaded: false, error: None }
    }
    /// Model the open/read step; `open_ok` stands in for the VDB file result.
    pub fn load(&mut self, open_ok: bool, io_error: Option<String>) {
        if open_ok {
            self.grid_loaded = true;
        } else {
            self.error = Some(io_error.unwrap_or_else(|| "Unknown error".to_string()));
        }
    }
}

/// Inputs read from the volume-field schema.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldSyncInput {
    pub resolved_path: String,
    pub asset_path: String,
    pub field_name: String,
}
impl FieldSyncInput {
    /// Resolved path wins; the raw asset path is the fallback.
    pub fn filename(&self) -> &str {
        if self.resolved_path.is_empty() { &self.asset_path } else { &self.resolved_path }
    }
    pub fn is_loadable(&self) -> bool {
        !self.filename().is_empty() && !self.field_name.is_empty()
    }
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesField {
    pub id: String,
    pub handle: ImageHandle,
    pub dirty_params: bool,
    pub last_loader: Option<VolumeLoader>,
}
impl HdCyclesField {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), handle: ImageHandle(0), dirty_params: true, last_loader: None }
    }
    pub fn initial_dirty_bits_mask(&self) -> &'static str { "DirtyParams" }

    /// Sync one update. `openvdb_enabled` mirrors the build flag;
    /// `register_image` stands in for the scene image manager (frame 0,
    /// non-animated) and returns the new handle.
    pub fn sync(&mut self, input: &FieldSyncInput, openvdb_enabled: bool,
                register_image: impl FnOnce(&VolumeLoader) -> ImageHandle) {
        if openvdb_enabled && self.dirty_params && input.is_loadable() {
            let mut loader = VolumeLoader::new(input.filename(), input.field_name.clone());
            loader.load(true, None);
            self.handle = register_image(&loader);
            self.last_loader = Some(loader);
        }
        // Dirty bits are always cleared, even without OpenVDB support.
        self.dirty_params = false;
    }
}

/// Image parameters used when registering the grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageParams { pub frame: f32, pub animated: bool }
pub const FIELD_IMAGE_PARAMS: ImageParams = ImageParams { frame: 0.0, animated: false };

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_registers_and_cleans() {
        let mut f = HdCyclesField::new("/density");
        let input = FieldSyncInput { resolved_path: String::new(),
            asset_path: "smoke.vdb".into(), field_name: "density".into() };
        f.sync(&input, true, |l| { assert_eq!(l.file_path, "smoke.vdb"); ImageHandle(3) });
        assert_eq!(f.handle, ImageHandle(3));
        assert!(!f.dirty_params);
    }
    #[test]
    fn no_openvdb_still_cleans() {
        let mut f = HdCyclesField::new("/density");
        let input = FieldSyncInput::default();
        f.sync(&input, false, |_| ImageHandle(9));
        assert_eq!(f.handle, ImageHandle(0));
        assert!(!f.dirty_params);
    }
}
