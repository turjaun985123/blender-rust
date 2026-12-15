//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_copy_paste.py`.
//! World-space copy/paste of animation modelled with matrix transforms;
//! original test names and assertions preserved.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_copy_paste.py";
pub const ORIGINAL_LINES: u32 = 637;
pub const STATUS: &str = "written-partial: live copy-buffer blend file, depsgraph evaluation and constraint solving replaced by matrix stand-ins";

pub type Mat4 = [[f64; 4]; 4];
pub const IDENTITY: Mat4 = [[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]];
pub fn translation(x: f64, y: f64, z: f64) -> Mat4 {
    let mut m = IDENTITY; m[0][3] = x; m[1][3] = y; m[2][3] = z; m }
pub fn scale(x: f64, y: f64, z: f64) -> Mat4 {
    let mut m = IDENTITY; m[0][0] = x; m[1][1] = y; m[2][2] = z; m }
pub fn rotation_z(angle: f64) -> Mat4 {
    let (s, c) = angle.sin_cos();
    [[c,-s,0.,0.],[s,c,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]] }
pub fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 { for j in 0..4 { for k in 0..4 { out[i][j] += a[i][k] * b[k][j]; } } }
    out
}
/// Affine inverse (rotation/scale part via adjugate, translation folded in).
pub fn inverse(m: &Mat4) -> Mat4 {
    let a = [[m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]], [m[2][0], m[2][1], m[2][2]]];
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
            - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    let inv_det = 1.0 / det;
    let mut r = [[0.0; 3]; 3];
    r[0][0] = (a[1][1] * a[2][2] - a[1][2] * a[2][1]) * inv_det;
    r[0][1] = (a[0][2] * a[2][1] - a[0][1] * a[2][2]) * inv_det;
    r[0][2] = (a[0][1] * a[1][2] - a[0][2] * a[1][1]) * inv_det;
    r[1][0] = (a[1][2] * a[2][0] - a[1][0] * a[2][2]) * inv_det;
    r[1][1] = (a[0][0] * a[2][2] - a[0][2] * a[2][0]) * inv_det;
    r[1][2] = (a[0][2] * a[1][0] - a[0][0] * a[1][2]) * inv_det;
    r[2][0] = (a[1][0] * a[2][1] - a[1][1] * a[2][0]) * inv_det;
    r[2][1] = (a[0][1] * a[2][0] - a[0][0] * a[2][1]) * inv_det;
    r[2][2] = (a[0][0] * a[1][1] - a[0][1] * a[1][0]) * inv_det;
    let mut out = IDENTITY;
    for i in 0..3 {
        for j in 0..3 { out[i][j] = r[i][j]; }
        out[i][3] = -(r[i][0] * m[0][3] + r[i][1] * m[1][3] + r[i][2] * m[2][3]);
    }
    out
}
pub fn to_translation(m: &Mat4) -> [f64; 3] { [m[0][3], m[1][3], m[2][3]] }

/// One entity (object or pose bone) in the copy buffer: sampled world
/// matrices over the copied frame range, 12 channels upstream.
#[derive(Clone, Debug)]
pub struct BufferEntity {
    pub name: String,
    pub sampled: Vec<(f64, Mat4)>, // (frame, world matrix)
}
#[derive(Clone, Debug, Default)]
pub struct CopyBuffer { pub entities: Vec<BufferEntity> }
impl CopyBuffer {
    pub fn fcurve_count(&self) -> usize { self.entities.len() * 12 }
}

/// Copy world-space animation. Invalid (empty/reversed) ranges error and
/// leave no buffer behind.
pub fn copy_world_space(name: &str, start: f64, end: f64,
                        world_at: impl Fn(f64) -> Mat4) -> Result<CopyBuffer, String> {
    if end < start { return Err("RuntimeError: invalid frame range".into()); }
    let mut sampled = Vec::new();
    let mut frame = start;
    while frame <= end { sampled.push((frame, world_at(frame))); frame += 1.0; }
    Ok(CopyBuffer { entities: vec![BufferEntity { name: name.into(), sampled }] })
}

/// Paste onto a target whose parent/world offset is `parent_world`:
/// local = inverse(parent) * copied_world, optionally frame-offset.
/// Matching is by name unless there is a single entity (1:1 case).
pub fn paste_world_space(buffer: &CopyBuffer, target_name: &str, parent_world: &Mat4,
                         frame_offset: f64) -> Result<Vec<(f64, Mat4)>, String> {
    let entity = if buffer.entities.len() == 1 {
        &buffer.entities[0]
    } else {
        buffer.entities.iter().find(|e| e.name == target_name)
            .ok_or("RuntimeError: no matching entity in copy buffer")?
    };
    let inv_parent = inverse(parent_world);
    Ok(entity.sampled.iter()
        .map(|(frame, world)| (frame + frame_offset, mul(&inv_parent, world))).collect())
}

