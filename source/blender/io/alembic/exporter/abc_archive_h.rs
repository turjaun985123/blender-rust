//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_archive.h`.
//! Self-contained stand-in records; no copied upstream code. The Alembic
//! output archive itself lives behind [`AlembicArchiveProvider`].
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_archive.h";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: Alembic OArchive/OBox3dProperty and ofstream behind AlembicArchiveProvider trait; frame-set and subset logic preserved";

use std::collections::BTreeSet;

/// Ordered set of (possibly fractional) frames, upstream `Frames`.
pub type Frames = BTreeSet<FrameKey>;

/// `f64` wrapper with total ordering so frames can live in a `BTreeSet`,
/// mirroring `std::set<double>`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameKey(pub f64);
impl Eq for FrameKey {}
impl PartialOrd for FrameKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for FrameKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

/// Which subset of writers writes on a given frame (from the common
/// hierarchy-iterator header).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExportSubset {
    pub transforms: bool,
    pub shapes: bool,
}

/// Axis-aligned bounds in double precision (stand-in `Imath::Box3d`).
#[derive(Clone, Copy, Debug)]
pub struct Box3d {
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub empty: bool,
}
impl Default for Box3d {
    fn default() -> Self {
        Self { min: [0.0; 3], max: [0.0; 3], empty: true }
    }
}
impl Box3d {
    pub fn extend_by(&mut self, other: &Box3d) {
        if other.empty {
            return;
        }
        if self.empty {
            *self = *other;
            return;
        }
        for i in 0..3 {
            self.min[i] = self.min[i].min(other.min[i]);
            self.max[i] = self.max[i].max(other.max[i]);
        }
    }
}

/// Export parameters relevant to archive creation (stand-in
/// `AlembicExportParams` fields used by the archive).
#[derive(Clone, Debug)]
pub struct AlembicExportParams {
    pub frame_start: f64,
    pub frame_end: f64,
    pub frame_samples_xform: u32,
    pub frame_samples_shape: u32,
    pub shutter_open: f64,
    pub shutter_close: f64,
    pub global_scale: f32,
}
impl Default for AlembicExportParams {
    fn default() -> Self {
        Self {
            frame_start: 1.0,
            frame_end: 250.0,
            frame_samples_xform: 1,
            frame_samples_shape: 1,
            shutter_open: 0.0,
            shutter_close: 0.0,
            global_scale: 1.0,
        }
    }
}

/// The external Alembic library surface the archive needs: opening the
/// output file, registering time samplings and writing the archive
/// bounding-box property.
pub trait AlembicArchiveProvider {
    /// Open `filepath` for writing and stamp archive metadata; returns
    /// false when the stream cannot be opened.
    fn open_archive(&mut self, filepath: &str, params: &AlembicExportParams) -> bool;
    /// Register a time sampling; returns its index in the archive.
    fn add_time_sampling(&mut self, samples_per_frame: u32, shutter: (f64, f64)) -> u32;
    fn set_archive_bounding_box(&mut self, bounds: &Box3d);
    fn close_archive(&mut self);
}

/// Container for an Alembic archive and its time-sampling info.
pub struct AbcArchive<P: AlembicArchiveProvider> {
    pub provider: P,
    pub filepath: String,
    pub params: AlembicExportParams,
    time_sampling_index_transforms: u32,
    time_sampling_index_shapes: u32,
    xform_frames: Frames,
    shape_frames: Frames,
    export_frames: Frames,
    bounding_box: Box3d,
    opened: bool,
}

impl<P: AlembicArchiveProvider> AbcArchive<P> {
    pub fn new(mut provider: P, params: AlembicExportParams, filepath: &str) -> Self {
        let opened = provider.open_archive(filepath, &params);
        let time_sampling_index_transforms =
            provider.add_time_sampling(params.frame_samples_xform, (params.shutter_open, params.shutter_close));
        let time_sampling_index_shapes =
            provider.add_time_sampling(params.frame_samples_shape, (params.shutter_open, params.shutter_close));
        Self {
            provider,
            filepath: filepath.to_string(),
            params,
            time_sampling_index_transforms,
            time_sampling_index_shapes,
            xform_frames: Frames::new(),
            shape_frames: Frames::new(),
            export_frames: Frames::new(),
            bounding_box: Box3d::default(),
            opened,
        }
    }

