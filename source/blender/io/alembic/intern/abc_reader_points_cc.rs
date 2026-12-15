//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_points.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_points.cc";
pub const ORIGINAL_LINES: u32 = 339;
pub const STATUS: &str = "written-partial: Alembic IPointsSchema sample and arb geom params behind AbcPointsReaderProvider trait; widths, velocity and attribute conversion preserved";

#[derive(Clone, Debug, Default)]
pub struct AbcReaderConstructorArgs {
    pub object_path: String,
    pub object_name: String,
    pub data_name: String,
    pub schema_name: String,
    pub is_sequence: bool,
    pub always_add_cache_reader: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SampleSelector {
    pub time: f64,
}
#[derive(Clone, Debug)]
pub struct AbcReadGeometryParams {
    pub velocity_name: String,
    pub read_flag: i32,
    pub velocity_scale: f32,
}
impl Default for AbcReadGeometryParams {
    fn default() -> Self {
        Self { velocity_name: String::new(), read_flag: 0, velocity_scale: 1.0 }
    }
}
pub fn copy_zup_from_yup(yup: [f32; 3]) -> [f32; 3] {
    [yup[0], -yup[2], yup[1]]
}

pub const DEFAULT_RADIUS: f32 = 0.01;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryScope {
    Unknown,
    Constant,
    Uniform,
    Varying,
    Vertex,
    FaceVarying,
}
#[derive(Clone, Debug, Default)]
pub struct PointsSample {
    pub positions: Vec<[f32; 3]>,
    pub widths: Option<Vec<f32>>,
    pub widths_scope: GeometryScope,
}
impl Default for GeometryScope {
    fn default() -> Self { GeometryScope::Unknown }
}
#[derive(Clone, Debug)]
pub struct ArbGeomParam {
    pub name: String,
    pub is_array: bool,
    /// (pod extent, interpretation)
    pub extent: u32,
    pub interpretation: String,
    pub float_values: Vec<f32>,
    pub float2_values: Vec<[f32; 2]>,
    pub float3_values: Vec<[f32; 3]>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PointAttribute {
    Float(Vec<f32>),
    Float2(Vec<[f32; 2]>),
    Float3(Vec<[f32; 3]>),
    Color(Vec<[f32; 4]>),
}
#[derive(Clone, Debug, Default)]
pub struct PointCloud {
    pub positions: Vec<[f32; 3]>,
    pub radius: Vec<f32>,
    pub radius_is_single: bool,
    pub attributes: Vec<(String, PointAttribute)>,
}
impl PointCloud {
    pub fn set_attribute(&mut self, name: &str, value: PointAttribute) {
        if let Some(entry) = self.attributes.iter_mut().find(|(n, _)| n == name) {
            entry.1 = value;
        } else {
            self.attributes.push((name.to_string(), value));
        }
    }
}
pub trait AbcPointsReaderProvider {
    fn schema_valid(&self, object_path: &str) -> bool;
    fn schema_is_constant(&self, object_path: &str) -> bool;
    fn widths_is_constant(&self, object_path: &str) -> bool;
    fn velocities_is_constant(&self, object_path: &str) -> bool;
    fn points_matches(&self, schema_name: &str) -> bool;
    fn read_sample(&self, object_path: &str, selector: SampleSelector) -> Result<PointsSample, String>;
    fn arb_geom_params(&self, object_path: &str, selector: SampleSelector) -> Vec<ArbGeomParam>;
    fn velocity_property(&self, object_path: &str, selector: SampleSelector, name: &str) -> Option<Vec<[f32; 3]>>;
    fn add_pointcloud(&mut self, data_name: &str) -> u64;
    fn add_pointcloud_object(&mut self, object_name: &str, cloud_id: u64) -> u64;
    fn add_cache_modifier(&mut self, object_id: u64);
    fn warn(&mut self, message: &str);
}
pub fn has_animations<P: AbcPointsReaderProvider>(
    provider: &P,
    object_path: &str,
    is_sequence: bool,
) -> bool {
    if is_sequence || !provider.schema_is_constant(object_path) {
        return true;
    }
    if !provider.widths_is_constant(object_path) {
        return true;
    }
    if !provider.velocities_is_constant(object_path) {
        return true;
    }
    false
}
pub fn convert_v3f(value: [f32; 3]) -> [f32; 3] {
    copy_zup_from_yup(value)
}
pub fn convert_c3f(value: [f32; 3]) -> [f32; 4] {
    [value[0], value[1], value[2], 1.0]
}
#[derive(Clone, Debug)]
pub struct AbcPointsReader {
    pub name: String,
    pub object_name: String,
    pub data_name: String,
    pub iobject_path: String,
    pub object_id: Option<u64>,
    pub schema_valid: bool,
    pub is_sequence: bool,
    pub always_add_cache_reader: bool,
    pub refcount: i32,
    pub point_cloud: PointCloud,
}
impl AbcPointsReader {
    pub fn new<P: AbcPointsReaderProvider>(provider: &P, args: &AbcReaderConstructorArgs) -> Self {
        Self {
            name: args.object_path.clone(),
            object_name: if args.object_name.is_empty() { args.data_name.clone() } else { args.object_name.clone() },
            data_name: if args.data_name.is_empty() { args.object_name.clone() } else { args.data_name.clone() },
            iobject_path: args.object_path.clone(),
            object_id: None,
            schema_valid: provider.schema_valid(&args.object_path),
            is_sequence: args.is_sequence,
            always_add_cache_reader: args.always_add_cache_reader,
            refcount: 0,
            point_cloud: PointCloud::default(),
        }
    }
    pub fn valid(&self) -> bool { self.schema_valid }
    pub fn accepts_object_type<P: AbcPointsReaderProvider>(
        &self,
        provider: &P,
        schema_name: &str,
        object_type: &str,
    ) -> Result<(), String> {
        if !provider.points_matches(schema_name) {
            return Err("Object type mismatch, Alembic object path pointed to Points when importing, but not any more".into());
        }
        if object_type != "POINTCLOUD" {
            return Err("Object type mismatch, Alembic object path points to Points.".into());
        }
        Ok(())
    }
    pub fn read_object_data<P: AbcPointsReaderProvider>(&mut self, provider: &mut P, selector: SampleSelector) {
        let cloud_id = provider.add_pointcloud(&self.data_name.clone());
        let _ = self.read_geometry(provider, selector, &AbcReadGeometryParams::default());
        self.object_id = Some(provider.add_pointcloud_object(&self.object_name.clone(), cloud_id));
        if self.always_add_cache_reader
            || has_animations(provider, &self.iobject_path.clone(), self.is_sequence)
        {
            if let Some(object_id) = self.object_id {
                provider.add_cache_modifier(object_id);
            }
        }
    }
    pub fn read_geometry<P: AbcPointsReaderProvider>(
        &mut self,
        provider: &mut P,
        selector: SampleSelector,
        read_params: &AbcReadGeometryParams,
    ) -> Result<(), String> {
        let sample = match provider.read_sample(&self.iobject_path.clone(), selector) {
            Ok(sample) => sample,
            Err(message) => {
                provider.warn(&format!(
                    "Error reading points sample for '{}' at time {}: {}",
                    self.iobject_path, selector.time, message
                ));
                return Err("Error reading points sample; more detail on the console".into());
            }
        };
        let mut cloud = PointCloud::default();
        cloud.positions = sample.positions.iter().map(|p| copy_zup_from_yup(*p)).collect();
        let count = cloud.positions.len();
        let mut widths_handled = false;
        if let Some(widths) = &sample.widths {
            match sample.widths_scope {
                GeometryScope::Constant => {
                    if !widths.is_empty() {
                        cloud.radius = vec![widths[0] / 2.0];
                        cloud.radius_is_single = true;
                        widths_handled = true;
                    }
                }
                GeometryScope::Uniform | GeometryScope::Varying | GeometryScope::Vertex
                | GeometryScope::FaceVarying => {
                    cloud.radius = (0..count)
                        .map(|i| widths.get(i).copied().unwrap_or(0.0) / 2.0)
                        .collect();
                    widths_handled = true;
                }
                GeometryScope::Unknown => {}
            }
        }
        if !widths_handled {
            cloud.radius = vec![DEFAULT_RADIUS];
            cloud.radius_is_single = true;
        }
        self.read_point_arb_geom_params(provider, selector, &mut cloud);
        if !read_params.velocity_name.is_empty() && read_params.velocity_scale != 0.0 {
            if let Some(velocities) = provider.velocity_property(
                &self.iobject_path.clone(),
                selector,
                &read_params.velocity_name,
            ) {
                if velocities.len() == count {
                    let scaled: Vec<[f32; 3]> = velocities
                        .iter()
                        .map(|v| {
                            let zup = copy_zup_from_yup(*v);
                            [
                                zup[0] * read_params.velocity_scale,
                                zup[1] * read_params.velocity_scale,
                                zup[2] * read_params.velocity_scale,
                            ]
                        })
                        .collect();
                    cloud.set_attribute("velocity", PointAttribute::Float3(scaled));
                }
            }
        }
        self.point_cloud = cloud;
        Ok(())
    }
    fn read_point_arb_geom_params<P: AbcPointsReaderProvider>(
        &self,
        provider: &P,
        selector: SampleSelector,
        cloud: &mut PointCloud,
    ) {
        let count = cloud.positions.len();
        for param in provider.arb_geom_params(&self.iobject_path.clone(), selector) {
            if !param.is_array {
                continue;
            }
            match param.extent {
                3 => {
                    if param.interpretation == "rgb" {
                        let values: Vec<[f32; 4]> = param
                            .float3_values
                            .iter()
                            .take(count)
                            .map(|v| convert_c3f(*v))
                            .collect();
                        cloud.set_attribute(&param.name, PointAttribute::Color(values));
                    } else {
                        // Normal and vector interpretations both axis-swap.
                        let values: Vec<[f32; 3]> = param
                            .float3_values
                            .iter()
                            .take(count)
                            .map(|v| convert_v3f(*v))
                            .collect();
                        cloud.set_attribute(&param.name, PointAttribute::Float3(values));
                    }
                }
                2 => {
                    let values: Vec<[f32; 2]> =
                        param.float2_values.iter().take(count).copied().collect();
                    cloud.set_attribute(&param.name, PointAttribute::Float2(values));
                }
                1 => {
                    let values: Vec<f32> =
                        param.float_values.iter().take(count).copied().collect();
                    cloud.set_attribute(&param.name, PointAttribute::Float(values));
                }
                _ => {}
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake {
        animated_widths: bool,
        modifiers: u32,
    }
    impl AbcPointsReaderProvider for Fake {
        fn schema_valid(&self, _p: &str) -> bool { true }
        fn schema_is_constant(&self, _p: &str) -> bool { true }
        fn widths_is_constant(&self, _p: &str) -> bool { !self.animated_widths }
        fn velocities_is_constant(&self, _p: &str) -> bool { true }
        fn points_matches(&self, schema_name: &str) -> bool { schema_name == "Points" }
        fn read_sample(&self, _p: &str, _s: SampleSelector) -> Result<PointsSample, String> {
            Ok(PointsSample {
                positions: vec![[0.0, 1.0, 2.0], [1.0, 1.0, 2.0]],
                widths: Some(vec![0.4]),
                widths_scope: GeometryScope::Constant,
            })
        }
        fn arb_geom_params(&self, _p: &str, _s: SampleSelector) -> Vec<ArbGeomParam> {
            vec![ArbGeomParam {
                name: "Cd".into(),
                is_array: true,
                extent: 3,
                interpretation: "rgb".into(),
                float_values: vec![],
                float2_values: vec![],
                float3_values: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            }]
        }
        fn velocity_property(&self, _p: &str, _s: SampleSelector, _n: &str) -> Option<Vec<[f32; 3]>> {
            Some(vec![[0.0, 1.0, 0.0], [0.0, 1.0, 0.0]])
        }
        fn add_pointcloud(&mut self, _n: &str) -> u64 { 1 }
        fn add_pointcloud_object(&mut self, _n: &str, _c: u64) -> u64 { 2 }
        fn add_cache_modifier(&mut self, _id: u64) { self.modifiers += 1; }
        fn warn(&mut self, _m: &str) {}
    }
    #[test]
    fn read_points_and_attributes() {
        let args = AbcReaderConstructorArgs { object_path: "/Pts".into(), object_name: "Pts".into(),
            data_name: "PtsData".into(), schema_name: "Points".into(), ..Default::default() };
        let mut provider = Fake::default();
        let mut reader = AbcPointsReader::new(&provider, &args);
        assert!(reader.accepts_object_type(&provider, "Points", "POINTCLOUD").is_ok());
        let params = AbcReadGeometryParams { velocity_name: "v".into(), read_flag: 0, velocity_scale: 2.0 };
        reader.read_geometry(&mut provider, SampleSelector::default(), &params).unwrap();
        assert_eq!(reader.point_cloud.positions[0], [0.0, -2.0, 1.0]);
        assert_eq!(reader.point_cloud.radius, vec![0.2]);
        assert!(reader.point_cloud.radius_is_single);
        assert!(reader.point_cloud.attributes.iter().any(|(n, _)| n == "Cd"));
        let velocity = reader
            .point_cloud
            .attributes
            .iter()
            .find(|(n, _)| n == "velocity")
            .unwrap();
        assert_eq!(velocity.1, PointAttribute::Float3(vec![[0.0, 0.0, 2.0], [0.0, 0.0, 2.0]]));
        reader.read_object_data(&mut provider, SampleSelector::default());
        assert_eq!(provider.modifiers, 0);
        provider.animated_widths = true;
        reader.read_object_data(&mut provider, SampleSelector::default());
        assert_eq!(provider.modifiers, 1);
    }
}
