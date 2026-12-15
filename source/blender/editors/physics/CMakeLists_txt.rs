//! Rust mirror of upstream `source/blender/editors/physics/CMakeLists.txt`.
//! Build-definition data only: include dirs, sources, libraries and the
//! conditional fluid/bullet additions, expressed as typed constants.

pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_editor_physics";
pub const INCLUDE_DIRS: &[&str] = &[
    "../include",
    "../../makesrna",
    "../../../../intern/mantaflow/extern",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "dynamicpaint_ops.cc", "particle_boids.cc", "particle_edit.cc",
    "particle_edit_undo.cc", "particle_object.cc", "physics_fluid.cc",
    "physics_ops.cc", "physics_pointcache.cc", "rigidbody_constraint.cc",
    "rigidbody_object.cc", "rigidbody_world.cc",
    "particle_edit_utildefines.h", "physics_intern.hh",
];
pub const LIBRARIES: &[&str] = &[
    "bf::blenkernel", "bf::blenlib", "bf::blentranslation", "bf::depsgraph",
    "bf::dna", "bf::gpu", "bf::intern::clog", "bf::intern::guardedalloc",
    "bf::windowmanager",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhysicsBuildOptions {
    pub with_mod_fluid: bool,
    pub with_bullet: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicsTarget {
    pub name: &'static str,
    pub sources: Vec<&'static str>,
    pub include_dirs: Vec<&'static str>,
    pub system_include_dirs: Vec<&'static str>,
    pub libraries: Vec<&'static str>,
    pub definitions: Vec<&'static str>,
    /// `add_dependencies(bf_editor_physics bf_rna)` (RNA_prototypes.hh).
    pub dependencies: Vec<&'static str>,
}

pub fn resolve_target(options: PhysicsBuildOptions) -> PhysicsTarget {
    let mut include_dirs = INCLUDE_DIRS.to_vec();
    let mut libraries = LIBRARIES.to_vec();
    let mut definitions = Vec::new();
    if options.with_mod_fluid {
        libraries.push("bf_intern_mantaflow");
        definitions.push("WITH_FLUID");
    }
    if options.with_bullet {
        include_dirs.push("../../../../intern/rigidbody");
        definitions.push("WITH_BULLET");
    }
    PhysicsTarget {
        name: LIBRARY_NAME,
        sources: SOURCES.to_vec(),
        include_dirs,
        system_include_dirs: SYSTEM_INCLUDE_DIRS.to_vec(),
        libraries,
        definitions,
        dependencies: vec!["bf_rna"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_have_no_conditionals() {
        let t = resolve_target(PhysicsBuildOptions::default());
        assert_eq!(t.name, "bf_editor_physics");
        assert_eq!(t.sources.len(), 13);
        assert!(t.definitions.is_empty());
        assert_eq!(t.dependencies, ["bf_rna"]);
    }
    #[test]
    fn fluid_and_bullet_additions() {
        let t = resolve_target(PhysicsBuildOptions { with_mod_fluid: true, with_bullet: true });
        assert!(t.libraries.contains(&"bf_intern_mantaflow"));
        assert!(t.include_dirs.iter().any(|d| d.ends_with("intern/rigidbody")));
        assert_eq!(t.definitions, ["WITH_FLUID", "WITH_BULLET"]);
    }
}
