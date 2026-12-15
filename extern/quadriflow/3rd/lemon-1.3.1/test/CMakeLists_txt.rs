//! LEMON test CMakeLists: test registry and conditional lp/mip targets.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/CMakeLists.txt` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written";
/// Test executables registered unconditionally (SET(TESTS ...)).
pub const TESTS:&[&str]=&[
 "adaptors_test","arc_look_up_test","bellman_ford_test","bfs_test",
 "bpgraph_test","circulation_test","connectivity_test","counter_test",
 "dfs_test","digraph_test","dijkstra_test","dim_test","edge_set_test",
 "error_test","euler_test","fractional_matching_test","gomory_hu_test",
 "graph_copy_test","graph_test","graph_utils_test","hao_orlin_test",
 "heap_test","kruskal_test","lgf_reader_writer_test","lgf_test",
 "maps_test","matching_test","max_cardinality_search_test",
 "max_clique_test","max_flow_test","min_cost_arborescence_test",
 "min_cost_flow_test","min_mean_cycle_test","nagamochi_ibaraki_test",
 "path_test","planarity_test","radix_sort_test","random_test",
 "suurballe_test","time_measure_test","tsp_test","unionfind_test"];
#[derive(Clone,Debug,Default)]
pub struct Config{
    pub build_type:String,          // "Maintainer" => built by default
    pub test_with_valgrind:bool,    // TEST_WITH_VALGRIND cache var
    pub valgrind_flags:String,
    pub have_lp:bool, pub have_mip:bool,
    pub have_glpk:bool, pub have_cplex:bool, pub have_clp:bool,
    pub have_soplex:bool, pub have_cbc:bool,
    pub win32:bool,
    pub glpk_bin_dir:String, pub ilog_cplex_dll:String,
    pub glpk_libraries:String, pub ilog_libraries:String,
    pub coin_clp_libraries:String, pub soplex_libraries:String,
    pub coin_cbc_libraries:String,
}
impl Config{
    pub fn maintainer(&self)->bool{self.build_type=="Maintainer"}
    /// ADD_EXECUTABLE line: EXCLUDE_FROM_ALL unless Maintainer.
    pub fn add_executable(&self,name:&str)->String{
        if self.maintainer(){format!("ADD_EXECUTABLE({} {}.cc)",name,name)}
        else{format!("ADD_EXECUTABLE({} EXCLUDE_FROM_ALL {}.cc)",name,name)}}
    /// ADD_TEST line, through valgrind when requested.
    pub fn add_test(&self,name:&str)->String{
        if self.test_with_valgrind{
            format!("ADD_TEST({} valgrind --error-exitcode=1 {} {})",
                name,self.valgrind_flags,name)}
        else{format!("ADD_TEST({} {})",name,name)}}
    pub fn lp_test_libs(&self)->Vec<String>{
        let mut v=vec!["lemon".to_string()];
        if self.have_glpk{v.push(self.glpk_libraries.clone());}
        if self.have_cplex{v.push(self.ilog_libraries.clone());}
        if self.have_clp{v.push(self.coin_clp_libraries.clone());}
        if self.have_soplex{v.push(self.soplex_libraries.clone());}
        v}
    pub fn mip_test_libs(&self)->Vec<String>{
        let mut v=vec!["lemon".to_string()];
        if self.have_glpk{v.push(self.glpk_libraries.clone());}
        if self.have_cplex{v.push(self.ilog_libraries.clone());}
        if self.have_cbc{v.push(self.coin_cbc_libraries.clone());}
        v}
    /// Windows DLL copy commands for lp_test/mip_test.
    pub fn dll_copies(&self,target:&str)->Vec<String>{
        let mut v=Vec::new();
        if !self.win32{return v;}
        if self.have_glpk{
            for dll in ["glpk.dll","libltdl3.dll","zlib1.dll"]{
                v.push(format!(
                    "ADD_CUSTOM_COMMAND(TARGET {} POST_BUILD COMMAND ${{CMAKE_COMMAND}} -E copy {}/{} ${{TARGET_PATH}})",
                    target,self.glpk_bin_dir,dll));}}
        if self.have_cplex{
            v.push(format!(
                "ADD_CUSTOM_COMMAND(TARGET {} POST_BUILD COMMAND ${{CMAKE_COMMAND}} -E copy {} ${{TARGET_PATH}})",
                target,self.ilog_cplex_dll));}
        v}
    /// The whole file as generated CMake commands, in order.
    pub fn generate(&self)->Vec<String>{
        let mut out=vec![
            "INCLUDE_DIRECTORIES(${PROJECT_SOURCE_DIR} ${PROJECT_BINARY_DIR})".into(),
            "LINK_DIRECTORIES(${PROJECT_BINARY_DIR}/lemon)".into(),
            format!("SET(TEST_WITH_VALGRIND \"{}\" CACHE STRING \"Run the test with valgrind (YES/NO).\")",
                if self.test_with_valgrind{"YES"}else{"NO"}),
            format!("SET(VALGRIND_FLAGS \"{}\" CACHE STRING \"Valgrind flags used by the tests.\")",
                self.valgrind_flags)];
        if self.have_lp{
            out.push(self.add_executable("lp_test"));
            out.push(format!("TARGET_LINK_LIBRARIES(lp_test {})",
                self.lp_test_libs().join(" ")));
            out.push("ADD_TEST(lp_test lp_test)".into());
            out.push("ADD_DEPENDENCIES(check lp_test)".into());
            out.extend(self.dll_copies("lp_test"));}
        if self.have_mip{
            out.push(self.add_executable("mip_test"));
            out.push(format!("TARGET_LINK_LIBRARIES(mip_test {})",
                self.mip_test_libs().join(" ")));
            out.push("ADD_TEST(mip_test mip_test)".into());
            out.push("ADD_DEPENDENCIES(check mip_test)".into());
            out.extend(self.dll_copies("mip_test"));}
        for name in TESTS{
            out.push(self.add_executable(name));
            out.push(format!("TARGET_LINK_LIBRARIES({} lemon)",name));
            out.push(self.add_test(name));
            out.push(format!("ADD_DEPENDENCIES(check {})",name));}
        out}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn cmake(){assert_eq!(TESTS.len(),43);
  let c=Config::default();let lines=c.generate();
  assert!(lines.iter().any(|l|l.contains("EXCLUDE_FROM_ALL bfs_test.cc")));
  assert!(!lines.iter().any(|l|l.contains("lp_test")));
  let c2=Config{build_type:"Maintainer".into(),have_lp:true,have_glpk:true,
      glpk_libraries:"glpk".into(),test_with_valgrind:true,..Default::default()};
  let lines=c2.generate();
  assert!(lines.iter().any(|l|l=="ADD_EXECUTABLE(lp_test lp_test.cc)"));
  assert!(lines.iter().any(|l|l.contains("valgrind --error-exitcode=1")));
  assert_eq!(c2.lp_test_libs(),vec!["lemon".to_string(),"glpk".to_string()]);}}
