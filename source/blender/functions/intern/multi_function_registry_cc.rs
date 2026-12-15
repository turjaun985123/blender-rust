//! Rust port of upstream Blender file `source/blender/functions/intern/multi_function_registry.cc`.
//! Registry storage: one function per name, lookup expects existence.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/multi_function_registry.cc";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written-partial: concurrent map replaced by a mutex-guarded map; log-and-assert becomes panic with the same message";

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub trait MultiFunction: Send + Sync {
    fn name(&self) -> &str;
    fn call(&self, mask: &[i64], params: &mut [Vec<i32>]);
}

struct Registry {
    map: HashMap<String, Arc<dyn MultiFunction>>,
}
fn get_registry() -> &'static Mutex<Registry> {
    static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(Registry { map: HashMap::new() }))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    AlreadyRegistered(String),
    DoesNotExist(String),
}

pub fn try_add_new(function: Arc<dyn MultiFunction>) -> Result<(), RegistryError> {
    let id = function.name().to_string();
    let mut registry = get_registry().lock().unwrap();
    if registry.map.contains_key(&id) {
        return Err(RegistryError::AlreadyRegistered(id));
    }
    registry.map.insert(id, function);
    Ok(())
}

/// Register under the function's name; a function can only be
/// registered once.
pub fn add_new(function: Arc<dyn MultiFunction>) {
    if let Err(RegistryError::AlreadyRegistered(id)) = try_add_new(function) {
        panic!("multi-function already registered: {id}");
    }
}

pub fn try_lookup(id: &str) -> Option<Arc<dyn MultiFunction>> {
    get_registry().lock().unwrap().map.get(id).cloned()
}

/// The function is expected to exist.
pub fn lookup(id: &str) -> Arc<dyn MultiFunction> {
    try_lookup(id).unwrap_or_else(|| panic!("multi-function does not exist: {id}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Inc;
    impl MultiFunction for Inc {
        fn name(&self) -> &str { "registry-cc-inc" }
        fn call(&self, mask: &[i64], params: &mut [Vec<i32>]) {
            for &i in mask { params[1][i as usize] = params[0][i as usize] + 1; }
        }
    }
    #[test]
    fn add_lookup_duplicate() {
        if try_lookup("registry-cc-inc").is_none() {
            add_new(Arc::new(Inc));
        }
        let f = lookup("registry-cc-inc");
        let mut params = vec![vec![1, 2], vec![0, 0]];
        f.call(&[0, 1], &mut params);
        assert_eq!(params[1], vec![2, 3]);
        assert_eq!(try_add_new(Arc::new(Inc)),
            Err(RegistryError::AlreadyRegistered("registry-cc-inc".into())));
        assert!(try_lookup("registry-cc-missing").is_none());
    }
}
