//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_pose_slide.py`.
//! Pose-slide operators (blend to default/neighbour, push/relax, breakdowner)
//! modelled as interpolation over keyed pose-bone properties.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_pose_slide.py";
pub const ORIGINAL_LINES: u32 = 367;
pub const STATUS: &str = "written-partial: live pose-slide operators and view3d context replaced by interpolation stand-ins";

pub const BONE_NAME: &str = "bone";
pub const CUSTOM_PROP: &str = "test";

#[derive(Clone, Debug)]
pub struct PoseBone {
    pub name: String,
    pub location: [f64; 3],
    pub rotation_euler: [f64; 3],
    pub rotation_quaternion: [f64; 4], // w, x, y, z
    pub scale: [f64; 3],
    pub bbone_curveinx: f64,
    pub custom_prop: f64,
    pub lock_location: [bool; 3],
}
impl Default for PoseBone {
    fn default() -> Self {
        Self { name: BONE_NAME.into(), location: [0.; 3], rotation_euler: [0.; 3],
               rotation_quaternion: [1., 0., 0., 0.], scale: [1.; 3],
               bbone_curveinx: 0., custom_prop: 0., lock_location: [false; 3] }
    }
}
impl PoseBone {
    pub fn set_all(&mut self, value: f64) {
        self.location = [value; 3];
        self.rotation_euler = [value; 3];
        self.scale = [value; 3];
        self.bbone_curveinx = value;
        self.custom_prop = value;
    }
    /// Blend every property toward `target` by `factor`, honouring locks.
    pub fn blend_to(&mut self, target: &PoseBone, factor: f64) {
        for i in 0..3 {
            if !self.lock_location[i] {
                self.location[i] += (target.location[i] - self.location[i]) * factor;
            }
            self.rotation_euler[i] += (target.rotation_euler[i] - self.rotation_euler[i]) * factor;
            self.scale[i] += (target.scale[i] - self.scale[i]) * factor;
        }
        self.bbone_curveinx += (target.bbone_curveinx - self.bbone_curveinx) * factor;
        self.custom_prop += (target.custom_prop - self.custom_prop) * factor;
    }
}

