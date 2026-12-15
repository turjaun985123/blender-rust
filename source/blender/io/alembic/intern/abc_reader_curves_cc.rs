//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_curves.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_curves.cc";
pub const ORIGINAL_LINES: u32 = 675;
pub const STATUS: &str = "written-partial: Alembic ICurvesSchema sample behind AbcCurveReaderProvider trait; preprocessing, overlap/cyclic handling, bezier unpacking, radii and interpolation preserved";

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

pub const ABC_CURVE_RESOLUTION_U_PROPNAME: &str = "blender:resolution";
pub const BEZIER_HANDLE_ALIGN: i8 = 3;
pub const NURBS_KNOT_MODE_NORMAL: i8 = 0;
pub const NURBS_KNOT_MODE_ENDPOINT: i8 = 1;
pub const MOD_MESHSEQ_INTERPOLATE_VERTICES: i32 = 1 << 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbcBasisType {
    NoBasis,
    BezierBasis,
    BsplineBasis,
    CatmullromBasis,
    HermiteBasis,
    PowerBasis,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbcCurveType {
    Linear,
    Cubic,
    VariableOrder,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlenderCurveType {
    Poly,
    Bezier,
    Nurbs,
    CatmullRom,
}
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
pub struct CurvesSample {
    pub positions: Vec<[f32; 3]>,
    pub per_curve_vertices_count: Vec<i32>,
    pub basis: Option<AbcBasisType>,
    pub curve_type: Option<AbcCurveType>,
    pub periodic: bool,
    pub orders: Option<Vec<u8>>,
    pub weights: Option<Vec<f32>>,
    pub widths: Option<Vec<f32>>,
    pub widths_scope: GeometryScope,
    pub velocities: Option<Vec<[f32; 3]>>,
    pub resolution: i16,
}
impl Default for GeometryScope {
    fn default() -> Self { GeometryScope::Unknown }
}
#[derive(Clone, Debug, Default)]
pub struct CurvesGeometry {
    pub offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    pub curve_type: Option<BlenderCurveType>,
    pub cyclic: Vec<bool>,
    pub resolution: Vec<i32>,
    pub radius: Vec<f32>,
    pub radius_is_single: bool,
    pub handle_left: Vec<[f32; 3]>,
    pub handle_right: Vec<[f32; 3]>,
    pub handle_type: i8,
    pub nurbs_orders: Vec<i8>,
    pub nurbs_knot_mode: i8,
    pub nurbs_weights: Vec<f32>,
    pub velocity: Option<Vec<[f32; 3]>>,
}
pub trait AbcCurveReaderProvider {
    fn schema_valid(&self, object_path: &str) -> bool;
    fn schema_is_constant(&self, object_path: &str) -> bool;
    fn widths_is_constant(&self, object_path: &str) -> bool;
    fn velocities_is_constant(&self, object_path: &str) -> bool;
    fn curves_matches(&self, schema_name: &str) -> bool;
    fn read_sample(&self, object_path: &str, selector: SampleSelector) -> Result<CurvesSample, String>;
    fn read_ceil_sample(&self, object_path: &str, ceil_index: i64) -> Option<CurvesSample>;
    fn interpolation_settings(&self, object_path: &str, time: f64) -> Option<(i64, i64, f64)>;
    fn velocity_property(&self, object_path: &str, selector: SampleSelector, name: &str) -> Option<Vec<[f32; 3]>>;
    fn add_curves(&mut self, data_name: &str) -> u64;
    fn add_curves_object(&mut self, object_name: &str, curves_id: u64) -> u64;
    fn add_cache_modifier(&mut self, object_id: u64);
    fn warn(&mut self, message: &str);
}
pub fn has_animations<P: AbcCurveReaderProvider>(provider: &P, object_path: &str, is_sequence: bool) -> bool {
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
pub fn get_curve_order(curve_type: AbcCurveType, orders: Option<&[u8]>, curve_index: usize) -> i16 {
    match curve_type {
        AbcCurveType::Cubic => 4,
        AbcCurveType::VariableOrder => match orders {
            Some(orders) if orders.len() > curve_index => orders[curve_index] as i16,
            _ => 2,
        },
        AbcCurveType::Linear => 2,
    }
}
pub fn get_knot_mode(curve_type: AbcCurveType) -> i8 {
    if curve_type == AbcCurveType::Cubic {
        NURBS_KNOT_MODE_ENDPOINT
    } else {
        NURBS_KNOT_MODE_NORMAL
    }
}
pub fn get_curve_type(basis: AbcBasisType) -> BlenderCurveType {
    match basis {
        AbcBasisType::NoBasis => BlenderCurveType::Poly,
        AbcBasisType::BezierBasis => BlenderCurveType::Bezier,
        AbcBasisType::BsplineBasis => BlenderCurveType::Nurbs,
        AbcBasisType::CatmullromBasis => BlenderCurveType::CatmullRom,
        AbcBasisType::HermiteBasis | AbcBasisType::PowerBasis => BlenderCurveType::Poly,
    }
}
pub fn bezier_point_count(alembic_count: i32, is_cyclic: bool) -> i32 {
    if is_cyclic {
        alembic_count / 3
    } else {
        alembic_count / 3 + 1
    }
}
/// Overlapping start/end points indicating cyclicity.
pub fn get_curve_overlap(positions: &[[f32; 3]], idx: usize, num_verts: usize, order: i16) -> usize {
    let start = idx;
    let end = idx + num_verts;
    let safe_order = (order.max(0) as usize).min(num_verts);
    let mut overlap = 0;
    for j in 0..safe_order {
        if positions[start + j] != positions[end - safe_order + j] {
            break;
        }
        overlap += 1;
    }
    if overlap == 0 && num_verts > 2 && positions[start] == positions[end - 1] {
        overlap = 1;
    }
    overlap
}
pub fn samples_have_same_topology(sample: &CurvesSample, ceil: &CurvesSample) -> bool {
    sample.positions.len() == ceil.positions.len()
        && sample.per_curve_vertices_count == ceil.per_curve_vertices_count
}
#[derive(Clone, Debug, Default)]
pub struct PreprocessedSampleData {
    pub offset_in_blender: Vec<i32>,
    pub offset_in_alembic: Vec<i32>,
    pub curves_cyclic: Vec<bool>,
    pub curves_orders: Vec<i8>,
    pub do_cyclic: bool,
    pub curve_type: Option<BlenderCurveType>,
    pub knot_mode: i8,
    pub interpolation_weight: Option<f32>,
    pub ceil_positions: Option<Vec<[f32; 3]>>,
}
pub fn preprocess_sample(
    sample: &CurvesSample,
    ceil_sample: Option<&CurvesSample>,
    interpolation_weight: Option<f64>,
) -> Option<PreprocessedSampleData> {
    if sample.positions.is_empty() {
        return None;
    }
    let curve_count = sample.per_curve_vertices_count.len();
    let abc_type = sample.curve_type.unwrap_or(AbcCurveType::Linear);
    let mut data = PreprocessedSampleData {
        offset_in_blender: vec![0; curve_count + 1],
        offset_in_alembic: vec![0; curve_count + 1],
        curves_cyclic: vec![false; curve_count],
        curve_type: Some(get_curve_type(sample.basis.unwrap_or(AbcBasisType::NoBasis))),
        knot_mode: get_knot_mode(abc_type),
        do_cyclic: sample.periodic,
        ..Default::default()
    };
    if abc_type == AbcCurveType::VariableOrder && sample.orders.is_none() {
        data.curve_type = Some(BlenderCurveType::Poly);
        data.knot_mode = NURBS_KNOT_MODE_NORMAL;
        data.do_cyclic = false;
    }
    if data.curve_type == Some(BlenderCurveType::Nurbs) {
        data.curves_orders = vec![0; curve_count];
    }
    let positions_size = sample.positions.len() as i32;
    let mut blender_offset = 0i32;
    let mut alembic_offset = 0i32;
    for i in 0..curve_count {
        let mut vertices_count = sample.per_curve_vertices_count[i];
        if vertices_count < 0 || vertices_count > positions_size - alembic_offset {
            vertices_count = (positions_size - alembic_offset).max(0);
        }
        let curve_order = get_curve_order(abc_type, sample.orders.as_deref(), i);
        data.offset_in_blender[i] = blender_offset;
        data.offset_in_alembic[i] = alembic_offset;
        data.curves_cyclic[i] = data.do_cyclic;
        if data.curve_type == Some(BlenderCurveType::Nurbs) {
            data.curves_orders[i] = curve_order as i8;
        }
        let overlap = if data.do_cyclic {
            get_curve_overlap(
                &sample.positions,
                alembic_offset as usize,
                vertices_count as usize,
                curve_order,
            ) as i32
        } else {
            0
        };
        if data.curve_type == Some(BlenderCurveType::Bezier) {
            blender_offset += bezier_point_count(vertices_count, data.do_cyclic);
        } else {
            blender_offset += if overlap >= vertices_count {
                vertices_count
            } else {
                vertices_count - overlap
            };
        }
        alembic_offset += vertices_count;
    }
    data.offset_in_blender[curve_count] = blender_offset;
    data.offset_in_alembic[curve_count] = alembic_offset;
    if let (Some(weight), Some(ceil)) = (interpolation_weight, ceil_sample) {
        if samples_have_same_topology(sample, ceil) {
            data.ceil_positions = Some(ceil.positions.clone());
            data.interpolation_weight = Some(weight as f32);
        }
    }
    Some(data)
}
pub fn interpolate_to_zup(floor: [f32; 3], ceil: [f32; 3], weight: f32) -> [f32; 3] {
    let p = [
        floor[0] * (1.0 - weight) + ceil[0] * weight,
        floor[1] * (1.0 - weight) + ceil[1] * weight,
        floor[2] * (1.0 - weight) + ceil[2] * weight,
    ];
    copy_zup_from_yup(p)
}
#[derive(Clone, Debug)]
pub struct AbcCurveReader {
    pub name: String,
    pub object_name: String,
    pub data_name: String,
    pub iobject_path: String,
    pub object_id: Option<u64>,
    pub schema_valid: bool,
    pub is_sequence: bool,
    pub always_add_cache_reader: bool,
    pub refcount: i32,
    pub curves: CurvesGeometry,
}
impl AbcCurveReader {
    pub fn new<P: AbcCurveReaderProvider>(provider: &P, args: &AbcReaderConstructorArgs) -> Self {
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
            curves: CurvesGeometry::default(),
        }
    }
    pub fn valid(&self) -> bool { self.schema_valid }
    pub fn accepts_object_type<P: AbcCurveReaderProvider>(
        &self,
        provider: &P,
        schema_name: &str,
        object_type: &str,
    ) -> Result<(), String> {
        if !provider.curves_matches(schema_name) {
            return Err("Object type mismatch, Alembic object path pointed to Curves when importing, but not anymore.".into());
        }
        if object_type != "CURVES" {
            return Err("Object type mismatch, Alembic object path points to Curves.".into());
        }
        Ok(())
    }
    pub fn read_object_data<P: AbcCurveReaderProvider>(&mut self, provider: &mut P, selector: SampleSelector) {
        let curves_id = provider.add_curves(&self.data_name.clone());
        self.object_id = Some(provider.add_curves_object(&self.object_name.clone(), curves_id));
        self.read_curves_sample(provider, selector, &AbcReadGeometryParams::default());
        if self.always_add_cache_reader
            || has_animations(provider, &self.iobject_path.clone(), self.is_sequence)
        {
            if let Some(object_id) = self.object_id {
                provider.add_cache_modifier(object_id);
            }
        }
    }
    pub fn read_geometry<P: AbcCurveReaderProvider>(
        &mut self,
        provider: &mut P,
        selector: SampleSelector,
        read_params: &AbcReadGeometryParams,
    ) {
        self.read_curves_sample(provider, selector, read_params);
    }
    pub fn read_curves_sample<P: AbcCurveReaderProvider>(
        &mut self,
        provider: &mut P,
        selector: SampleSelector,
        read_params: &AbcReadGeometryParams,
    ) {
        let sample = match provider.read_sample(&self.iobject_path.clone(), selector) {
            Ok(sample) => sample,
            Err(message) => {
                provider.warn(&format!(
                    "Error reading curve sample for '{}' at time {}: {}",
                    self.iobject_path, selector.time, message
                ));
                return;
            }
        };
        let use_interpolation = read_params.read_flag & MOD_MESHSEQ_INTERPOLATE_VERTICES != 0;
        let (ceil_sample, weight) = if use_interpolation {
            match provider.interpolation_settings(&self.iobject_path.clone(), selector.time) {
                Some((_, ceil_index, weight)) => (
                    provider.read_ceil_sample(&self.iobject_path.clone(), ceil_index),
                    Some(weight),
                ),
                None => (None, None),
            }
        } else {
            (None, None)
        };
        let Some(data) = preprocess_sample(&sample, ceil_sample.as_ref(), weight) else {
            return;
        };
        let point_count = *data.offset_in_blender.last().unwrap_or(&0) as usize;
        let curve_count = data.offset_in_blender.len().saturating_sub(1);
        let mut curves = CurvesGeometry {
            offsets: data.offset_in_blender.clone(),
            positions: vec![[0.0; 3]; point_count],
            curve_type: data.curve_type,
            ..Default::default()
        };
        if data.curve_type != Some(BlenderCurveType::Poly) && sample.resolution > 0 {
            curves.resolution = vec![sample.resolution as i32; curve_count];
        }
        let ceil_positions = data
            .ceil_positions
            .clone()
            .unwrap_or_else(|| sample.positions.clone());
        let interp_weight = data.interpolation_weight.unwrap_or(0.0);
        let point_at = |index: usize| -> [f32; 3] {
            interpolate_to_zup(sample.positions[index], ceil_positions[index], interp_weight)
        };
        if data.curve_type == Some(BlenderCurveType::Bezier) {
            curves.handle_type = BEZIER_HANDLE_ALIGN;
            curves.handle_left = vec![[0.0; 3]; point_count];
            curves.handle_right = vec![[0.0; 3]; point_count];
            let mut point_offset = 0usize;
            for i_curve in 0..curve_count {
                let alembic_offset = data.offset_in_alembic[i_curve] as usize;
                let alembic_count =
                    (data.offset_in_alembic[i_curve + 1] - data.offset_in_alembic[i_curve]) as usize;
                let cp_count =
                    (data.offset_in_blender[i_curve + 1] - data.offset_in_blender[i_curve]) as usize;
                let mut cp_offset = 0usize;
                for cp in 0..cp_count {
                    let index = point_offset + cp;
                    let position = point_at(alembic_offset + cp_offset);
                    curves.positions[index] = position;
                    if cp_offset == 0 {
                        let right = point_at(alembic_offset + cp_offset + 1);
                        curves.handle_right[index] = right;
                        curves.handle_left[index] = [
                            2.0 * position[0] - right[0],
                            2.0 * position[1] - right[1],
                            2.0 * position[2] - right[2],
                        ];
                    } else if cp_offset == alembic_count - 1 {
                        let left = point_at(alembic_offset + cp_offset - 1);
                        curves.handle_left[index] = left;
                        curves.handle_right[index] = [
                            2.0 * position[0] - left[0],
                            2.0 * position[1] - left[1],
                            2.0 * position[2] - left[2],
                        ];
                    } else {
                        curves.handle_left[index] = point_at(alembic_offset + cp_offset - 1);
                        curves.handle_right[index] = point_at(alembic_offset + cp_offset + 1);
                    }
                    cp_offset += 3;
                }
                point_offset += cp_count;
            }
        } else {
            for i_curve in 0..curve_count {
                let mut position_offset = data.offset_in_alembic[i_curve] as usize;
                let start = data.offset_in_blender[i_curve] as usize;
                let end = data.offset_in_blender[i_curve + 1] as usize;
                for i_point in start..end {
                    curves.positions[i_point] = point_at(position_offset);
                    position_offset += 1;
                }
            }
        }
        if data.do_cyclic {
            curves.cyclic = data.curves_cyclic.clone();
        }
        if let Some(widths) = &sample.widths {
            if !widths.is_empty() {
                match sample.widths_scope {
                    GeometryScope::Constant => {
                        curves.radius = vec![widths[0] / 2.0];
                        curves.radius_is_single = true;
                    }
                    GeometryScope::Vertex | GeometryScope::Varying | GeometryScope::FaceVarying => {
                        curves.radius = (0..point_count)
                            .map(|i| widths.get(i).copied().unwrap_or(0.0) / 2.0)
                            .collect();
                    }
                    GeometryScope::Uniform => {
                        curves.radius = vec![0.0; point_count];
                        for i_curve in 0..curve_count.min(widths.len()) {
                            let start = data.offset_in_blender[i_curve] as usize;
                            let end = data.offset_in_blender[i_curve + 1] as usize;
                            for i_point in start..end {
                                curves.radius[i_point] = widths[i_curve] / 2.0;
                            }
                        }
                    }
                    GeometryScope::Unknown => {}
                }
            }
        }
        if data.curve_type == Some(BlenderCurveType::Nurbs) {
            curves.nurbs_orders = data.curves_orders.clone();
            curves.nurbs_knot_mode = data.knot_mode;
            if let Some(weights) = &sample.weights {
                if weights.len() > 1 {
                    curves.nurbs_weights = vec![0.0; point_count];
                    for i_curve in 0..curve_count {
                        let alembic_offset = data.offset_in_alembic[i_curve] as usize;
                        let start = data.offset_in_blender[i_curve] as usize;
                        let end = data.offset_in_blender[i_curve + 1] as usize;
                        for (j, i_point) in (start..end).enumerate() {
                            curves.nurbs_weights[i_point] =
                                weights.get(alembic_offset + j).copied().unwrap_or(0.0);
                        }
                    }
                }
            }
        }
        let velocities = if !read_params.velocity_name.is_empty() && read_params.velocity_scale != 0.0 {
            provider.velocity_property(&self.iobject_path.clone(), selector, &read_params.velocity_name)
        } else {
            sample.velocities.clone()
        };
        if let Some(velocities) = velocities {
            if velocities.len() == point_count {
                curves.velocity = Some(
                    velocities
                        .iter()
                        .map(|v| {
                            let zup = copy_zup_from_yup(*v);
                            [
                                zup[0] * read_params.velocity_scale,
                                zup[1] * read_params.velocity_scale,
                                zup[2] * read_params.velocity_scale,
                            ]
                        })
                        .collect(),
                );
            }
        }
        self.curves = curves;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl AbcCurveReaderProvider for Fake {
        fn schema_valid(&self, _p: &str) -> bool { true }
        fn schema_is_constant(&self, _p: &str) -> bool { true }
        fn widths_is_constant(&self, _p: &str) -> bool { true }
        fn velocities_is_constant(&self, _p: &str) -> bool { true }
        fn curves_matches(&self, schema_name: &str) -> bool { schema_name == "Curves" }
        fn read_sample(&self, _p: &str, _s: SampleSelector) -> Result<CurvesSample, String> {
            Ok(CurvesSample {
                positions: vec![
                    [0.0, 0.0, 0.0], [0.5, 0.0, 0.0], [0.5, 1.0, 0.0], [1.0, 1.0, 0.0],
                ],
                per_curve_vertices_count: vec![4],
                basis: Some(AbcBasisType::BezierBasis),
                curve_type: Some(AbcCurveType::Cubic),
                widths: Some(vec![0.2, 0.4]),
                widths_scope: GeometryScope::Vertex,
                resolution: 12,
                ..Default::default()
            })
        }
        fn read_ceil_sample(&self, _p: &str, _i: i64) -> Option<CurvesSample> { None }
        fn interpolation_settings(&self, _p: &str, _t: f64) -> Option<(i64, i64, f64)> { None }
        fn velocity_property(&self, _p: &str, _s: SampleSelector, _n: &str) -> Option<Vec<[f32; 3]>> { None }
        fn add_curves(&mut self, _n: &str) -> u64 { 1 }
        fn add_curves_object(&mut self, _n: &str, _c: u64) -> u64 { 2 }
        fn add_cache_modifier(&mut self, _id: u64) {}
        fn warn(&mut self, _m: &str) {}
    }
    #[test]
    fn bezier_unpacking() {
        let args = AbcReaderConstructorArgs { object_path: "/Hair".into(), object_name: "Hair".into(),
            data_name: "HairData".into(), schema_name: "Curves".into(), ..Default::default() };
        let mut provider = Fake;
        let mut reader = AbcCurveReader::new(&provider, &args);
        assert!(reader.accepts_object_type(&provider, "Curves", "CURVES").is_ok());
        reader.read_object_data(&mut provider, SampleSelector::default());
        assert_eq!(reader.curves.offsets, vec![0, 2]);
        assert_eq!(reader.curves.positions[1], [1.0, -0.0, 1.0]);
        assert_eq!(reader.curves.handle_left[1], [0.5, -0.0, 1.0]);
        assert_eq!(reader.curves.resolution, vec![12]);
        assert_eq!(reader.curves.radius, vec![0.1, 0.2]);
        assert_eq!(reader.curves.handle_type, BEZIER_HANDLE_ALIGN);
    }
    #[test]
    fn overlap_and_orders() {
        let positions = vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0; 3]];
        assert_eq!(get_curve_overlap(&positions, 0, 3, 2), 1);
        assert_eq!(get_curve_order(AbcCurveType::Cubic, None, 0), 4);
        assert_eq!(get_curve_order(AbcCurveType::VariableOrder, Some(&[3]), 0), 3);
        assert_eq!(get_curve_order(AbcCurveType::VariableOrder, None, 0), 2);
        assert_eq!(bezier_point_count(6, true), 2);
        assert_eq!(bezier_point_count(4, false), 2);
    }
}