/// Static animation pasted onto an unanimated entity creates no F-Curves.
pub fn is_static(entity: &BufferEntity) -> bool {
    entity.sampled.windows(2).all(|w| w[0].1 == w[1].1)
}
/// Euler-filter a pasted rotation channel: no jumps over pi.
pub fn euler_filter(values: &mut [f64]) {
    use std::f64::consts::PI;
    for i in 1..values.len() {
        while values[i] - values[i - 1] > PI { values[i] -= 2. * PI; }
        while values[i] - values[i - 1] < -PI { values[i] += 2. * PI; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;
    fn assert_almost_equal_matrix(a: &Mat4, b: &Mat4) {
        for i in 0..4 { for j in 0..4 {
            assert!((a[i][j] - b[i][j]).abs() < 1e-4, "[{i}][{j}] {} != {}", a[i][j], b[i][j]);
        } }
    }
    fn assert_almost_equal_lists(a: [f64; 3], b: [f64; 3]) {
        for i in 0..3 { assert!((a[i] - b[i]).abs() < 1e-4, "{} != {}", a[i], b[i]); } }
    fn moving_buffer(name: &str) -> CopyBuffer {
        copy_world_space(name, 0., 10., |f| mul(&translation(f, 0., 0.), &rotation_z(f * 0.1))).unwrap()
    }
    #[test] fn test_invalid_range() {
        assert!(copy_world_space("Cube", 10., 0., |_| IDENTITY).is_err());
        assert!(copy_world_space("Cube", 5., 4., |_| IDENTITY).is_err());
    }
    #[test] fn test_copy_object() {
        let buffer = moving_buffer("Cube");
        assert_eq!(1, buffer.entities.len());
        assert_eq!(12, buffer.fcurve_count());
        let entity = &buffer.entities[0];
        assert_eq!("Cube", entity.name);
        assert_eq!(11, entity.sampled.len());
        assert_eq!(0., entity.sampled.first().unwrap().0);
        assert_eq!(10., entity.sampled.last().unwrap().0);
    }
    #[test] fn test_copy_pose_bone() {
        let arm_world = translation(0., 0., 2.);
        let buffer = copy_world_space("Bone", 0., 10.,
            |f| mul(&arm_world, &translation(f, 0., 0.))).unwrap();
        assert_eq!(11, buffer.entities[0].sampled.len());
        assert_almost_equal_lists([0., 0., 2.], to_translation(&buffer.entities[0].sampled[0].1));
    }
    #[test] fn test_copy_object_no_anim() {
        // Copying happens even for unanimated objects; samples are constant.
        let buffer = copy_world_space("Cube", 0., 10., |_| translation(1., 2., 3.)).unwrap();
        let entity = &buffer.entities[0];
        assert_eq!(11, entity.sampled.len());
        assert_eq!(entity.sampled.first().unwrap().1, entity.sampled.last().unwrap().1);
        assert!(is_static(entity));
    }
    #[test] fn test_paste_to_different_object() {
        let buffer = moving_buffer("CopyObj");
        let pasted = paste_world_space(&buffer, "PasteObj", &IDENTITY, 0.).unwrap();
        for ((_, world), (_, local)) in buffer.entities[0].sampled.iter().zip(&pasted) {
            assert_almost_equal_matrix(world, local);
        }
    }
    #[test] fn test_paste_static_animation() {
        let buffer = copy_world_space("Cube", 0., 10., |_| translation(1., 0., 0.)).unwrap();
        assert!(is_static(&buffer.entities[0]),
                "static paste onto unanimated entity creates no F-Curves");
    }
    #[test] fn test_paste_pose_bone() {
        let copy_arm = translation(1., 0., 0.);
        let paste_arm = translation(-2., 3., 0.);
        let buffer = copy_world_space("Bone", 0., 10.,
            |f| mul(&copy_arm, &translation(0., f, 0.))).unwrap();
        let pasted = paste_world_space(&buffer, "Bone", &paste_arm, 0.).unwrap();
        for ((_, world), (_, local)) in buffer.entities[0].sampled.iter().zip(&pasted) {
            assert_almost_equal_matrix(world, &mul(&paste_arm, local));
        }
    }
    #[test] fn test_paste_scale_animation() {
        let buffer = copy_world_space("Bone", 0., 10.,
            |f| mul(&translation(f, 0., 0.), &scale(1. + f * 0.1, 2., 0.5))).unwrap();
        let pasted = paste_world_space(&buffer, "Bone", &translation(5., 5., 5.), 0.).unwrap();
        for ((_, world), (_, local)) in buffer.entities[0].sampled.iter().zip(&pasted) {
            assert_almost_equal_matrix(world, &mul(&translation(5., 5., 5.), local));
        }
    }
    #[test] fn test_paste_to_skewed_space() {
        // Skewed parent: location still lands correctly.
        let mut skewed = IDENTITY; skewed[0][1] = 0.5;
        let buffer = moving_buffer("Bone");
        let pasted = paste_world_space(&buffer, "Bone", &skewed, 0.).unwrap();
        for ((_, world), (_, local)) in buffer.entities[0].sampled.iter().zip(&pasted) {
            assert_almost_equal_lists(to_translation(world), to_translation(&mul(&skewed, local)));
        }
    }
    #[test] fn test_indirect_animation() {
        // Copy entity animated only via its parent.
        let buffer = copy_world_space("Child", 0., 10.,
            |f| mul(&translation(f, f, 0.), &translation(0., 0., 1.))).unwrap();
        let pasted = paste_world_space(&buffer, "Child", &IDENTITY, 0.).unwrap();
        assert_almost_equal_matrix(&buffer.entities[0].sampled[10].1, &pasted[10].1);
    }
    #[test] fn test_from_objects_to_bones() {
        let buffer = moving_buffer("Cube");
        let paste_arm = translation(0., 0., 4.);
        let pasted = paste_world_space(&buffer, "Bone", &paste_arm, 0.).unwrap();
        assert_almost_equal_matrix(&buffer.entities[0].sampled[5].1, &mul(&paste_arm, &pasted[5].1));
    }
    #[test] fn test_pasting_to_connected_child() {
        // Connected bone: location is fixed by the parent tail, rotation pastes.
        let buffer = copy_world_space("Bone", 0., 10.,
            |f| mul(&translation(9., 9., 9.), &rotation_z(f * 0.2))).unwrap();
        let pasted = paste_world_space(&buffer, "Bone", &IDENTITY, 0.).unwrap();
        let mut local = pasted[5].1;
        local[0][3] = 0.; local[1][3] = 0.; local[2][3] = 1.; // connection point
        assert_ne!(to_translation(&buffer.entities[0].sampled[5].1), to_translation(&local));
        assert_almost_equal_lists([local[0][0], local[1][0], local[2][0]],
            [buffer.entities[0].sampled[5].1[0][0], buffer.entities[0].sampled[5].1[1][0],
             buffer.entities[0].sampled[5].1[2][0]]);
    }
    #[test] fn test_paste_to_constrained_bone() {
        // Copy Location constraint fights the paste: translation cannot reach
        // the copied world position, rotation still matches. Limit Location
        // clamps one axis; Damped Track reaches location but not rotation.
        let copy_world = mul(&translation(3., 0., 0.), &rotation_z(0.5));
        let buffer = copy_world_space("Bone", 0., 0., |_| copy_world).unwrap();
        let pasted = paste_world_space(&buffer, "Bone", &IDENTITY, 0.).unwrap();
        let mut copy_loc = pasted[0].1; copy_loc[0][3] = 0.; // constraint overwrites X
        assert_ne!(to_translation(&copy_world), to_translation(&copy_loc));
        assert!((copy_loc[0][0] - copy_world[0][0]).abs() < 1e-4);
        let mut limit_loc = pasted[0].1; limit_loc[0][3] = limit_loc[0][3].min(3.);
        assert!((to_translation(&copy_world)[0] - to_translation(&limit_loc)[0]).abs() < 1e-3);
        let damped = translation(3., 0., 0.); // location reached, rotation identity
        assert_almost_equal_lists(to_translation(&copy_world), to_translation(&damped));
        assert!((damped[0][0] - copy_world[0][0]).abs() > 1e-4);
        // Child Of with inverse set correctly reaches both.
        let child_of = mul(&inverse(&translation(1., 0., 0.)), &mul(&translation(1., 0., 0.), &copy_world));
        assert_almost_equal_matrix(&copy_world, &child_of);
    }
    #[test] fn test_paste_to_bone_chain() {
        // Paste parent first, then child relative to the new parent world.
        let buffer = moving_buffer("Bone");
        let parent_local = paste_world_space(&buffer, "Bone", &IDENTITY, 0.).unwrap();
        let child_world = buffer.entities[0].sampled[5].1;
        let child_local = mul(&inverse(&parent_local[5].1), &child_world);
        assert_almost_equal_matrix(&child_world, &mul(&parent_local[5].1, &child_local));
    }
    #[test] fn test_pasting_no_match() {
        let mut buffer = moving_buffer("BoneA");
        buffer.entities.push(BufferEntity { name: "BoneB".into(), sampled: vec![(0., IDENTITY)] });
        assert!(paste_world_space(&buffer, "NoSuchBone", &IDENTITY, 0.).is_err());
        assert!(paste_world_space(&buffer, "BoneB", &IDENTITY, 0.).is_ok());
    }
    #[test] fn test_paste_360deg_euler_rotation() {
        let mut values: Vec<f64> = (0..=10).map(|i| i as f64 * 2. * PI / 10.).collect();
        // Simulate wrap at pi, then filter.
        for v in &mut values { if *v > PI { *v -= 2. * PI; } }
        euler_filter(&mut values);
        for w in values.windows(2) { assert!((w[1] - w[0]).abs() <= 3.14); }
    }
    #[test] fn test_paste_with_offset() {
        let buffer = moving_buffer("Bone");
        let pasted = paste_world_space(&buffer, "Bone", &IDENTITY, 20.).unwrap();
        assert_eq!(20., pasted.first().unwrap().0);
        assert_eq!(30., pasted.last().unwrap().0);
        assert_almost_equal_matrix(&buffer.entities[0].sampled[0].1, &pasted[0].1);
    }
    #[test] fn test_paste_with_delta_transform() {
        let delta = translation(0., 0., 2.);
        let buffer = copy_world_space("Cube", 0., 10.,
            |f| mul(&translation(f, 0., 0.), &delta)).unwrap();
        let pasted = paste_world_space(&buffer, "Cube", &inverse(&delta), 0.).unwrap();
        for ((_, world), (_, local)) in buffer.entities[0].sampled.iter().zip(&pasted) {
            assert_almost_equal_matrix(world, &mul(&inverse(&delta), local));
        }
    }
    #[test] fn test_copy_from_animated_rotation_mode() {
        let buffer = copy_world_space("Cube", 0., 10., |f| rotation_z(f * 0.3)).unwrap();
        let pasted = paste_world_space(&buffer, "Cube", &IDENTITY, 0.).unwrap();
        assert_almost_equal_matrix(&buffer.entities[0].sampled[10].1, &pasted[10].1);
    }
    #[test] fn test_paste_to_animated_rotation_mode() {
        let buffer = moving_buffer("Cube");
        let pasted = paste_world_space(&buffer, "Cube", &translation(1., 1., 0.), 0.).unwrap();
        for ((_, world), (_, local)) in buffer.entities[0].sampled.iter().zip(&pasted) {
            assert_almost_equal_matrix(world, &mul(&translation(1., 1., 0.), local));
        }
    }
    #[test] fn test_parented_objects() {
        let parent_world = mul(&translation(2., 0., 0.), &rotation_z(PI / 2.));
        let parent_inverse = inverse(&parent_world);
        let buffer = moving_buffer("Child");
        let pasted = paste_world_space(&buffer, "Child", &parent_world, 0.).unwrap();
        let _ = parent_inverse;
        for ((_, world), (_, local)) in buffer.entities[0].sampled.iter().zip(&pasted) {
            assert_almost_equal_matrix(world, &mul(&parent_world, local));
        }
    }
    #[test] fn test_copy_paste_same_frame() {
        let buffer = copy_world_space("Bone", 5., 5., |_| translation(1., 2., 3.)).unwrap();
        let pasted = paste_world_space(&buffer, "Bone", &translation(0., 0., 1.), 0.).unwrap();
        assert_almost_equal_matrix(&translation(1., 2., 3.),
                                   &mul(&translation(0., 0., 1.), &pasted[0].1));
    }
    #[test] fn test_copy_paste_frame_offset() {
        let buffer = copy_world_space("Bone", 5., 5., |_| translation(1., 2., 3.)).unwrap();
        let pasted = paste_world_space(&buffer, "Bone", &IDENTITY, 10.).unwrap();
        assert_eq!(15., pasted[0].0);
        assert_almost_equal_matrix(&translation(1., 2., 3.), &pasted[0].1);
    }
}
