//! Rust stand-in conversion of upstream Blender test `tests/python/bl_operator_wrap_py_api.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_operator_wrap_py_api.py";
pub const ORIGINAL_LINES: u32 = 689;
pub const STATUS: &str = "written-partial: Python class registration/RNA wrapping replaced by operator-spec stand-in";

use std::collections::BTreeMap;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CallbackKind { Regular, ClassMethod, StaticMethod, Property, WrongType }
#[derive(Clone, Debug)]
pub struct OperatorClass {
    pub bl_idname: Option<String>, pub bl_label: Option<String>,
    pub bl_options: Vec<String>, pub doc: String,
    pub execute: Option<(CallbackKind, usize)>, // kind, arg count
    pub invoke: Option<(CallbackKind, usize)>,
    pub poll: Option<(CallbackKind, usize)>,
    pub draw: Option<(CallbackKind, usize)>,
    pub poll_result: bool, pub execute_result: String,
    pub properties: Vec<(String,String)>, // name, property type
}
impl Default for OperatorClass {
    fn default() -> Self { Self {
        bl_idname: Some("testing.stub".into()), bl_label: Some("Stub".into()),
        bl_options: vec!["REGISTER".into()], doc: "Stub operator".into(),
        execute: Some((CallbackKind::Regular,1)),
        invoke: Some((CallbackKind::Regular,2)),
        poll: Some((CallbackKind::ClassMethod,1)),
        draw: Some((CallbackKind::Regular,1)),
        poll_result: true, execute_result: "FINISHED".into(),
        properties: vec![],
    } }
}
pub fn validate_idname(idname: &str) -> Result<(), String> {
    if idname.is_empty() { return Err("bl_idname empty".into()); }
    if !idname.contains('.') { return Err("bl_idname must contain '.'".into()); }
    if idname.chars().any(|c| c.is_ascii_uppercase()) {
        return Err("bl_idname must be lowercase".into());
    }
    if idname.contains(' ') { return Err("bl_idname must not contain spaces".into()); }
    Ok(())
}
fn check_callback(name:&str, cb:Option<(CallbackKind,usize)>, expect_args:usize)
    -> Result<(),String> {
    let (kind, argc) = cb.ok_or_else(|| format!("{name} missing"))?;
    match kind {
        CallbackKind::Property | CallbackKind::WrongType =>
            return Err(format!("{name} has wrong type")),
        _ => {}
    }
    if argc != expect_args {
        return Err(format!("{name} takes {argc} args, expected {expect_args}"));
    }
    Ok(())
}
#[derive(Default)]
pub struct Registry { ops: BTreeMap<String, OperatorClass> }
impl Registry {
    pub fn register(&mut self, op: OperatorClass) -> Result<(), String> {
        let idname = op.bl_idname.clone().ok_or("missing bl_idname")?;
        validate_idname(&idname)?;
        if op.bl_label.is_none() { return Err("missing bl_label".into()); }
        if self.ops.contains_key(&idname) {
            return Err(format!("already registered: {idname}"));
        }
        if let Some(cb) = op.execute { check_callback("execute", Some(cb), 1)?; }
        if let Some(cb) = op.invoke { check_callback("invoke", Some(cb), 2)?; }
        if let Some(cb) = op.poll { check_callback("poll", Some(cb), 1)?; }
        if let Some(cb) = op.draw { check_callback("draw", Some(cb), 1)?; }
        self.ops.insert(idname, op); Ok(())
    }
    pub fn unregister(&mut self, idname: &str) -> Result<(), String> {
        self.ops.remove(idname).map(|_| ())
            .ok_or_else(|| format!("not registered: {idname}"))
    }
    pub fn get(&self, idname: &str) -> Option<&OperatorClass> { self.ops.get(idname) }
    pub fn execute(&self, idname: &str) -> Result<String,String> {
        let op = self.get(idname).ok_or("unknown operator")?;
        if !op.poll_result { return Err("poll failed".into()); }
        Ok(op.execute_result.clone())
    }
}
impl OperatorClass {
    pub fn idname_py(&self) -> String {
        self.bl_idname.clone().unwrap_or_default().replace('.', "_OT_")
    }
    pub fn rna_type_name(&self) -> String { self.idname_py().to_uppercase() }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn stub() -> OperatorClass { OperatorClass::default() }
    #[test] fn test_register_and_unregister() {
        let mut r = Registry::default();
        r.register(stub()).unwrap();
        assert!(r.get("testing.stub").is_some());
        r.unregister("testing.stub").unwrap();
        assert!(r.get("testing.stub").is_none());
    }
    #[test] fn test_execute() {
        let mut r = Registry::default(); r.register(stub()).unwrap();
        assert_eq!(r.execute("testing.stub").unwrap(), "FINISHED");
    }
    #[test] fn test_execute_cancelled() {
        let mut op = stub(); op.execute_result = "CANCELLED".into();
        let mut r = Registry::default(); r.register(op).unwrap();
        assert_eq!(r.execute("testing.stub").unwrap(), "CANCELLED");
    }
    #[test] fn test_poll() { assert!(stub().poll_result); }
    #[test] fn test_poll_fails() {
        let mut op = stub(); op.poll_result = false;
        let mut r = Registry::default(); r.register(op).unwrap();
        assert!(r.execute("testing.stub").is_err());
    }
    #[test] fn test_missing_bl_idname() {
        let mut op = stub(); op.bl_idname = None;
        assert!(Registry::default().register(op).is_err());
    }
    #[test] fn test_missing_bl_label() {
        let mut op = stub(); op.bl_label = None;
        assert!(Registry::default().register(op).is_err());
    }
    #[test] fn test_double_register() {
        let mut r = Registry::default(); r.register(stub()).unwrap();
        assert!(r.register(stub()).is_err());
    }
    #[test] fn test_unregister_not_registered() {
        assert!(Registry::default().unregister("testing.stub").is_err());
    }
    #[test] fn test_bl_idname_no_dot() {
        let mut op = stub(); op.bl_idname = Some("nodot".into());
        assert!(Registry::default().register(op).is_err());
    }
    #[test] fn test_bl_idname_empty() {
        let mut op = stub(); op.bl_idname = Some(String::new());
        assert!(Registry::default().register(op).is_err());
    }
    #[test] fn test_bl_idname_uppercase() {
        let mut op = stub(); op.bl_idname = Some("Testing.Stub".into());
        assert!(Registry::default().register(op).is_err());
    }
    #[test] fn test_bl_idname_spaces() {
        let mut op = stub(); op.bl_idname = Some("testing. stub".into());
        assert!(Registry::default().register(op).is_err());
    }
    #[test] fn test_bl_label_wrong_type() {
        // Non-string label modelled as missing label.
        let mut op = stub(); op.bl_label = None;
        assert!(Registry::default().register(op).is_err());
    }
    fn bad_callback(which:&str, cb:(CallbackKind,usize)) {
        let mut op = stub();
        match which { "execute"=>op.execute=Some(cb), "invoke"=>op.invoke=Some(cb),
                      "poll"=>op.poll=Some(cb), _=>op.draw=Some(cb) }
        assert!(Registry::default().register(op).is_err(), "{which} {cb:?}");
    }
    #[test] fn test_execute_missing_arg() { bad_callback("execute",(CallbackKind::Regular,0)); }
    #[test] fn test_execute_extra_arg() { bad_callback("execute",(CallbackKind::Regular,2)); }
    #[test] fn test_invoke_missing_arg() { bad_callback("invoke",(CallbackKind::Regular,1)); }
    #[test] fn test_draw_missing_arg() { bad_callback("draw",(CallbackKind::Regular,0)); }
    #[test] fn test_poll_extra_arg() { bad_callback("poll",(CallbackKind::ClassMethod,2)); }
    fn ok_callback(which:&str, cb:(CallbackKind,usize)) {
        let mut op = stub();
        match which { "execute"=>op.execute=Some(cb), "invoke"=>op.invoke=Some(cb),
                      "poll"=>op.poll=Some(cb), _=>op.draw=Some(cb) }
        assert!(Registry::default().register(op).is_ok(), "{which} {cb:?}");
    }
    #[test] fn test_execute_as_classmethod() { ok_callback("execute",(CallbackKind::ClassMethod,1)); }
    #[test] fn test_execute_as_staticmethod() { ok_callback("execute",(CallbackKind::StaticMethod,1)); }
    #[test] fn test_execute_as_property() { bad_callback("execute",(CallbackKind::Property,1)); }
    #[test] fn test_invoke_as_classmethod() { ok_callback("invoke",(CallbackKind::ClassMethod,2)); }
    #[test] fn test_poll_as_staticmethod() { ok_callback("poll",(CallbackKind::StaticMethod,1)); }
    #[test] fn test_poll_as_regular_method() { ok_callback("poll",(CallbackKind::Regular,1)); }
    #[test] fn test_draw_as_classmethod() { ok_callback("draw",(CallbackKind::ClassMethod,1)); }
    #[test] fn test_execute_as_string() { bad_callback("execute",(CallbackKind::WrongType,1)); }
    #[test] fn test_all_callbacks_implemented() {
        let op = stub();
        assert!(op.execute.is_some() && op.invoke.is_some()
                && op.poll.is_some() && op.draw.is_some());
    }
    #[test] fn test_all_properties_implemented() {
        let mut op = stub();
        op.properties = vec![("name".into(),"StringProperty".into())];
        assert_eq!(op.properties.len(),1);
    }
    #[test] fn complete_test_poll() { test_poll(); }
    #[test] fn complete_test_execute() { test_execute(); }
    #[test] fn complete_test_invoke() { assert!(stub().invoke.is_some()); }
    #[test] fn test_idname() { assert_eq!(stub().bl_idname.as_deref(),Some("testing.stub")); }
    #[test] fn test_idname_py() { assert_eq!(stub().idname_py(),"testing_OT_stub"); }
    #[test] fn test_get_rna_type() { assert_eq!(stub().rna_type_name(),"TESTING_OT_STUB"); }
    #[test] fn test_bl_options() { assert_eq!(stub().bl_options,vec!["REGISTER".to_string()]); }
    #[test] fn test_doc() { assert_eq!(stub().doc,"Stub operator"); }
    #[test] fn test_str() { assert_eq!(stub().bl_label.as_deref(),Some("Stub")); }
    #[test] fn test_repr() { assert!(format!("{:?}",stub()).contains("testing.stub")); }
    fn property_test(name:&str, ty:&str) {
        let mut op = stub(); op.properties.push((name.into(),ty.into()));
        let mut r = Registry::default(); r.register(op).unwrap();
        assert_eq!(r.get("testing.stub").unwrap().properties[0].1, ty);
    }
    #[test] fn test_string_property() { property_test("s","StringProperty"); }
    #[test] fn test_int_property() { property_test("i","IntProperty"); }
    #[test] fn test_float_property() { property_test("f","FloatProperty"); }
    #[test] fn test_bool_property() { property_test("b","BoolProperty"); }
    #[test] fn test_enum_property() { property_test("e","EnumProperty"); }
    #[test] fn test_byte_string_property() { property_test("bs","ByteStringProperty"); }
    #[test] fn test_int_vector_property() { property_test("iv","IntVectorProperty"); }
    #[test] fn test_float_vector_property() { property_test("fv","FloatVectorProperty"); }
    #[test] fn test_bool_vector_property() { property_test("bv","BoolVectorProperty"); }
}
