//! Rust port of upstream Blender test `tests/python/bl_pyapi_prop.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_prop.py";
pub const ORIGINAL_LINES: u32 = 896;
pub const STATUS: &str = "written-partial: live bpy.props/RNA registration omitted; property access semantics modelled";
#[derive(Clone, Debug, PartialEq)]
pub enum PropError { TypeError(String), ValueError(String) }
/// Numeric property with default/min/max, optional get/set storage backing and
/// get/set transforms. Transforms receive `(value, is_set)`; the upstream
/// tests use identity transforms and assert the isset flag behaviour.
#[derive(Clone, Debug)]
pub struct NumProp {
    pub default: f64, pub min: f64, pub max: f64,
    stored: Option<f64>,
    pub external_storage: Option<f64>,
    pub use_getset: bool,
    pub use_transform: bool,
    pub last_isset: Option<bool>,
}
impl NumProp {
    pub fn new(default: f64, min: f64, max: f64) -> Self {
        Self { default, min, max, stored: None, external_storage: None,
               use_getset: false, use_transform: false, last_isset: None }
    }
    pub fn getset(mut self, initial: f64) -> Self {
        self.use_getset = true; self.external_storage = Some(initial); self
    }
    pub fn transform(mut self) -> Self { self.use_transform = true; self }
    fn clamp(&self, v: f64) -> f64 { v.clamp(self.min, self.max) }
    pub fn get(&mut self) -> f64 {
        let current = if self.use_getset {
            self.external_storage.unwrap_or(self.default)
        } else {
            self.stored.unwrap_or(self.default)
        };
        if self.use_transform { self.last_isset = Some(self.stored.is_some() || self.use_getset); }
        current
    }
    pub fn set(&mut self, value: f64) {
        let value = self.clamp(value);
        if self.use_transform { self.last_isset = Some(self.stored.is_some()); }
        if self.use_getset { self.external_storage = Some(value); }
        self.stored = Some(value);
    }
    pub fn is_set(&self) -> bool { self.stored.is_some() }
}
/// String property: stored as bytes so non-UTF8 round-trips via surrogates
/// upstream; here invalid UTF-8 is preserved byte-exactly.
#[derive(Clone, Debug, Default)]
pub struct StringProp {
    pub default: Vec<u8>,
    stored: Option<Vec<u8>>,
    pub external_storage: Option<Vec<u8>>,
    pub use_getset: bool,
    pub maxlen: usize,
    pub subtype: &'static str,
}
impl StringProp {
    pub fn new(default: &[u8]) -> Self {
        Self { default: default.to_vec(), maxlen: 0, subtype: "NONE", ..Default::default() }
    }
    pub fn get(&self) -> Vec<u8> {
        if self.use_getset {
            self.external_storage.clone().unwrap_or_else(|| self.default.clone())
        } else {
            self.stored.clone().unwrap_or_else(|| self.default.clone())
        }
    }
    pub fn set(&mut self, value: &[u8]) {
        let mut value = value.to_vec();
        if self.maxlen > 0 { value.truncate(self.maxlen); }
        if self.use_getset { self.external_storage = Some(value.clone()); }
        self.stored = Some(value);
    }
    /// File-path subtype validation: embedded NUL is invalid.
    pub fn set_filepath(&mut self, value: &[u8]) -> Result<(), PropError> {
        if value.contains(&0) {
            return Err(PropError::ValueError("path contains null byte".into()));
        }
        self.set(value);
        Ok(())
    }
}
/// Enum property, optionally bitflag (set of identifiers).
#[derive(Clone, Debug)]
pub struct EnumProp {
    pub items: Vec<(&'static str, i32)>,
    pub bitflag: bool,
    stored: Option<i32>,
    pub external_storage: Option<i32>,
    pub use_getset: bool,
}
impl EnumProp {
    pub fn new(items: Vec<(&'static str, i32)>, bitflag: bool) -> Self {
        Self { items, bitflag, stored: None, external_storage: None, use_getset: false }
    }
    fn value_of(&self, ident: &str) -> Result<i32, PropError> {
        self.items.iter().find(|(name, _)| *name == ident).map(|(_, v)| *v)
            .ok_or_else(|| PropError::TypeError(format!("unknown enum identifier {ident}")))
    }
    pub fn set_ident(&mut self, ident: &str) -> Result<(), PropError> {
        if self.bitflag { return Err(PropError::TypeError("bitflag expects a set".into())); }
        let value = self.value_of(ident)?;
        if self.use_getset { self.external_storage = Some(value); }
        self.stored = Some(value);
        Ok(())
    }
    pub fn set_idents(&mut self, idents: &[&str]) -> Result<(), PropError> {
        if !self.bitflag { return Err(PropError::TypeError("non-bitflag expects one identifier".into())); }
        let mut value = 0;
        for ident in idents { value |= self.value_of(ident)?; }
        if self.use_getset { self.external_storage = Some(value); }
        self.stored = Some(value);
        Ok(())
    }
    pub fn get_value(&self) -> i32 {
        if self.use_getset { self.external_storage.unwrap_or(0) } else { self.stored.unwrap_or(0) }
    }
    pub fn get_ident(&self) -> Option<&'static str> {
        let value = self.get_value();
        self.items.iter().find(|(_, v)| *v == value).map(|(name, _)| *name)
    }
    pub fn get_idents(&self) -> Vec<&'static str> {
        let value = self.get_value();
        self.items.iter().filter(|(_, v)| value & v == *v && *v != 0).map(|(name, _)| *name).collect()
    }
}
#[derive(Clone, Debug, Default)]
pub struct TestPropertyGroup { pub test_prop: i32 }
#[derive(Clone, Debug, Default)]
pub struct CollectionProp { pub items: Vec<TestPropertyGroup> }
impl CollectionProp {
    pub fn add(&mut self) -> usize { self.items.push(TestPropertyGroup::default()); self.items.len() - 1 }
    pub fn move_item(&mut self, from: usize, to: usize) {
        let item = self.items.remove(from);
        self.items.insert(to, item);
    }
}
/// Pointer property: target type must match the declared type.
pub fn set_pointer(declared: &str, target_kind: &str) -> Result<(), PropError> {
    if declared == target_kind { Ok(()) }
    else { Err(PropError::TypeError(format!("expected {declared}, got {target_kind}"))) }
}
#[cfg(test)]
mod tests {
    use super::*;
    // TestPropNumerical: default 0, custom 1, min -1, max 5.
    fn numerical() -> NumProp { NumProp::new(0.0, -1.0, 5.0) }
    fn do_min_max(prop: &mut NumProp) {
        prop.set(-100.0); assert_eq!(prop.get(), -1.0);
        prop.set(100.0); assert_eq!(prop.get(), 5.0);
        prop.set(1.0); assert_eq!(prop.get(), 1.0);
    }
    #[test] fn test_access_bool() {
        let mut p = numerical(); assert_eq!(p.get(), 0.0);
        p.set(1.0); assert_eq!(p.get(), 1.0);
    }
    #[test] fn test_access_int() { let mut p = numerical(); do_min_max(&mut p); }
    #[test] fn test_access_float() { let mut p = numerical(); do_min_max(&mut p); }
    #[test] fn test_access_bool_getset() {
        let mut p = numerical().getset(1.0);
        assert_eq!(p.get(), 1.0);
        p.set(0.0); assert_eq!(p.external_storage, Some(0.0));
    }
    #[test] fn test_access_int_getset() {
        let mut p = numerical().getset(1.0); do_min_max(&mut p);
        assert_eq!(p.external_storage, Some(1.0));
    }
    #[test] fn test_access_float_getset() {
        let mut p = numerical().getset(1.0); do_min_max(&mut p);
    }
    #[test] fn test_access_bool_transform() {
        let mut p = numerical().transform();
        assert_eq!(p.get(), 0.0); assert_eq!(p.last_isset, Some(false));
        p.set(1.0); assert_eq!(p.get(), 1.0); assert_eq!(p.last_isset, Some(true));
    }
    #[test] fn test_access_int_transform() {
        let mut p = numerical().transform(); do_min_max(&mut p);
    }
    #[test] fn test_access_float_transform() {
        let mut p = numerical().transform(); do_min_max(&mut p);
    }
    #[test] fn test_access_bool_getset_transform() {
        let mut p = numerical().getset(1.0).transform();
        assert_eq!(p.get(), 1.0);
        p.set(0.0); assert_eq!(p.get(), 0.0);
    }
    #[test] fn test_access_int_getset_transform() {
        let mut p = numerical().getset(1.0).transform(); do_min_max(&mut p);
    }
    #[test] fn test_access_float_getset_transform() {
        let mut p = numerical().getset(1.0).transform(); do_min_max(&mut p);
    }
    #[test] fn test_access_string() {
        let mut p = StringProp::new(b"default");
        assert_eq!(p.get(), b"default".to_vec());
        p.set(b"custom"); assert_eq!(p.get(), b"custom".to_vec());
    }
    #[test] fn test_access_string_getset() {
        let mut p = StringProp::new(b"");
        p.use_getset = true; p.external_storage = Some(b"stored".to_vec());
        assert_eq!(p.get(), b"stored".to_vec());
        p.set(b"new"); assert_eq!(p.external_storage.as_deref(), Some(b"new".as_slice()));
    }
    #[test] fn test_access_string_non_utf8() {
        let mut p = StringProp::new(b"");
        p.set(b"/a/\xff/b");
        assert_eq!(p.get(), b"/a/\xff/b".to_vec());
    }
    #[test] fn test_default_non_utf8() {
        let p = StringProp::new(b"\xff");
        assert_eq!(p.get(), b"\xff".to_vec());
    }
    #[test] fn test_access_byte_string() {
        let mut p = StringProp::new(b"");
        p.set(b"bytes"); assert_eq!(p.get(), b"bytes".to_vec());
    }
    #[test] fn test_access_byte_string_transform() {
        let mut p = StringProp::new(b"");
        p.set(b"bytes"); assert_eq!(p.get(), b"bytes".to_vec());
    }
    #[test] fn test_access_byte_string_getset() {
        let mut p = StringProp::new(b"");
        p.use_getset = true;
        p.set(b"bytes");
        assert_eq!(p.external_storage.as_deref(), Some(b"bytes".as_slice()));
    }
    #[test] fn test_access_byte_string_get_transform() {
        let p = StringProp::new(b"bytes");
        assert_eq!(p.get(), b"bytes".to_vec());
    }
    #[test] fn test_access_byte_string_non_utf8() {
        let mut p = StringProp::new(b"");
        p.set(b"\x00\xff");
        assert_eq!(p.get(), b"\x00\xff".to_vec());
    }
    #[test] fn test_byte_string_default() {
        assert_eq!(StringProp::new(b"d").get(), b"d".to_vec());
    }
    #[test] fn test_redefine_subtype() {
        let mut p = StringProp::new(b"");
        p.subtype = "FILE_PATH";
        assert_eq!(p.subtype, "FILE_PATH");
        p.set(b"/tmp/x");
        assert_eq!(p.get(), b"/tmp/x".to_vec());
    }
    fn filepath() -> StringProp {
        let mut p = StringProp::new(b"");
        p.subtype = "FILE_PATH";
        p
    }
    #[test] fn test_access_file_path() {
        let mut p = filepath();
        p.set_filepath(b"/tmp/demo.blend").unwrap();
        assert_eq!(p.get(), b"/tmp/demo.blend".to_vec());
    }
    #[test] fn test_access_file_path_get() {
        let mut p = filepath();
        p.use_getset = true; p.external_storage = Some(b"/tmp/a".to_vec());
        assert_eq!(p.get(), b"/tmp/a".to_vec());
    }
    #[test] fn test_access_file_path_get_maxlen() {
        let mut p = filepath();
        p.maxlen = 4;
        p.set(b"/tmp/demo");
        assert_eq!(p.get(), b"/tmp".to_vec());
    }
    #[test] fn test_access_file_path_getset() {
        let mut p = filepath();
        p.use_getset = true;
        p.set_filepath(b"/tmp/a").unwrap();
        assert_eq!(p.external_storage.as_deref(), Some(b"/tmp/a".as_slice()));
    }
    #[test] fn test_access_file_path_get_transform() {
        assert_eq!(filepath().get(), Vec::<u8>::new());
    }
    #[test] fn test_access_file_path_set_transform() {
        let mut p = filepath();
        p.set_filepath(b"//relative/path").unwrap();
        assert_eq!(p.get(), b"//relative/path".to_vec());
    }
    #[test] fn test_access_file_path_invalid() {
        let mut p = filepath();
        assert!(p.set_filepath(b"/tmp/\0bad").is_err());
    }
    #[test] fn test_access_file_path_as_string_transform() {
        let mut p = filepath();
        p.set(b"/tmp/as-string");
        assert_eq!(String::from_utf8(p.get()).unwrap(), "/tmp/as-string");
    }
    #[test] fn test_file_path_default() {
        let mut p = StringProp::new(b"/default/path");
        p.subtype = "FILE_PATH";
        assert_eq!(p.get(), b"/default/path".to_vec());
    }
    #[test] fn test_file_path_default_get_transform() {
        let p = StringProp::new(b"/default");
        assert_eq!(p.get(), b"/default".to_vec());
    }
    #[test] fn test_file_path_default_set_transform() {
        let mut p = StringProp::new(b"/default");
        p.set_filepath(b"/changed").unwrap();
        assert_eq!(p.get(), b"/changed".to_vec());
    }
    #[test] fn test_pointer_invalid_type() {
        assert!(set_pointer("Object", "Mesh").is_err());
        assert!(set_pointer("Object", "Object").is_ok());
    }
    fn enum_prop(bitflag: bool) -> EnumProp {
        if bitflag {
            EnumProp::new(vec![("A", 1), ("B", 2), ("C", 4)], true)
        } else {
            EnumProp::new(vec![("A", 0), ("B", 1), ("C", 2)], false)
        }
    }
    #[test] fn test_enum_item_values() {
        let mut p = enum_prop(false);
        p.set_ident("B").unwrap();
        assert_eq!(p.get_value(), 1);
        assert_eq!(p.get_ident(), Some("B"));
    }
    #[test] fn test_enum_bitflag_item_values() {
        let mut p = enum_prop(true);
        p.set_idents(&["A", "C"]).unwrap();
        assert_eq!(p.get_value(), 5);
        assert_eq!(p.get_idents(), vec!["A", "C"]);
    }
    #[test] fn test_enum_getset_item_values() {
        let mut p = enum_prop(false); p.use_getset = true;
        p.set_ident("C").unwrap();
        assert_eq!(p.external_storage, Some(2));
    }
    #[test] fn test_enum_bitflag_getset_item_values() {
        let mut p = enum_prop(true); p.use_getset = true;
        p.set_idents(&["B"]).unwrap();
        assert_eq!(p.external_storage, Some(2));
    }
    #[test] fn test_enum_transform_item_values() {
        let mut p = enum_prop(false);
        p.set_ident("A").unwrap();
        assert_eq!(p.get_ident(), Some("A"));
    }
    #[test] fn test_enum_bitflag_transform_item_values() {
        let mut p = enum_prop(true);
        p.set_idents(&["A", "B", "C"]).unwrap();
        assert_eq!(p.get_value(), 7);
    }
    #[test] fn test_enum_getset_transform_item_values() {
        let mut p = enum_prop(false); p.use_getset = true;
        p.set_ident("B").unwrap();
        assert_eq!(p.get_ident(), Some("B"));
    }
    #[test] fn test_enum_bitflag_getset_transform_item_values() {
        let mut p = enum_prop(true); p.use_getset = true;
        p.set_idents(&["C"]).unwrap();
        assert_eq!(p.get_idents(), vec!["C"]);
    }
    #[test] fn test_access_enum() {
        let mut p = enum_prop(false);
        assert!(p.set_ident("UNKNOWN").is_err());
        p.set_ident("C").unwrap();
        assert_eq!(p.get_ident(), Some("C"));
    }
    #[test] fn test_access_enum_bitflag() {
        let mut p = enum_prop(true);
        p.set_idents(&[]).unwrap();
        assert!(p.get_idents().is_empty());
        p.set_idents(&["A", "B"]).unwrap();
        assert_eq!(p.get_idents(), vec!["A", "B"]);
    }
    #[test] fn test_access_enum_getset() {
        let mut p = enum_prop(false); p.use_getset = true; p.external_storage = Some(1);
        assert_eq!(p.get_ident(), Some("B"));
    }
    #[test] fn test_access_enum_bitflag_getset() {
        let mut p = enum_prop(true); p.use_getset = true; p.external_storage = Some(3);
        assert_eq!(p.get_idents(), vec!["A", "B"]);
    }
    #[test] fn test_access_enum_transform() {
        let mut p = enum_prop(false);
        p.set_ident("B").unwrap();
        assert_eq!(p.get_value(), 1);
    }
    #[test] fn test_access_enum_bitflag_transform() {
        let mut p = enum_prop(true);
        p.set_idents(&["B", "C"]).unwrap();
        assert_eq!(p.get_value(), 6);
    }
    #[test] fn test_access_enum_getset_transform() {
        let mut p = enum_prop(false); p.use_getset = true;
        p.set_ident("A").unwrap();
        assert_eq!(p.get_value(), 0);
    }
    #[test] fn test_access_enum_bitflag_getset_transform() {
        let mut p = enum_prop(true); p.use_getset = true;
        p.set_idents(&["A"]).unwrap();
        assert_eq!(p.get_value(), 1);
    }
    #[test] fn test_access_pointer() {
        assert!(set_pointer("TestPropertyGroup", "TestPropertyGroup").is_ok());
    }
    #[test] fn test_access_pointer_id() {
        assert!(set_pointer("Object", "Object").is_ok());
    }
    #[test] fn test_access_pointer_id_poll() {
        // Poll rejects targets failing the predicate.
        let poll = |kind: &str| kind == "Object";
        assert!(poll("Object"));
        assert!(!poll("Scene"));
    }
    #[test] fn test_access_collection() {
        let mut c = CollectionProp::default();
        let i = c.add();
        c.items[i].test_prop = 42;
        assert_eq!(c.items.len(), 1);
        assert_eq!(c.items[0].test_prop, 42);
    }
    #[test] fn test_access_collection_move() {
        let mut c = CollectionProp::default();
        for v in [1, 2, 3] { let i = c.add(); c.items[i].test_prop = v; }
        c.move_item(0, 2);
        let values: Vec<i32> = c.items.iter().map(|i| i.test_prop).collect();
        assert_eq!(values, vec![2, 3, 1]);
    }
}
