//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_keyframing.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_keyframing.h";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written-partial: Alembic ISampleSelector and animrig action/channelbag behind KeyframingProvider trait; helper declaration preserved";

#[derive(Clone, Copy, Debug, Default)]
pub struct SampleSelector {
    pub time: f64,
    pub index: i64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameSampleInfo {
    pub selector: SampleSelector,
    pub sample_index: i64,
    pub frame: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct TimeInfo {
    pub min_time: f64,
    pub max_time: f64,
}
impl TimeInfo {
    pub fn is_valid(&self) -> bool {
        self.min_time <= self.max_time && self.min_time != f64::MAX && self.max_time != -f64::MAX
    }
}
/// One keyframed curve being built.
#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub samples: Vec<(f32, f32)>,
}
#[derive(Clone, Debug, Default)]
pub struct FCurveDescriptor {
    pub rna_path: String,
    pub array_index: i32,
}
/// External animation-system surface.
pub trait KeyframingProvider {
    fn ensure_action_data(&mut self, id: u64, sample_count: i32);
    fn create_fcurve(&mut self, descriptor: &FCurveDescriptor, sample_count: i32) -> FCurve;
    fn finish(&mut self, id: u64);
}
/// Base state for helpers that turn Alembic samples into FCurves.
#[derive(Clone, Debug, Default)]
pub struct FCurveCreationHelperBase {
    pub id: Option<u64>,
    pub action: Option<u64>,
    pub has_channelbag: bool,
    pub fcurves: Vec<FCurve>,
}
impl FCurveCreationHelperBase {
    pub fn new(id: u64) -> Self {
        Self { id: Some(id), ..Default::default() }
    }
    pub fn ensure_action_data<P: KeyframingProvider>(&mut self, provider: &mut P, sample_count: i32) {
        if let Some(id) = self.id {
            provider.ensure_action_data(id, sample_count);
            self.has_channelbag = true;
        }
    }
    pub fn create_fcurve<P: KeyframingProvider>(&mut self, provider: &mut P, descriptor: &FCurveDescriptor, sample_count: i32) -> usize {
        self.fcurves.push(provider.create_fcurve(descriptor, sample_count));
        self.fcurves.len() - 1
    }
    pub fn finish<P: KeyframingProvider>(&mut self, provider: &mut P) {
        if let Some(id) = self.id {
            provider.finish(id);
        }
    }
}
/// Virtual surface implemented per reader type.
pub trait FCurveCreationHelper {
    fn base(&self) -> &FCurveCreationHelperBase;
    fn base_mut(&mut self) -> &mut FCurveCreationHelperBase;
    fn set_fcurves_sample(&mut self, sample_info: &FrameSampleInfo);
    fn create_fcurves(&mut self, sample_count: i32);
    fn remove_unnecessary_fcurves(&mut self) {}
}
/// Write one sample into a curve at `sample_index`.
pub fn set_fcurve_sample(fcu: &mut FCurve, sample_index: i64, frame: f32, value: f32) {
    let index = sample_index.max(0) as usize;
    if index >= fcu.samples.len() {
        fcu.samples.resize(index + 1, (frame, 0.0));
    }
    fcu.samples[index] = (frame, value);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fcurve_sample_writes() {
        let mut fcu = FCurve::default();
        set_fcurve_sample(&mut fcu, 2, 3.0, 1.5);
        assert_eq!(fcu.samples.len(), 3);
        assert_eq!(fcu.samples[2], (3.0, 1.5));
        set_fcurve_sample(&mut fcu, 2, 3.0, 2.5);
        assert_eq!(fcu.samples[2].1, 2.5);
    }
    #[test]
    fn time_info_validity() {
        assert!(TimeInfo { min_time: 0.0, max_time: 1.0 }.is_valid());
        assert!(!TimeInfo { min_time: f64::MAX, max_time: -f64::MAX }.is_valid());
    }
}
