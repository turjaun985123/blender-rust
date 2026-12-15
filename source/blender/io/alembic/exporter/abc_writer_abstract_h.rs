//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_abstract.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_abstract.h";
pub const ORIGINAL_LINES: u32 = 108;
pub const STATUS: &str = "written-partial: Alembic OObject/OCompoundProperty/OCharProperty behind AbcWriterProvider trait; writer state and virtual surface preserved as trait";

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
    pub object_type: String,
    pub visible: bool,
    pub is_dupli: bool,
    pub has_custom_properties: bool,
    pub bounds_min: [f64; 3],
    pub bounds_max: [f64; 3],
    pub has_bounds: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Box3d {
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub empty: bool,
}
impl Default for Box3d {
    fn default() -> Self {
        Self { min: [0.0; 3], max: [0.0; 3], empty: true }
    }
}
impl Box3d {
    pub fn extend_by(&mut self, min: [f64; 3], max: [f64; 3]) {
        if self.empty {
            self.min = min;
            self.max = max;
            self.empty = false;
            return;
        }
        for i in 0..3 {
            self.min[i] = self.min[i].min(min[i]);
            self.max[i] = self.max[i].max(max[i]);
        }
    }
}

/// External Alembic surface: visibility property and custom-property compound.
pub trait AbcWriterProvider {
    fn write_visibility(&mut self, abc_path: &str, visible: bool);
    fn custom_props_compound(&mut self, abc_path: &str) -> Option<String>;
}

/// Shared state of every Alembic writer; concrete writers embed this.
#[derive(Clone, Debug)]
pub struct AbcAbstractWriter {
    pub args: AbcWriterConstructorArgs,
    pub frame_has_been_written: bool,
    pub is_animated: bool,
    pub timesample_index: u32,
    pub bounding_box: Box3d,
    pub has_visibility_property: bool,
    pub has_custom_props_exporter: bool,
}
impl AbcAbstractWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self {
            args,
            frame_has_been_written: false,
            is_animated: false,
            timesample_index: 0,
            bounding_box: Box3d::default(),
            has_visibility_property: false,
            has_custom_props_exporter: false,
        }
    }
    pub fn timesample_index(&self) -> u32 {
        self.timesample_index
    }
    pub fn bounding_box(&self) -> &Box3d {
        &self.bounding_box
    }
    pub fn update_bounding_box(&mut self, context: &HierarchyContext) {
        if context.has_bounds {
            self.bounding_box.extend_by(context.bounds_min, context.bounds_max);
        }
    }
    pub fn write_visibility<P: AbcWriterProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        self.has_visibility_property = true;
        provider.write_visibility(&self.args.abc_path, context.visible);
    }
    pub fn ensure_custom_properties_exporter(&mut self, context: &HierarchyContext) {
        if self.args.export_custom_properties && context.has_custom_properties {
            self.has_custom_props_exporter = true;
        }
    }
}

/// Virtual surface. `is_supported` false on a transform writer prunes the
/// subtree; on a data writer it only drops that data (Empty remains).
pub trait AbcWriter {
    fn base(&self) -> &AbcAbstractWriter;
    fn base_mut(&mut self) -> &mut AbcAbstractWriter;
    fn is_supported(&self, _context: &HierarchyContext) -> bool {
        true
    }
    fn check_is_animated(&self, _context: &HierarchyContext) -> bool {
        false
    }
    fn create_alembic_objects(&mut self, context: &HierarchyContext);
    fn alembic_object_path(&self) -> String;
    /// Compound receiving custom properties (schema user properties upstream).
    fn abc_prop_for_custom_props(&mut self) -> Option<String>;
    fn do_write(&mut self, context: &HierarchyContext);
    fn has_id_properties(&self, context: &HierarchyContext) -> bool {
        context.has_custom_properties
    }
    fn write(&mut self, context: &HierarchyContext) {
        let animated = self.check_is_animated(context);
        self.base_mut().is_animated = animated;
        if self.has_id_properties(context) {
            let export = self.base().args.export_custom_properties;
            if export {
                self.base_mut().has_custom_props_exporter = true;
            }
        }
        self.do_write(context);
        self.base_mut().frame_has_been_written = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct DummyWriter {
        base: AbcAbstractWriter,
        writes: u32,
    }
    impl AbcWriter for DummyWriter {
        fn base(&self) -> &AbcAbstractWriter {
            &self.base
        }
        fn base_mut(&mut self) -> &mut AbcAbstractWriter {
            &mut self.base
        }
        fn create_alembic_objects(&mut self, _c: &HierarchyContext) {}
        fn alembic_object_path(&self) -> String {
            self.base.args.abc_path.clone()
        }
        fn abc_prop_for_custom_props(&mut self) -> Option<String> {
            Some(format!("{}.userProperties", self.base.args.abc_path))
        }
        fn do_write(&mut self, _c: &HierarchyContext) {
            self.writes += 1;
        }
    }
    #[test]
    fn write_marks_frame_and_custom_props() {
        let args = AbcWriterConstructorArgs {
            abc_path: "/Cube".into(),
            export_custom_properties: true,
            ..Default::default()
        };
        let mut writer = DummyWriter { base: AbcAbstractWriter::new(args), writes: 0 };
        let context = HierarchyContext { has_custom_properties: true, ..Default::default() };
        assert!(writer.is_supported(&context));
        writer.write(&context);
        assert_eq!(writer.writes, 1);
        assert!(writer.base.frame_has_been_written);
        assert!(writer.base.has_custom_props_exporter);
    }
    #[test]
    fn bounding_box_extends() {
        let mut base = AbcAbstractWriter::new(AbcWriterConstructorArgs::default());
        let context = HierarchyContext {
            has_bounds: true,
            bounds_min: [-1.0; 3],
            bounds_max: [2.0; 3],
            ..Default::default()
        };
        base.update_bounding_box(&context);
        assert_eq!(base.bounding_box().max, [2.0; 3]);
        assert!(!base.bounding_box().empty);
    }
}
