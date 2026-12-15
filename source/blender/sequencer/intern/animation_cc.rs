//! Rust port of upstream Blender file `source/blender/sequencer/intern/animation.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: animrig channelbag/action storage as stand-in FCurve lists; depsgraph tagging omitted.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/animation.cc";
pub const ORIGINAL_LINES: u32 = 203;
pub const STATUS: &str = "written-partial";

pub const STRIP_TYPE_META: u32 = 1;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub bezier_x: Vec<[f32; 3]>,
    pub sample_x: Vec<f32>,
    pub has_group: bool,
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StripLite {
    pub name: String,
    pub strip_type: u32,
    pub seqbase: Vec<StripLite>,
}
pub fn animation_keyframes_exist(scene: &SceneAnim) -> bool {
    scene.has_animdata && scene.has_action && !scene.fcurves.is_empty()
}
pub fn animation_drivers_exist(scene: &SceneAnim) -> bool {
    scene.has_animdata && !scene.drivers.is_empty()
}
pub fn fcurve_matches(strip: &StripLite, fcurve: &FCurve) -> bool {
    let name = strip.name.get(2..).unwrap_or(&strip.name);
    fcurve.rna_path.starts_with("sequence_editor.strips_all[")
        && fcurve.rna_path.contains(&format!("\"{name}\""))
}
pub fn offset_animdata(scene: &mut SceneAnim, strip: &StripLite, ofs: f32) {
    if !animation_keyframes_exist(scene) || ofs == 0.0 { return; }
    for fcu in scene.fcurves.iter_mut().filter(|f| fcurve_matches(strip, f)) {
        for triple in &mut fcu.bezier_x { for x in triple { *x += ofs; } }
        for x in &mut fcu.sample_x { *x += ofs; }
    }
}
pub fn free_animdata(scene: &mut SceneAnim, strip: &StripLite) {
    if !animation_keyframes_exist(scene) { return; }
    scene.fcurves.retain(|f| !fcurve_matches(strip, f));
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
fn strip_animation_duplicate(strip: &StripLite, dst: &mut Vec<FCurve>,
                             src: &AnimationBackup) {
    if strip.strip_type == STRIP_TYPE_META {
        for child in &strip.seqbase { strip_animation_duplicate(child, dst, src); }
    }
    for fcu in src.channelbag_fcurves.iter().filter(|f| fcurve_matches(strip, f)) {
        let mut copy = fcu.clone();
        copy.has_group = false;
        dst.push(copy);
    }
}
fn strip_drivers_duplicate(strip: &StripLite, dst: &mut Vec<FCurve>,
                           src: &AnimationBackup) {
    if strip.strip_type == STRIP_TYPE_META {
        for child in &strip.seqbase { strip_drivers_duplicate(child, dst, src); }
    }
    for fcu in src.drivers.iter().filter(|f| fcurve_matches(strip, f)) {
        dst.push(fcu.clone());
    }
}
pub fn animation_duplicate_backup_to_scene(scene: &mut SceneAnim, strip: &StripLite,
                                           backup: &AnimationBackup) {
    if !backup.channelbag_fcurves.is_empty() {
        strip_animation_duplicate(strip, &mut scene.fcurves, backup);
    }
    if !backup.drivers.is_empty() {
        strip_drivers_duplicate(strip, &mut scene.drivers, backup);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backup_restore_duplicate() {
        let strip = StripLite { name: "SQClip".into(), strip_type: 3, seqbase: vec![] };
        let mut scene = SceneAnim { has_animdata: true, has_action: true,
            fcurves: vec![FCurve { rna_path:
                "sequence_editor.strips_all[\"Clip\"].volume".into(),
                bezier_x: vec![[0.0, 1.0, 2.0]], ..Default::default() }],
            drivers: vec![] };
        let mut backup = AnimationBackup::default();
        animation_backup_original(&mut scene, &mut backup);
        assert!(scene.fcurves.is_empty());
        animation_duplicate_backup_to_scene(&mut scene, &strip, &backup);
        assert_eq!(scene.fcurves.len(), 1);
        offset_animdata(&mut scene, &strip, 10.0);
        assert_eq!(scene.fcurves[0].bezier_x[0][1], 11.0);
        free_animdata(&mut scene, &strip);
        assert!(scene.fcurves.is_empty());
    }
}
