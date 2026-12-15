//! Rust equivalent of upstream Blender file `source/blender/io/alembic/tests/abc_export_test.cc`.
//! Test cases preserved; archive/scene/depsgraph replaced by a
//! stand-in implementing the same frame-sampling computation.
//! Tests written, not run.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/tests/abc_export_test.cc";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written-partial: Alembic archive writing behind stand-in frame sampler; time-sample cases preserved";

#[derive(Clone, Copy, Debug, Default)]
pub struct AlembicExportParams {
    pub shutter_open: f64,
    pub shutter_close: f64,
    pub frame_start: f64,
    pub frame_end: f64,
    pub frame_samples_xform: i32,
    pub frame_samples_shape: i32,
}
#[derive(Clone, Debug)]
pub struct Scene {
    pub frs_sec: i32,
    pub frs_sec_base: f32,
    pub id_name: String,
}
impl Scene {
    pub fn frames_per_second(&self) -> f64 {
        self.frs_sec as f64 / self.frs_sec_base as f64
    }
}

/// Stand-in archive: computes the union of transform/shape sample
/// frames. Samples are evenly spaced across the shutter interval,
/// starting at shutter_open, `samples` per frame.
#[derive(Clone, Debug)]
pub struct AbcArchive {
    pub params: AlembicExportParams,
    pub filepath: String,
    frames: Vec<f64>,
}
impl AbcArchive {
    pub fn new(params: AlembicExportParams, filepath: &str) -> Self {
        let mut frames = Vec::new();
        let mut frame = params.frame_start;
        while frame <= params.frame_end + 1e-9 {
            for samples in [params.frame_samples_xform, params.frame_samples_shape] {
                for i in 0..samples.max(1) {
                    let offset = params.shutter_open
                        + (params.shutter_close - params.shutter_open)
                            * i as f64 / samples.max(1) as f64;
                    frames.push(frame + offset);
                }
            }
            frame += 1.0;
        }
        frames.sort_by(|a, b| a.total_cmp(b));
        frames.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        Self { params, filepath: filepath.to_string(), frames }
    }
    pub fn frames(&self) -> &[f64] { &self.frames }
    fn is_sample_frame(&self, frame: f64, samples: i32) -> bool {
        let base = frame.floor();
        // Sample offsets are relative to the integer frame at or
        // before the shutter window containing `frame`.
        for candidate_base in [base - 1.0, base, base + 1.0] {
            if candidate_base < self.params.frame_start - 1e-9
                || candidate_base > self.params.frame_end + 1e-9
            {
                continue;
            }
            for i in 0..samples.max(1) {
                let offset = self.params.shutter_open
                    + (self.params.shutter_close - self.params.shutter_open)
                        * i as f64 / samples.max(1) as f64;
                if (candidate_base + offset - frame).abs() < 1e-5 { return true; }
            }
        }
        false
    }
    pub fn is_xform_frame(&self, frame: f64) -> bool {
        self.is_sample_frame(frame, self.params.frame_samples_xform)
    }
    pub fn is_shape_frame(&self, frame: f64) -> bool {
        self.is_sample_frame(frame, self.params.frame_samples_shape)
    }
}

/// Test fixture mirroring SetUp/TearDown/createArchive/deleteArchive.
pub struct AlembicExportTest {
    pub abc_archive: Option<AbcArchive>,
    pub params: AlembicExportParams,
    pub scene: Scene,
    pub file_deleted: bool,
}
impl AlembicExportTest {
    pub fn set_up() -> Self {
        Self {
            abc_archive: None,
            params: AlembicExportParams::default(),
            // Fake 25 FPS scene with a nonzero base.
            scene: Scene { frs_sec: 50, frs_sec_base: 2.0, id_name: "SCTestScene".into() },
            file_deleted: false,
        }
    }
    pub fn create_archive(&mut self) {
        if self.abc_archive.is_some() { self.delete_archive(); }
        self.abc_archive = Some(AbcArchive::new(self.params, "somefile.abc"));
    }
    pub fn delete_archive(&mut self) {
        self.abc_archive = None;
        self.file_deleted = true; // somefile.abc removed if it existed
    }
    pub fn tear_down(&mut self) { self.delete_archive(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn assert_near(expected: f64, actual: f64) {
        assert!((expected - actual).abs() < 1e-5, "expected {expected}, got {actual}");
    }

    #[test]
    fn time_samples_full_shutter_uniform() {
        // 5 samples per frame, for 2 frames.
        let mut test = AlembicExportTest::set_up();
        test.params.shutter_open = 0.0;
        test.params.shutter_close = 1.0;
        test.params.frame_start = 31.0;
        test.params.frame_end = 32.0;
        test.params.frame_samples_xform = 5;
        test.params.frame_samples_shape = 5;
        test.create_archive();
        let archive = test.abc_archive.as_ref().unwrap();
        let frames = archive.frames().to_vec();
        assert_eq!(10, frames.len());
        for (i, expected) in [31.0, 31.2, 31.4, 31.6, 31.8, 32.0, 32.2, 32.4, 32.6, 32.8]
            .iter().enumerate()
        {
            assert_near(*expected, frames[i]);
        }
        for frame in frames {
            assert!(archive.is_xform_frame(frame));
            assert!(archive.is_shape_frame(frame));
        }
        test.tear_down();
    }
    #[test]
    fn time_samples_full_shutter_different() {
        // 3 transform samples and 2 shape samples per frame, 2 frames.
        let mut test = AlembicExportTest::set_up();
        test.params.shutter_open = 0.0;
        test.params.shutter_close = 1.0;
        test.params.frame_start = 31.0;
        test.params.frame_end = 32.0;
        test.params.frame_samples_xform = 3;
        test.params.frame_samples_shape = 2;
        test.create_archive();
        let archive = test.abc_archive.as_ref().unwrap();
        let frames = archive.frames().to_vec();
        assert_eq!(8, frames.len());
        // (frame, is_xform, is_shape)
        let expected = [
            (31.0, true, true),
            (31.33333, true, false),
            (31.5, false, true),
            (31.66666, true, false),
            (32.0, true, true),
            (32.33333, true, false),
            (32.5, false, true),
            (32.66666, true, false),
        ];
        for (i, (frame, xform, shape)) in expected.iter().enumerate() {
            assert_near(*frame, frames[i]);
            assert_eq!(*xform, archive.is_xform_frame(frames[i]));
            assert_eq!(*shape, archive.is_shape_frame(frames[i]));
        }
        test.tear_down();
    }
    #[test]
    fn time_samples_180deg_shutter() {
        // 5 samples per frame, for 2 frames.
        let mut test = AlembicExportTest::set_up();
        test.params.shutter_open = -0.25;
        test.params.shutter_close = 0.25;
        test.params.frame_start = 31.0;
        test.params.frame_end = 32.0;
        test.params.frame_samples_xform = 5;
        test.params.frame_samples_shape = 5;
        test.create_archive();
        let archive = test.abc_archive.as_ref().unwrap();
        let frames = archive.frames().to_vec();
        assert_eq!(10, frames.len());
        for (i, expected) in [
            31.0 - 0.25, 31.0 - 0.15, 31.0 - 0.05, 31.0 + 0.05, 31.0 + 0.15,
            32.0 - 0.25, 32.0 - 0.15, 32.0 - 0.05, 32.0 + 0.05, 32.0 + 0.15,
        ].iter().enumerate()
        {
            assert_near(*expected, frames[i]);
        }
        test.tear_down();
    }
}
