//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_transform.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_transform.h";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written-partial: Alembic OXform/OXformSchema behind AbcTransformProvider trait; writer declaration preserved";

#[derive(Clone, Debug, Default)]
pub struct AbcWriterConstructorArgs {
    pub depsgraph: u64,
    pub abc_archive: u64,
    pub abc_parent_path: String,
    pub abc_name: String,
    pub abc_path: String,
    pub hierarchy_iterator: u64,
    pub export_custom_properties: bool,
    pub global_scale: f32,
}

#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub object_id: u64,
    pub object_name: String,
    pub visible: bool,
    pub has_custom_properties: bool,
    pub matrix_world: [[f32; 4]; 4],
    pub parent_matrix_world: [[f32; 4]; 4],
    pub has_parent: bool,
    pub is_animated: bool,
}

pub trait AbcTransformProvider {
    fn create_xform(&mut self, parent_path: &str, name: &str) -> String;
    fn write_xform_sample(&mut self, abc_path: &str, matrix: &[[f64; 4]; 4], inherits: bool);
    fn custom_props_compound(&mut self, abc_path: &str) -> Option<String>;
}

#[derive(Clone, Debug)]
pub struct AbcTransformWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_xform_path: String,
    pub frame_has_been_written: bool,
    pub is_animated: bool,
    pub timesample_index: u32,
}
impl AbcTransformWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self {
            args,
            abc_xform_path: String::new(),
            frame_has_been_written: false,
            is_animated: false,
            timesample_index: 0,
        }
    }
    pub fn create_alembic_objects<P: AbcTransformProvider>(&mut self, provider: &mut P, _c: &HierarchyContext) {
        self.abc_xform_path = provider.create_xform(&self.args.abc_parent_path, &self.args.abc_name);
    }
    pub fn alembic_object_path(&self) -> &str {
        &self.abc_xform_path
    }
    pub fn check_is_animated(&self, context: &HierarchyContext) -> bool {
        context.is_animated
    }
    pub fn has_id_properties(&self, context: &HierarchyContext) -> bool {
        context.has_custom_properties
    }
    pub fn abc_prop_for_custom_props<P: AbcTransformProvider>(&mut self, provider: &mut P) -> Option<String> {
        provider.custom_props_compound(&self.abc_xform_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct FakeProvider;
    impl AbcTransformProvider for FakeProvider {
        fn create_xform(&mut self, parent_path: &str, name: &str) -> String {
            format!("{parent_path}/{name}")
        }
        fn write_xform_sample(&mut self, _p: &str, _m: &[[f64; 4]; 4], _i: bool) {}
        fn custom_props_compound(&mut self, abc_path: &str) -> Option<String> {
            Some(format!("{abc_path}.userProperties"))
        }
    }
    #[test]
    fn creates_xform_under_parent() {
        let args = AbcWriterConstructorArgs {
            abc_parent_path: "/root".into(),
            abc_name: "Cube".into(),
            ..Default::default()
        };
        let mut writer = AbcTransformWriter::new(args);
        let mut provider = FakeProvider;
        writer.create_alembic_objects(&mut provider, &HierarchyContext::default());
        assert_eq!(writer.alembic_object_path(), "/root/Cube");
        assert_eq!(writer.abc_prop_for_custom_props(&mut provider).as_deref(), Some("/root/Cube.userProperties"));
    }
}
