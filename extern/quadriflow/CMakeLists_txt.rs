//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written";

// Blender CMake glue: GPL-2.0-or-later (file header); library itself see header note.
pub const LIB_NAME:&str="extern_quadriflow"; pub const LEMON_VERSION:&str="1.3.1"; pub const LEMON_3RD_PATH:&str="3rd/lemon-1.3.1";
pub const INCLUDE_DIRS:&[&str]=&["src","3rd/pcg32","3rd/pss"];
pub const LEMON_SOURCES:&[&str]=&["arg_parser.cc","base.cc","color.cc","lp_base.cc","lp_skeleton.cc","random.cc","bits/windows.cc"];
pub const SOURCES:&[&str]=&["patches/boykov_kolmogorov_max_flow.hpp","src/adjacent-matrix.cpp","src/adjacent-matrix.hpp","src/compare-key.hpp","src/config.hpp","src/dedge.cpp","src/dedge.hpp","src/disajoint-tree.hpp","src/dset.hpp","src/field-math.hpp","src/flow.hpp","src/hierarchy.cpp","src/hierarchy.hpp","src/loader.cpp","src/loader.hpp","src/localsat.cpp","src/localsat.hpp","src/merge-vertex.cpp","src/merge-vertex.hpp","src/optimizer.cpp","src/optimizer.hpp","src/parametrizer.cpp","src/parametrizer-flip.cpp","src/parametrizer-int.cpp","src/parametrizer-mesh.cpp","src/parametrizer-scale.cpp","src/parametrizer-sing.cpp","src/parametrizer.hpp","src/post-solver.hpp","src/serialize.hpp","src/subdivide.cpp","src/subdivide.hpp"];
pub const LINK_LIBS:&[&str]=&["bf::dependencies::eigen"];
pub fn cxx_flags(gnu_or_clang:bool)->Vec<&'static str>{if gnu_or_clang{vec!["-Wno-unused-result","remove:-Wmissing-declarations"]}else{vec![]}}
pub fn definitions(windows:bool)->Vec<&'static str>{if windows{vec!["_USE_MATH_DEFINES"]}else{vec![]}}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){assert_eq!(SOURCES.len(),31);assert_eq!(LEMON_SOURCES.len(),7);assert!(definitions(true).contains(&"_USE_MATH_DEFINES"));}}
