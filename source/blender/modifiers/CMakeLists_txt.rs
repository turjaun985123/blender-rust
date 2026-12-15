//! Rust equivalent of upstream `source/blender/modifiers/CMakeLists.txt`:
//! the bf_modifiers library definition as data plus option resolution.
//! Self-contained; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 207;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_modifiers";
/// Include directories (INC); INC_SYS is empty upstream.
pub const INCLUDE_DIRS: &[&str] = &[
    ".",
    "intern",
    "intern/lineart",
    "../editors/include",
    "../makesrna",
    "../../../intern/eigen",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const INCLUDE_DIRS_SYS: &[&str] = &[];
/// Source and header files (SRC), in upstream order.
pub const SOURCES: &[&str] = &[
    "intern/MOD_armature.cc",
    "intern/MOD_array.cc",
    "intern/MOD_bevel.cc",
    "intern/MOD_boolean.cc",
    "intern/MOD_build.cc",
    "intern/MOD_cast.cc",
    "intern/MOD_cloth.cc",
    "intern/MOD_collision.cc",
    "intern/MOD_correctivesmooth.cc",
    "intern/MOD_curve.cc",
    "intern/MOD_datatransfer.cc",
    "intern/MOD_decimate.cc",
    "intern/MOD_displace.cc",
    "intern/MOD_dynamicpaint.cc",
    "intern/MOD_edgesplit.cc",
    "intern/MOD_explode.cc",
    "intern/MOD_fluid.cc",
    "intern/MOD_grease_pencil_armature.cc",
    "intern/MOD_grease_pencil_array.cc",
    "intern/MOD_grease_pencil_build.cc",
    "intern/MOD_grease_pencil_color.cc",
    "intern/MOD_grease_pencil_dash.cc",
    "intern/MOD_grease_pencil_envelope.cc",
    "intern/MOD_grease_pencil_hook.cc",
    "intern/MOD_grease_pencil_lattice.cc",
    "intern/MOD_grease_pencil_length.cc",
    "intern/MOD_grease_pencil_mirror.cc",
    "intern/MOD_grease_pencil_multiply.cc",
    "intern/MOD_grease_pencil_noise.cc",
    "intern/MOD_grease_pencil_offset.cc",
    "intern/MOD_grease_pencil_opacity.cc",
    "intern/MOD_grease_pencil_outline.cc",
    "intern/MOD_grease_pencil_shrinkwrap.cc",
    "intern/MOD_grease_pencil_simplify.cc",
    "intern/MOD_grease_pencil_smooth.cc",
    "intern/MOD_grease_pencil_subdiv.cc",
    "intern/MOD_grease_pencil_texture.cc",
    "intern/MOD_grease_pencil_thickness.cc",
    "intern/MOD_grease_pencil_time.cc",
    "intern/MOD_grease_pencil_tint.cc",
    "intern/MOD_grease_pencil_util.cc",
    "intern/MOD_grease_pencil_weight_angle.cc",
    "intern/MOD_grease_pencil_weight_proximity.cc",
    "intern/MOD_hook.cc",
    "intern/MOD_laplaciandeform.cc",
    "intern/MOD_laplaciansmooth.cc",
    "intern/MOD_lattice.cc",
    "intern/MOD_lineart.cc",
    "intern/MOD_mask.cc",
    "intern/MOD_mesh_to_volume.cc",
    "intern/MOD_meshcache.cc",
    "intern/MOD_meshcache_mdd.cc",
    "intern/MOD_meshcache_pc2.cc",
    "intern/MOD_meshcache_util.cc",
    "intern/MOD_meshdeform.cc",
    "intern/MOD_meshsequencecache.cc",
    "intern/MOD_mirror.cc",
    "intern/MOD_multires.cc",
    "intern/MOD_nodes.cc",
    "intern/MOD_none.cc",
    "intern/MOD_normal_edit.cc",
    "intern/MOD_ocean.cc",
    "intern/MOD_particleinstance.cc",
    "intern/MOD_particlesystem.cc",
    "intern/MOD_remesh.cc",
    "intern/MOD_screw.cc",
    "intern/MOD_shapekey.cc",
    "intern/MOD_shrinkwrap.cc",
    "intern/MOD_simpledeform.cc",
    "intern/MOD_skin.cc",
    "intern/MOD_smooth.cc",
    "intern/MOD_softbody.cc",
    "intern/MOD_solidify.cc",
    "intern/MOD_solidify_extrude.cc",
    "intern/MOD_solidify_nonmanifold.cc",
    "intern/MOD_subsurf.cc",
    "intern/MOD_surface.cc",
    "intern/MOD_surfacedeform.cc",
    "intern/MOD_triangulate.cc",
    "intern/MOD_ui_common.cc",
    "intern/MOD_util.cc",
    "intern/MOD_uvproject.cc",
    "intern/MOD_uvwarp.cc",
    "intern/MOD_volume_displace.cc",
    "intern/MOD_volume_to_mesh.cc",
    "intern/MOD_warp.cc",
    "intern/MOD_wave.cc",
    "intern/MOD_weighted_normal.cc",
    "intern/MOD_weightvg_util.cc",
    "intern/MOD_weightvgedit.cc",
    "intern/MOD_weightvgmix.cc",
    "intern/MOD_weightvgproximity.cc",
    "intern/MOD_weld.cc",
    "intern/MOD_wireframe.cc",
    "intern/lineart/lineart_chain.cc",
    "intern/lineart/lineart_cpu.cc",
    "intern/lineart/lineart_shadow.cc",
    "intern/lineart/lineart_util.cc",
    "MOD_modifiertypes.hh",
    "MOD_nodes.hh",
    "intern/MOD_grease_pencil_util.hh",
    "intern/MOD_meshcache_util.hh",
    "intern/MOD_solidify_util.hh",
    "intern/MOD_ui_common.hh",
    "intern/MOD_util.hh",
    "intern/MOD_weightvg_util.hh",
    "intern/lineart/MOD_lineart.hh",
    "intern/lineart/lineart_intern.hh",
];
/// Link libraries (LIB) with their visibility, in upstream order.
pub const LIBRARIES: &[&str] = &[
    "PRIVATE bf::blenfont",
    "PRIVATE bf::blenkernel",
    "PRIVATE bf::blenlib",
    "PRIVATE bf::blenloader",
    "PRIVATE bf::blentranslation",
    "PRIVATE bf::bmesh",
    "PRIVATE bf::depsgraph",
    "PUBLIC bf::dna",
    "PRIVATE bf::functions",
    "PRIVATE bf::geometry",
    "PRIVATE bf::imbuf",
    "PRIVATE bf::intern::guardedalloc",
    "PRIVATE bf::extern::xxhash",
    "PRIVATE bf::nodes",
    "PRIVATE bf::render",
    "PRIVATE bf::windowmanager",
    "PRIVATE bf::dependencies::zlib",
    "PRIVATE bf::dependencies::optional::gmp",
    "PRIVATE bf::dependencies::optional::bullet",
    "PRIVATE bf::dependencies::optional::opensubdiv",
];

/// Build options that conditionally extend the library definition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_alembic: bool,
    pub with_usd: bool,
    pub with_mod_remesh: bool,
    pub with_mod_fluid: bool,
    pub with_mod_oceansim: bool,
    pub with_cycles: bool,
    pub with_experimental_features: bool,
}

