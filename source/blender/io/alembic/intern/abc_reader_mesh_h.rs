//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_mesh.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_mesh.h";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written-partial: Alembic IPolyMeshSchema/ISubDSchema behind AbcMeshReaderProvider trait; mesh and subdiv reader declarations preserved";

#[derive(Clone, Debug, Default)]
pub struct ImportSettings {
    pub blender_archive_version_prior_44: bool,
    pub scale: f32,
    pub is_sequence: bool,
    pub velocity_name: String,
    pub velocity_scale: f32,
    pub validate_meshes: bool,
}
#[derive(Clone, Debug, Default)]
pub struct AbcReaderConstructorArgs {
    pub object_path: String,
    pub object_name: String,
    pub schema_name: String,
    pub settings: ImportSettings,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SampleSelector {
    pub time: f64,
    pub index: i64,
}
#[derive(Clone, Debug, Default)]
pub struct AbcReadGeometryParams {
    pub velocity_name: String,
    pub read_flag: i32,
    pub velocity_scale: f32,
}
/// Shared reader state (stand-in AbcObjectReader members).
#[derive(Clone, Debug, Default)]
pub struct AbcObjectReaderBase {
    pub name: String,
    pub object_name: String,
    pub data_name: String,
    pub object_id: Option<u64>,
    pub iobject_path: String,
    pub is_reading_a_file_sequence: bool,
    pub refcount: i32,
    pub inherits_xform: bool,
    pub has_visibility_keyframes: bool,
    pub parent_reader: Option<usize>,
}
impl AbcObjectReaderBase {
    pub fn new(args: &AbcReaderConstructorArgs) -> Self {
        Self { name: args.object_name.clone(), object_name: args.object_name.clone(),
               data_name: args.object_name.clone(), iobject_path: args.object_path.clone(),
               is_reading_a_file_sequence: args.settings.is_sequence, refcount: 0,
               ..Default::default() }
    }
    pub fn incref(&mut self) { self.refcount += 1; }
    pub fn decref(&mut self) { self.refcount -= 1; }
}

#[derive(Clone, Debug, Default)]
pub struct MeshSample {
    pub positions: Vec<[f32; 3]>,
    pub face_counts: Vec<i32>,
    pub face_indices: Vec<i32>,
}
pub trait AbcMeshReaderProvider {
    fn poly_schema_valid(&self, object_path: &str) -> bool;
    fn subd_schema_valid(&self, object_path: &str) -> bool;
    fn read_poly_mesh(&mut self, object_path: &str, selector: SampleSelector) -> MeshSample;
    fn read_subd_mesh(&mut self, object_path: &str, selector: SampleSelector) -> MeshSample;
    fn add_subdiv_modifier(&mut self, object_id: u64);
}
#[derive(Clone, Debug)]
pub struct AbcMeshReader {
    pub base: AbcObjectReaderBase,
    pub schema_valid: bool,
}
impl AbcMeshReader {
    pub fn new<P: AbcMeshReaderProvider>(provider: &P, args: &AbcReaderConstructorArgs) -> Self {
        Self { base: AbcObjectReaderBase::new(args), schema_valid: provider.poly_schema_valid(&args.object_path) }
    }
    pub fn valid(&self) -> bool { self.schema_valid }
    pub fn accepts_object_type(&self, schema_name: &str, object_type: Option<&str>) -> Result<(), String> {
        if schema_name != "PolyMesh" {
            return Err("not a polymesh schema".into());
        }
        match object_type {
            None | Some("MESH") => Ok(()),
            Some(other) => Err(format!("cannot read mesh into {other} object")),
        }
    }
    pub fn read_mesh<P: AbcMeshReaderProvider>(
        &mut self,
        provider: &mut P,
        _existing: Option<&MeshSample>,
        selector: SampleSelector,
        _params: &AbcReadGeometryParams,
    ) -> Result<MeshSample, String> {
        if !self.valid() {
            return Err("invalid polymesh schema".into());
        }
        Ok(provider.read_poly_mesh(&self.base.iobject_path.clone(), selector))
    }
    pub fn topology_changed(&self, existing: &MeshSample, sample: &MeshSample) -> bool {
        existing.positions.len() != sample.positions.len()
            || existing.face_counts != sample.face_counts
            || existing.face_indices != sample.face_indices
    }
}
#[derive(Clone, Debug)]
pub struct AbcSubDReader {
    pub base: AbcObjectReaderBase,
    pub schema_valid: bool,
    pub subdiv_modifier_added: bool,
}
impl AbcSubDReader {
    pub fn new<P: AbcMeshReaderProvider>(provider: &P, args: &AbcReaderConstructorArgs) -> Self {
        Self { base: AbcObjectReaderBase::new(args), schema_valid: provider.subd_schema_valid(&args.object_path),
               subdiv_modifier_added: false }
    }
    pub fn valid(&self) -> bool { self.schema_valid }
    pub fn accepts_object_type(&self, schema_name: &str, object_type: Option<&str>) -> Result<(), String> {
        if schema_name != "SubD" {
            return Err("not a subdivision schema".into());
        }
        match object_type {
            None | Some("MESH") => Ok(()),
            Some(other) => Err(format!("cannot read subdiv into {other} object")),
        }
    }
    pub fn read_geometry<P: AbcMeshReaderProvider>(
        &mut self,
        provider: &mut P,
        selector: SampleSelector,
        _params: &AbcReadGeometryParams,
    ) -> Result<MeshSample, String> {
        if !self.valid() {
            return Err("invalid subdiv schema".into());
        }
        let sample = provider.read_subd_mesh(&self.base.iobject_path.clone(), selector);
        self.add_subdiv_modifier(provider);
        Ok(sample)
    }
    pub fn topology_changed(&self, existing: &MeshSample, sample: &MeshSample) -> bool {
        existing.face_counts != sample.face_counts || existing.face_indices != sample.face_indices
    }
    fn add_subdiv_modifier<P: AbcMeshReaderProvider>(&mut self, provider: &mut P) {
        if !self.subdiv_modifier_added {
            if let Some(object_id) = self.base.object_id {
                provider.add_subdiv_modifier(object_id);
            }
            self.subdiv_modifier_added = true;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { modifiers: u32 }
    impl AbcMeshReaderProvider for Fake {
        fn poly_schema_valid(&self, _p: &str) -> bool { true }
        fn subd_schema_valid(&self, _p: &str) -> bool { true }
        fn read_poly_mesh(&mut self, _p: &str, _s: SampleSelector) -> MeshSample {
            MeshSample { positions: vec![[0.0; 3]], face_counts: vec![3], face_indices: vec![0, 0, 0] }
        }
        fn read_subd_mesh(&mut self, _p: &str, _s: SampleSelector) -> MeshSample { MeshSample::default() }
        fn add_subdiv_modifier(&mut self, _id: u64) { self.modifiers += 1; }
    }
    #[test]
    fn mesh_and_subd_readers() {
        let args = AbcReaderConstructorArgs { object_path: "/Cube".into(), object_name: "Cube".into(), ..Default::default() };
        let mut provider = Fake::default();
        let mut mesh = AbcMeshReader::new(&provider, &args);
        assert!(mesh.accepts_object_type("PolyMesh", Some("MESH")).is_ok());
        let sample = mesh.read_mesh(&mut provider, None, SampleSelector::default(), &AbcReadGeometryParams::default()).unwrap();
        assert!(!mesh.topology_changed(&sample, &sample.clone()));
        let mut subd = AbcSubDReader::new(&provider, &args);
        subd.base.object_id = Some(1);
        subd.read_geometry(&mut provider, SampleSelector::default(), &AbcReadGeometryParams::default()).unwrap();
        subd.read_geometry(&mut provider, SampleSelector::default(), &AbcReadGeometryParams::default()).unwrap();
        assert_eq!(provider.modifiers, 1);
    }
}
