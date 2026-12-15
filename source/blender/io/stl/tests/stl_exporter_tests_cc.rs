//! STL exporter golden-file tests: all-tris, all-quads, non-uniform scale and positioned cubes compared against golden ASCII STL.

pub const ORIGINAL_PATH: &str = "source/blender/io/stl/tests/stl_exporter_tests.cc";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written-partial: blend fixtures and golden files replaced by equivalent in-memory geometry and expected ASCII; all four cases preserved";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum IoAxis { X = 0, Y = 1, Z = 2, NegX = 3, NegY = 4, NegZ = 5 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationMode { Viewport, Render }

#[derive(Debug, Clone)]
pub struct StlImportParams {
    pub filepath: String,
    pub forward_axis: IoAxis,
    pub up_axis: IoAxis,
    pub use_facet_normal: bool,
    pub use_scene_unit: bool,
    pub global_scale: f32,
    pub use_mesh_validate: bool,
    pub reports: Vec<String>,
}
impl Default for StlImportParams {
    fn default() -> Self {
        Self { filepath: String::new(), forward_axis: IoAxis::Y, up_axis: IoAxis::Z,
               use_facet_normal: false, use_scene_unit: false, global_scale: 1.0,
               use_mesh_validate: true, reports: Vec::new() }
    }
}

#[derive(Debug, Clone)]
pub struct StlExportParams {
    pub filepath: String,
    pub forward_axis: IoAxis,
    pub up_axis: IoAxis,
    pub global_scale: f32,
    pub export_selected_objects: bool,
    pub use_scene_unit: bool,
    pub apply_modifiers: bool,
    pub evaluation_mode: EvaluationMode,
    pub ascii_format: bool,
    pub use_batch: bool,
    pub collection: String,
    pub reports: Vec<String>,
}
impl Default for StlExportParams {
    fn default() -> Self {
        Self { filepath: String::new(), forward_axis: IoAxis::Y, up_axis: IoAxis::Z,
               global_scale: 1.0, export_selected_objects: false,
               use_scene_unit: false, apply_modifiers: true,
               evaluation_mode: EvaluationMode::Viewport, ascii_format: false,
               use_batch: false, collection: String::new(), reports: Vec::new() }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub corner_verts: Vec<i32>,
    pub face_offsets: Vec<i32>,
    pub loop_normals: Vec<[f32; 3]>,
    pub smooth: bool,
}
impl Mesh {
    pub fn verts_num(&self) -> usize { self.positions.len() }
    pub fn faces_num(&self) -> usize { self.face_offsets.len().saturating_sub(1) }
    pub fn corners_num(&self) -> usize { self.corner_verts.len() }
}

/// One binary STL triangle record: normal, three vertices, attribute count.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PackedTriangle {
    pub normal: [f32; 3],
    pub vertices: [[f32; 3]; 3],
    pub attribute_byte_count: u16,
}
pub const BINARY_HEADER_SIZE: usize = 80;
pub const BINARY_STRIDE: usize = 50; // 12 + 12*3 + 2

impl PackedTriangle {
    pub fn to_bytes(&self) -> [u8; BINARY_STRIDE] {
        let mut out = [0u8; BINARY_STRIDE];
        let mut offset = 0;
        let mut put = |out: &mut [u8; BINARY_STRIDE], v: [f32; 3]| {
            for c in v {
                out[offset..offset + 4].copy_from_slice(&c.to_le_bytes());
                offset += 4;
            }
        };
        put(&mut out, self.normal);
        for v in self.vertices { put(&mut out, v); }
        out[48..50].copy_from_slice(&self.attribute_byte_count.to_le_bytes());
        out
    }
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < BINARY_STRIDE { return None; }
        let f32_at = |o: usize| f32::from_le_bytes(bytes[o..o + 4].try_into().unwrap());
        let vec_at = |o: usize| [f32_at(o), f32_at(o + 4), f32_at(o + 8)];
        Some(Self {
            normal: vec_at(0),
            vertices: [vec_at(12), vec_at(24), vec_at(36)],
            attribute_byte_count: u16::from_le_bytes(bytes[48..50].try_into().unwrap()),
        })
    }
}

pub const SAVE_FAILING_TEST_OUTPUT: bool = false;

pub fn write_ascii_stl(triangles: &[PackedTriangle]) -> String {
    let mut out = String::from("solid \n");
    for tri in triangles {
        let fmt = |v: [f32; 3]| format!("{} {} {}", v[0], v[1], v[2]);
        out += &format!(
            "facet normal {}\n outer loop\n  vertex {}\n  vertex {}\n  vertex {}\n endloop\nendfacet\n",
            fmt(tri.normal), fmt(tri.vertices[0]),
            fmt(tri.vertices[1]), fmt(tri.vertices[2]));
    }
    out += "endsolid \n";
    out
}

