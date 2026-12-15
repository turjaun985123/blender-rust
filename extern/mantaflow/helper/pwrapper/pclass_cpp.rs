//! `PbClass` implementation: registry, locking, plugin hooks, renaming.
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/pwrapper/pclass.cpp";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str =
    "written-partial: CPython module-dict scan in renameObjects, Qt GUI update (updateQtGui), TimingData singleton and Pb::setReference/createPy unported; modelled with explicit registry/log values";

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

/// Stand-in for Qt's `QMutex`. Without the GUI the original compiles a
/// no-op stub whose `tryLock` always returns true; with the GUI it is a
/// real mutex. Both behaviours are available here.
pub struct QMutex {
    inner: Option<Mutex<()>>,
}

impl QMutex {
    pub fn gui() -> Self {
        Self { inner: Some(Mutex::new(())) }
    }
    pub fn stub() -> Self {
        Self { inner: None }
    }
    pub fn is_stub(&self) -> bool {
        self.inner.is_none()
    }
    /// Returns a guard for the real mutex; the stub locks nothing.
    pub fn lock(&self) -> Option<std::sync::MutexGuard<'_, ()>> {
        self.inner.as_ref().map(|m| m.lock().unwrap_or_else(|e| e.into_inner()))
    }
    pub fn try_lock(&self) -> Option<Option<std::sync::MutexGuard<'_, ()>>> {
        match &self.inner {
            None => Some(None), // stub: always succeeds
            Some(m) => m.try_lock().ok().map(Some),
        }
    }
}

/// Minimal Python-value model for the two reference tests.
#[derive(Clone, Debug, PartialEq)]
pub enum PyRef {
    None,
    Long(i64),
    Float(f64),
    Other,
}

/// `PbClass::isNullRef`: a Python int equal to 0 (the generated bindings
/// pass `0` for a null pointer).
pub fn is_null_ref(obj: &PyRef) -> bool {
    matches!(obj, PyRef::Long(0))
}
/// `PbClass::isNoneRef`: identity with `Py_None`.
pub fn is_none_ref(obj: &PyRef) -> bool {
    matches!(obj, PyRef::None)
}

