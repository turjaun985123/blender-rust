//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_nurbs.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_nurbs.cc";
pub const ORIGINAL_LINES: u32 = 185;
pub const STATUS: &str = "written-partial: Alembic ONuPatch sample/bool property writes behind AbcNurbsProvider trait; knot extrapolation, naming and flag properties preserved";

#[derive(Clone, Debug, Default)]
pub struct AbcWriterConstructorArgs {
    pub abc_parent_path: String,
    pub abc_name: String,
    pub abc_path: String,
    pub time_sampling_index_shapes: u32,
}

pub const CU_NURB_CYCLIC: i32 = 1 << 0;
pub const CU_NURB_ENDPOINT: i32 = 1 << 1;
pub const ABC_NURBS_CYCLIC_U_PROPNAME: &str = "cyclic_u";
pub const ABC_NURBS_CYCLIC_V_PROPNAME: &str = "cyclic_v";
pub const ABC_NURBS_ENDPOINT_U_PROPNAME: &str = "endpoint_u";
pub const ABC_NURBS_ENDPOINT_V_PROPNAME: &str = "endpoint_v";
#[derive(Clone, Debug, Default)]
pub struct Nurb {
    pub pntsu: i32,
    pub pntsv: i32,
    pub orderu: i32,
    pub orderv: i32,
    pub flagu: i32,
    pub flagv: i32,
    pub knotsu: Vec<f32>,
    pub knotsv: Vec<f32>,
    /// Control points as (x, y, z, weight).
    pub bp: Vec<[f32; 4]>,
}
#[derive(Clone, Debug, Default)]
pub struct NuPatchSample {
    pub u_order: i32,
    pub v_order: i32,
    pub positions: Vec<[f32; 3]>,
    pub position_weights: Vec<f32>,
    pub u_knot: Vec<f32>,
    pub v_knot: Vec<f32>,
    pub nu: i32,
    pub nv: i32,
}
pub trait AbcNurbsProvider {
    fn child_header_exists(&self, parent_path: &str, name: &str) -> bool;
    fn create_nu_patch(&mut self, parent_path: &str, name: &str, timesample_index: u32) -> String;
    fn set_bool_property(&mut self, abc_path: &str, name: &str, value: bool);
    fn write_nu_patch_sample(&mut self, abc_path: &str, sample: &NuPatchSample);
}
#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub object_type: String,
    pub nurbs: Vec<Nurb>,
    pub deformed_nurbs: Option<Vec<Nurb>>,
    pub has_shape_keys: bool,
}
/// Extrapolate an extra knot at both ends, as most applications expect.
pub fn get_knots(nu_knots: &[f32]) -> Vec<f32> {
    let num_knots = nu_knots.len();
    if num_knots <= 1 {
        return Vec::new();
    }
    let mut knots = Vec::with_capacity(num_knots + 2);
    knots.push(0.0);
    knots.extend_from_slice(nu_knots);
    knots[0] = 2.0 * knots[1] - knots[2];
    knots.push(2.0 * knots[num_knots] - knots[num_knots - 1]);
    knots
}
pub fn to_yup(v: [f32; 3]) -> [f32; 3] {
    [v[0], v[2], -v[1]]
}
#[derive(Clone, Debug)]
pub struct AbcNurbsWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_nurbs_paths: Vec<String>,
    pub timesample_index: u32,
}
impl AbcNurbsWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        let timesample_index = args.time_sampling_index_shapes;
        Self { args, abc_nurbs_paths: Vec::new(), timesample_index }
    }
    pub fn create_alembic_objects<P: AbcNurbsProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        for i in 0..context.nurbs.len() {
            let mut patch_name = format!("{}_{}", self.args.abc_name, i);
            while provider.child_header_exists(&self.args.abc_parent_path.clone(), &patch_name) {
                patch_name.push('_');
            }
            let path = provider.create_nu_patch(&self.args.abc_parent_path.clone(), &patch_name, self.timesample_index);
            self.abc_nurbs_paths.push(path);
        }
    }
    pub fn alembic_object_path(&self) -> Option<&str> {
        self.abc_nurbs_paths.first().map(|s| s.as_str())
    }
    pub fn abc_prop_for_custom_props(&self) -> Option<String> {
        self.alembic_object_path().map(|p| format!("{p}.userProperties"))
    }
    pub fn check_is_animated(&self, context: &HierarchyContext) -> bool {
        context.has_shape_keys
    }
    pub fn is_supported(&self, context: &HierarchyContext) -> bool {
        matches!(context.object_type.as_str(), "SURF" | "CURVES_LEGACY")
    }
    pub fn do_write<P: AbcNurbsProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        let nurbs = context.deformed_nurbs.as_ref().unwrap_or(&context.nurbs);
        for (count, nu) in nurbs.iter().enumerate() {
            let Some(path) = self.abc_nurbs_paths.get(count).cloned() else { break };
            let size = (nu.pntsu * nu.pntsv).max(0) as usize;
            let mut positions = Vec::with_capacity(size);
            let mut weights = Vec::with_capacity(size);
            for bp in nu.bp.iter().take(size) {
                positions.push(to_yup([bp[0], bp[1], bp[2]]));
                weights.push(bp[3]);
            }
            if nu.flagu & CU_NURB_ENDPOINT != 0 {
                provider.set_bool_property(&path, ABC_NURBS_ENDPOINT_U_PROPNAME, true);
            }
            if nu.flagv & CU_NURB_ENDPOINT != 0 {
                provider.set_bool_property(&path, ABC_NURBS_ENDPOINT_V_PROPNAME, true);
            }
            if nu.flagu & CU_NURB_CYCLIC != 0 {
                provider.set_bool_property(&path, ABC_NURBS_CYCLIC_U_PROPNAME, true);
            }
            if nu.flagv & CU_NURB_CYCLIC != 0 {
                provider.set_bool_property(&path, ABC_NURBS_CYCLIC_V_PROPNAME, true);
            }
            let sample = NuPatchSample {
                u_order: nu.orderu + 1,
                v_order: nu.orderv + 1,
                positions,
                position_weights: weights,
                u_knot: get_knots(&nu.knotsu),
                v_knot: get_knots(&nu.knotsv),
                nu: nu.pntsu,
                nv: nu.pntsv,
            };
            provider.write_nu_patch_sample(&path, &sample);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake {
        existing: Vec<String>,
        samples: Vec<NuPatchSample>,
        props: Vec<String>,
    }
    impl AbcNurbsProvider for Fake {
        fn child_header_exists(&self, _p: &str, name: &str) -> bool {
            self.existing.iter().any(|n| n == name)
        }
        fn create_nu_patch(&mut self, p: &str, n: &str, _t: u32) -> String { format!("{p}/{n}") }
        fn set_bool_property(&mut self, _p: &str, name: &str, _v: bool) { self.props.push(name.to_string()); }
        fn write_nu_patch_sample(&mut self, _p: &str, s: &NuPatchSample) { self.samples.push(s.clone()); }
    }
    #[test]
    fn knots_extrapolated() {
        assert!(get_knots(&[0.0]).is_empty());
        assert_eq!(get_knots(&[0.0, 1.0, 2.0]), vec![-1.0, 0.0, 1.0, 2.0, 3.0]);
    }
    #[test]
    fn patch_naming_and_write() {
        let args = AbcWriterConstructorArgs { abc_parent_path: "/".into(), abc_name: "Surf".into(), ..Default::default() };
        let mut w = AbcNurbsWriter::new(args);
        let mut provider = Fake { existing: vec!["Surf_0".into()], ..Default::default() };
        let context = HierarchyContext {
            object_type: "SURF".into(),
            nurbs: vec![Nurb {
                pntsu: 2, pntsv: 1, orderu: 2, orderv: 1,
                flagu: CU_NURB_ENDPOINT | CU_NURB_CYCLIC, flagv: 0,
                knotsu: vec![0.0, 1.0], knotsv: vec![0.0],
                bp: vec![[0.0, 1.0, 2.0, 0.5], [1.0, 1.0, 2.0, 1.0]],
            }],
            ..Default::default()
        };
        assert!(w.is_supported(&context));
        w.create_alembic_objects(&mut provider, &context);
        assert_eq!(w.alembic_object_path(), Some("//Surf_0_"));
        w.do_write(&mut provider, &context);
        assert_eq!(provider.props, vec!["endpoint_u".to_string(), "cyclic_u".into()]);
        let sample = &provider.samples[0];
        assert_eq!(sample.u_order, 3);
        assert_eq!(sample.positions[0], [0.0, 2.0, -1.0]);
        assert_eq!(sample.position_weights, vec![0.5, 1.0]);
    }
}
