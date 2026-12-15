//! Applying a 4x4 transform (or pure translation) to every geometry
//! component: mesh/curves/point-cloud positions, instance transforms,
//! grease-pencil points and layer offsets, volume grid transform, and
//! edit hints. Normals-like data is not stored in the stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/transform.cc";
pub const ORIGINAL_LINES: u32 = 320;
pub const STATUS: &str = "written-partial: volume transform updates grid matrix only (no OpenVDB resampling); edit hints are position vectors";
pub type Vec3 = [f32; 3];
/// Row-major 4x4, `p' = M * (p,1)`.
pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]];
pub fn transform_point(m: &Mat4, p: Vec3) -> Vec3 {
    [m[0][0]*p[0]+m[0][1]*p[1]+m[0][2]*p[2]+m[0][3],
     m[1][0]*p[0]+m[1][1]*p[1]+m[1][2]*p[2]+m[1][3],
     m[2][0]*p[0]+m[2][1]*p[1]+m[2][2]*p[2]+m[2][3]]
}
pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0;4];4];
    for i in 0..4 { for j in 0..4 { for k in 0..4 { out[i][j] += a[i][k]*b[k][j]; } } } out
}
pub fn translation_mat(t: Vec3) -> Mat4 {
    let mut m = IDENTITY; m[0][3]=t[0]; m[1][3]=t[1]; m[2][3]=t[2]; m
}
pub fn is_translation_only(m: &Mat4) -> bool {
    (0..3).all(|i| (0..3).all(|j| m[i][j] == if i==j {1.0} else {0.0}))
}
#[derive(Clone, Default, Debug)]
pub struct Mesh { pub positions: Vec<Vec3>, pub corner_verts: Vec<i32>, pub face_offsets: Vec<i32>,
                  pub edit_hints: Vec<Vec3> }
#[derive(Clone, Default, Debug)]
pub struct Curves { pub positions: Vec<Vec3>, pub handle_left: Vec<Vec3>, pub handle_right: Vec<Vec3>,
                    pub offsets: Vec<i32>, pub edit_hints: Vec<Vec3> }
