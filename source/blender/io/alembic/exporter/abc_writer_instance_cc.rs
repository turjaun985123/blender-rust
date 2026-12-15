//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_instance.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_instance.cc";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written-partial: Alembic addChildInstance behind AbcInstanceProvider trait; instance creation flow preserved";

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

#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub original_export_path: String,
    pub is_instance: bool,
}
pub trait AbcInstanceProvider {
    fn alembic_object_exists(&self, export_path: &str) -> bool;
    /// Returns false when the instance could not be added.
    fn add_child_instance(&mut self, parent_path: &str, original_path: &str, name: &str) -> bool;
    fn warn_unable_to_export_instance(&mut self, abc_path: &str);
}
#[derive(Clone, Debug)]
pub struct AbcInstanceWriter {
    pub args: AbcWriterConstructorArgs,
    pub created: bool,
}
impl AbcInstanceWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self { args, created: false }
    }
    pub fn create_alembic_objects<P: AbcInstanceProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        if !provider.alembic_object_exists(&context.original_export_path)
            || !provider.add_child_instance(&self.args.abc_parent_path.clone(), &context.original_export_path, &self.args.abc_name.clone())
        {
            provider.warn_unable_to_export_instance(&self.args.abc_path.clone());
            self.created = false;
            return;
        }
        self.created = true;
    }
    /// Instances have no custom properties of their own.
    pub fn ensure_custom_properties_exporter(&mut self) {}
    pub fn abc_prop_for_custom_props(&mut self) -> Option<String> { None }
    /// There is no Alembic object for an instance.
    pub fn alembic_object_path(&self) -> Option<&str> { None }
    pub fn is_supported(&self, context: &HierarchyContext) -> bool { context.is_instance }
    /// Creating the instance is enough; nothing per-frame to write.
    pub fn do_write(&mut self, _context: &HierarchyContext) {}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { exists: bool, warnings: u32 }
    impl AbcInstanceProvider for Fake {
        fn alembic_object_exists(&self, _p: &str) -> bool { self.exists }
        fn add_child_instance(&mut self, _p: &str, _o: &str, _n: &str) -> bool { true }
        fn warn_unable_to_export_instance(&mut self, _p: &str) { self.warnings += 1; }
    }
    #[test]
    fn instance_creation() {
        let mut w = AbcInstanceWriter::new(AbcWriterConstructorArgs::default());
        let context = HierarchyContext { original_export_path: "/Cube".into(), is_instance: true };
        assert!(w.is_supported(&context));
        let mut provider = Fake { exists: false, warnings: 0 };
        w.create_alembic_objects(&mut provider, &context);
        assert!(!w.created);
        assert_eq!(provider.warnings, 1);
        provider.exists = true;
        w.create_alembic_objects(&mut provider, &context);
        assert!(w.created);
        assert_eq!(w.alembic_object_path(), None);
    }
}
