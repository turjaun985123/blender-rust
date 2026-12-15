//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_points.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_points.cc";
pub const ORIGINAL_LINES: u32 = 263;
pub const STATUS: &str = "written-partial: Alembic OPoints sample writes and particle simulation state behind AbcPointsProvider trait; filtering, ids and width logic preserved";

#[derive(Clone, Debug, Default)]
pub struct AbcWriterConstructorArgs {
    pub abc_parent_path: String,
    pub abc_name: String,
    pub abc_path: String,
    pub time_sampling_index_shapes: u32,
}

pub const PART_EMITTER: i16 = 0;
pub const PART_HAIR: i16 = 2;
pub const PART_FLUID_FLIP: i16 = 4;
pub const PART_FLUID_SPRAY: i16 = 5;
pub const PART_FLUID_BUBBLE: i16 = 6;
pub const PART_FLUID_FOAM: i16 = 7;
pub const PART_FLUID_TRACER: i16 = 8;
pub const PART_FLUID_SPRAYFOAM: i16 = 9;
pub const PART_FLUID_SPRAYBUBBLE: i16 = 10;
pub const PART_FLUID_FOAMBUBBLE: i16 = 11;
pub const PART_FLUID_SPRAYFOAMBUBBLE: i16 = 12;
pub const PARS_UNEXIST: i32 = 1 << 0;
pub const PARS_NO_DISP: i32 = 1 << 1;
pub const SUPPORTED_PARTICLE_TYPES: [i16; 10] = [
    PART_EMITTER, PART_FLUID_FLIP, PART_FLUID_SPRAY, PART_FLUID_BUBBLE,
    PART_FLUID_FOAM, PART_FLUID_TRACER, PART_FLUID_SPRAYFOAM,
    PART_FLUID_SPRAYBUBBLE, PART_FLUID_FOAMBUBBLE, PART_FLUID_SPRAYFOAMBUBBLE,
];
pub const EXCLUDED_POINT_CLOUD_ATTRS: [&str; 4] = ["position", "velocity", "id", "radius"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryScope {
    Constant,
    Vertex,
}
#[derive(Clone, Debug, Default)]
pub struct PointsSample {
    pub positions: Vec<[f32; 3]>,
    pub ids: Vec<u64>,
    pub velocities: Option<Vec<[f32; 3]>>,
    pub widths: Option<Vec<f32>>,
    pub width_scope: Option<GeometryScope>,
}
#[derive(Clone, Debug, Default)]
pub struct Particle {
    pub flag: i32,
    pub size: f32,
    pub prev_co: [f32; 3],
    /// Current state position; `None` when state lookup fails.
    pub state_co: Option<[f32; 3]>,
}
#[derive(Clone, Debug, Default)]
pub struct PointCloud {
    pub positions: Vec<[f32; 3]>,
    pub ids: Option<Vec<i32>>,
    pub radius: Vec<f32>,
    pub radius_is_single: bool,
    pub velocity: Option<Vec<[f32; 3]>>,
    pub attribute_names: Vec<String>,
}
pub trait AbcPointsProvider {
    fn create_points(&mut self, parent_path: &str, name: &str, timesample_index: u32) -> String;
    fn write_points_sample(&mut self, abc_path: &str, sample: &PointsSample);
    fn num_samples(&self, abc_path: &str) -> usize;
    fn write_arb_geo_param(&mut self, abc_path: &str, attribute_name: &str, num_geom_samples_minus_one: usize);
    fn write_empty_attribute_samples(&mut self, abc_path: &str, num_geom_samples: usize);
    /// Transform a world position into object space.
    fn world_to_object(&self, co: [f32; 3]) -> [f32; 3];
}
#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub particle_type: i16,
    pub particles: Vec<Particle>,
    pub point_cloud: PointCloud,
}
pub fn to_yup(v: [f32; 3]) -> [f32; 3] {
    [v[0], v[2], -v[1]]
}
#[derive(Clone, Debug)]
pub struct AbcPointsWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_points_path: String,
    pub timesample_index: u32,
}
impl AbcPointsWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        let timesample_index = args.time_sampling_index_shapes;
        Self { args, abc_points_path: String::new(), timesample_index }
    }
    pub fn create_alembic_objects<P: AbcPointsProvider>(&mut self, provider: &mut P) {
        self.abc_points_path = provider.create_points(&self.args.abc_parent_path, &self.args.abc_name, self.timesample_index);
    }
    pub fn alembic_object_path(&self) -> &str { &self.abc_points_path }
    pub fn abc_prop_for_custom_props(&self) -> String { format!("{}.userProperties", self.abc_points_path) }
    pub fn is_supported(&self, context: &HierarchyContext) -> bool {
        SUPPORTED_PARTICLE_TYPES.contains(&context.particle_type)
    }
    pub fn check_is_animated(&self) -> bool { true }
    pub fn do_write<P: AbcPointsProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        let mut sample = PointsSample::default();
        let mut velocities = Vec::new();
        let mut widths = Vec::new();
        let mut index: u64 = 0;
        for particle in &context.particles {
            if particle.flag & (PARS_NO_DISP | PARS_UNEXIST) != 0 {
                continue;
            }
            let Some(state_co) = particle.state_co else { continue };
            let pos = provider.world_to_object(state_co);
            let vel = [
                state_co[0] - particle.prev_co[0],
                state_co[1] - particle.prev_co[1],
                state_co[2] - particle.prev_co[2],
            ];
            sample.positions.push(to_yup(pos));
            velocities.push(to_yup(vel));
            widths.push(particle.size);
            sample.ids.push(index);
            index += 1;
        }
        sample.velocities = Some(velocities);
        sample.widths = Some(widths);
        sample.width_scope = Some(GeometryScope::Vertex);
        provider.write_points_sample(&self.abc_points_path.clone(), &sample);
    }
}
#[derive(Clone, Debug)]
pub struct AbcPointCloudWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_points_path: String,
    pub timesample_index: u32,
    pub has_attribute_maps: bool,
}
impl AbcPointCloudWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        let timesample_index = args.time_sampling_index_shapes;
        Self { args, abc_points_path: String::new(), timesample_index, has_attribute_maps: false }
    }
    pub fn create_alembic_objects<P: AbcPointsProvider>(&mut self, provider: &mut P) {
        self.abc_points_path = provider.create_points(&self.args.abc_parent_path, &self.args.abc_name, self.timesample_index);
    }
    pub fn alembic_object_path(&self) -> &str { &self.abc_points_path }
    pub fn abc_prop_for_custom_props(&self) -> String { format!("{}.userProperties", self.abc_points_path) }
    pub fn do_write<P: AbcPointsProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        let cloud = &context.point_cloud;
        let mut sample = PointsSample::default();
        sample.positions = cloud.positions.iter().map(|p| to_yup(*p)).collect();
        sample.ids = match &cloud.ids {
            Some(ids) if !ids.is_empty() => ids.iter().map(|id| *id as u64).collect(),
            _ => (0..cloud.positions.len() as u64).collect(),
        };
        if !cloud.radius.is_empty() {
            if cloud.radius_is_single {
                sample.width_scope = Some(GeometryScope::Constant);
                sample.widths = Some(vec![cloud.radius[0] * 2.0]);
            } else {
                sample.width_scope = Some(GeometryScope::Vertex);
                sample.widths = Some(cloud.radius.iter().map(|r| r * 2.0).collect());
            }
        }
        sample.velocities = cloud
            .velocity
            .as_ref()
            .filter(|v| !v.is_empty())
            .map(|v| v.iter().map(|p| to_yup(*p)).collect());
        provider.write_points_sample(&self.abc_points_path.clone(), &sample);
        let num_samples = provider.num_samples(&self.abc_points_path.clone());
        self.write_arb_geo_params(provider, cloud, num_samples);
    }
    pub fn write_arb_geo_params<P: AbcPointsProvider>(
        &mut self,
        provider: &mut P,
        cloud: &PointCloud,
        num_geom_samples: usize,
    ) {
        for name in &cloud.attribute_names {
            if name.starts_with('.') || EXCLUDED_POINT_CLOUD_ATTRS.contains(&name.as_str()) {
                continue;
            }
            self.has_attribute_maps = true;
            provider.write_arb_geo_param(&self.abc_points_path.clone(), name, num_geom_samples.saturating_sub(1));
        }
        if self.has_attribute_maps {
            provider.write_empty_attribute_samples(&self.abc_points_path.clone(), num_geom_samples);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { samples: Vec<PointsSample>, arb: Vec<String> }
    impl AbcPointsProvider for Fake {
        fn create_points(&mut self, p: &str, n: &str, _t: u32) -> String { format!("{p}/{n}") }
        fn write_points_sample(&mut self, _p: &str, s: &PointsSample) { self.samples.push(s.clone()); }
        fn num_samples(&self, _p: &str) -> usize { self.samples.len() }
        fn write_arb_geo_param(&mut self, _p: &str, name: &str, _n: usize) { self.arb.push(name.to_string()); }
        fn write_empty_attribute_samples(&mut self, _p: &str, _n: usize) {}
        fn world_to_object(&self, co: [f32; 3]) -> [f32; 3] { co }
    }
    #[test]
    fn particle_filtering() {
        let mut w = AbcPointsWriter::new(AbcWriterConstructorArgs::default());
        let mut provider = Fake::default();
        let context = HierarchyContext {
            particle_type: PART_FLUID_FOAM,
            particles: vec![
                Particle { flag: 0, size: 0.5, prev_co: [0.0; 3], state_co: Some([1.0, 2.0, 3.0]) },
                Particle { flag: PARS_NO_DISP, size: 1.0, prev_co: [0.0; 3], state_co: Some([0.0; 3]) },
                Particle { flag: 0, size: 1.0, prev_co: [0.0; 3], state_co: None },
            ],
            ..Default::default()
        };
        assert!(w.is_supported(&context));
        assert!(w.check_is_animated());
        w.do_write(&mut provider, &context);
        let sample = &provider.samples[0];
        assert_eq!(sample.positions, vec![[1.0, 3.0, -2.0]]);
        assert_eq!(sample.velocities.as_ref().unwrap(), &vec![[1.0, 3.0, -2.0]]);
        assert_eq!(sample.ids, vec![0]);
        assert_eq!(sample.widths.as_ref().unwrap(), &vec![0.5]);
        let hair = HierarchyContext { particle_type: PART_HAIR, ..Default::default() };
        assert!(!w.is_supported(&hair));
    }
    #[test]
    fn point_cloud_ids_and_widths() {
        let mut w = AbcPointCloudWriter::new(AbcWriterConstructorArgs::default());
        let mut provider = Fake::default();
        let context = HierarchyContext {
            point_cloud: PointCloud {
                positions: vec![[0.0; 3], [1.0, 0.0, 0.0]],
                ids: None,
                radius: vec![0.25],
                radius_is_single: true,
                attribute_names: vec!["position".into(), "color".into()],
                ..Default::default()
            },
            ..Default::default()
        };
        w.do_write(&mut provider, &context);
        let sample = &provider.samples[0];
        assert_eq!(sample.ids, vec![0, 1]);
        assert_eq!(sample.widths.as_ref().unwrap(), &vec![0.5]);
        assert_eq!(sample.width_scope, Some(GeometryScope::Constant));
        assert_eq!(provider.arb, vec!["color".to_string()]);
    }
}
