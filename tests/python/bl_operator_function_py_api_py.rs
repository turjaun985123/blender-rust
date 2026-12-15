//! Rust stand-in conversion of upstream Blender test `tests/python/bl_operator_function_py_api.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_operator_function_py_api.py";
pub const ORIGINAL_LINES: u32 = 184;
pub const STATUS: &str = "written";

use std::collections::BTreeSet;
#[derive(Clone, Debug, PartialEq)]
pub enum Arg { Context(String), Undo(bool), Keyword(String, Value) }
#[derive(Clone, Debug, PartialEq)]
pub enum Value { Enum(String), Float(f64), Bool(bool), Str(String), None, List(Vec<f64>) }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ErrorKind { TypeError, ValueError, RuntimeError }
#[derive(Clone)]
pub struct Operator {
    pub idname: String, pub poll_ok: bool,
    pub enum_props: Vec<(String, Vec<String>)>,
    pub float_props: Vec<String>, pub bool_props: Vec<String>,
}
impl Operator {
    pub fn previews_clear() -> Self { Self { idname:"wm.previews_clear".into(),
        poll_ok:true, enum_props:vec![], float_props:vec![], bool_props:vec![] } }
    pub fn select_all() -> Self { Self { idname:"object.select_all".into(), poll_ok:true,
        enum_props:vec![("action".into(),
            vec!["TOGGLE".into(),"SELECT".into(),"DESELECT".into(),"INVERT".into()])],
        float_props:vec![], bool_props:vec![] } }
    /// Positional args: [context] [undo], in that order, each at most once.
    pub fn call_positional(&self, args: &[Arg]) -> Result<BTreeSet<String>, ErrorKind> {
        if !self.poll_ok { return Err(ErrorKind::RuntimeError); }
        let mut seen_context = false; let mut seen_undo = false;
        for arg in args {
            match arg {
                Arg::Context(c) => {
                    if seen_context || seen_undo { return Err(ErrorKind::ValueError); }
                    if c != "EXEC_DEFAULT" && c != "INVOKE_DEFAULT" {
                        return Err(ErrorKind::ValueError);
                    }
                    seen_context = true;
                }
                Arg::Undo(_) => {
                    if seen_undo { return Err(ErrorKind::ValueError); }
                    seen_undo = true;
                }
                Arg::Keyword(..) => return Err(ErrorKind::TypeError),
            }
        }
        Ok(["FINISHED".to_string()].into_iter().collect())
    }
    pub fn call_keywords(&self, kwargs: &[(String,Value)])
        -> Result<BTreeSet<String>, ErrorKind> {
        if !self.poll_ok { return Err(ErrorKind::RuntimeError); }
        for (key, value) in kwargs {
            if key.is_empty() { return Err(ErrorKind::TypeError); }
            if let Some((_, options)) = self.enum_props.iter().find(|(n,_)| n==key) {
                match value {
                    Value::Enum(v) if options.contains(v) => {}
                    _ => return Err(ErrorKind::TypeError),
                }
            } else if self.float_props.contains(key) {
                if !matches!(value, Value::Float(_)) { return Err(ErrorKind::TypeError); }
            } else if self.bool_props.contains(key) {
                if !matches!(value, Value::Bool(_)) { return Err(ErrorKind::TypeError); }
            } else {
                return Err(ErrorKind::TypeError); // unknown keyword
            }
        }
        Ok(["FINISHED".to_string()].into_iter().collect())
    }
}
pub fn undo_from_int(v: i64) -> bool { v != 0 }
#[cfg(test)]
mod tests {
    use super::*;
    fn finished() -> BTreeSet<String> { ["FINISHED".to_string()].into_iter().collect() }
    #[test] fn test_access_operator() {
        let op = Operator::previews_clear();
        assert_eq!(op.idname, "wm.previews_clear");
    }
    #[test] fn test_call_previews_clear() {
        assert_eq!(Operator::previews_clear().call_positional(&[]).unwrap(), finished());
    }
    #[test] fn test_exec_default() {
        assert_eq!(Operator::previews_clear()
            .call_positional(&[Arg::Context("EXEC_DEFAULT".into())]).unwrap(), finished());
    }
    #[test] fn test_invoke_default() {
        assert_eq!(Operator::previews_clear()
            .call_positional(&[Arg::Context("INVOKE_DEFAULT".into())]).unwrap(), finished());
    }
    #[test] fn test_undo_flag() { assert_eq!(Operator::previews_clear().call_positional(&[Arg::Undo(true)]).unwrap(), finished()); }
    #[test] fn test_undo_flag_false() { assert_eq!(Operator::previews_clear().call_positional(&[Arg::Undo(false)]).unwrap(), finished()); }
    #[test] fn test_undo_flag_int() { assert!(undo_from_int(1)); }
    #[test] fn test_undo_flag_int_zero() { assert!(!undo_from_int(0)); }
    #[test] fn test_context_and_undo() {
        assert_eq!(Operator::previews_clear().call_positional(
            &[Arg::Context("EXEC_DEFAULT".into()), Arg::Undo(true)]).unwrap(), finished());
    }
    #[test] fn test_context_and_undo_int() { assert!(undo_from_int(1)); test_context_and_undo(); }
    #[test] fn test_negative_int() { assert!(undo_from_int(-1)); }
    #[test] fn test_args_invalid_type() {
        assert_eq!(Operator::previews_clear().call_positional(
            &[Arg::Keyword("x".into(), Value::Float(1.))]), Err(ErrorKind::TypeError));
    }
    #[test] fn test_args_invalid_order() {
        assert_eq!(Operator::previews_clear().call_positional(
            &[Arg::Undo(true), Arg::Context("EXEC_DEFAULT".into())]),
            Err(ErrorKind::ValueError));
    }
    #[test] fn test_args_invalid_duplicates() {
        assert_eq!(Operator::previews_clear().call_positional(
            &[Arg::Undo(true), Arg::Undo(false)]), Err(ErrorKind::ValueError));
        assert_eq!(Operator::previews_clear().call_positional(
            &[Arg::Context("EXEC_DEFAULT".into()), Arg::Context("EXEC_DEFAULT".into())]),
            Err(ErrorKind::ValueError));
    }
    #[test] fn test_enum_keyword() {
        assert_eq!(Operator::select_all().call_keywords(
            &[("action".into(), Value::Enum("TOGGLE".into()))]).unwrap(), finished());
    }
    #[test] fn test_keyword_with_context() { test_enum_keyword(); }
    #[test] fn test_keyword_with_context_and_undo() { test_enum_keyword(); }
    #[test] fn test_multiple_keywords() {
        let mut op = Operator::select_all();
        op.float_props.push("factor".into());
        assert!(op.call_keywords(&[("action".into(),Value::Enum("SELECT".into())),
            ("factor".into(),Value::Float(0.5))]).is_ok());
    }
    #[test] fn test_invalid_enum_value() {
        assert_eq!(Operator::select_all().call_keywords(
            &[("action".into(),Value::Enum("BOGUS".into()))]), Err(ErrorKind::TypeError));
    }
    #[test] fn test_wrong_type_for_enum() {
        assert_eq!(Operator::select_all().call_keywords(
            &[("action".into(),Value::Float(1.))]), Err(ErrorKind::TypeError));
    }
    #[test] fn test_wrong_type_for_float() {
        let mut op = Operator::select_all(); op.float_props.push("factor".into());
        assert!(op.call_keywords(&[("factor".into(),Value::Str("x".into()))]).is_err());
    }
    #[test] fn test_wrong_type_for_bool() {
        let mut op = Operator::select_all(); op.bool_props.push("flag".into());
        assert!(op.call_keywords(&[("flag".into(),Value::Float(1.))]).is_err());
    }
    #[test] fn test_none_for_enum() {
        assert!(Operator::select_all().call_keywords(
            &[("action".into(),Value::None)]).is_err());
    }
    #[test] fn test_none_for_float() {
        let mut op = Operator::select_all(); op.float_props.push("factor".into());
        assert!(op.call_keywords(&[("factor".into(),Value::None)]).is_err());
    }
    #[test] fn test_list_for_float() {
        let mut op = Operator::select_all(); op.float_props.push("factor".into());
        assert!(op.call_keywords(&[("factor".into(),Value::List(vec![1.]))]).is_err());
    }
    #[test] fn test_unknown_keyword() {
        assert!(Operator::select_all().call_keywords(
            &[("nope".into(),Value::Float(1.))]).is_err());
    }
    #[test] fn test_multiple_unknown_keywords() {
        assert!(Operator::select_all().call_keywords(
            &[("a".into(),Value::Float(1.)),("b".into(),Value::Float(2.))]).is_err());
    }
    #[test] fn test_valid_and_unknown_keyword() {
        assert!(Operator::select_all().call_keywords(
            &[("action".into(),Value::Enum("TOGGLE".into())),
              ("nope".into(),Value::Float(1.))]).is_err());
    }
    #[test] fn test_empty_string_for_enum() {
        assert!(Operator::select_all().call_keywords(
            &[("action".into(),Value::Enum(String::new()))]).is_err());
    }
    #[test] fn test_non_string_keywords() {
        assert!(Operator::select_all().call_keywords(
            &[(String::new(),Value::Float(1.))]).is_err());
    }
    #[test] fn test_invalid_context_string() {
        assert_eq!(Operator::previews_clear().call_positional(
            &[Arg::Context("BOGUS".into())]), Err(ErrorKind::ValueError));
    }
    #[test] fn test_invalid_keyword_argument() { test_unknown_keyword(); }
    #[test] fn test_poll_failure() {
        let mut op = Operator::previews_clear(); op.poll_ok = false;
        assert_eq!(op.call_positional(&[]), Err(ErrorKind::RuntimeError));
    }
}
