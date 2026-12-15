//! Build description for the vendored Mantaflow fluid solver.
//! Third-party: Mantaflow 0.13 as vendored by Blender; the CMake file itself
//! is Blender Foundation code, GPL-2.0-or-later. Mantaflow sources are
//! Apache License 2.0. Reimplemented as data/logic in Rust; no CMake copied
//! beyond factual file names, option names and define names.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 243;
pub const STATUS: &str = "written";

pub const MANTA_VERSION: &str = "0.13";
pub const LIBRARY_NAME: &str = "extern_mantaflow";

/// Options consulted by the original build script. `with_manta_dependencies`
/// and `with_manta_numpy` are hard-set to 0 there (not user options); they are
/// fields here so the conditional structure stays testable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MantaBuildOptions {
    pub with_tbb: bool,
    pub with_openvdb: bool,
    pub with_openvdb_blosc: bool,
    pub with_python_numpy: bool,
    pub with_manta_dependencies: bool,
    pub with_manta_numpy: bool,
    pub windows: bool,
    pub msvc_clang: bool,
    pub compiler_is_gnu_or_clang: bool,
}

impl MantaBuildOptions {
    /// The configuration exactly as shipped: dependencies and NumPy off.
    pub fn shipped() -> Self {
        Self { compiler_is_gnu_or_clang: true, ..Self::default() }
    }
    pub fn numpy_enabled(&self) -> bool {
        self.with_manta_numpy && self.with_python_numpy
    }
}

/// Preprocessor definitions (`add_definitions`) for the given options, in
/// the order the original script adds them. On Windows it additionally
/// *removes* NOMINMAX and WIN32_LEAN_AND_MEAN; see `removed_definitions`.
pub fn definitions(o: &MantaBuildOptions) -> Vec<&'static str> {
    let mut d = vec!["WITH_FLUID=1"];
    if !o.with_manta_dependencies {
        d.push("NO_CNPY=1");
    }
    if o.with_tbb {
        d.push("TBB=1");
    }
    if o.with_openvdb {
        d.push("OPENVDB=1");
        // OpenVDB headers use deprecated TBB headers; silence the warning.
        d.push("TBB_SUPPRESS_DEPRECATED_MESSAGES=1");
    }
    if o.with_openvdb_blosc {
        d.push("OPENVDB_BLOSC=1");
    }
    if o.windows {
        d.push("_USE_MATH_DEFINES");
    }
    if o.numpy_enabled() {
        d.push("NUMPY=1");
    }
    d
}

pub fn removed_definitions(o: &MantaBuildOptions) -> Vec<&'static str> {
    if o.windows { vec!["NOMINMAX", "WIN32_LEAN_AND_MEAN"] } else { Vec::new() }
}

/// Extra C++ flags: `-Wno-unused-result` for GNU/Clang (noisy-warning
/// suppression), `/wd4251` for OpenVDB on Windows/MSVC.
pub fn cxx_flags(o: &MantaBuildOptions) -> Vec<&'static str> {
    let mut f = Vec::new();
    if o.compiler_is_gnu_or_clang {
        f.push("-Wno-unused-result");
    }
    if o.with_openvdb && o.windows {
        f.push("/wd4251");
    }
    f
}

/// Per-file compile flags: MSVC-Clang needs delayed template parsing off for
/// the OpenVDB IO translation unit (Blender issue #120317 workaround).
pub fn file_compile_flags(o: &MantaBuildOptions, path: &str) -> Vec<&'static str> {
    if o.with_openvdb && o.msvc_clang && path == "preprocessed/fileio/iovdb.cpp" {
        vec!["-fno-delayed-template-parsing"]
    } else {
        Vec::new()
    }
}

pub fn include_dirs(o: &MantaBuildOptions) -> Vec<&'static str> {
    let mut inc = vec![
        "preprocessed",
        "preprocessed/fileio",
        "preprocessed/python",
        "preprocessed/plugin",
        "helper/pwrapper",
        "helper/util",
    ];
    if o.with_manta_dependencies {
        inc.push("dependencies/cnpy");
    }
    inc
}