/// `PbType::str` / `PbTypeVec::str` bodies.
pub fn pb_type_str(s: &str) -> &str {
    match s {
        "float" => "Real",
        "manta.vec3" => "Vec3",
        other => other,
    }
}
pub fn pb_type_vec_str(types: &[String]) -> String {
    if types.is_empty() {
        return String::new();
    }
    let inner: Vec<&str> = types.iter().map(|t| pb_type_str(t)).collect();
    format!("<{}>", inner.join(","))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SolverId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InstanceId(pub u64);

pub struct PbClass {
    mutex: QMutex,
    parent: Option<SolverId>,
    py_linked: bool,
    name: String,
    hidden: bool,
}

impl PbClass {
    pub fn new(parent: Option<SolverId>, name: impl Into<String>, gui: bool) -> Self {
        Self {
            mutex: if gui { QMutex::gui() } else { QMutex::stub() },
            parent,
            py_linked: false,
            name: name.into(),
            hidden: false,
        }
    }
    /// Copy: same parent, no PyObject, name `"_unnamed"`, not hidden.
    pub fn copy_of(other: &PbClass) -> Self {
        Self::new(other.parent, "_unnamed", !other.mutex.is_stub())
    }
    pub fn get_name(&self) -> &str { &self.name }
    pub fn set_name(&mut self, n: impl Into<String>) { self.name = n.into(); }
    pub fn get_parent(&self) -> Option<SolverId> { self.parent }
    pub fn set_parent(&mut self, p: Option<SolverId>) { self.parent = p; }
    pub fn is_hidden(&self) -> bool { self.hidden }
    pub fn set_hidden(&mut self, v: bool) { self.hidden = v; }
    pub fn lock(&self) -> Option<std::sync::MutexGuard<'_, ()>> { self.mutex.lock() }
    pub fn try_lock(&self) -> bool { self.mutex.try_lock().is_some() }

    pub fn check_parent(&self) -> Result<(), String> {
        if self.parent.is_none() {
            Err(format!(
                "New class {}: no parent given -- specify using parent=xxx !", self.name))
        } else {
            Ok(())
        }
    }

    /// `registerObject`: cross-link the Python object, append to the
    /// registry, and adopt a non-empty `name=` argument if present.
    pub fn register_object(
        &mut self,
        registry: &mut InstanceRegistry,
        id: InstanceId,
        name_arg: Option<&str>,
    ) {
        self.py_linked = true;
        registry.instances.push(id);
        if let Some(n) = name_arg {
            if !n.is_empty() {
                self.set_name(n.to_string());
            }
        }
    }
    pub fn is_py_linked(&self) -> bool { self.py_linked }
}

/// The static `PbClass::mInstances` vector, made explicit. Destruction of
/// an instance erases its first matching entry.
#[derive(Default)]
pub struct InstanceRegistry {
    pub instances: Vec<InstanceId>,
}

impl InstanceRegistry {
    pub fn get_num_instances(&self) -> usize {
        self.instances.len()
    }
    /// The original bounds check is `idx < 0 || idx > size`, which lets
    /// `idx == size` through to an out-of-bounds read; this port returns
    /// the same error message for that case instead of reproducing UB.
    pub fn get_instance(&self, idx: i64) -> Result<InstanceId, String> {
        if idx < 0 || idx as usize >= self.instances.len() {
            return Err("PbClass::getInstance(): invalid index".into());
        }
        Ok(self.instances[idx as usize])
    }
    pub fn on_destroy(&mut self, id: InstanceId) {
        if let Some(pos) = self.instances.iter().position(|&x| x == id) {
            self.instances.remove(pos);
        }
    }

    /// `renameObjects`: unnamed instances adopt the Python variable name
    /// that refers to them in `__main__`'s dict. `main_dict` maps variable
    /// name -> instance; only still-unnamed instances are renamed, first
    /// matching variable wins.
    pub fn rename_objects(
        &self,
        classes: &mut HashMap<InstanceId, PbClass>,
        main_dict: &[(String, InstanceId)],
    ) {
        for id in &self.instances {
            let Some(obj) = classes.get_mut(id) else { continue };
            if obj.get_name().is_empty() {
                if let Some((var, _)) = main_dict.iter().find(|(_, v)| v == id) {
                    obj.set_name(var.clone());
                }
            }
        }
    }
}

/// Timing bookkeeping behind `pbPreparePlugin`/`pbFinalizePlugin`
/// (`TimingData::instance().start/stop`), plus the debug/GUI messages the
/// finalize hook emits. Returned as data instead of printed.
#[derive(Default)]
pub struct PluginLog {
    started: HashMap<String, Instant>,
    pub finished: Vec<(String, Option<std::time::Duration>)>,
    pub gui_messages: Vec<String>,
    pub debug_messages: Vec<String>,
    pub python_error: Option<String>,
}

impl PluginLog {
    /// `pbPreparePlugin`: start timing if requested.
    pub fn pb_prepare_plugin(&mut self, _parent: Option<SolverId>, name: &str, do_time: bool) {
        if do_time {
            self.started.insert(name.to_string(), Instant::now());
        }
    }

    /// `pbFinalizePlugin`: stop timing, build the GUI status message
    /// (parent name prefixed only when the solver has instances, and
    /// suppressed entirely for `FluidSolver::step`), log "<name> done",
    /// then rename unnamed objects. Returns the GUI message.
    pub fn pb_finalize_plugin(
        &mut self,
        parent_name: Option<&str>,
        parent_num_instances: usize,
        name: &str,
        do_time: bool,
    ) -> String {
        let elapsed = if do_time {
            self.started.remove(name).map(|t| t.elapsed())
        } else {
            None
        };
        self.finished.push((name.to_string(), elapsed));
        let mut msg = String::new();
        if name != "FluidSolver::step" {
            if let Some(p) = parent_name {
                if parent_num_instances > 0 {
                    msg.push_str(p);
                    msg.push('.');
                }
            }
            msg.push_str(name);
        }
        self.gui_messages.push(msg.clone());
        self.debug_messages.push(format!("{name} done"));
        msg
    }

    /// `pbSetError`: debug-log the failure; set the Python RuntimeError
    /// only when the message is non-empty.
    pub fn pb_set_error(&mut self, fn_name: &str, ex: &str) {
        self.debug_messages.push(format!("Error in {fn_name}"));
        if !ex.is_empty() {
            self.python_error = Some(ex.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_and_rename() {
        let mut reg = InstanceRegistry::default();
        let mut classes: HashMap<InstanceId, PbClass> = HashMap::new();
        for (n, name) in [(1u64, ""), (2, "keep")] {
            let mut c = PbClass::new(Some(SolverId(9)), name, false);
            c.register_object(&mut reg, InstanceId(n), None);
            classes.insert(InstanceId(n), c);
        }
        assert_eq!(reg.get_num_instances(), 2);
        assert_eq!(reg.get_instance(1), Ok(InstanceId(2)));
        assert!(reg.get_instance(2).is_err());
        assert!(reg.get_instance(-1).is_err());
        reg.rename_objects(&mut classes, &[("density".into(), InstanceId(1))]);
        assert_eq!(classes[&InstanceId(1)].get_name(), "density");
        assert_eq!(classes[&InstanceId(2)].get_name(), "keep");
        reg.on_destroy(InstanceId(1));
        assert_eq!(reg.get_num_instances(), 1);
    }
    #[test]
    fn plugin_hooks() {
        let mut log = PluginLog::default();
        log.pb_prepare_plugin(Some(SolverId(1)), "advect", true);
        assert_eq!(log.pb_finalize_plugin(Some("solver"), 3, "advect", true), "solver.advect");
        assert_eq!(log.pb_finalize_plugin(Some("solver"), 3, "FluidSolver::step", false), "");
        assert_eq!(log.pb_finalize_plugin(Some("solver"), 0, "advect", false), "advect");
        log.pb_set_error("advect", "");
        assert!(log.python_error.is_none());
        log.pb_set_error("advect", "boom");
        assert_eq!(log.python_error.as_deref(), Some("boom"));
    }
    #[test]
    fn refs_and_types() {
        assert!(is_null_ref(&PyRef::Long(0)));
        assert!(!is_null_ref(&PyRef::Float(0.0)));
        assert!(is_none_ref(&PyRef::None));
        assert_eq!(pb_type_vec_str(&["float".into(), "int".into()]), "<Real,int>");
        assert_eq!(pb_type_vec_str(&[]), "");
        let stub = PbClass::new(None, "x", false);
        assert!(stub.try_lock());
        assert!(stub.check_parent().is_err());
    }
}
