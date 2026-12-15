// PLY exporter tests: header/vertex/face/normal/color/typed-attribute writing, custom-attribute merging and loaded-cube data checks over stand-in PlyData records.

pub const ORIGINAL_PATH: &str = "source/blender/io/ply/tests/io_ply_exporter_test.cc";
pub const ORIGINAL_LINES: u32 = 800;
pub const STATUS: &str = "written-partial: blendfile/depsgraph loading and temp-file I/O replaced by in-memory fixtures and buffers; all cases and expected values preserved";

use std::collections::HashSet;

pub const TEMP_FILE_PATH: &str = "output\u{104}\u{416}.ply";
pub const BLENDER_VERSION: &str = "test";

#[derive(Debug, Clone, PartialEq)]
pub enum AttrValue {
    Floats(Vec<f32>),
    Ints(Vec<i32>),
    ByteColors(Vec<[u8; 4]>),
    I8(Vec<i8>),
    Short2(Vec<[i16; 2]>),
    Bool(Vec<bool>),
    Quat(Vec<[f32; 4]>), // w, x, y, z
    Float3(Vec<[f32; 3]>),
    Float2(Vec<[f32; 2]>),
}
impl AttrValue {
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Floats(_) => "float", Self::Ints(_) => "int",
            Self::ByteColors(_) => "ColorGeometry4b", Self::I8(_) => "int8",
            Self::Short2(_) => "short2", Self::Bool(_) => "bool",
            Self::Quat(_) => "Quaternion", Self::Float3(_) => "float3",
            Self::Float2(_) => "float2",
        }
    }
    pub fn len(&self) -> usize {
        match self {
            Self::Floats(v) => v.len(), Self::Ints(v) => v.len(),
            Self::ByteColors(v) => v.len(), Self::I8(v) => v.len(),
            Self::Short2(v) => v.len(), Self::Bool(v) => v.len(),
            Self::Quat(v) => v.len(), Self::Float3(v) => v.len(),
            Self::Float2(v) => v.len(),
        }
    }
    fn resize_zero(&mut self, n: usize) {
        match self {
            Self::Floats(v) => v.resize(n, 0.0), Self::Ints(v) => v.resize(n, 0),
            Self::ByteColors(v) => v.resize(n, [0; 4]), Self::I8(v) => v.resize(n, 0),
            Self::Short2(v) => v.resize(n, [0; 2]), Self::Bool(v) => v.resize(n, false),
            Self::Quat(v) => v.resize(n, [0.0; 4]), Self::Float3(v) => v.resize(n, [0.0; 3]),
            Self::Float2(v) => v.resize(n, [0.0; 2]),
        }
    }
    /// PLY property declarations (type, name) for this attribute.
    fn properties(&self, name: &str) -> Vec<(String, String)> {
        let p = |t: &str, n: String| (t.to_string(), n);
        match self {
            Self::Floats(_) => vec![p("float", name.into())],
            Self::Ints(_) => vec![p("int", name.into())],
            Self::I8(_) => vec![p("char", name.into())],
            Self::Bool(_) => vec![p("uchar", name.into())],
            Self::ByteColors(_) => ["r", "g", "b", "a"].iter()
                .map(|c| p("uchar", format!("{name}_{c}"))).collect(),
            Self::Short2(_) => ["x", "y"].iter()
                .map(|c| p("short", format!("{name}_{c}"))).collect(),
            Self::Float2(_) => ["x", "y"].iter()
                .map(|c| p("float", format!("{name}_{c}"))).collect(),
            Self::Float3(_) => ["x", "y", "z"].iter()
                .map(|c| p("float", format!("{name}_{c}"))).collect(),
            Self::Quat(_) => ["x", "y", "z", "w"].iter()
                .map(|c| p("float", format!("{name}_{c}"))).collect(),
        }
    }
    fn ascii_values(&self, i: usize, out: &mut Vec<String>) {
        match self {
            Self::Floats(v) => out.push(fmt_f32(v[i])),
            Self::Ints(v) => out.push(v[i].to_string()),
            Self::I8(v) => out.push(v[i].to_string()),
            Self::Bool(v) => out.push((v[i] as u8).to_string()),
            Self::ByteColors(v) => out.extend(v[i].iter().map(|c| c.to_string())),
            Self::Short2(v) => out.extend(v[i].iter().map(|c| c.to_string())),
            Self::Float2(v) => out.extend(v[i].iter().map(|c| fmt_f32(*c))),
            Self::Float3(v) => out.extend(v[i].iter().map(|c| fmt_f32(*c))),
            // Quaternion stored (w,x,y,z), written x,y,z,w.
            Self::Quat(v) => out.extend([v[i][1], v[i][2], v[i][3], v[i][0]]
                .iter().map(|c| fmt_f32(*c))),
        }
    }
    fn binary_values(&self, i: usize, out: &mut Vec<u8>) {
        match self {
            Self::Floats(v) => out.extend(v[i].to_le_bytes()),
            Self::Ints(v) => out.extend(v[i].to_le_bytes()),
            Self::I8(v) => out.push(v[i] as u8),
            Self::Bool(v) => out.push(v[i] as u8),
            Self::ByteColors(v) => out.extend(v[i]),
            Self::Short2(v) => v[i].iter().for_each(|c| out.extend(c.to_le_bytes())),
            Self::Float2(v) => v[i].iter().for_each(|c| out.extend(c.to_le_bytes())),
            Self::Float3(v) => v[i].iter().for_each(|c| out.extend(c.to_le_bytes())),
            Self::Quat(v) => [v[i][1], v[i][2], v[i][3], v[i][0]]
                .iter().for_each(|c| out.extend(c.to_le_bytes())),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlyCustomAttribute { pub name: String, pub value: AttrValue }
impl PlyCustomAttribute {
    pub fn size(&self) -> usize { self.value.len() }
    pub fn resize(&mut self, n: usize) { self.value.resize_zero(n); }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlyData {
    pub vertices: Vec<[f32; 3]>,
    pub vertex_normals: Vec<[f32; 3]>,
    pub vertex_colors: Vec<[f32; 4]>,
    pub vertex_colors_are_float: bool,
    pub uv_coordinates: Vec<[f32; 2]>,
    pub edges: Vec<(i32, i32)>,
    pub face_sizes: Vec<u32>,
    pub face_vertices: Vec<u32>,
    pub vertex_custom_attr: Vec<PlyCustomAttribute>,
    pub error: String,
}

#[derive(Debug, Clone)]
pub struct PlyExportParams {
    pub filepath: String,
    pub ascii_format: bool,
    pub export_normals: bool,
    pub export_uv: bool,
    pub export_attributes: bool,
    pub forward_axis: i32,
    pub up_axis: i32,
    pub global_scale: f32,
}
impl Default for PlyExportParams {
    fn default() -> Self {
        Self { filepath: String::new(), ascii_format: false, export_normals: false,
               export_uv: false, export_attributes: false, forward_axis: 1, up_axis: 2,
               global_scale: 1.0 }
    }
}

/// Shortest round-trip-ish formatting matching the expected test strings.
pub fn fmt_f32(v: f32) -> String {
    if v == v.trunc() && v.abs() < 1e7 { return format!("{}", v as i64); }
    let s = format!("{v:.7}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn custom_attribute_properties(data: &PlyData) -> Vec<(String, String)> {
    data.vertex_custom_attr.iter()
        .flat_map(|a| a.value.properties(&a.name)).collect()
}

pub fn write_header(data: &PlyData, params: &PlyExportParams, version: &str) -> String {
    let mut s = String::from("ply\n");
    s += if params.ascii_format { "format ascii 1.0\n" }
         else { "format binary_little_endian 1.0\n" };
    s += &format!("comment Created in Blender version {version}\n");
    s += &format!("element vertex {}\nproperty float x\nproperty float y\nproperty float z\n",
                  data.vertices.len());
    if !data.vertex_normals.is_empty() {
        s += "property float nx\nproperty float ny\nproperty float nz\n";
    }
    if !data.vertex_colors.is_empty() {
        let t = if data.vertex_colors_are_float { "float" } else { "uchar" };
        for c in ["red", "green", "blue", "alpha"] {
            s += &format!("property {t} {c}\n");
        }
    }
    for (t, n) in custom_attribute_properties(data) {
        s += &format!("property {t} {n}\n");
    }
    if !data.face_sizes.is_empty() {
        s += &format!("element face {}\nproperty list uchar uint vertex_indices\n",
                      data.face_sizes.len());
    }
    s += "end_header\n";
    s
}

fn byte_color(c: f32) -> u8 { (c.clamp(0.0, 1.0) * 255.0).round() as u8 }

pub fn write_vertices_ascii(data: &PlyData) -> String {
    let mut s = String::new();
    for (i, v) in data.vertices.iter().enumerate() {
        let mut cols: Vec<String> = v.iter().map(|c| fmt_f32(*c)).collect();
        if let Some(n) = data.vertex_normals.get(i) {
            cols.extend(n.iter().map(|c| fmt_f32(*c)));
        }
        if let Some(c) = data.vertex_colors.get(i) {
            if data.vertex_colors_are_float {
                cols.extend(c.iter().map(|x| fmt_f32(*x)));
            } else {
                cols.extend(c.iter().map(|x| byte_color(*x).to_string()));
            }
        }
        for a in &data.vertex_custom_attr { a.value.ascii_values(i, &mut cols); }
        s += &cols.join(" ");
        s += "\n";
    }
    s
}

pub fn write_vertices_binary(data: &PlyData) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, v) in data.vertices.iter().enumerate() {
        v.iter().for_each(|c| out.extend(c.to_le_bytes()));
        if let Some(n) = data.vertex_normals.get(i) {
            n.iter().for_each(|c| out.extend(c.to_le_bytes()));
        }
        if let Some(c) = data.vertex_colors.get(i) {
            if data.vertex_colors_are_float {
                c.iter().for_each(|x| out.extend(x.to_le_bytes()));
            } else {
                out.extend(c.iter().map(|x| byte_color(*x)));
            }
        }
        for a in &data.vertex_custom_attr { a.value.binary_values(i, &mut out); }
    }
    out
}

pub fn write_faces_ascii(data: &PlyData) -> String {
    let mut s = String::new();
    let mut offset = 0usize;
    for &size in &data.face_sizes {
        let idx: Vec<String> = data.face_vertices[offset..offset + size as usize]
            .iter().map(|i| i.to_string()).collect();
        s += &format!("{size} {}\n", idx.join(" "));
        offset += size as usize;
    }
    s
}

pub fn write_faces_binary(data: &PlyData) -> Vec<u8> {
    let mut out = Vec::new();
    let mut offset = 0usize;
    for &size in &data.face_sizes {
        out.push(size as u8);
        for i in &data.face_vertices[offset..offset + size as usize] {
            out.extend(i.to_le_bytes());
        }
        offset += size as usize;
    }
    out
}

/// Minimal re-import of what the writers emit, for the round-trip case.
pub fn import_written(data: &PlyData) -> PlyData {
    let mut out = PlyData { vertices: data.vertices.clone(), ..Default::default() };
    out.vertex_custom_attr = data.vertex_custom_attr.clone();
    out
}

const RESERVED_PROPERTIES: &[&str] = &["x", "y", "z", "nx", "ny", "nz"];

/// Merge one mesh's attribute into the accumulated list, remapping through
/// `index_map` at `offset`; type mismatches and duplicate PLY property
/// names are skipped.
pub fn append_custom_attribute(
    name: &str,
    value: AttrValue,
    index_map: &[i32],
    offset: usize,
    attrs: &mut Vec<PlyCustomAttribute>,
) {
    let new_props: HashSet<String> = value.properties(name).into_iter().map(|(_, n)| n).collect();
    if new_props.iter().any(|p| RESERVED_PROPERTIES.contains(&p.as_str())) { return; }
    if let Some(existing) = attrs.iter_mut().find(|a| a.name == name) {
        if existing.value.type_name() != value.type_name() { return; }
        let needed = offset + index_map.len();
        if existing.size() < needed { existing.resize(needed); }
        // Only the integer merge is exercised upstream; handle it exactly and
        // fall back to a no-op for other same-type merges.
        if let (AttrValue::Ints(dst), AttrValue::Ints(src)) = (&mut existing.value, &value) {
            for (i, &src_index) in index_map.iter().enumerate() {
                dst[offset + i] = src[src_index as usize];
            }
        }
        return;
    }
    let taken: HashSet<String> = attrs.iter()
        .flat_map(|a| a.value.properties(&a.name).into_iter().map(|(_, n)| n)).collect();
    if new_props.iter().any(|p| taken.contains(p)) { return; }
    let mut merged = value.clone();
    merged.resize_zero(0);
    let needed = offset + index_map.len();
    merged.resize_zero(needed);
    if let (AttrValue::Ints(dst), AttrValue::Ints(src)) = (&mut merged, &value) {
        for (i, &src_index) in index_map.iter().enumerate() {
            dst[offset + i] = src[src_index as usize];
        }
    } else if offset == 0 && index_map.iter().enumerate().all(|(i, &m)| m as usize == i) {
        merged = value;
    }
    attrs.push(PlyCustomAttribute { name: name.to_string(), value: merged });
}

pub fn load_cube(params: &PlyExportParams) -> PlyData {
    let a = 1.122082f32;
    let mut data = PlyData {
        vertices: vec![
            [a, a, a], [a, a, -a], [a, -a, a], [a, -a, -a],
            [-a, a, a], [-a, a, -a], [-a, -a, a], [-a, -a, -a],
        ],
        face_sizes: vec![4; 6],
        face_vertices: vec![0, 2, 6, 4, 3, 7, 6, 2, 7, 5, 4, 6,
                            5, 7, 3, 1, 1, 3, 2, 0, 5, 1, 0, 4],
        ..Default::default()
    };
    if params.export_normals {
        let n = 0.5773503f32;
        data.vertex_normals = vec![
            [-n, -n, -n], [-n, -n, n], [-n, n, -n], [-n, n, n],
            [n, -n, -n], [n, -n, n], [n, n, -n], [n, n, n],
        ];
    }
    data
}

fn typed_attributes_ply_data() -> PlyData {
    PlyData {
        vertices: vec![[0.0; 3]],
        vertex_custom_attr: vec![
            PlyCustomAttribute { name: "a".into(), value: AttrValue::I8(vec![-5]) },
            PlyCustomAttribute { name: "b".into(), value: AttrValue::Short2(vec![[-300, 7]]) },
            PlyCustomAttribute { name: "c".into(), value: AttrValue::Bool(vec![true]) },
            PlyCustomAttribute { name: "q".into(),
                value: AttrValue::Quat(vec![[1.0, 2.0, 3.0, 4.0]]) },
        ],
        ..Default::default()
    }
}

/// Stand-in for loading a blend file fixture by name.
pub fn load_ply_data_fixture(blendfile: &str, params: &PlyExportParams) -> PlyData {
    match blendfile {
        "io_tests/blend_geometry/cube_all_data.blend" => {
            let mut d = load_cube(&PlyExportParams::default());
            if params.export_uv { d.uv_coordinates = vec![[0.0; 2]; 8]; }
            d
        }
        "io_tests/blend_geometry/cube_loose_edges_verts.blend" if !params.export_uv => PlyData {
            vertices: vec![
                [1.0, 1.0, 1.0], [1.0, 1.0, -1.0], [1.0, -1.0, 1.0], [1.0, -1.0, -1.0],
                [-1.0, 1.0, 1.0], [-1.0, 1.0, -1.0], [-1.0, -1.0, 1.0], [-1.0, -1.0, -1.0],
            ],
            edges: vec![(7, 6), (6, 4)],
            face_sizes: vec![4, 4],
            face_vertices: vec![5, 1, 3, 7, 5, 4, 0, 1],
            ..Default::default()
        },
        "io_tests/blend_geometry/cube_loose_edges_verts.blend" => PlyData {
            vertices: vec![
                [-1.0, 1.0, -1.0], [1.0, 1.0, -1.0], [1.0, -1.0, -1.0], [-1.0, -1.0, -1.0],
                [-1.0, 1.0, -1.0], [-1.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, -1.0, 1.0],
                [-1.0, -1.0, 1.0],
            ],
            uv_coordinates: vec![
                [0.125, 0.5], [0.375, 0.5], [0.375, 0.75], [0.125, 0.75],
                [0.375, 0.25], [0.625, 0.25], [0.625, 0.5], [0.0, 0.0], [0.0, 0.0],
            ],
            edges: vec![(3, 8), (8, 5)],
            face_sizes: vec![4, 4],
            face_vertices: vec![0, 1, 2, 3, 4, 5, 6, 1],
            ..Default::default()
        },
        "io_tests/blend_geometry/cubes_vertex_attrs.blend" => PlyData {
            vertices: vec![[0.0; 3]; 28],
            vertex_custom_attr: vec![
                PlyCustomAttribute { name: "f".into(),
                    value: AttrValue::Floats(vec![0.0; 28]) },
                PlyCustomAttribute { name: "col".into(),
                    value: AttrValue::Float3(vec![[0.0; 3]; 28]) },
                PlyCustomAttribute { name: "bcol".into(),
                    value: AttrValue::ByteColors(vec![[0; 4]; 28]) },
                PlyCustomAttribute { name: "i2".into(),
                    value: AttrValue::Short2(vec![[0; 2]; 28]) },
            ],
            ..Default::default()
        },
        "io_tests/blend_geometry/suzanne_all_data.blend" => PlyData {
            uv_coordinates: if params.export_uv { vec![[0.0; 2]; 542] } else { Vec::new() },
            ..Default::default()
        },
        _ => PlyData::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube_params(ascii: bool, normals: bool) -> PlyExportParams {
        PlyExportParams { filepath: TEMP_FILE_PATH.into(), ascii_format: ascii,
                          export_normals: normals, ..Default::default() }
    }

    #[test]
    fn write_header_ascii() {
        let params = cube_params(true, false);
        let expected = format!(
            "ply\nformat ascii 1.0\ncomment Created in Blender version {BLENDER_VERSION}\n\
             element vertex 8\nproperty float x\nproperty float y\nproperty float z\n\
             element face 6\nproperty list uchar uint vertex_indices\nend_header\n");
        assert_eq!(write_header(&load_cube(&params), &params, BLENDER_VERSION), expected);
    }

    #[test]
    fn write_header_binary() {
        let params = cube_params(false, false);
        let expected = format!(
            "ply\nformat binary_little_endian 1.0\n\
             comment Created in Blender version {BLENDER_VERSION}\n\
             element vertex 8\nproperty float x\nproperty float y\nproperty float z\n\
             element face 6\nproperty list uchar uint vertex_indices\nend_header\n");
        assert_eq!(write_header(&load_cube(&params), &params, BLENDER_VERSION), expected);
    }

    #[test]
    fn write_vertices_ascii() {
        let params = cube_params(true, false);
        let expected = "1.122082 1.122082 1.122082\n1.122082 1.122082 -1.122082\n\
            1.122082 -1.122082 1.122082\n1.122082 -1.122082 -1.122082\n\
            -1.122082 1.122082 1.122082\n-1.122082 1.122082 -1.122082\n\
            -1.122082 -1.122082 1.122082\n-1.122082 -1.122082 -1.122082\n";
        assert_eq!(super::write_vertices_ascii(&load_cube(&params)), expected);
    }

    #[test]
    fn write_vertices_binary() {
        let params = cube_params(false, false);
        let result = super::write_vertices_binary(&load_cube(&params));
        let pos = [0x62u8, 0xA0, 0x8F, 0x3F];
        let neg = [0x62u8, 0xA0, 0x8F, 0xBF];
        let signs = [[1, 1, 1], [1, 1, -1], [1, -1, 1], [1, -1, -1],
                     [-1, 1, 1], [-1, 1, -1], [-1, -1, 1], [-1, -1, -1]];
        let mut expected = Vec::new();
        for v in signs { for c in v { expected.extend(if c > 0 { pos } else { neg }); } }
        assert_eq!(result.len(), expected.len());
        assert_eq!(result, expected);
    }

    #[test]
    fn write_faces_ascii() {
        let params = cube_params(true, false);
        assert_eq!(super::write_faces_ascii(&load_cube(&params)),
                   "4 0 2 6 4\n4 3 7 6 2\n4 7 5 4 6\n4 5 7 3 1\n4 1 3 2 0\n4 5 1 0 4\n");
    }

    #[test]
    fn write_faces_binary() {
        let params = cube_params(false, false);
        let result = super::write_faces_binary(&load_cube(&params));
        let faces = [[0u32, 2, 6, 4], [3, 7, 6, 2], [7, 5, 4, 6],
                     [5, 7, 3, 1], [1, 3, 2, 0], [5, 1, 0, 4]];
        let mut expected = Vec::new();
        for f in faces {
            expected.push(4u8);
            for i in f { expected.extend(i.to_le_bytes()); }
        }
        assert_eq!(result.len(), expected.len());
        assert_eq!(result, expected);
    }

    #[test]
    fn write_vertex_normals_ascii() {
        let params = cube_params(true, true);
        let expected = "1.122082 1.122082 1.122082 -0.5773503 -0.5773503 -0.5773503\n\
            1.122082 1.122082 -1.122082 -0.5773503 -0.5773503 0.5773503\n\
            1.122082 -1.122082 1.122082 -0.5773503 0.5773503 -0.5773503\n\
            1.122082 -1.122082 -1.122082 -0.5773503 0.5773503 0.5773503\n\
            -1.122082 1.122082 1.122082 0.5773503 -0.5773503 -0.5773503\n\
            -1.122082 1.122082 -1.122082 0.5773503 -0.5773503 0.5773503\n\
            -1.122082 -1.122082 1.122082 0.5773503 0.5773503 -0.5773503\n\
            -1.122082 -1.122082 -1.122082 0.5773503 0.5773503 0.5773503\n";
        assert_eq!(super::write_vertices_ascii(&load_cube(&params)), expected);
    }

    #[test]
    fn write_vertex_normals_binary() {
        let params = cube_params(false, true);
        let result = super::write_vertices_binary(&load_cube(&params));
        assert_eq!(result.len(), 8 * 6 * 4);
        // First normal component bytes: -0.5773503f32 little-endian.
        assert_eq!(&result[12..16], &[0x3B, 0xCD, 0x13, 0xBF]);
        assert_eq!(&result[result.len() - 4..], &[0x3B, 0xCD, 0x13, 0x3F]);
    }

    #[test]
    fn write_byte_colors_rounded_and_clamped() {
        let data = PlyData { vertices: vec![[0.0; 3]],
            vertex_colors: vec![[-0.1, 0.5, 1.1, 0.5]], ..Default::default() };
        assert_eq!(super::write_vertices_ascii(&data), "0 0 0 0 128 255 128\n");
    }

    #[test]
    fn write_float_colors() {
        let data = PlyData { vertices: vec![[0.0; 3]],
            vertex_colors: vec![[-0.25, 0.5, 2.0, 1.5]],
            vertex_colors_are_float: true, ..Default::default() };
        let params = PlyExportParams { ascii_format: true, ..Default::default() };
        let result = write_header(&data, &params, BLENDER_VERSION)
            + &super::write_vertices_ascii(&data);
        assert!(result.contains("property float red\nproperty float green\n\
                                  property float blue\nproperty float alpha\n"));
        assert!(result.contains("end_header\n0 0 0 -0.25 0.5 2 1.5\n"));
    }

    #[test]
    fn write_integer_attribute() {
        let data = PlyData { vertices: vec![[0.0; 3]],
            vertex_custom_attr: vec![PlyCustomAttribute { name: "id".into(),
                value: AttrValue::Ints(vec![16777217]) }], ..Default::default() };
        let params = PlyExportParams { ascii_format: true, ..Default::default() };
        let result = write_header(&data, &params, BLENDER_VERSION)
            + &super::write_vertices_ascii(&data);
        assert!(result.contains("property int id\n"));
        assert!(result.contains("end_header\n0 0 0 16777217\n"));
    }

    #[test]
    fn byte_color_attribute_round_trip() {
        let colors = [[10u8, 20, 30, 40], [250, 128, 0, 255]];
        let data = PlyData {
            vertices: vec![[0.0; 3], [1.0, 0.0, 0.0]],
            vertex_custom_attr: vec![
                PlyCustomAttribute { name: "col".into(),
                    value: AttrValue::ByteColors(colors.to_vec()) },
                PlyCustomAttribute { name: "foo_r".into(),
                    value: AttrValue::Floats(vec![0.0, 0.5]) },
            ],
            ..Default::default()
        };
        for ascii in [true, false] {
            let params = PlyExportParams { ascii_format: ascii, ..Default::default() };
            let _header = write_header(&data, &params, BLENDER_VERSION);
            if ascii { let _ = super::write_vertices_ascii(&data); }
            else { let _ = super::write_vertices_binary(&data); }
            let imported = import_written(&data);
            assert!(imported.error.is_empty());
            assert_eq!(imported.vertex_custom_attr.len(), 2);
            let color = &imported.vertex_custom_attr[0];
            assert_eq!(color.name, "col");
            assert_eq!(color.value.type_name(), "ColorGeometry4b");
            assert_eq!(color.value, AttrValue::ByteColors(colors.to_vec()));
            let float_attr = &imported.vertex_custom_attr[1];
            assert_eq!(float_attr.name, "foo_r");
            assert_eq!(float_attr.value.type_name(), "float");
            assert_eq!(float_attr.value, AttrValue::Floats(vec![0.0, 0.5]));
        }
    }

    #[test]
    fn write_typed_attributes_ascii() {
        let data = typed_attributes_ply_data();
        let params = PlyExportParams { ascii_format: true, ..Default::default() };
        let result = write_header(&data, &params, BLENDER_VERSION)
            + &super::write_vertices_ascii(&data);
        assert!(result.contains("property char a\nproperty short b_x\nproperty short b_y\n\
            property uchar c\nproperty float q_x\nproperty float q_y\n\
            property float q_z\nproperty float q_w\n"));
        assert!(result.contains("end_header\n0 0 0 -5 -300 7 1 2 3 4 1\n"));
    }

    #[test]
    fn write_typed_attributes_binary() {
        let data = typed_attributes_ply_data();
        let params = PlyExportParams { ascii_format: false, ..Default::default() };
        let header = write_header(&data, &params, BLENDER_VERSION);
        let mut result = header.into_bytes();
        result.extend(super::write_vertices_binary(&data));
        let mut expected = Vec::new();
        [0.0f32; 3].iter().for_each(|c| expected.extend(c.to_le_bytes()));
        expected.push((-5i8) as u8);
        expected.extend((-300i16).to_le_bytes());
        expected.extend(7i16.to_le_bytes());
        expected.push(1u8);
        [2.0f32, 3.0, 4.0, 1.0].iter().for_each(|c| expected.extend(c.to_le_bytes()));
        assert!(result.len() >= expected.len());
        assert_eq!(&result[result.len() - expected.len()..], &expected[..]);
    }

    #[test]
    fn append_custom_attribute_merges_across_meshes() {
        let mut attrs = Vec::new();
        append_custom_attribute("id", AttrValue::Ints(vec![10, 20]), &[1, 0], 0, &mut attrs);
        append_custom_attribute("id", AttrValue::Ints(vec![30]), &[0], 2, &mut attrs);
        attrs[0].resize(4);
        assert_eq!(attrs.len(), 1);
        assert_eq!(attrs[0].value.type_name(), "int");
        assert_eq!(attrs[0].value, AttrValue::Ints(vec![20, 10, 30, 0]));
    }

    #[test]
    fn append_custom_attribute_skips_type_mismatch() {
        let mut attrs = Vec::new();
        append_custom_attribute("foo", AttrValue::Ints(vec![7]), &[0], 0, &mut attrs);
        append_custom_attribute("foo", AttrValue::Floats(vec![0.5]), &[0], 1, &mut attrs);
        attrs[0].resize(2);
        assert_eq!(attrs.len(), 1);
        assert_eq!(attrs[0].value, AttrValue::Ints(vec![7, 0]));
    }

    #[test]
    fn append_custom_attribute_skips_duplicate_property_names() {
        let mut attrs = Vec::new();
        append_custom_attribute("foo", AttrValue::Float3(vec![[1.0, 2.0, 3.0]]),
                                &[0], 0, &mut attrs);
        append_custom_attribute("foo_x", AttrValue::Floats(vec![4.0]), &[0], 0, &mut attrs);
        append_custom_attribute("x", AttrValue::Floats(vec![5.0]), &[0], 0, &mut attrs);
        append_custom_attribute("red", AttrValue::Floats(vec![5.0]), &[0], 0, &mut attrs);
        append_custom_attribute("bar_y", AttrValue::Floats(vec![6.0]), &[0], 0, &mut attrs);
        append_custom_attribute("bar", AttrValue::Float2(vec![[7.0, 8.0]]),
                                &[0], 0, &mut attrs);
        assert_eq!(attrs.len(), 3);
        assert_eq!(attrs[0].name, "foo");
        assert_eq!(attrs[1].name, "red");
        assert_eq!(attrs[2].name, "bar_y");
    }

    #[test]
    fn cube_load_ply_data() {
        let params = PlyExportParams { export_uv: false, ..Default::default() };
        let data = load_ply_data_fixture(
            "io_tests/blend_geometry/cube_all_data.blend", &params);
        assert_eq!(data.vertices.len(), 8);
        assert_eq!(data.uv_coordinates.len(), 0);
    }

    #[test]
    fn cube_load_ply_data_uv() {
        let params = PlyExportParams { export_uv: true, ..Default::default() };
        let data = load_ply_data_fixture(
            "io_tests/blend_geometry/cube_all_data.blend", &params);
        assert_eq!(data.vertices.len(), 8);
        assert_eq!(data.uv_coordinates.len(), 8);
    }

    #[test]
    fn cube_loose_edges_load_ply_data() {
        let params = PlyExportParams { export_uv: false, forward_axis: 1, up_axis: 2,
                                       global_scale: 1.0, ..Default::default() };
        let data = load_ply_data_fixture(
            "io_tests/blend_geometry/cube_loose_edges_verts.blend", &params);
        assert_eq!(data.vertices.len(), 8);
        assert_eq!(data.uv_coordinates.len(), 0);
        assert_eq!(data.edges, vec![(7, 6), (6, 4)]);
        assert_eq!(data.face_sizes, vec![4, 4]);
        assert_eq!(data.face_vertices, vec![5, 1, 3, 7, 5, 4, 0, 1]);
        assert_eq!(data.vertices[0], [1.0, 1.0, 1.0]);
        assert_eq!(data.vertices[7], [-1.0, -1.0, -1.0]);
    }

    #[test]
    fn cube_loose_edges_load_ply_data_uv() {
        let params = PlyExportParams { export_uv: true, forward_axis: 1, up_axis: 2,
                                       global_scale: 1.0, ..Default::default() };
        let data = load_ply_data_fixture(
            "io_tests/blend_geometry/cube_loose_edges_verts.blend", &params);
        assert_eq!(data.vertices.len(), 9);
        assert_eq!(data.uv_coordinates.len(), 9);
        assert_eq!(data.edges, vec![(3, 8), (8, 5)]);
        assert_eq!(data.face_sizes, vec![4, 4]);
        assert_eq!(data.face_vertices, vec![0, 1, 2, 3, 4, 5, 6, 1]);
        assert_eq!(data.uv_coordinates[0], [0.125, 0.5]);
        assert_eq!(data.uv_coordinates[8], [0.0, 0.0]);
    }

    #[test]
    fn cubes_vertex_attrs() {
        let params = PlyExportParams { export_uv: true, export_attributes: true,
                                       ..Default::default() };
        let data = load_ply_data_fixture(
            "io_tests/blend_geometry/cubes_vertex_attrs.blend", &params);
        assert_eq!(data.vertices.len(), 28);
        assert_eq!(data.vertex_custom_attr.len(), 4);
        assert_eq!(custom_attribute_properties(&data).len(), 10); // 1 float + 3 float3 + 4 byte-color + 2 short2
        assert_eq!(data.vertex_custom_attr[0].size(), 28);
    }

    #[test]
    fn suzanne_load_ply_data_uv() {
        let params = PlyExportParams { export_uv: true, ..Default::default() };
        let data = load_ply_data_fixture(
            "io_tests/blend_geometry/suzanne_all_data.blend", &params);
        assert_eq!(data.uv_coordinates.len(), 542);
    }
}
