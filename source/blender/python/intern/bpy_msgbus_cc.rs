//! Conversion of upstream Blender file `source/blender/python/intern/bpy_msgbus.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_msgbus.cc";
pub const ORIGINAL_LINES: u32 = 445;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); WM message-bus registry and RNA property lookup";

pub const MODULE_NAME: &str = "msgbus";
pub const MODULE_SIZE: i32 = 0;
pub const METHODS: &[&str] = &["subscribe_rna", "publish_rna", "clear_by_owner"];
pub const SUBSCRIBE_KEYWORDS: &[&str] = &["key", "owner", "args", "notify", "options"];
pub const PUBLISH_KEYWORDS: &[&str] = &["key"];
pub const USER_DATA_LEN: usize = 2; // (args, notify)
pub const OPTION_PERSISTENT: &str = "PERSISTENT";
/// Subscription key forms accepted by `py_msgbus_rna_key_from_py`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RnaKey {
    Property { owner: String, property: String },
    Struct { owner: String },
    Type { type_name: String },
    TypeProperty { type_name: String, property: String },
    MathWithoutOwner,
    InvalidPair,
}
pub fn validate_key(key: &RnaKey, error_prefix: &str,
                    property_exists: impl Fn(&str, &str) -> bool) -> Result<(), String> {
    match key {
        RnaKey::MathWithoutOwner =>
            Err(format!("{}: math argument has no owner", error_prefix)),
        RnaKey::InvalidPair =>
            Err(format!("{}: Expected a pair (type, property_id)", error_prefix)),
        RnaKey::TypeProperty { type_name, property } => {
            if property_exists(type_name, property) { Ok(()) } else {
                Err(format!("{}: property '{}' not found in '{}'",
                            error_prefix, property, type_name))
            }
        }
        _ => Ok(()),
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subscription {
    pub key: RnaKey,
    pub owner_id: u64,
    pub args: Vec<String>,
    pub notify_id: u64,
    pub persistent: bool,
}
#[derive(Clone, Debug, Default)]
pub struct MsgBus { pub subscriptions: Vec<Subscription> }
impl MsgBus {
    /// `subscribe_rna`: keyword-only; notify must be a function.
    pub fn subscribe_rna(&mut self, positional: usize, sub: Subscription,
                         notify_is_function: bool, notify_type: &str) -> Result<(), String> {
        if positional > 0 {
            return Err("subscribe_rna: only keyword arguments are supported".to_string());
        }
        validate_key(&sub.key, "subscribe_rna", |_, _| true)?;
        if !notify_is_function {
            return Err(format!("notify expects a function, found {}", notify_type));
        }
        self.subscriptions.push(sub);
        Ok(())
    }
    /// `publish_rna`: keyword-only; returns matching subscriber count.
    pub fn publish_rna(&self, positional: usize, key: &RnaKey) -> Result<usize, String> {
        if positional > 0 {
            return Err("publish_rna: only keyword arguments are supported".to_string());
        }
        validate_key(key, "publish_rna", |_, _| true)?;
        Ok(self.subscriptions.iter().filter(|s| &s.key == key).count())
    }
    pub fn clear_by_owner(&mut self, owner_id: u64) -> usize {
        let before = self.subscriptions.len();
        self.subscriptions.retain(|s| s.owner_id != owner_id);
        before - self.subscriptions.len()
    }
    /// File-load clears subscribers except persistent ones are kept only
    /// across ID remapping; load itself clears all (re-register on load).
    pub fn clear_on_load(&mut self) { self.subscriptions.clear(); }
}
/// Notify callback must return None.
pub fn notify_result(returned_none: bool) -> Result<(), String> {
    if returned_none { Ok(()) } else { Err("the return value must be None".to_string()) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bus() {
        let mut bus = MsgBus::default();
        let key = RnaKey::TypeProperty { type_name: "Object".into(), property: "location".into() };
        let sub = Subscription { key: key.clone(), owner_id: 1, args: vec![],
                                 notify_id: 2, persistent: false };
        assert!(bus.subscribe_rna(1, sub.clone(), true, "function").is_err());
        bus.subscribe_rna(0, sub, true, "function").unwrap();
        assert_eq!(bus.publish_rna(0, &key).unwrap(), 1);
        assert_eq!(bus.clear_by_owner(1), 1);
        assert!(notify_result(false).is_err());
    }
}
