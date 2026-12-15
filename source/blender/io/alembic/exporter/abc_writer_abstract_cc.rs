//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_abstract.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_abstract.cc";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written-partial: Alembic visibility property and object boundbox behind AbcAbstractWriterProvider trait; write gating and bbox axis conversion preserved";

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

pub const VISIBILITY_DEFERRED: i8 = -1;
pub const VISIBILITY_HIDDEN: i8 = 0;
pub const VISIBILITY_VISIBLE: i8 = 1;
#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub object_type: String,
    pub has_data: bool,
    pub data_custom_property_count: usize,
    pub object_custom_property_count: usize,
    pub visible: bool,
    pub check_is_animated: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Box3d {
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub empty: bool,
}
impl Default for Box3d {
    fn default() -> Self { Self { min: [0.0; 3], max: [0.0; 3], empty: true } }
}
pub trait AbcAbstractWriterProvider {
    fn create_visibility_property(&mut self, abc_path: &str, timesample_index: u32);
    fn set_visibility(&mut self, abc_path: &str, value: i8);
    fn warn_null_bounding_box(&mut self);
}
#[derive(Clone, Debug)]
pub struct AbcAbstractWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_path: String,
    pub frame_has_been_written: bool,
    pub is_animated: bool,
    pub timesample_index: u32,
    pub bounding_box: Box3d,
    pub has_visibility_property: bool,
    pub has_custom_props_exporter: bool,
}
impl AbcAbstractWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        let timesample_index = args.time_sampling_index_shapes;
        let abc_path = args.abc_path.clone();
        Self { args, abc_path, frame_has_been_written: false, is_animated: false,
               timesample_index, bounding_box: Box3d::default(),
               has_visibility_property: false, has_custom_props_exporter: false }
    }
    pub fn is_supported(&self, _context: &HierarchyContext) -> bool { true }
    /// Returns true when `do_write` should run for this frame.
    pub fn begin_write(&mut self, context: &HierarchyContext) -> bool {
        if !self.frame_has_been_written {
            self.is_animated = self.args.frame_start != self.args.frame_end && context.check_is_animated;
            self.ensure_custom_properties_exporter(context);
        } else if !self.is_animated {
            return false;
        }
        true
    }
    pub fn end_write(&mut self) {
        self.frame_has_been_written = true;
    }
    pub fn ensure_custom_properties_exporter(&mut self, context: &HierarchyContext) {
        if !self.args.export_custom_properties || self.has_custom_props_exporter {
            return;
        }
        if self.id_property_count(context) == 0 {
            return;
        }
        self.has_custom_props_exporter = true;
    }
    /// Default: object data properties; none when the object has no data.
    pub fn id_property_count(&self, context: &HierarchyContext) -> usize {
        if context.has_data { context.data_custom_property_count } else { 0 }
    }
    pub fn timesample_index(&self) -> u32 { self.timesample_index }
    pub fn bounding_box(&self) -> &Box3d { &self.bounding_box }
    /// `corners` are the 8 boundbox corners; index 0 is min, 6 is max.
    pub fn update_bounding_box<P: AbcAbstractWriterProvider>(
        &mut self,
        provider: &mut P,
        object_type: &str,
        corners: Option<[[f32; 3]; 8]>,
    ) {
        match corners {
            None => {
                if object_type != "CAMERA" {
                    provider.warn_null_bounding_box();
                }
                self.bounding_box = Box3d { min: [0.0; 3], max: [0.0; 3], empty: false };
            }
            Some(corners) => {
                // Z-up to Y-up conversion swaps which corner feeds min/max.
                self.bounding_box = Box3d {
                    min: [corners[0][0] as f64, corners[0][2] as f64, -corners[6][1] as f64],
                    max: [corners[6][0] as f64, corners[6][2] as f64, -corners[0][1] as f64],
                    empty: false,
                };
            }
        }
    }
    pub fn write_visibility<P: AbcAbstractWriterProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        if !self.has_visibility_property {
            provider.create_visibility_property(&self.abc_path.clone(), self.timesample_index);
            self.has_visibility_property = true;
        }
        let value = if context.visible { VISIBILITY_VISIBLE } else { VISIBILITY_HIDDEN };
        provider.set_visibility(&self.abc_path.clone(), value);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { warnings: u32, visibility: Vec<i8>, created: u32 }
    impl AbcAbstractWriterProvider for Fake {
        fn create_visibility_property(&mut self, _p: &str, _t: u32) { self.created += 1; }
        fn set_visibility(&mut self, _p: &str, v: i8) { self.visibility.push(v); }
        fn warn_null_bounding_box(&mut self) { self.warnings += 1; }
    }
    #[test]
    fn write_gating() {
        let args = AbcWriterConstructorArgs { frame_start: 1.0, frame_end: 1.0,
            export_custom_properties: true, ..Default::default() };
        let mut w = AbcAbstractWriter::new(args);
        let context = HierarchyContext { has_data: true, data_custom_property_count: 2,
            check_is_animated: true, visible: true, ..Default::default() };
        assert!(w.begin_write(&context));
        assert!(!w.is_animated);
        assert!(w.has_custom_props_exporter);
        w.end_write();
        assert!(!w.begin_write(&context));
    }
    #[test]
    fn bounding_box_and_visibility() {
        let mut w = AbcAbstractWriter::new(AbcWriterConstructorArgs::default());
        let mut provider = Fake::default();
        w.update_bounding_box(&mut provider, "MESH", None);
        assert_eq!(provider.warnings, 1);
        w.update_bounding_box(&mut provider, "CAMERA", None);
        assert_eq!(provider.warnings, 1);
        let mut corners = [[0.0f32; 3]; 8];
        corners[0] = [-1.0, -2.0, -3.0];
        corners[6] = [1.0, 2.0, 3.0];
        w.update_bounding_box(&mut provider, "MESH", Some(corners));
        assert_eq!(w.bounding_box().min, [-1.0, -3.0, -2.0]);
        assert_eq!(w.bounding_box().max, [1.0, 3.0, 2.0]);
        let context = HierarchyContext { visible: false, ..Default::default() };
        w.write_visibility(&mut provider, &context);
        w.write_visibility(&mut provider, &context);
        assert_eq!(provider.created, 1);
        assert_eq!(provider.visibility, vec![VISIBILITY_HIDDEN, VISIBILITY_HIDDEN]);
    }
}
