//! Entry point for registering the common multi-functions.
//! Upstream this header declares one registration function whose
//! implementation populates the registry exactly once. This port models
//! that contract: registration is idempotent and thread-safe, and
//! registrars may be queued before the one-time registration runs.

use std::sync::{Mutex, OnceLock};

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_init.hh";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written";

/// Callback registering a batch of common functions by name into the sink.
pub type Registrar = fn(&mut Vec<&'static str>);

struct Registry {
    registrars: Vec<Registrar>,
    registered_names: Vec<&'static str>,
    done: bool,
}

fn registry() -> &'static Mutex<Registry> {
    static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(Registry {
        registrars: Vec::new(), registered_names: Vec::new(), done: false,
    }))
}

/// Queue a registrar for the first [`register_common_functions`] call.
/// If registration already happened it runs immediately, so late
/// registrants are never dropped. Returns true when it ran immediately.
pub fn add_registrar(registrar: Registrar) -> bool {
    let mut reg = registry().lock().expect("registry mutex poisoned");
    if reg.done {
        let mut names = Vec::new();
        registrar(&mut names);
        reg.registered_names.extend(names);
        true
    } else {
        reg.registrars.push(registrar);
        false
    }
}

/// Register all common multi-functions. Safe to call repeatedly and from
/// multiple threads; queued registrars run only on the first call.
/// Returns how many names this call registered (zero afterwards).
pub fn register_common_functions() -> usize {
    let mut reg = registry().lock().expect("registry mutex poisoned");
    if reg.done { return 0; }
    reg.done = true;
    let registrars = std::mem::take(&mut reg.registrars);
    let mut names = Vec::new();
    for registrar in registrars { registrar(&mut names); }
    let count = names.len();
    reg.registered_names.extend(names);
    count
}

pub fn common_functions_registered() -> bool {
    registry().lock().expect("registry mutex poisoned").done
}

pub fn registered_function_names() -> Vec<&'static str> {
    registry().lock().expect("registry mutex poisoned").registered_names.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(names: &mut Vec<&'static str>) { names.push("sample"); }
    #[test]
    fn registration_is_idempotent() {
        let _ = add_registrar(sample);
        let _ = register_common_functions();
        assert!(common_functions_registered());
        assert_eq!(register_common_functions(), 0);
        assert!(registered_function_names().contains(&"sample"));
    }
}
