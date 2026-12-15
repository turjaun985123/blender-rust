//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_animation.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: animrig action/slot internals are stand-in FCurve records (see intern/animation).

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_animation.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    /// Bezier key x/y triples flattened as (handle_left, key, handle_right) x-coords.
    pub bezier_x: Vec<[f32; 3]>,
    pub sample_x: Vec<f32>,
    pub is_driver: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneAnim {
    pub has_animdata: bool,
    pub has_action: bool,
    pub fcurves: Vec<FCurve>,
    pub drivers: Vec<FCurve>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimationBackup {
    pub channelbag_fcurves: Vec<FCurve>,
    pub drivers: Vec<FCurve>,
}
pub fn animation_keyframes_exist(scene: &SceneAnim) -> bool {
    scene.has_animdata && scene.has_action && !scene.fcurves.is_empty()
}
pub fn animation_drivers_exist(scene: &SceneAnim) -> bool {
    scene.has_animdata && !scene.drivers.is_empty()
}
/// Strip animation lives under `sequence_editor.strips_all["<name>"]...`;
/// the DNA name's two-char ID prefix is skipped upstream.
pub fn fcurve_matches(strip_name: &str, fcurve: &FCurve) -> bool {
    let name = strip_name.get(2..).unwrap_or(strip_name);
    fcurve.rna_path.starts_with("sequence_editor.strips_all[")
        && fcurve.rna_path.contains(&format!("\"{name}\""))
}
pub fn offset_animdata(scene: &mut SceneAnim, strip_name: &str, ofs: f32) {
    if !animation_keyframes_exist(scene) || ofs == 0.0 { return; }
    for fcu in scene.fcurves.iter_mut().filter(|f| fcurve_matches(strip_name, f)) {
        for triple in &mut fcu.bezier_x { for x in triple { *x += ofs; } }
        for x in &mut fcu.sample_x { *x += ofs; }
    }
}
pub fn free_animdata(scene: &mut SceneAnim, strip_name: &str) {
    if !animation_keyframes_exist(scene) { return; }
    scene.fcurves.retain(|f| !fcurve_matches(strip_name, f));
}
pub fn animation_backup_original(scene: &mut SceneAnim, backup: &mut AnimationBackup) {
    if animation_keyframes_exist(scene) {
        backup.channelbag_fcurves = std::mem::take(&mut scene.fcurves);
    }
    if animation_drivers_exist(scene) {
        backup.drivers = std::mem::take(&mut scene.drivers);
    }
}
pub fn animation_restore_original(scene: &mut SceneAnim, backup: &mut AnimationBackup) {
    if !backup.channelbag_fcurves.is_empty() {
        scene.fcurves = std::mem::take(&mut backup.channelbag_fcurves);
    }
    if !backup.drivers.is_empty() {
        scene.drivers = std::mem::take(&mut backup.drivers);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn match_and_offset() {
        let mut scene = SceneAnim { has_animdata: true, has_action: true,
            fcurves: vec![FCurve { rna_path: "sequence_editor.strips_all[\"Clip\"].blend_alpha".into(),
                                   bezier_x: vec![[0.0, 1.0, 2.0]], ..Default::default() }],
            drivers: vec![] };
        assert!(fcurve_matches("SQClip", &scene.fcurves[0]));
        offset_animdata(&mut scene, "SQClip", 5.0);
        assert_eq!(scene.fcurves[0].bezier_x[0], [5.0, 6.0, 7.0]);
    }
}
