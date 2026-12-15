//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_transform.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_transform.cc";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written-partial: Alembic OXform sample write and depsgraph animation query behind AbcTransformProvider trait; matrix composition preserved";

#[derive(Clone, Debug, Default)]
pub struct AbcWriterConstructorArgs {
    pub depsgraph: u64,
    pub abc_parent_path: String,
    pub abc_name: String,
    pub abc_path: String,
    pub export_custom_properties: bool,
    pub global_scale: f32,
    pub frame_start: f64,
    pub frame_end: f64,
    pub time_sampling_index_shapes: u32,
    pub time_sampling_index_transforms: u32,
}

pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn mul_m4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 { for row in 0..4 { out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum(); } }
    out
}
pub fn rot_x_mat(angle: f32) -> Mat4 {
    let (s, c) = angle.sin_cos();
    [[1.0,0.0,0.0,0.0],[0.0,c,s,0.0],[0.0,-s,c,0.0],[0.0,0.0,0.0,1.0]]
}

#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub object_type: String,
    pub parent_type: Option<String>,
    pub is_root: bool,
    pub matrix_world: Mat4,
    pub parent_matrix_inv_world: Mat4,
    pub has_custom_properties: bool,
    pub has_duplicator: bool,
    pub has_physics: bool,
    pub moves_in_time: bool,
    pub visible: bool,
}
pub trait AbcTransformProvider {
    fn create_xform(&mut self, parent_path: &str, name: &str, timesample_index: u32) -> String;
    fn write_xform_sample(&mut self, abc_path: &str, matrix: &[[f64; 4]; 4], inherits: bool);
    fn write_visibility(&mut self, abc_path: &str, visible: bool);
    /// Axis-swap a matrix from Z-up to Y-up (abc_axis_conversion).
    fn axis_swap_yup_from_zup(&self, mat: &Mat4) -> Mat4;
}
#[derive(Clone, Debug)]
pub struct AbcTransformWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_xform_path: String,
    pub timesample_index: u32,
}
impl AbcTransformWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        let timesample_index = args.time_sampling_index_transforms;
        Self { args, abc_xform_path: String::new(), timesample_index }
    }
    pub fn create_alembic_objects<P: AbcTransformProvider>(&mut self, provider: &mut P) {
        self.abc_xform_path = provider.create_xform(&self.args.abc_parent_path, &self.args.abc_name, self.timesample_index);
    }
    pub fn alembic_object_path(&self) -> &str { &self.abc_xform_path }
    pub fn abc_prop_for_custom_props(&self) -> String { format!("{}.userProperties", self.abc_xform_path) }
    pub fn has_id_properties(&self, context: &HierarchyContext) -> bool { context.has_custom_properties }
    pub fn do_write<P: AbcTransformProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        let relative = mul_m4(&context.parent_matrix_inv_world, &context.matrix_world);
        let mut mat = provider.axis_swap_yup_from_zup(&relative);
        // Undo a camera parent's to-Maya rotation.
        if !context.is_root && context.parent_type.as_deref() == Some("CAMERA") {
            mat = mul_m4(&rot_x_mat(std::f32::consts::FRAC_PI_2), &mat);
        }
        // Cameras get an extra rotation to Maya orientation.
        if context.object_type == "CAMERA" {
            mat = mul_m4(&mat, &rot_x_mat(-std::f32::consts::FRAC_PI_2));
        }
        if context.is_root {
            let scale = self.args.global_scale;
            for col in 0..4 {
                for row in 0..4 {
                    mat[col][row] *= scale;
                }
            }
            mat[3][3] /= scale;
        }
        let mut sample = [[0.0f64; 4]; 4];
        for col in 0..4 {
            for row in 0..4 {
                sample[col][row] = mat[col][row] as f64;
            }
        }
        provider.write_xform_sample(&self.abc_xform_path.clone(), &sample, true);
        provider.write_visibility(&self.abc_xform_path.clone(), context.visible);
    }
    pub fn check_is_animated(&self, context: &HierarchyContext) -> bool {
        context.has_duplicator || context.has_physics || context.moves_in_time
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { samples: Vec<[[f64; 4]; 4]> }
    impl AbcTransformProvider for Fake {
        fn create_xform(&mut self, p: &str, n: &str, _t: u32) -> String { format!("{p}/{n}") }
        fn write_xform_sample(&mut self, _p: &str, m: &[[f64; 4]; 4], inherits: bool) {
            assert!(inherits);
            self.samples.push(*m);
        }
        fn write_visibility(&mut self, _p: &str, _v: bool) {}
        fn axis_swap_yup_from_zup(&self, mat: &Mat4) -> Mat4 { *mat }
    }
    #[test]
    fn root_scale_and_animation() {
        let args = AbcWriterConstructorArgs { abc_parent_path: "/".into(), abc_name: "Cube".into(),
            global_scale: 2.0, time_sampling_index_transforms: 1, ..Default::default() };
        let mut w = AbcTransformWriter::new(args);
        assert_eq!(w.timesample_index, 1);
        let mut provider = Fake::default();
        w.create_alembic_objects(&mut provider);
        let context = HierarchyContext { is_root: true, matrix_world: MAT4_IDENTITY,
            parent_matrix_inv_world: MAT4_IDENTITY, ..Default::default() };
        w.do_write(&mut provider, &context);
        assert_eq!(provider.samples[0][0][0], 2.0);
        assert_eq!(provider.samples[0][3][3], 1.0);
        assert!(!w.check_is_animated(&context));
        let dup = HierarchyContext { has_duplicator: true, ..Default::default() };
        assert!(w.check_is_animated(&dup));
    }
}