/// System include dirs: only the NumPy headers, and only when both NumPy
/// switches are on. The concrete path comes from the Python config.
pub fn system_include_dirs(o: &MantaBuildOptions) -> Vec<&'static str> {
    if o.numpy_enabled() { vec!["${PYTHON_NUMPY_INCLUDE_DIRS}"] } else { Vec::new() }
}

/// The unconditional source list (preprocessed solver + pwrapper + util).
pub const SOURCES: &[&str] = &[
    "preprocessed/commonkernels.h",
    "preprocessed/commonkernels.h.reg.cpp",
    "preprocessed/conjugategrad.cpp",
    "preprocessed/conjugategrad.h",
    "preprocessed/conjugategrad.h.reg.cpp",
    "preprocessed/edgecollapse.cpp",
    "preprocessed/edgecollapse.h",
    "preprocessed/edgecollapse.h.reg.cpp",
    "preprocessed/fastmarch.cpp",
    "preprocessed/fastmarch.h",
    "preprocessed/fastmarch.h.reg.cpp",
    "preprocessed/fileio/iogrids.cpp",
    "preprocessed/fileio/iomeshes.cpp",
    "preprocessed/fileio/ioparticles.cpp",
    "preprocessed/fileio/ioutil.cpp",
    "preprocessed/fileio/iovdb.cpp",
    "preprocessed/fileio/mantaio.cpp",
    "preprocessed/fileio/mantaio.h",
    "preprocessed/fileio/mantaio.h.reg.cpp",
    "preprocessed/fluidsolver.cpp",
    "preprocessed/fluidsolver.h",
    "preprocessed/fluidsolver.h.reg.cpp",
    "preprocessed/general.cpp",
    "preprocessed/general.h",
    "preprocessed/general.h.reg.cpp",
    "preprocessed/gitinfo.h",
    "preprocessed/grid.cpp",
    "preprocessed/grid.h",
    "preprocessed/grid.h.reg.cpp",
    "preprocessed/grid4d.cpp",
    "preprocessed/grid4d.h",
    "preprocessed/grid4d.h.reg.cpp",
    "preprocessed/kernel.cpp",
    "preprocessed/kernel.h",
    "preprocessed/kernel.h.reg.cpp",
    "preprocessed/levelset.cpp",
    "preprocessed/levelset.h",
    "preprocessed/levelset.h.reg.cpp",
    "preprocessed/mesh.cpp",
    "preprocessed/mesh.h",
    "preprocessed/mesh.h.reg.cpp",
    "preprocessed/movingobs.cpp",
    "preprocessed/movingobs.h",
    "preprocessed/movingobs.h.reg.cpp",
    "preprocessed/multigrid.cpp",
    "preprocessed/multigrid.h",
    "preprocessed/multigrid.h.reg.cpp",
    "preprocessed/noisefield.cpp",
    "preprocessed/noisefield.h",
    "preprocessed/noisefield.h.reg.cpp",
    "preprocessed/particle.cpp",
    "preprocessed/particle.h",
    "preprocessed/particle.h.reg.cpp",
    "preprocessed/plugin/advection.cpp",
    "preprocessed/plugin/apic.cpp",
    "preprocessed/plugin/extforces.cpp",
    "preprocessed/plugin/fire.cpp",
    "preprocessed/plugin/flip.cpp",
    "preprocessed/plugin/fluidguiding.cpp",
    "preprocessed/plugin/initplugins.cpp",
    "preprocessed/plugin/kepsilon.cpp",
    "preprocessed/plugin/meshplugins.cpp",
    "preprocessed/plugin/pressure.cpp",
    "preprocessed/plugin/ptsplugins.cpp",
    "preprocessed/plugin/secondaryparticles.cpp",
    "preprocessed/plugin/surfaceturbulence.cpp",
    "preprocessed/plugin/viscosity.cpp",
    "preprocessed/plugin/vortexplugins.cpp",
    "preprocessed/plugin/waveletturbulence.cpp",
    "preprocessed/plugin/waves.cpp",
    "preprocessed/python/defines.py",
    "preprocessed/python/defines.py.reg.cpp",
    "preprocessed/registration.cpp",
    "preprocessed/shapes.cpp",
    "preprocessed/shapes.h",
    "preprocessed/shapes.h.reg.cpp",
    "preprocessed/test.cpp",
    "preprocessed/timing.cpp",
    "preprocessed/timing.h",
    "preprocessed/timing.h.reg.cpp",
    "preprocessed/turbulencepart.cpp",
    "preprocessed/turbulencepart.h",
    "preprocessed/turbulencepart.h.reg.cpp",
    "preprocessed/vortexpart.cpp",
    "preprocessed/vortexpart.h",
    "preprocessed/vortexpart.h.reg.cpp",
    "preprocessed/vortexsheet.cpp",
    "preprocessed/vortexsheet.h",
    "preprocessed/vortexsheet.h.reg.cpp",
    "helper/pwrapper/manta.h",
    "helper/pwrapper/pclass.cpp",
    "helper/pwrapper/pclass.h",
    "helper/pwrapper/pconvert.cpp",
    "helper/pwrapper/pconvert.h",
    "helper/pwrapper/pvec3.cpp",
    "helper/pwrapper/pythonInclude.h",
    "helper/pwrapper/registry.cpp",
    "helper/pwrapper/registry.h",
    "helper/util/integrator.h",
    "helper/util/interpol.h",
    "helper/util/interpolHigh.h",
    "helper/util/matrixbase.h",
    "helper/util/mcubes.h",
    "helper/util/quaternion.h",
    "helper/util/randomstream.h",
    "helper/util/rcmatrix.h",
    "helper/util/simpleimage.cpp",
    "helper/util/simpleimage.h",
    "helper/util/solvana.h",
    "helper/util/vector4d.cpp",
    "helper/util/vector4d.h",
    "helper/util/vectorbase.cpp",
    "helper/util/vectorbase.h",
];

