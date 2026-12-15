//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_instance.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_instance.h";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written-partial: Alembic instance object creation behind AbcInstanceProvider trait; writer declaration preserved";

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
    /// Export path of the instanced object, when this is an instance.
    pub instance_source_path: Option<String>,
    pub has_custom_properties: bool,
}

/// External Alembic surface: creating an object that instances another
/// Alembic hierarchy. Such an object cannot be used as a parent, since it
/// already instantiates the referenced hierarchy.
pub trait AbcInstanceProvider {
    fn create_instance(&mut self, parent_path: &str, name: &str, source_path: &str) -> String;
}

#[derive(Clone, Debug)]
pub struct AbcInstanceWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_instance_path: String,
    pub frame_has_been_written: bool,
    pub is_animated: bool,
    pub timesample_index: u32,
}
impl AbcInstanceWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self {
            args,
            abc_instance_path: String::new(),
            frame_has_been_written: false,
            is_animated: false,
            timesample_index: 0,
        }
    }
    pub fn create_alembic_objects<P: AbcInstanceProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        if let Some(source) = &context.instance_source_path {
            self.abc_instance_path =
                provider.create_instance(&self.args.abc_parent_path, &self.args.abc_name, source);
        }
    }
    pub fn alembic_object_path(&self) -> &str {
        &self.abc_instance_path
    }
    pub fn is_supported(&self, context: &HierarchyContext) -> bool {
        context.instance_source_path.is_some()
    }
    /// Instances carry no custom properties of their own.
    pub fn ensure_custom_properties_exporter(&mut self, _context: &HierarchyContext) {}
    pub fn abc_prop_for_custom_props(&mut self) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct FakeProvider;
    impl AbcInstanceProvider for FakeProvider {
        fn create_instance(&mut self, parent_path: &str, name: &str, _source: &str) -> String {
            format!("{parent_path}/{name}")
        }
    }
    #[test]
    fn instance_requires_source() {
        let args = AbcWriterConstructorArgs {
            abc_parent_path: "/root".into(),
            abc_name: "CubeInst".into(),
            ..Default::default()
        };
        let mut writer = AbcInstanceWriter::new(args);
        assert!(!writer.is_supported(&HierarchyContext::default()));
        let context = HierarchyContext {
            instance_source_path: Some("/root/Cube".into()),
            ..Default::default()
        };
        assert!(writer.is_supported(&context));
        writer.create_alembic_objects(&mut FakeProvider, &context);
        assert_eq!(writer.alembic_object_path(), "/root/CubeInst");
        assert_eq!(writer.abc_prop_for_custom_props(), None);
    }
}
