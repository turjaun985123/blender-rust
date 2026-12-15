//! Rust port of Blender's `source/blender/makesdna/DNA_sdna_type_ids.hh`.
//!
//! In C++ each DNA struct type has a generated `sdna_struct_id_get<T>()`
//! specialisation returning an integer that is unique within one Blender
//! build and indexes `SDNA.structs`. The generated table itself is produced
//! by makesdna and is not part of this header, so this port provides the
//! same lookup surface backed by an explicit registry: generated/wiring
//! code registers each DNA struct type once (see
//! [`register_sdna_struct_id`]), after which [`sdna_struct_id_get`] and
//! [`sdna_struct_id_get_max`] behave like the C++ functions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_sdna_type_ids.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: makesdna-generated per-struct id specialisations are not in the header; an explicit registry with the same lookup functions is provided instead";

use std::any::TypeId;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

fn registry() -> &'static Mutex<HashMap<TypeId, i32>> {
    static REGISTRY: OnceLock<Mutex<HashMap<TypeId, i32>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Register the SDNA struct id for DNA struct type `T`.
///
/// This is the wiring step that replaces the generated C++ specialisation.
/// Registering the same type twice with a different id is a programming
/// error and panics, matching the uniqueness the generated table provides.
pub fn register_sdna_struct_id<T: 'static>(struct_id: i32) {
    let mut map = registry().lock().expect("sdna struct id registry poisoned");
    if let Some(existing) = map.insert(TypeId::of::<T>(), struct_id) {
        assert_eq!(
            existing, struct_id,
            "SDNA struct id for a type was registered twice with different values"
        );
    }
}

/// The SDNA struct id of `T`, usable to index into `SDNA.structs`.
///
/// Panics if `T` was never registered, which corresponds to calling the
/// C++ template for a type that is not a DNA struct (a link error there).
pub fn sdna_struct_id_get<T: 'static>() -> i32 {
    let map = registry().lock().expect("sdna struct id registry poisoned");
    *map.get(&TypeId::of::<T>())
        .expect("sdna_struct_id_get called for an unregistered (non-DNA) type")
}

/// The maximum id [`sdna_struct_id_get`] can return in this build, or -1
/// when nothing has been registered yet.
pub fn sdna_struct_id_get_max() -> i32 {
    let map = registry().lock().expect("sdna struct id registry poisoned");
    map.values().copied().max().unwrap_or(-1)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DummyDnaStruct {
        _value: i32,
    }

    #[test]
    fn register_and_lookup() {
        register_sdna_struct_id::<DummyDnaStruct>(7);
        register_sdna_struct_id::<DummyDnaStruct>(7);
        assert_eq!(sdna_struct_id_get::<DummyDnaStruct>(), 7);
        assert!(sdna_struct_id_get_max() >= 7);
    }
}