pub fn sources(o: &MantaBuildOptions) -> Vec<&'static str> {
    let mut s: Vec<&'static str> = SOURCES.to_vec();
    if o.with_manta_dependencies {
        s.extend(["dependencies/cnpy/cnpy.cpp", "dependencies/cnpy/cnpy.h"]);
    }
    if o.numpy_enabled() {
        s.extend([
            "preprocessed/plugin/numpyconvert.cpp",
            "preprocessed/plugin/tfplugins.cpp",
            "helper/pwrapper/numpyWrap.cpp",
            "helper/pwrapper/numpyWrap.h",
        ]);
    }
    s
}

/// Link libraries passed to `blender_add_lib`, all PRIVATE; the first three
/// are optional-dependency targets that resolve to nothing when disabled.
pub const LIBRARIES: &[&str] = &[
    "bf::dependencies::optional::openvdb",
    "bf::dependencies::optional::tbb",
    "bf::dependencies::optional::python",
    "bf::dependencies::zlib",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shipped_config() {
        let o = MantaBuildOptions::shipped();
        assert_eq!(definitions(&o), ["WITH_FLUID=1", "NO_CNPY=1"]);
        assert_eq!(sources(&o).len(), 113);
        assert_eq!(include_dirs(&o).len(), 6);
        assert!(system_include_dirs(&o).is_empty());
        assert_eq!(cxx_flags(&o), ["-Wno-unused-result"]);
    }
    #[test]
    fn full_config() {
        let o = MantaBuildOptions {
            with_tbb: true, with_openvdb: true, with_openvdb_blosc: true,
            with_python_numpy: true, with_manta_dependencies: true,
            with_manta_numpy: true, windows: true, msvc_clang: true,
            compiler_is_gnu_or_clang: false,
        };
        let d = definitions(&o);
        for want in ["TBB=1", "OPENVDB=1", "OPENVDB_BLOSC=1", "_USE_MATH_DEFINES", "NUMPY=1"] {
            assert!(d.contains(&want), "{want}");
        }
        assert!(!d.contains(&"NO_CNPY=1"));
        assert_eq!(removed_definitions(&o), ["NOMINMAX", "WIN32_LEAN_AND_MEAN"]);
        assert_eq!(sources(&o).len(), 113 + 2 + 4);
        assert_eq!(file_compile_flags(&o, "preprocessed/fileio/iovdb.cpp"),
                   ["-fno-delayed-template-parsing"]);
        assert!(file_compile_flags(&o, "preprocessed/grid.cpp").is_empty());
    }
}
