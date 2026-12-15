//! Rust port of upstream Blender file `source/blender/functions/FN_multi_function_registry.hh`.
//! Global registry of named multi-functions with static lifetime.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_multi_function_registry.hh";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial: static-storage functions held in a global Arc registry";

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Float(f32), Bool(bool) }

pub trait MultiFunction: Send + Sync {
    fn name(&self) -> &str;
    fn call(&self, mask: &[i64], params: &mut [Vec<Value>]);
}

fn registry() -> &'static Mutex<HashMap<String, Arc<dyn MultiFunction>>> {
    static REGISTRY: OnceLock<Mutex<HashMap<String, Arc<dyn MultiFunction>>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Register a function under its own name. Registering the same name
/// twice is an error, as upstream.
pub fn add_new(function: Arc<dyn MultiFunction>) {
    let id = function.name().to_string();
    let mut map = registry().lock().unwrap();
    assert!(map.insert(id.clone(), function).is_none(),
        "multi-function already registered: {id}");
}

/// Create a function and register it (upstream gives it static storage).
pub fn add_new_cb<F: FnOnce() -> Arc<dyn MultiFunction>>(create_fn: F) {
    add_new(create_fn());
}

/// Find a registered function; it is expected to exist.
pub fn lookup(id: &str) -> Arc<dyn MultiFunction> {
    registry().lock().unwrap().get(id).cloned()
        .unwrap_or_else(|| panic!("multi-function does not exist: {id}"))
}
pub fn try_lookup(id: &str) -> Option<Arc<dyn MultiFunction>> {
    registry().lock().unwrap().get(id).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Negate;
    impl MultiFunction for Negate {
        fn name(&self) -> &str { "registry-test-negate" }
        fn call(&self, mask: &[i64], params: &mut [Vec<Value>]) {
            for &i in mask {
                if let Value::Int(v) = params[0][i as usize] {
                    params[1][i as usize] = Value::Int(-v);
                }
            }
        }
    }
    #[test]
    fn register_and_lookup() {
        if try_lookup("registry-test-negate").is_none() {
            add_new_cb(|| Arc::new(Negate));
        }
        let f = lookup("registry-test-negate");
        let mut params = vec![vec![Value::Int(3)], vec![Value::Int(0)]];
        f.call(&[0], &mut params);
        assert_eq!(params[1][0], Value::Int(-3));
        assert!(try_lookup("registry-test-missing").is_none());
    }
}
