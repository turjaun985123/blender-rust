//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_transform.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_transform.cc";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written-partial: Alembic IXform schema matching and object creation behind AbcEmptyReaderProvider trait; reader flow preserved";

#[derive(Clone, Debug, Default)]
pub struct AbcReaderConstructorArgs {
    pub object_path: String,
    pub object_name: String,
    pub schema_name: String,
    pub is_sequence: bool,
}
pub trait AbcEmptyReaderProvider {
    fn xform_schema_valid(&self, object_path: &str) -> bool;
    fn xform_matches(&self, schema_name: &str) -> bool;
    fn add_empty_object(&mut self, name: &str) -> u64;
}
#[derive(Clone, Debug)]
pub struct AbcEmptyReader {
    pub name: String,
    pub object_name: String,
    pub iobject_path: String,
    pub object_id: Option<u64>,
    pub schema_valid: bool,
    pub refcount: i32,
}
impl AbcEmptyReader {
    pub fn new<P: AbcEmptyReaderProvider>(provider: &P, args: &AbcReaderConstructorArgs) -> Self {
        Self {
            name: args.object_name.clone(),
            // Empties are named after their Alembic name.
            object_name: args.object_name.clone(),
            iobject_path: args.object_path.clone(),
            object_id: None,
            schema_valid: provider.xform_schema_valid(&args.object_path),
            refcount: 0,
        }
    }
    pub fn valid(&self) -> bool { self.schema_valid }
    pub fn accepts_object_type<P: AbcEmptyReaderProvider>(
        &self,
        provider: &P,
        schema_name: &str,
        object_type: &str,
    ) -> Result<(), String> {
        if !provider.xform_matches(schema_name) {
            return Err("Object type mismatch, Alembic object path pointed to XForm when importing, but not any more".into());
        }
        if object_type != "EMPTY" {
            return Err("Object type mismatch, Alembic object path points to XForm".into());
        }
        Ok(())
    }
    pub fn read_object_data<P: AbcEmptyReaderProvider>(&mut self, provider: &mut P) {
        self.object_id = Some(provider.add_empty_object(&self.object_name.clone()));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl AbcEmptyReaderProvider for Fake {
        fn xform_schema_valid(&self, _p: &str) -> bool { true }
        fn xform_matches(&self, schema_name: &str) -> bool { schema_name == "Xform" }
        fn add_empty_object(&mut self, _name: &str) -> u64 { 42 }
    }
    #[test]
    fn empty_reader_flow() {
        let args = AbcReaderConstructorArgs { object_path: "/Empty".into(), object_name: "Empty".into(),
            schema_name: "Xform".into(), is_sequence: false };
        let mut reader = AbcEmptyReader::new(&Fake, &args);
        assert!(reader.valid());
        assert!(reader.accepts_object_type(&Fake, "Xform", "EMPTY").is_ok());
        assert!(reader.accepts_object_type(&Fake, "PolyMesh", "EMPTY").is_err());
        assert!(reader.accepts_object_type(&Fake, "Xform", "MESH").is_err());
        reader.read_object_data(&mut Fake);
        assert_eq!(reader.object_id, Some(42));
    }
}