    pub fn is_open(&self) -> bool {
        self.opened
    }
    pub fn time_sampling_index_transforms(&self) -> u32 {
        self.time_sampling_index_transforms
    }
    pub fn time_sampling_index_shapes(&self) -> u32 {
        self.time_sampling_index_shapes
    }

    pub fn add_xform_frame(&mut self, frame: f64) {
        self.xform_frames.insert(FrameKey(frame));
        self.export_frames.insert(FrameKey(frame));
    }
    pub fn add_shape_frame(&mut self, frame: f64) {
        self.shape_frames.insert(FrameKey(frame));
        self.export_frames.insert(FrameKey(frame));
    }

    /// All export frames in ascending order (`frames_begin`/`frames_end`).
    pub fn frames(&self) -> impl Iterator<Item = f64> + '_ {
        self.export_frames.iter().map(|f| f.0)
    }
    pub fn total_frame_count(&self) -> usize {
        self.export_frames.len()
    }
    pub fn is_xform_frame(&self, frame: f64) -> bool {
        self.xform_frames.contains(&FrameKey(frame))
    }
    pub fn is_shape_frame(&self, frame: f64) -> bool {
        self.shape_frames.contains(&FrameKey(frame))
    }
    pub fn export_subset_for_frame(&self, frame: f64) -> ExportSubset {
        ExportSubset {
            transforms: self.is_xform_frame(frame),
            shapes: self.is_shape_frame(frame),
        }
    }

    pub fn update_bounding_box(&mut self, bounds: &Box3d) {
        self.bounding_box.extend_by(bounds);
        let merged = self.bounding_box;
        self.provider.set_archive_bounding_box(&merged);
    }
    pub fn bounding_box(&self) -> &Box3d {
        &self.bounding_box
    }
    pub fn close(&mut self) {
        if self.opened {
            self.provider.close_archive();
            self.opened = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeProvider {
        samplings: u32,
        bbox: Option<Box3d>,
        closed: bool,
    }
    impl AlembicArchiveProvider for FakeProvider {
        fn open_archive(&mut self, _filepath: &str, _params: &AlembicExportParams) -> bool {
            true
        }
        fn add_time_sampling(&mut self, _n: u32, _shutter: (f64, f64)) -> u32 {
            self.samplings += 1;
            self.samplings
        }
        fn set_archive_bounding_box(&mut self, bounds: &Box3d) {
            self.bbox = Some(*bounds);
        }
        fn close_archive(&mut self) {
            self.closed = true;
        }
    }

    #[test]
    fn frame_sets_and_subset() {
        let mut archive = AbcArchive::new(FakeProvider::default(), AlembicExportParams::default(), "/tmp/x.abc");
        archive.add_xform_frame(1.0);
        archive.add_xform_frame(2.0);
        archive.add_shape_frame(2.0);
        assert_eq!(archive.total_frame_count(), 2);
        assert_eq!(archive.frames().collect::<Vec<_>>(), vec![1.0, 2.0]);
        assert_eq!(
            archive.export_subset_for_frame(1.0),
            ExportSubset { transforms: true, shapes: false }
        );
        assert_eq!(
            archive.export_subset_for_frame(2.0),
            ExportSubset { transforms: true, shapes: true }
        );
        assert_ne!(archive.time_sampling_index_transforms(), archive.time_sampling_index_shapes());
    }

    #[test]
    fn bounding_box_merges() {
        let mut archive = AbcArchive::new(FakeProvider::default(), AlembicExportParams::default(), "/tmp/x.abc");
        archive.update_bounding_box(&Box3d { min: [-1.0; 3], max: [1.0; 3], empty: false });
        archive.update_bounding_box(&Box3d { min: [0.0, -2.0, 0.0], max: [3.0, 0.0, 0.0], empty: false });
        assert_eq!(archive.bounding_box().min, [-1.0, -2.0, -1.0]);
        assert_eq!(archive.bounding_box().max, [3.0, 1.0, 1.0]);
        archive.close();
        assert!(archive.provider.closed);
    }
}