#[derive(Clone, Default, Debug)]
pub struct PointCloud { pub positions: Vec<Vec3> }
#[derive(Clone, Default, Debug)]
pub struct Instances { pub transforms: Vec<Mat4>, pub reference_ids: Vec<i32> }
#[derive(Clone, Default, Debug)]
pub struct GreasePencilLayer { pub points: Vec<Vec3>, pub offsets: Vec<i32>, pub translation: Vec3 }
#[derive(Clone, Default, Debug)]
pub struct GreasePencil { pub layers: Vec<GreasePencilLayer>, pub edit_hints: Vec<Vec3> }
#[derive(Clone, Debug)]
pub struct Volume { pub grid_transform: Mat4, pub grid_names: Vec<String> }
impl Default for Volume { fn default() -> Self { Self { grid_transform: IDENTITY, grid_names: Vec::new() } } }
#[derive(Clone, Default, Debug)]
pub struct Geometry {
    pub mesh: Option<Mesh>, pub curves: Option<Curves>, pub pointcloud: Option<PointCloud>,
    pub instances: Option<Instances>, pub grease_pencil: Option<GreasePencil>,
    pub volume: Option<Volume>, pub gizmo_hints: Vec<Vec3>,
}
fn xform_positions(positions: &mut [Vec3], m: &Mat4) {
    for p in positions { *p = transform_point(m, *p); }
}
pub fn transform_mesh(mesh: &mut Mesh, m: &Mat4) {
    xform_positions(&mut mesh.positions, m);
    xform_positions(&mut mesh.edit_hints, m);
}
pub fn transform_curves(curves: &mut Curves, m: &Mat4) {
    xform_positions(&mut curves.positions, m);
    xform_positions(&mut curves.handle_left, m);
    xform_positions(&mut curves.handle_right, m);
    xform_positions(&mut curves.edit_hints, m);
}
pub fn transform_pointcloud(points: &mut PointCloud, m: &Mat4) { xform_positions(&mut points.positions, m); }
pub fn transform_instances(instances: &mut Instances, m: &Mat4) {
    for t in &mut instances.transforms { *t = mat_mul(m, t); }
}
pub fn translate_instances(instances: &mut Instances, t: Vec3) {
    for m in &mut instances.transforms { m[0][3]+=t[0]; m[1][3]+=t[1]; m[2][3]+=t[2]; }
}
pub fn transform_greasepencil(gp: &mut GreasePencil, m: &Mat4) {
    for layer in &mut gp.layers {
        xform_positions(&mut layer.points, m);
        layer.translation = transform_point(m, layer.translation);
    }
    xform_positions(&mut gp.edit_hints, m);
}
pub fn translate_greasepencil_points(gp: &mut GreasePencil, t: Vec3) {
    // Translation folds into layer offsets instead of rewriting points.
    for layer in &mut gp.layers {
        layer.translation = [layer.translation[0]+t[0], layer.translation[1]+t[1], layer.translation[2]+t[2]];
    }
}
pub fn transform_volume(volume: &mut Volume, m: &Mat4) {
    volume.grid_transform = mat_mul(m, &volume.grid_transform);
}
pub fn translate_volume(volume: &mut Volume, t: Vec3) { transform_volume(volume, &translation_mat(t)); }
pub fn transform_geometry(geo: &mut Geometry, m: &Mat4) {
    if let Some(mesh) = &mut geo.mesh { transform_mesh(mesh, m); }
    if let Some(curves) = &mut geo.curves { transform_curves(curves, m); }
    if let Some(points) = &mut geo.pointcloud { transform_pointcloud(points, m); }
    if let Some(inst) = &mut geo.instances { transform_instances(inst, m); }
    if let Some(gp) = &mut geo.grease_pencil { transform_greasepencil(gp, m); }
    if let Some(vol) = &mut geo.volume { transform_volume(vol, m); }
    xform_positions(&mut geo.gizmo_hints, m);
}
/// Translation takes the cheap paths: instance/layer offsets only.
pub fn translate_geometry(geo: &mut Geometry, t: Vec3) {
    let m = translation_mat(t);
    if let Some(mesh) = &mut geo.mesh { transform_mesh(mesh, &m); }
    if let Some(curves) = &mut geo.curves { transform_curves(curves, &m); }
    if let Some(points) = &mut geo.pointcloud { transform_pointcloud(points, &m); }
    if let Some(inst) = &mut geo.instances { translate_instances(inst, t); }
    if let Some(gp) = &mut geo.grease_pencil {
        translate_greasepencil_points(gp, t);
        xform_positions(&mut gp.edit_hints, &m);
    }
    if let Some(vol) = &mut geo.volume { translate_volume(vol, t); }
    xform_positions(&mut geo.gizmo_hints, &m);
}
pub fn translate_points_and_instances(geo: &mut Geometry, t: Vec3) {
    let m = translation_mat(t);
    if let Some(points) = &mut geo.pointcloud { transform_pointcloud(points, &m); }
    if let Some(inst) = &mut geo.instances { translate_instances(inst, t); }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn transform_and_translate() {
        let mut geo = Geometry {
            mesh: Some(Mesh { positions: vec![[1.,0.,0.]], ..Default::default() }),
            instances: Some(Instances { transforms: vec![IDENTITY], reference_ids: vec![0] }),
            grease_pencil: Some(GreasePencil { layers: vec![GreasePencilLayer {
                points: vec![[0.,0.,0.]], offsets: vec![0,1], translation: [0.;3] }], edit_hints: vec![] }),
            ..Default::default() };
        let mut scale = IDENTITY; scale[0][0] = 2.0; scale[0][3] = 10.0;
        transform_geometry(&mut geo, &scale);
        assert_eq!(geo.mesh.as_ref().unwrap().positions[0], [12.,0.,0.]);
        assert_eq!(geo.instances.as_ref().unwrap().transforms[0][0][0], 2.0);
        translate_geometry(&mut geo, [0.,5.,0.]);
        assert_eq!(geo.mesh.as_ref().unwrap().positions[0], [12.,5.,0.]);
        // GP points unchanged by translation; offset carries it.
        let layer = &geo.grease_pencil.as_ref().unwrap().layers[0];
        assert_eq!(layer.translation[1], 5.0);
    }
}