/// Fully resolved library definition for one option set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryDef {
    pub name: &'static str,
    pub include_dirs: Vec<&'static str>,
    pub sources: &'static [&'static str],
    pub libraries: Vec<&'static str>,
    pub definitions: Vec<&'static str>,
    /// add_dependencies(bf_modifiers bf_rna) for RNA_prototypes.hh.
    pub dependencies: Vec<&'static str>,
}

pub fn resolve(options: &BuildOptions) -> LibraryDef {
    let mut include_dirs: Vec<&'static str> = INCLUDE_DIRS.to_vec();
    let mut libraries: Vec<&'static str> = LIBRARIES.to_vec();
    let mut definitions: Vec<&'static str> = Vec::new();
    if options.with_alembic {
        definitions.push("WITH_ALEMBIC");
        include_dirs.push("../io/alembic");
        libraries.push("bf_io_alembic");
    }
    if options.with_usd {
        definitions.push("WITH_USD");
        include_dirs.push("../io/usd");
        libraries.push("bf_io_usd");
    }
    if options.with_mod_remesh {
        include_dirs.push("../../../intern/dualcon");
        libraries.push("bf_intern_dualcon");
        definitions.push("WITH_MOD_REMESH");
    }
    if options.with_mod_fluid {
        definitions.push("WITH_FLUID");
    }
    if options.with_mod_oceansim {
        definitions.push("WITH_OCEANSIM");
    }
    // Disables the adaptive-subdivision test in the subdiv UI without Cycles.
    if options.with_cycles {
        definitions.push("WITH_CYCLES");
    }
    if options.with_experimental_features {
        definitions.push("WITH_SIMULATION_DATABLOCK");
    }
    LibraryDef {
        name: LIBRARY_NAME,
        include_dirs,
        sources: SOURCES,
        libraries,
        definitions,
        dependencies: vec!["bf_rna"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts() {
        assert_eq!(INCLUDE_DIRS.len(), 7);
        assert_eq!(SOURCES.len(), 108);
        assert_eq!(LIBRARIES.len(), 20);
        assert!(SOURCES.contains(&"intern/MOD_nodes.cc"));
        assert!(LIBRARIES.contains(&"PUBLIC bf::dna"));
    }
    #[test]
    fn defaults_have_no_definitions() {
        let def = resolve(&BuildOptions::default());
        assert!(def.definitions.is_empty());
        assert_eq!(def.dependencies, vec!["bf_rna"]);
    }
    #[test]
    fn options_extend() {
        let def = resolve(&BuildOptions { with_alembic: true, with_mod_remesh: true, ..Default::default() });
        assert!(def.definitions.contains(&"WITH_ALEMBIC"));
        assert!(def.definitions.contains(&"WITH_MOD_REMESH"));
        assert!(def.libraries.contains(&"bf_io_alembic"));
        assert!(def.include_dirs.contains(&"../../../intern/dualcon"));
    }
}
