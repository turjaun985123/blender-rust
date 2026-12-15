// Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_nurbs.cc`.
// Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_nurbs.cc";
pub const ORIGINAL_LINES: u32 = 241;
pub const STATUS: &str = "written-partial: Alembic INuPatchSchema samples behind AbcNurbsReaderProvider trait; patch collection, knot trimming and flag reading preserved";

#[derive(Clone, Debug, Default)]
pub struct AbcReaderConstructorArgs {
    pub object_path: String,
    pub object_name: String,
    pub data_name: String,
    pub schema_name: String,
    pub is_sequence: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SampleSelector {
    pub time: f64,
}

pub const CU_SMOOTH: i32 = 1 << 0;
pub const CU_NURBS: i32 = 4;
pub const CU_NURB_CYCLIC: i32 = 1 << 0;
pub const CU_NURB_ENDPOINT: i32 = 1 << 1;
pub const CU_ACT_NONE: i32 = -1;
pub const ABC_NURBS_CYCLIC_U_PROPNAME: &str = "cyclic_u";
pub const ABC_NURBS_CYCLIC_V_PROPNAME: &str = "cyclic_v";
pub const ABC_NURBS_ENDPOINT_U_PROPNAME: &str = "endpoint_u";
pub const ABC_NURBS_ENDPOINT_V_PROPNAME: &str = "endpoint_v";
#[derive(Clone, Debug, Default)]
pub struct NuPatchSample {
    pub u_order: i32,
    pub v_order: i32,
    pub num_u: i32,
    pub num_v: i32,
    pub positions: Vec<[f32; 3]>,
    pub position_weights: Option<Vec<f32>>,
    pub u_knot: Option<Vec<f32>>,
    pub v_knot: Option<Vec<f32>>,
    pub user_property_names: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct BPoint {
    pub vec: [f32; 4],
    pub selected: bool,
    pub radius: f32,
    pub weight: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Nurb {
    pub flag: i32,
    pub nurb_type: i32,
    pub resolu: i32,
    pub resolv: i32,
    pub orderu: i32,
    pub orderv: i32,
    pub pntsu: i32,
    pub pntsv: i32,
    pub flagu: i32,
    pub flagv: i32,
    pub bp: Vec<BPoint>,
    pub knotsu: Option<Vec<f32>>,
    pub knotsv: Option<Vec<f32>>,
}
#[derive(Clone, Debug)]
pub struct AbcObjectNode {
    pub full_name: String,
    pub schema_name: String,
    pub valid: bool,
    pub schema_valid: bool,
    pub children: Vec<AbcObjectNode>,
}
pub trait AbcNurbsReaderProvider {
    fn nurbs_matches(&self, schema_name: &str) -> bool;
    fn read_sample(&self, object_path: &str, selector: SampleSelector) -> Result<NuPatchSample, String>;
    fn add_curve(&mut self, data_name: &str) -> (u64, i32, i32);
    fn add_surface_object(&mut self, object_name: &str, curve_id: u64) -> u64;
    fn calc_knots_u(&mut self, nurb: &mut Nurb);
    fn calc_knots_v(&mut self, nurb: &mut Nurb);
    fn warn(&mut self, message: &str);
}
/// Skip first/last padding knots; `None` when fewer than two knots.
pub fn set_knots(knots: Option<&[f32]>) -> Option<Vec<f32>> {
    let knots = knots?;
    if knots.len() < 2 {
        return None;
    }
    Some(knots[1..knots.len() - 1].to_vec())
}
pub fn copy_zup_from_yup(yup: [f32; 3]) -> [f32; 3] {
    [yup[0], -yup[2], yup[1]]
}
#[derive(Clone, Debug)]
pub struct AbcNurbsReader {
    pub name: String,
    pub object_name: String,
    pub data_name: String,
    pub iobject_path: String,
    pub object_id: Option<u64>,
    /// (patch object path, schema valid)
    pub schemas: Vec<(String, bool)>,
    pub refcount: i32,
}
impl AbcNurbsReader {
    pub fn new(args: &AbcReaderConstructorArgs, root: &AbcObjectNode) -> Self {
        let mut reader = Self {
            name: args.object_name.clone(),
            object_name: args.object_name.clone(),
            data_name: if args.data_name.is_empty() { args.object_name.clone() } else { args.data_name.clone() },
            iobject_path: args.object_path.clone(),
            object_id: None,
            schemas: Vec::new(),
            refcount: 0,
        };
        reader.get_nurbs_patches(root);
        reader
    }
    pub fn valid(&self) -> bool {
        !self.schemas.is_empty() && self.schemas.iter().all(|(_, valid)| *valid)
    }
    pub fn accepts_object_type<P: AbcNurbsReaderProvider>(
        &self,
        provider: &P,
        schema_name: &str,
        object_type: &str,
    ) -> Result<(), String> {
        if !provider.nurbs_matches(schema_name) {
            return Err("Object type mismatch, Alembic object path pointed to NURBS when importing, but not any more".into());
        }
        if object_type != "CURVES_LEGACY" {
            return Err("Object type mismatch, Alembic object path points to NURBS".into());
        }
        Ok(())
    }
    pub fn get_nurbs_patches(&mut self, obj: &AbcObjectNode) {
        if !obj.valid {
            return;
        }
        if obj.children.is_empty() {
            // Deviation from upstream getNurbsPatches, which emplaces a leaf
            // NuPatch child twice (once in the parent loop, once in the
            // recursive leaf case): keep each patch once.
            if !self.schemas.iter().any(|(path, _)| path == &obj.full_name) {
                self.schemas.push((obj.full_name.clone(), obj.schema_valid));
            }
            return;
        }
        for child in &obj.children {
            if !child.valid {
                continue;
            }
            let ok = self.name.is_empty() || child.full_name.starts_with(&self.name);
            if child.schema_name == "NuPatch" && ok {
                self.schemas.push((child.full_name.clone(), child.schema_valid));
            }
            self.get_nurbs_patches(child);
        }
    }
    pub fn read_object_data<P: AbcNurbsReaderProvider>(
        &mut self,
        provider: &mut P,
        selector: SampleSelector,
    ) -> Vec<Nurb> {
        let (curve_id, resolu, resolv) = provider.add_curve(&self.data_name.clone());
        let mut nurbs = Vec::new();
        for (path, _) in self.schemas.clone() {
            let sample = match provider.read_sample(&path, selector) {
                Ok(sample) => sample,
                Err(message) => {
                    provider.warn(&format!(
                        "Error reading nurbs sample for '{}/{}' at time {}: {}",
                        self.iobject_path, path, selector.time, message
                    ));
                    return nurbs;
                }
            };
            let mut nurb = Nurb {
                flag: CU_SMOOTH,
                nurb_type: CU_NURBS,
                resolu,
                resolv,
                orderu: sample.u_order - 1,
                orderv: sample.v_order - 1,
                pntsu: sample.num_u,
                pntsv: sample.num_v,
                ..Default::default()
            };
            let num_points = sample.positions.len();
            let has_weights = sample
                .position_weights
                .as_ref()
                .map(|w| w.len() >= num_points)
                .unwrap_or(false);
            let mut posw = 1.0f32;
            for (i, pos) in sample.positions.iter().enumerate() {
                if has_weights {
                    posw = sample.position_weights.as_ref().unwrap()[i];
                }
                let zup = copy_zup_from_yup(*pos);
                nurb.bp.push(BPoint {
                    vec: [zup[0], zup[1], zup[2], posw],
                    selected: true,
                    radius: 1.0,
                    weight: 1.0,
                });
            }
            nurb.knotsu = set_knots(sample.u_knot.as_deref());
            if nurb.knotsu.is_none() {
                provider.calc_knots_u(&mut nurb);
            }
            nurb.knotsv = set_knots(sample.v_knot.as_deref());
            if nurb.knotsv.is_none() {
                provider.calc_knots_v(&mut nurb);
            }
            let has = |name: &str| sample.user_property_names.iter().any(|n| n == name);
            if has(ABC_NURBS_ENDPOINT_U_PROPNAME) {
                nurb.flagu |= CU_NURB_ENDPOINT;
            }
            if has(ABC_NURBS_ENDPOINT_V_PROPNAME) {
                nurb.flagv |= CU_NURB_ENDPOINT;
            }
            if has(ABC_NURBS_CYCLIC_U_PROPNAME) {
                nurb.flagu |= CU_NURB_CYCLIC;
            }
            if has(ABC_NURBS_CYCLIC_V_PROPNAME) {
                nurb.flagv |= CU_NURB_CYCLIC;
            }
            nurbs.push(nurb);
        }
        self.object_id = Some(provider.add_surface_object(&self.object_name.clone(), curve_id));
        nurbs
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl AbcNurbsReaderProvider for Fake {
        fn nurbs_matches(&self, schema_name: &str) -> bool { schema_name == "NuPatch" }
        fn read_sample(&self, _p: &str, _s: SampleSelector) -> Result<NuPatchSample, String> {
            Ok(NuPatchSample {
                u_order: 3, v_order: 2, num_u: 2, num_v: 1,
                positions: vec![[0.0, 1.0, 2.0], [1.0, 1.0, 2.0]],
                position_weights: Some(vec![0.5, 1.0]),
                u_knot: Some(vec![-1.0, 0.0, 1.0, 2.0]),
                v_knot: None,
                user_property_names: vec!["endpoint_u".into(), "cyclic_v".into()],
            })
        }
        fn add_curve(&mut self, _n: &str) -> (u64, i32, i32) { (1, 12, 12) }
        fn add_surface_object(&mut self, _n: &str, _c: u64) -> u64 { 2 }
        fn calc_knots_u(&mut self, _n: &mut Nurb) {}
        fn calc_knots_v(&mut self, nurb: &mut Nurb) { nurb.knotsv = Some(vec![0.0]); }
        fn warn(&mut self, _m: &str) {}
    }
    #[test]
    fn patch_collection_and_read() {
        let root = AbcObjectNode {
            full_name: "/Surf".into(), schema_name: "Xform".into(), valid: true, schema_valid: true,
            children: vec![AbcObjectNode {
                full_name: "/Surf/Surf_0".into(), schema_name: "NuPatch".into(),
                valid: true, schema_valid: true, children: vec![],
            }],
        };
        let args = AbcReaderConstructorArgs { object_path: "/Surf".into(), object_name: String::new(),
            data_name: "SurfData".into(), schema_name: "Xform".into(), is_sequence: false };
        let mut reader = AbcNurbsReader::new(&args, &root);
        assert!(reader.valid());
        assert_eq!(reader.schemas.len(), 1);
        let nurbs = reader.read_object_data(&mut Fake, SampleSelector::default());
        assert_eq!(reader.object_id, Some(2));
        let nurb = &nurbs[0];
        assert_eq!(nurb.orderu, 2);
        assert_eq!(nurb.bp[0].vec, [0.0, -2.0, 1.0, 0.5]);
        assert_eq!(nurb.knotsu.as_deref(), Some(&[0.0, 1.0][..]));
        assert_eq!(nurb.knotsv.as_deref(), Some(&[0.0][..]));
        assert_eq!(nurb.flagu, CU_NURB_ENDPOINT);
        assert_eq!(nurb.flagv, CU_NURB_CYCLIC);
        assert_eq!(set_knots(Some(&[1.0])), None);
    }
}
