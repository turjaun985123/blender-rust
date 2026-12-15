//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_keyframing.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_keyframing.cc";
pub const ORIGINAL_LINES: u32 = 113;
pub const STATUS: &str = "written-partial: animrig action/channelbag and FCurve storage behind KeyframingProvider trait; frame loop and sample writing preserved";

pub const BEZT_IPO_LIN: u8 = 1;
#[derive(Clone, Copy, Debug, Default)]
pub struct SampleSelector {
    pub time: f64,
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
#[derive(Clone, Debug, Default)]
pub struct BezTriple {
    pub frame: f32,
    pub value: f32,
    pub ipo: u8,
    pub selected: bool,
    pub handle_auto: bool,
}
#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub bezt: Vec<BezTriple>,
}
#[derive(Clone, Debug, Default)]
pub struct FCurveDescriptor {
    pub rna_path: String,
    pub array_index: i32,
}
pub fn set_fcurve_sample(fcu: &mut FCurve, sample_index: i64, frame: f32, value: f32) {
    assert!(sample_index >= 0 && (sample_index as usize) < fcu.bezt.len());
    let bez = &mut fcu.bezt[sample_index as usize];
    bez.frame = frame;
    bez.value = value;
    bez.ipo = BEZT_IPO_LIN;
    bez.selected = true;
    bez.handle_auto = true;
}
pub trait KeyframingProvider {
    fn ensure_action(&mut self, id: u64) -> u64;
    fn ensure_channelbag(&mut self, action: u64, id: u64);
    /// Create a unique curve; `None` if it already exists.
    fn fcurve_create_unique(&mut self, descriptor: &FCurveDescriptor) -> Option<FCurve>;
    fn fcurve_handles_recalc(&mut self, fcurve: &FCurve);
}
#[derive(Clone, Debug, Default)]
pub struct FCurveCreationHelperBase {
    pub id: Option<u64>,
    pub action: Option<u64>,
    pub has_channelbag: bool,
    pub fcurves: Vec<FCurve>,
}
impl FCurveCreationHelperBase {
    pub fn new(id: u64) -> Self { Self { id: Some(id), ..Default::default() } }
    pub fn create_fcurve<P: KeyframingProvider>(
        &mut self,
        provider: &mut P,
        descriptor: &FCurveDescriptor,
        sample_count: i32,
    ) -> Option<usize> {
        let mut fcurve = provider.fcurve_create_unique(descriptor)?;
        fcurve.bezt.resize(sample_count.max(0) as usize, BezTriple::default());
        self.fcurves.push(fcurve);
        Some(self.fcurves.len() - 1)
    }
    pub fn finish<P: KeyframingProvider>(&mut self, provider: &mut P) {
        for fcurve in &self.fcurves {
            provider.fcurve_handles_recalc(fcurve);
        }
    }
}
pub trait FCurveCreationHelper {
    fn ensure_action_data(&mut self, sample_count: i32);
    fn set_fcurves_sample(&mut self, sample_info: &FrameSampleInfo);
    fn finish(&mut self);
}
/// Drive all helpers over the frame range implied by `time_info`.
pub fn create_keyframes<H: FCurveCreationHelper>(helpers: &mut [H], fps: f64, time_info: TimeInfo) {
    if helpers.is_empty() {
        return;
    }
    let start_frame = (time_info.min_time * fps).round() as i32;
    let end_frame = (time_info.max_time * fps).round() as i32;
    let sample_count = end_frame - start_frame + 1;
    for helper in helpers.iter_mut() {
        helper.ensure_action_data(sample_count);
    }
    let mut sample_index: i64 = 0;
    for frame in start_frame..=end_frame {
        let sample_info = FrameSampleInfo {
            selector: SampleSelector { time: frame as f64 / fps },
            sample_index,
            frame: frame as f32,
        };
        sample_index += 1;
        for helper in helpers.iter_mut() {
            helper.set_fcurves_sample(&sample_info);
        }
    }
    for helper in helpers.iter_mut() {
        helper.finish();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Helper { ensured: i32, samples: Vec<FrameSampleInfo>, finished: bool }
    impl FCurveCreationHelper for Helper {
        fn ensure_action_data(&mut self, sample_count: i32) { self.ensured = sample_count; }
        fn set_fcurves_sample(&mut self, sample_info: &FrameSampleInfo) { self.samples.push(*sample_info); }
        fn finish(&mut self) { self.finished = true; }
    }
    #[test]
    fn frame_loop() {
        let mut helpers = vec![Helper { ensured: 0, samples: Vec::new(), finished: false }];
        create_keyframes(&mut helpers, 24.0, TimeInfo { min_time: 0.0, max_time: 0.5 });
        assert_eq!(helpers[0].ensured, 13);
        assert_eq!(helpers[0].samples.len(), 13);
        assert_eq!(helpers[0].samples[12].frame, 12.0);
        assert_eq!(helpers[0].samples[12].sample_index, 12);
        assert!(helpers[0].finished);
        let mut none: Vec<Helper> = Vec::new();
        create_keyframes(&mut none, 24.0, TimeInfo { min_time: 0.0, max_time: 1.0 });
    }
    #[test]
    fn sample_flags() {
        let mut fcu = FCurve { bezt: vec![BezTriple::default()], ..Default::default() };
        set_fcurve_sample(&mut fcu, 0, 1.0, 2.0);
        assert_eq!(fcu.bezt[0].ipo, BEZT_IPO_LIN);
        assert!(fcu.bezt[0].selected);
        assert!(fcu.bezt[0].handle_auto);
    }
}