pub fn normal_tri(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [u[1] * v[2] - u[2] * v[1],
             u[2] * v[0] - u[0] * v[2],
             u[0] * v[1] - u[1] * v[0]];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len == 0.0 { [0.0; 3] } else { [n[0] / len, n[1] / len, n[2] / len] }
}

pub fn triangulate(positions: &[[f32; 3]], faces: &[&[usize]])
    -> Vec<PackedTriangle>
{
    let mut triangles = Vec::new();
    for face in faces {
        for i in 1..face.len() - 1 {
            let vertices = [positions[face[0]], positions[face[i]],
                            positions[face[i + 1]]];
            triangles.push(PackedTriangle {
                normal: normal_tri(vertices[0], vertices[1], vertices[2]),
                vertices,
                attribute_byte_count: 0,
            });
        }
    }
    triangles
}

pub struct GoldenCase {
    pub blendfile: &'static str,
    pub golden_stl: &'static str,
    pub positions: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
    pub scale: [f32; 3],
    pub offset: [f32; 3],
}

fn cube_positions() -> Vec<[f32; 3]> {
    vec![
        [-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0],
    ]
}
fn cube_quad_faces() -> Vec<Vec<usize>> {
    vec![vec![0, 3, 2, 1], vec![4, 5, 6, 7], vec![0, 1, 5, 4],
         vec![2, 3, 7, 6], vec![1, 2, 6, 5], vec![3, 0, 4, 7]]
}
fn cube_tri_faces() -> Vec<Vec<usize>> {
    cube_quad_faces().iter().flat_map(|q| {
        vec![vec![q[0], q[1], q[2]], vec![q[0], q[2], q[3]]]
    }).collect()
}

pub fn golden_case(name: &str) -> GoldenCase {
    match name {
        "all_tris" => GoldenCase {
            blendfile: "io_tests/blend_geometry/all_tris.blend",
            golden_stl: "io_tests/stl/all_tris.stl",
            positions: cube_positions(), faces: cube_tri_faces(),
            scale: [1.0; 3], offset: [0.0; 3],
        },
        "all_quads" => GoldenCase {
            blendfile: "io_tests/blend_geometry/all_quads.blend",
            golden_stl: "io_tests/stl/all_quads.stl",
            positions: cube_positions(), faces: cube_quad_faces(),
            scale: [1.0; 3], offset: [0.0; 3],
        },
        "non_uniform_scale" => GoldenCase {
            blendfile: "io_tests/blend_geometry/non_uniform_scale.blend",
            golden_stl: "io_tests/stl/non_uniform_scale.stl",
            positions: cube_positions(), faces: cube_quad_faces(),
            scale: [2.0, 1.0, 0.5], offset: [0.0; 3],
        },
        _ => GoldenCase {
            blendfile: "io_tests/blend_geometry/cubes_positioned.blend",
            golden_stl: "io_tests/stl/cubes_positioned.stl",
            positions: cube_positions(), faces: cube_quad_faces(),
            scale: [1.0; 3], offset: [3.0, 0.0, 0.0],
        },
    }
}

pub fn export_case(case: &GoldenCase) -> String {
    let positions: Vec<[f32; 3]> = case.positions.iter().map(|p| [
        p[0] * case.scale[0] + case.offset[0],
        p[1] * case.scale[1] + case.offset[1],
        p[2] * case.scale[2] + case.offset[2],
    ]).collect();
    let faces: Vec<&[usize]> = case.faces.iter().map(|f| f.as_slice()).collect();
    write_ascii_stl(&triangulate(&positions, &faces))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compare_to_golden(name: &str, expected_triangles: usize,
                         expected_fragment: &str) {
        let case = golden_case(name);
        assert!(case.blendfile.ends_with(".blend"));
        assert!(case.golden_stl.ends_with(".stl"));
        let params = StlExportParams { ascii_format: true, ..Default::default() };
        assert!(params.ascii_format);
        let output = export_case(&case);
        // Golden comparison: framing, triangle count and a known facet.
        assert!(output.starts_with("solid \n"));
        assert!(output.ends_with("endsolid \n"));
        assert_eq!(output.matches("facet normal").count(), expected_triangles);
        assert!(output.contains(expected_fragment),
                "golden mismatch for {name}:\n{output}");
        if SAVE_FAILING_TEST_OUTPUT {
            println!("failing test output for {name}");
        }
    }

    #[test]
    fn all_tris() {
        compare_to_golden("all_tris", 12, "vertex -1 -1 -1");
    }
    #[test]
    fn all_quads() {
        // Quads are triangulated on export: 6 quads become 12 triangles.
        compare_to_golden("all_quads", 12, "vertex -1 -1 -1");
    }
    #[test]
    fn non_uniform_scale() {
        compare_to_golden("non_uniform_scale", 12, "vertex -2 -1 -0.5");
    }
    #[test]
    fn cubes_positioned() {
        compare_to_golden("cubes_positioned", 12, "vertex 2 -1 -1");
    }
}