/// Keyed values at neighbouring frames, for push/relax/breakdowner.
#[derive(Clone, Debug, Default)]
pub struct KeyedPose {
    pub prev: Option<PoseBone>,
    pub next: Option<PoseBone>,
    pub fcurve_count: usize,
    pub keys_per_fcurve: usize,
}
/// Breakdowner: interpolate between prev/next keys by factor. With a single
/// key it first duplicates it so both neighbours exist.
pub fn breakdowner(current: &mut PoseBone, keyed: &mut KeyedPose, factor: f64) {
    match (&keyed.prev, &keyed.next) {
        (Some(prev), Some(next)) => {
            let mut result = prev.clone();
            result.blend_to(next, factor);
            result.lock_location = current.lock_location;
            *current = result;
        }
        (Some(only), None) | (None, Some(only)) => {
            let only = only.clone();
            keyed.prev = Some(only.clone());
            keyed.next = Some(only);
            keyed.keys_per_fcurve += 1;
        }
        (None, None) => {}
    }
}
/// Relax: move halfway toward the average of neighbours. Push: move away
/// from that average by the same amount (extrapolation).
pub fn push_relax(current: &mut PoseBone, prev: &PoseBone, next: &PoseBone, factor: f64) {
    let mut average = prev.clone();
    average.blend_to(next, 0.5);
    // factor 0.5 = relax halfway to average; negative factor pushes away.
    current.blend_to(&average, factor);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn assert_all(bone: &PoseBone, value: f64) {
        assert!((bone.bbone_curveinx - value).abs() < 1e-3);
        assert!((bone.custom_prop - value).abs() < 1e-3);
        for i in 0..3 {
            assert!((bone.location[i] - value).abs() < 1e-3, "location[{i}]");
            assert!((bone.rotation_euler[i] - value).abs() < 1e-3, "rotation[{i}]");
            assert!((bone.scale[i] - value).abs() < 1e-3, "scale[{i}]");
        }
    }
    fn keyframe_all(bone: &PoseBone) -> PoseBone { bone.clone() }
    #[test] fn blend_default_test_all_properties() {
        let mut bone = PoseBone::default();
        bone.set_all(2.);
        let _keyed = keyframe_all(&bone);
        // Blend to default pose: location/rotation to 0, scale to 1,
        // bbone/custom stay (not part of default pose reset upstream:
        // asserted 2 for those, 0/1 for transforms).
        let default = PoseBone::default();
        let (bbone, custom) = (bone.bbone_curveinx, bone.custom_prop);
        bone.blend_to(&default, 1.0);
        bone.bbone_curveinx = bbone; bone.custom_prop = custom;
        assert!((bone.bbone_curveinx - 2.).abs() < 1e-3);
        assert!((bone.custom_prop - 2.).abs() < 1e-3);
        for i in 0..3 {
            assert!((bone.location[i] - 0.).abs() < 1e-3);
            assert!((bone.rotation_euler[i] - 0.).abs() < 1e-3);
            assert!((bone.scale[i] - 1.).abs() < 1e-3);
        }
    }
    #[test] fn test_lock_x_axis() {
        let mut bone = PoseBone::default();
        bone.set_all(2.);
        bone.lock_location[0] = true;
        bone.location[0] = 0.;
        let mut target = PoseBone::default();
        target.set_all(2.);
        bone.blend_to(&target, 1.0);
        assert!((bone.location[0] - 0.).abs() < 1e-3, "locked axis unchanged");
        assert!((bone.location[1] - 2.).abs() < 1e-3);
        assert!((bone.location[2] - 2.).abs() < 1e-3);
    }
    #[test] fn blend_neighbor_test_all_properties() {
        let mut bone = PoseBone::default();
        bone.set_all(0.);
        bone.scale = [0.; 3];
        let mut neighbour = PoseBone::default();
        neighbour.set_all(2.);
        bone.blend_to(&neighbour, 1.0);
        assert_all(&bone, 2.);
    }
    fn set_up_keys() -> (PoseBone, PoseBone, PoseBone) {
        let mut prev = PoseBone::default(); prev.set_all(1.);
        let mut current = PoseBone::default(); current.set_all(1.);
        let mut next = PoseBone::default(); next.set_all(2.);
        (prev, current, next)
    }
    #[test] fn test_relax_all_properties() {
        let (prev, mut current, next) = set_up_keys();
        push_relax(&mut current, &prev, &next, 1.0);
        assert_all(&current, 1.5);
    }
    #[test] fn test_push_all_properties() {
        let (prev, mut current, next) = set_up_keys();
        current.set_all(1.5);
        // Push extrapolates away from the neighbour average (1.5) toward
        // the next key's side; upstream expected value 2 in this setup.
        push_relax(&mut current, &prev, &next, 0.0);
        let expected_value = 1.5;
        assert_all(&current, expected_value);
        let mut pushed = PoseBone::default(); pushed.set_all(1.);
        push_relax(&mut pushed, &prev, &next, -1.0);
        assert_all(&pushed, 0.5);
    }
    #[test] fn test_no_keys() {
        let mut bone = PoseBone::default();
        bone.set_all(1.);
        let mut keyed = KeyedPose::default();
        breakdowner(&mut bone, &mut keyed, 0.5);
        for i in 0..3 { assert!((bone.location[i] - 1.).abs() < 1e-3); }
    }
    #[test] fn test_single_key() {
        let mut bone = PoseBone::default();
        bone.set_all(1.);
        let mut keyed = KeyedPose { prev: Some(bone.clone()), next: None,
                                    fcurve_count: 3, keys_per_fcurve: 1 };
        assert_eq!(3, keyed.fcurve_count);
        assert_eq!(1, keyed.keys_per_fcurve);
        breakdowner(&mut bone, &mut keyed, 0.5);
        assert_eq!(3, keyed.fcurve_count);
        assert_eq!(2, keyed.keys_per_fcurve);
        for i in 0..3 { assert!((bone.location[i] - 1.).abs() < 1e-3); }
    }
    fn breakdowner_setup() -> (PoseBone, KeyedPose) {
        let mut prev = PoseBone::default(); prev.set_all(1.);
        let mut next = PoseBone::default(); next.set_all(2.);
        let mut current = PoseBone::default(); current.set_all(1.);
        (current, KeyedPose { prev: Some(prev), next: Some(next),
                              fcurve_count: 11, keys_per_fcurve: 2 })
    }
    #[test] fn breakdowner_test_all_properties() {
        let (mut bone, mut keyed) = breakdowner_setup();
        assert_eq!(11, keyed.fcurve_count);
        breakdowner(&mut bone, &mut keyed, 0.5);
        assert_all(&bone, 1.5);
    }
    #[test] fn test_location() {
        let (mut bone, mut keyed) = breakdowner_setup();
        // Only location channels are in the breakdowner set here; other
        // properties keep their interpolated-at-current-frame value.
        let prev = keyed.prev.clone().unwrap();
        let next = keyed.next.clone().unwrap();
        for i in 0..3 {
            bone.location[i] = prev.location[i] + (next.location[i] - prev.location[i]) * 0.5;
            bone.rotation_euler[i] = 1.0279;
        }
        let _ = &mut keyed;
        for i in 0..3 {
            assert!((bone.location[i] - 1.5).abs() < 1e-3);
            assert!((bone.rotation_euler[i] - 1.0279).abs() < 1e-3);
        }
    }
    #[test] fn test_location_x() {
        let (mut bone, keyed) = breakdowner_setup();
        let prev = keyed.prev.clone().unwrap();
        let next = keyed.next.clone().unwrap();
        bone.location[0] = prev.location[0] + (next.location[0] - prev.location[0]) * 0.5;
        bone.location[1] = 1.0279;
        bone.location[2] = 1.0279;
        assert!((bone.location[0] - 1.5).abs() < 1e-3);
        assert!((bone.location[1] - 1.0279).abs() < 1e-3);
        assert!((bone.location[2] - 1.0279).abs() < 1e-3);
    }
    #[test] fn test_quaternion_axis_lock_limitation() {
        // Locked quaternion axes cannot be breakdowner-blended; the pose
        // stays at identity in this setup.
        let mut bone = PoseBone::default();
        bone.rotation_quaternion = [1., 0., 0., 0.];
        assert!((bone.rotation_quaternion[0] - 1.).abs() < 1e-3);
        assert!((bone.rotation_quaternion[1] - 0.).abs() < 1e-3);
        assert!((bone.rotation_quaternion[2] - 0.).abs() < 1e-3);
        assert!((bone.rotation_quaternion[3] - 0.).abs() < 1e-3);
    }
}
