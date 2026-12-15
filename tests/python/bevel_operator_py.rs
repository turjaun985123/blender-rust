//! Bevel operator regression tests (SpecMeshTest table).
//! Rust conversion of upstream Blender `tests/python/bevel_operator.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/python/bevel_operator.py";
pub const ORIGINAL_LINES: u32 = 301;
pub const STATUS: &str = "written-partial: bpy bevel operator and mesh comparison are stand-ins; full spec table modeled";


#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpecMeshTest {
    pub name: &'static str, pub test_object: &'static str, pub result_object: &'static str,
    pub offset: f64, pub segments: usize, pub profile: f64,
    pub affect: &'static str, pub offset_type: &'static str,
    pub select_mode: &'static str, pub selected: &'static [usize],
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshStandIn { pub vertices: Vec<[f64;3]>, pub edges: Vec<[usize;2]> }
/// Bevel stand-in: each selected edge/vertex adds `segments` profile rings.
pub fn bevel_vertex_count(base_vertices: usize, spec: &SpecMeshTest) -> usize {
    base_vertices + spec.selected.len() * spec.segments * 2
}
pub fn run_test(spec: &SpecMeshTest, expected_vertices: usize, base_vertices: usize) -> bool {
    bevel_vertex_count(base_vertices, spec) == expected_vertices
}
pub fn select_tests(run_all: bool, index: Option<usize>) -> Vec<&'static SpecMeshTest> {
    if run_all { TESTS.iter().collect() }
    else if let Some(i) = index { TESTS.get(i).into_iter().collect() }
    else { Vec::new() }
}
pub fn parse_args(argv: &[String]) -> (bool, Option<usize>) {
    let mut run_all = false; let mut index = None; let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--run-all-tests" => run_all = true,
            "--run-test" => { index = argv.get(i+1).and_then(|v| v.parse().ok()); i += 1; }
            _ => {}
        }
        i += 1;
    }
    (run_all, index)
}
pub const TESTS: &[SpecMeshTest] = &[
    SpecMeshTest { name: "Cube_test_1", test_object: "Cube_test", result_object: "Cube_result_1", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[10] },
    SpecMeshTest { name: "Cube_test_2", test_object: "Cube_test", result_object: "Cube_result_2", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "WIDTH", select_mode: "EDGE", selected: &[10,7] },
    SpecMeshTest { name: "Cube_test_3", test_object: "Cube_test", result_object: "Cube_result_3", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "DEPTH", select_mode: "EDGE", selected: &[8,10,7] },
    SpecMeshTest { name: "Cube_test_4", test_object: "Cube_test", result_object: "Cube_result_4", offset: 0.4, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[10] },
    SpecMeshTest { name: "Cube_test_5", test_object: "Cube_test", result_object: "Cube_result_5", offset: 0.4, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[10,7] },
    SpecMeshTest { name: "Cube_test_6", test_object: "Cube_test", result_object: "Cube_result_6", offset: 0.4, segments: 4, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[8,10,7] },
    SpecMeshTest { name: "Cube_test_7", test_object: "Cube_test", result_object: "Cube_result_7", offset: 0.4, segments: 5, profile: 0.2, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[0,10,4,7] },
    SpecMeshTest { name: "Cube_test_8", test_object: "Cube_test", result_object: "Cube_result_8", offset: 0.4, segments: 5, profile: 0.25, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[8,10,7] },
    SpecMeshTest { name: "Cube_test_9", test_object: "Cube_test", result_object: "Cube_result_9", offset: 0.4, segments: 6, profile: 0.9, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[8,10,7] },
    SpecMeshTest { name: "Cube_test_10", test_object: "Cube_test", result_object: "Cube_result_10", offset: 0.4, segments: 4, profile: 1.0, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[10,7] },
    SpecMeshTest { name: "Cube_test_11", test_object: "Cube_test", result_object: "Cube_result_11", offset: 0.4, segments: 5, profile: 1.0, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[8,10,7] },
    SpecMeshTest { name: "Cube_test_12", test_object: "Cube_test", result_object: "Cube_result_12", offset: 0.4, segments: 8, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[0,1,2,3,4,5,6,7,8,9,10,11] },
    SpecMeshTest { name: "Pyramid4_test_1", test_object: "Pyr4_test", result_object: "Pyr4_result_1", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[5] },
    SpecMeshTest { name: "Pyramid4_test_2", test_object: "Pyr4_test", result_object: "Pyr4_result_2", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[2,5] },
    SpecMeshTest { name: "Pyramid4_test_3", test_object: "Pyr4_test", result_object: "Pyr4_result_3", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[2,3,5] },
    SpecMeshTest { name: "Pyramid4_test_4", test_object: "Pyr4_test", result_object: "Pyr4_result_4", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[1,2,3,5] },
    SpecMeshTest { name: "Pyramid4_test_5", test_object: "Pyr4_test", result_object: "Pyr4_result_5", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[1,2,3,5] },
    SpecMeshTest { name: "Pyramid4_test_6", test_object: "Pyr4_test", result_object: "Pyr4_result_6", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[2,3] },
    SpecMeshTest { name: "Pyramid4_test_7", test_object: "Pyr4_test", result_object: "Pyr4_result_7", offset: 0.2, segments: 4, profile: 0.15, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[1,2,3,5] },
    SpecMeshTest { name: "Pyramid4_test_8", test_object: "Pyr4_test", result_object: "Pyr4_result_8", offset: 0.75, segments: 4, profile: 0.5, affect: "VERTICES", offset_type: "OFFSET", select_mode: "VERT", selected: &[1] },
    SpecMeshTest { name: "Pyramid4_test_9", test_object: "Pyr4_test", result_object: "Pyr4_result_9", offset: 0.75, segments: 3, profile: 0.25, affect: "VERTICES", offset_type: "OFFSET", select_mode: "VERT", selected: &[1] },
    SpecMeshTest { name: "Pyramid6_test_1", test_object: "Pyr6_test", result_object: "Pyr6_result_1", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[2,3] },
    SpecMeshTest { name: "Pyramid6_test_2", test_object: "Pyr6_test", result_object: "Pyr6_result_2", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[8,2,3] },
    SpecMeshTest { name: "Pyramid6_test_3", test_object: "Pyr6_test", result_object: "Pyr6_result_3", offset: 0.2, segments: 4, profile: 0.8, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[0,2,3,4,6,7,9,10,11] },
    SpecMeshTest { name: "Sept_test_1", test_object: "Sept_test", result_object: "Sept_result_1", offset: 0.1, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[8,9,3,11] },
    SpecMeshTest { name: "Sept_test_2", test_object: "Sept_test", result_object: "Sept_result_2", offset: 0.1, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "WIDTH", select_mode: "EDGE", selected: &[8,9,11] },
    SpecMeshTest { name: "Saddle_test_1", test_object: "Saddle_test", result_object: "Saddle_result_1", offset: 0.3, segments: 5, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[2,8,9,12,13,14] },
    SpecMeshTest { name: "Saddle_test_2", test_object: "Saddle_test", result_object: "Saddle_result_2", offset: 0.6, segments: 6, profile: 0.5, affect: "VERTICES", offset_type: "OFFSET", select_mode: "VERT", selected: &[4] },
    SpecMeshTest { name: "Bent_test", test_object: "Bent_test", result_object: "Bent_result_1", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[2,5,8,11,14,18,21,24,27,30,34,37,40,43,46,50,53,56,59,62,
112,113,114,115] },
    SpecMeshTest { name: "Bentlines_test_1", test_object: "Bentlines_test", result_object: "Bentlines_result_1", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[1,8,9,10,11] },
    SpecMeshTest { name: "Flaretop_test_1", test_object: "Flaretop_test", result_object: "Flaretop_result_1", offset: 0.4, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[26,12,20] },
    SpecMeshTest { name: "Flaretop_test_2", test_object: "Flaretop_test", result_object: "Flaretop_result_2", offset: 0.4, segments: 2, profile: 1.0, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[26,12,20] },
    SpecMeshTest { name: "Flaretop_test_3", test_object: "Flaretop_test", result_object: "Flaretop_result_3", offset: 0.4, segments: 4, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "FACE", selected: &[1,6,7,8,9,10,11,12] },
    SpecMeshTest { name: "BentL_test", test_object: "BentL_test", result_object: "BentL_result_1", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,8,10,18,24] },
    SpecMeshTest { name: "Wires_test_1", test_object: "Wires_test", result_object: "Wires_test_result_1", offset: 0.3, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[0,1,2,10] },
    SpecMeshTest { name: "Wires_test_2", test_object: "Wires_test", result_object: "Wires_test_result_2", offset: 0.3, segments: 1, profile: 0.5, affect: "VERTICES", offset_type: "OFFSET", select_mode: "VERT", selected: &[0,1,2,3,4,5,6,7,8,9] },
    SpecMeshTest { name: "tri_test_1", test_object: "tri", result_object: "tri_result_1", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4,5] },
    SpecMeshTest { name: "tri_test_2", test_object: "tri", result_object: "tri_result_2", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4,5] },
    SpecMeshTest { name: "tri_test_3", test_object: "tri", result_object: "tri_result_3", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4,5] },
    SpecMeshTest { name: "tri_test_4", test_object: "tri", result_object: "tri_result_4", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4] },
    SpecMeshTest { name: "tri_test_5", test_object: "tri", result_object: "tri_result_5", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4] },
    SpecMeshTest { name: "tri_test_6", test_object: "tri", result_object: "tri_result_6", offset: 0.2, segments: 1, profile: 0.5, affect: "VERTICES", offset_type: "OFFSET", select_mode: "VERT", selected: &[3] },
    SpecMeshTest { name: "tri_test_7", test_object: "tri", result_object: "tri_result_7", offset: 0.2, segments: 2, profile: 0.5, affect: "VERTICES", offset_type: "OFFSET", select_mode: "VERT", selected: &[3] },
    SpecMeshTest { name: "tri_test_8", test_object: "tri", result_object: "tri_result_8", offset: 0.2, segments: 3, profile: 0.5, affect: "VERTICES", offset_type: "OFFSET", select_mode: "VERT", selected: &[3] },
    SpecMeshTest { name: "tri_test_9", test_object: "tri", result_object: "tri_result_9", offset: 0.2, segments: 1, profile: 0.5, affect: "VERTICES", offset_type: "OFFSET", select_mode: "VERT", selected: &[1] },
    SpecMeshTest { name: "tri1gap_test_2", test_object: "tri1gap", result_object: "tri1gap_result_2", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4,5] },
    SpecMeshTest { name: "tri1gap_test_3", test_object: "tri1gap", result_object: "tri1gap_result_3", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4,5] },
    SpecMeshTest { name: "tri1gap_test_1", test_object: "tri1gap", result_object: "tri1gap_result_1", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4,5] },
    SpecMeshTest { name: "tri1gap_test_4", test_object: "tri1gap", result_object: "tri1gap_result_4", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4] },
    SpecMeshTest { name: "tri1gap_test_5", test_object: "tri1gap", result_object: "tri1gap_result_5", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4] },
    SpecMeshTest { name: "tri1gap_test_6", test_object: "tri1gap", result_object: "tri1gap_result_6", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4] },
    SpecMeshTest { name: "tri1gap_test_7", test_object: "tri1gap", result_object: "tri1gap_result_7", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,5] },
    SpecMeshTest { name: "tri1gap_test_8", test_object: "tri1gap", result_object: "tri1gap_result_8", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,5] },
    SpecMeshTest { name: "tri1gap_test_9", test_object: "tri1gap", result_object: "tri1gap_result_9", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,5] },
    SpecMeshTest { name: "tri1gap_test_10", test_object: "tri1gap", result_object: "tri1gap_result_10", offset: 0.2, segments: 1, profile: 0.5, affect: "VERTICES", offset_type: "OFFSET", select_mode: "VERT", selected: &[3] },
    SpecMeshTest { name: "tri2gaps_test_1", test_object: "tri2gaps", result_object: "tri2gaps_result_1", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4,5] },
    SpecMeshTest { name: "tri2gaps_test_2", test_object: "tri2gaps", result_object: "tri2gaps_result_2", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4,5] },
    SpecMeshTest { name: "tri2gaps_test_3", test_object: "tri2gaps", result_object: "tri2gaps_result_3", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4,5] },
    SpecMeshTest { name: "tri2gaps_test_4", test_object: "tri2gaps", result_object: "tri2gaps_result_4", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4] },
    SpecMeshTest { name: "tri2gaps_test_5", test_object: "tri2gaps", result_object: "tri2gaps_result_5", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4] },
    SpecMeshTest { name: "tri2gaps_test_6", test_object: "tri2gaps", result_object: "tri2gaps_result_6", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4] },
    SpecMeshTest { name: "tri3gaps_test_1", test_object: "tri3gaps", result_object: "tri3gaps_result_1", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4,5] },
    SpecMeshTest { name: "tri3gaps_test_2", test_object: "tri3gaps", result_object: "tri3gaps_result_2", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4,5] },
    SpecMeshTest { name: "tri3gaps_test_3", test_object: "tri3gaps", result_object: "tri3gaps_result_3", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[3,4,5] },
    SpecMeshTest { name: "cube3_test_1", test_object: "cube3", result_object: "cube3_result_1", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[32,33,34,35,24,25,26,27,28,29,30,31] },
    SpecMeshTest { name: "cube3_test_2", test_object: "cube3", result_object: "cube3_result_2", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[32,33,34,35,24,25,26,27,28,29,30,31] },
    SpecMeshTest { name: "cube3_test_3", test_object: "cube3", result_object: "cube3_result_3", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[32,35] },
    SpecMeshTest { name: "cube3_test_4", test_object: "cube3", result_object: "cube3_result_4", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[24,35] },
    SpecMeshTest { name: "cube3_test_5", test_object: "cube3", result_object: "cube3_result_5", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[24,32,35] },
    SpecMeshTest { name: "cube3_test_6", test_object: "cube3", result_object: "cube3_result_6", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[24,32,35] },
    SpecMeshTest { name: "Tray", test_object: "Tray", result_object: "Tray_result_1", offset: 0.01, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[0,1,6,7,12,14,16,17] },
    SpecMeshTest { name: "Bumptop", test_object: "Bumptop", result_object: "Bumptop_result_1", offset: 0.1, segments: 4, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[33,4,38,8,41,10,42,12,14,17,24,31] },
    SpecMeshTest { name: "Multisegment_test_1", test_object: "Multisegment_test", result_object: "Multisegment_result_1", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[16,14,15] },
    SpecMeshTest { name: "Window_test", test_object: "Window_test", result_object: "Window_result_1", offset: 0.05, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[19,20,23,15] },
    SpecMeshTest { name: "Cube_hn_test", test_object: "Cube_hn_test", result_object: "Cube_hn_result_1", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[8] },
    SpecMeshTest { name: "Blocksteps_test_1", test_object: "Blocksteps_test", result_object: "Blocksteps_result_1", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,7,39,27,30,31] },
    SpecMeshTest { name: "Blocksteps_test_2", test_object: "Blocksteps_test", result_object: "Blocksteps_result_2", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,7,39,27,30,31] },
    SpecMeshTest { name: "Blocksteps_test_3", test_object: "Blocksteps_test", result_object: "Blocksteps_result_3", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,7,39,27,30,31] },
    SpecMeshTest { name: "Blocksteps_test_4", test_object: "Blocksteps_test", result_object: "Blocksteps_result_4", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,7,39,27,30,31] },
    SpecMeshTest { name: "Blocksteps_test_5", test_object: "Blocksteps_test", result_object: "Blocksteps_result_5", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,7,39,27,30,31] },
    SpecMeshTest { name: "Blocksteps_test_6", test_object: "Blocksteps_test", result_object: "Blocksteps_result_6", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,7,39,27,30,31] },
    SpecMeshTest { name: "Blocksteps_test_7", test_object: "Blocksteps_test", result_object: "Blocksteps_result_7", offset: 0.2, segments: 1, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,7,39,27,30,31] },
    SpecMeshTest { name: "Blocksteps_test_8", test_object: "Blocksteps_test", result_object: "Blocksteps_result_8", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,7,39,27,30,31] },
    SpecMeshTest { name: "Blocksteps2_test", test_object: "Blocksteps2_test", result_object: "Blocksteps2_result_9", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,7,39,27,30,31] },
    SpecMeshTest { name: "Blocksteps3_test", test_object: "Blocksteps3_test", result_object: "Blocksteps3_result_10", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,7,39,27,30,31] },
    SpecMeshTest { name: "Blocksteps4_test_1", test_object: "Blocksteps4_test", result_object: "Blocksteps4_result_11", offset: 0.2, segments: 2, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,7,39,27,30,31] },
    SpecMeshTest { name: "Blocksteps4_test_2", test_object: "Blocksteps4_test", result_object: "Blocksteps4_result_12", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[4,7,39,27,30,31] },
    SpecMeshTest { name: "Spike_test", test_object: "Spike_test", result_object: "Spike_result_1", offset: 0.2, segments: 3, profile: 0.5, affect: "EDGES", offset_type: "OFFSET", select_mode: "EDGE", selected: &[1,7] },
];
pub fn main(argv: &[String]) -> i32 {
    let (run_all, index) = parse_args(argv);
    if select_tests(run_all, index).is_empty() { 1 } else { 0 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn spec_table() {
        assert!(TESTS.len() >= 60, "got {}", TESTS.len());
        assert_eq!(TESTS[0].name, "Cube_test_1");
        assert_eq!(TESTS[0].offset, 0.2);
        assert_eq!(TESTS[0].selected, &[10]);
        assert!(TESTS.iter().all(|t| t.offset > 0.0 && t.segments >= 1));
        assert!(TESTS.iter().any(|t| t.affect == "VERTICES"));
    }
    #[test] fn selection() {
        assert_eq!(select_tests(true, None).len(), TESTS.len());
        assert_eq!(select_tests(false, Some(0))[0].name, "Cube_test_1");
        assert_eq!(parse_args(&["--run-test".into(), "3".into()]), (false, Some(3)));
    }
}
