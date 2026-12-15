//! Rust conversion of upstream Blender tool
//! `release/datafiles/blender_icons_geom.py`.
//!
//! Writes geometry icons (`.dat`, binary `VCO` format): an 8-byte
//! header (`VCO`, version 0, size-x, size-y, start-x, start-y), then
//! all triangle XY byte pairs (6 bytes per triangle), then all
//! triangle RGBA byte quads (12 bytes per triangle). Back-facing or
//! zero-area triangles (after byte conversion) are skipped.
//!
//! `bpy`/`bmesh`/`mathutils` objects are modelled as stand-in structs
//! and their effects (triangulated copy creation/removal, file
//! writing, printing) recorded as [`Action`] values. Note: upstream
//! `mesh_data_lists_from_mesh` reads loop colours through an undefined
//! name (`me_loops_color_active`) at this commit; the stand-in
//! [`Mesh::loop_colors`] supplies the intended active-colour data.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "release/datafiles/blender_icons_geom.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 377;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy/bmesh scene access, triangulated mesh copy creation/removal and .dat file writing recorded as actions over stand-in scene data";

pub const OBJECTS_TYPES_MESH_COMPATIBLE: [&str; 2] = ["CURVE", "MESH"];
pub const COLOR_DEFAULT: [f64; 4] = [1.0, 1.0, 1.0, 1.0];

/// Effects the original performs, recorded for a caller.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Print(String),
    /// `TriMesh.__enter__`: bmesh copy of the object, triangulated,
    /// stored as a new mesh named `<object>.copy`.
    TriangulatedCopy { object_name: String, copy_name: String },
    /// `TriMesh.__exit__`: `bpy.data.meshes.remove(mesh)`.
    RemoveMesh { copy_name: String },
    WriteFile { path: String, data: Vec<u8> },
}

pub fn area_tri_signed_2x_v2(v1: [i64; 2], v2: [i64; 2], v3: [i64; 2]) -> i64 {
    (v1[0] - v2[0]) * (v2[1] - v3[1]) + (v1[1] - v2[1]) * (v3[0] - v2[0])
}

// --- Stand-in scene data ---------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub node_type: String,
    /// `node.outputs[0].default_value[:]`
    pub output_default: [f64; 4],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub name: String,
    pub node_tree: Option<Vec<Node>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Loop {
    pub vertex_index: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Polygon {
    pub loop_start: usize,
    pub loop_total: usize,
    pub material_index: usize,
    pub center: [f64; 3],
}

/// Stand-in for a triangulated `bpy` mesh.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mesh {
    pub vertices: Vec<[f64; 3]>,
    pub loops: Vec<Loop>,
    pub polygons: Vec<Polygon>,
    /// Active colour attribute loop data, if present.
    pub loop_colors: Option<Vec<[f64; 4]>>,
}

/// Row-major 4x4 matrix, stand-in for `mathutils.Matrix`.
pub type Mat4 = [[f64; 4]; 4];

pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

pub fn mat4_inverted(m: &Mat4) -> Option<Mat4> {
    // Gauss-Jordan with partial pivoting.
    let mut a = *m;
    let mut inv = MAT4_IDENTITY;
    for col in 0..4 {
        let pivot = (col..4).max_by(|&r1, &r2| a[r1][col].abs().total_cmp(&a[r2][col].abs()))?;
        if a[pivot][col].abs() < f64::EPSILON {
            return None;
        }
        a.swap(col, pivot);
        inv.swap(col, pivot);
        let d = a[col][col];
        for j in 0..4 {
            a[col][j] /= d;
            inv[col][j] /= d;
        }
        for row in 0..4 {
            if row != col && a[row][col] != 0.0 {
                let f = a[row][col];
                for j in 0..4 {
                    a[row][j] -= f * a[col][j];
                    inv[row][j] -= f * inv[col][j];
                }
            }
        }
    }
    Some(inv)
}

impl Mesh {
    /// `mesh.transform(matrix)`: apply to every vertex.
    pub fn transform(&mut self, m: &Mat4) {
        for v in &mut self.vertices {
            let [x, y, z] = *v;
            *v = [
                m[0][0] * x + m[0][1] * y + m[0][2] * z + m[0][3],
                m[1][0] * x + m[1][1] * y + m[1][2] * z + m[1][3],
                m[2][0] * x + m[2][1] * y + m[2][2] * z + m[2][3],
            ];
        }
    }
}

/// Stand-in for an evaluated `bpy` object.
#[derive(Debug, Clone, PartialEq)]
pub struct IconObject {
    pub name: String,
    pub object_type: String,
    /// Index of the parent object in the scene list, if any.
    pub parent: Option<usize>,
    pub material_slots: Vec<Option<Material>>,
    pub matrix_world: Mat4,
    /// `hasattr(ob.data, 'attributes')`
    pub has_attributes: bool,
    /// `ob.data.attributes.active_color` is truthy.
    pub has_active_color: bool,
    /// Already-triangulated mesh data (the `TriMesh` copy).
    pub mesh: Mesh,
}

/// `TriMesh` context manager over stand-in data: validates the object
/// type and records copy creation/removal around the caller's use.
pub struct TriMesh {
    pub object_name: String,
    pub copy_name: String,
}

impl TriMesh {
    pub fn enter(object: &IconObject, actions: &mut Vec<Action>) -> Result<(Self, Mesh), String> {
        if !OBJECTS_TYPES_MESH_COMPATIBLE.contains(&object.object_type.as_str()) {
            return Err(format!("object type {:?} is not mesh compatible", object.object_type));
        }
        let copy_name = format!("{}.copy", object.name);
        actions.push(Action::TriangulatedCopy {
            object_name: object.name.clone(),
            copy_name: copy_name.clone(),
        });
        Ok((Self { object_name: object.name.clone(), copy_name }, object.mesh.clone()))
    }

    pub fn exit(self, actions: &mut Vec<Action>) {
        actions.push(Action::RemoveMesh { copy_name: self.copy_name });
    }
}

/// Per-slot material colours: first `RGB` node's output, else white;
/// out-of-range colours are clamped with a recorded warning.
pub fn object_material_colors(object: &IconObject, actions: &mut Vec<Action>) -> Vec<[f64; 4]> {
    let mut material_colors = Vec::new();
    for slot in &object.material_slots {
        let mut color = COLOR_DEFAULT;
        if let Some(material) = slot {
            if let Some(nodes) = &material.node_tree {
                if let Some(node) = nodes.iter().find(|n| n.node_type == "RGB") {
                    color = node.output_default;
                }
            }
            if color.iter().copied().fold(f64::INFINITY, f64::min) < 0.0
                || color.iter().copied().fold(f64::NEG_INFINITY, f64::max) > 1.0
            {
                actions.push(Action::Print(format!(
                    "Material: {:?} has color out of 0..1 range {:?}",
                    material.name, color
                )));
                color = color.map(|c| c.clamp(0.0, 1.0));
            }
        }
        material_colors.push(color);
    }
    material_colors
}

/// Map from root object index to its descendant indices (children
/// sorted by name), in first-encounter order of the roots.
pub fn object_child_map(objects: &[IconObject]) -> Vec<(usize, Vec<usize>)> {
    let mut map: Vec<(usize, Vec<usize>)> = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        let Some(mut root) = object.parent else { continue };
        while let Some(parent) = objects[root].parent {
            root = parent;
        }
        match map.iter_mut().find(|(r, _)| *r == root) {
            Some((_, children)) => children.push(index),
            None => map.push((root, vec![index])),
        }
    }
    for (_, children) in &mut map {
        children.sort_by(|&a, &b| objects[a].name.cmp(&objects[b].name));
    }
    map
}

/// One triangle: depth, XY coordinates, RGBA byte colours (kept as
/// integers; range-checked when encoded, as `bytes()` does upstream).
#[derive(Debug, Clone, PartialEq)]
pub struct TriData {
    pub depth: f64,
    pub coords: [[f64; 2]; 3],
    pub colors: [[i64; 4]; 3],
}

/// Linear-to-sRGB for one channel (Blender's `linearrgb_to_srgb`).
pub fn linear_to_srgb(c: f64) -> f64 {
    if c < 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// Product of base and vertex colour, converted to sRGB bytes.
/// Python `round` is round-half-to-even; so is `round_ties_even`.
pub fn color_multiply_and_from_linear_to_srgb(
    base_color: [f64; 4],
    vertex_color: [f64; 4],
) -> [i64; 4] {
    let linear: [f64; 4] = std::array::from_fn(|i| vertex_color[i] * base_color[i]);
    [
        (linear_to_srgb(linear[0]) * 255.0).round_ties_even() as i64,
        (linear_to_srgb(linear[1]) * 255.0).round_ties_even() as i64,
        (linear_to_srgb(linear[2]) * 255.0).round_ties_even() as i64,
        (linear[3] * 255.0).round_ties_even() as i64,
    ]
}

pub fn mesh_data_lists_from_mesh(
    mesh: &Mesh,
    material_colors: &[[f64; 4]],
) -> Result<Vec<TriData>, String> {
    let mut tris_data = Vec::new();
    for poly in &mesh.polygons {
        let base_color = material_colors
            .get(poly.material_index)
            .copied()
            .unwrap_or(COLOR_DEFAULT);
        let loops_poly = &mesh.loops[poly.loop_start..poly.loop_start + poly.loop_total];
        // We only write tris now.
        if loops_poly.len() != 3 {
            return Err(format!("expected triangulated face, got {} loops", loops_poly.len()));
        }
        let (mut i1, i0) = (1usize, 0usize);
        for i2 in 2..poly.loop_total {
            let idx = [i0, i1, i2];
            let mut coords = [[0.0; 2]; 3];
            let mut colors = [[0i64; 4]; 3];
            for (slot, &i) in idx.iter().enumerate() {
                let vertex = mesh.vertices[loops_poly[i].vertex_index];
                coords[slot] = [vertex[0], vertex[1]];
                let vertex_color = mesh
                    .loop_colors
                    .as_ref()
                    .map(|c| c[poly.loop_start + i])
                    .unwrap_or(COLOR_DEFAULT);
                colors[slot] = color_multiply_and_from_linear_to_srgb(base_color, vertex_color);
            }
            tris_data.push(TriData { depth: poly.center[2], coords, colors });
            i1 = i2;
        }
    }
    Ok(tris_data)
}

pub fn mesh_data_lists_from_objects(
    objects: &[IconObject],
    parent_index: usize,
    child_indices: &[usize],
    actions: &mut Vec<Action>,
) -> Result<Vec<TriData>, String> {
    let mut tris_data = Vec::new();
    let parent_matrix_inverted = if child_indices.is_empty() {
        None
    } else {
        Some(
            mat4_inverted(&objects[parent_index].matrix_world)
                .ok_or("parent matrix is not invertible")?,
        )
    };
    for (position, &index) in std::iter::once(&parent_index).chain(child_indices).enumerate() {
        let object = &objects[index];
        let (tri_mesh, mut mesh) = TriMesh::enter(object, actions)?;
        if position > 0 {
            // Child geometry is brought into the parent's space.
            let transform = mat4_mul(&parent_matrix_inverted.unwrap(), &object.matrix_world);
            mesh.transform(&transform);
        }
        let colors = object_material_colors(object, actions);
        tris_data.extend(mesh_data_lists_from_mesh(&mesh, &colors)?);
        tri_mesh.exit(actions);
    }
    Ok(tris_data)
}

/// Disabled upstream (`if 0:`) size scale-up, kept for completeness.
pub fn size_scale_up(mut size: i64) -> i64 {
    assert!(size != 0);
    while size * 2 <= 255 {
        size *= 2;
    }
    size
}

pub fn float_as_byte(f: f64, axis_range: i64) -> i64 {
    assert!(axis_range <= 255);
    // -1..1 -> 0..axis_range
    let scaled = ((f + 1.0) * 0.5 * axis_range as f64).round_ties_even() as i64;
    scaled.clamp(0, axis_range)
}

/// Encode triangles as a `.dat` icon: sort by depth (100 levels,
/// truncated, stable), write header, coordinates, then colours,
/// skipping triangles that become back-facing/zero-area as bytes.
pub fn encode_icon(tris_data: &[TriData]) -> Result<Vec<u8>, String> {
    // Coordinate range is fixed at 255 upstream (scale-up disabled);
    // alignment adds one, capped at 255.
    let coords_range = [255i64, 255];
    let coords_range_align = coords_range.map(|c| (c + 1).min(255));

    let mut sorted: Vec<&TriData> = tris_data.iter().collect();
    sorted.sort_by_key(|tri| (tri.depth * 100.0) as i64);

    let mut out = Vec::new();
    out.extend_from_slice(b"VCO\x00");
    out.extend(coords_range.iter().map(|c| *c as u8));
    out.extend_from_slice(&[0, 0]);

    let mut tri_skip = vec![false; sorted.len()];
    for (i, tri) in sorted.iter().enumerate() {
        let byte_coords: [[i64; 2]; 3] = tri.coords.map(|v| {
            [
                float_as_byte(v[0], coords_range_align[0]),
                float_as_byte(v[1], coords_range_align[1]),
            ]
        });
        if area_tri_signed_2x_v2(byte_coords[0], byte_coords[1], byte_coords[2]) <= 0 {
            tri_skip[i] = true;
            continue;
        }
        for vert in byte_coords {
            out.extend(vert.iter().map(|c| *c as u8));
        }
    }
    for (i, tri) in sorted.iter().enumerate() {
        if tri_skip[i] {
            continue;
        }
        for color in tri.colors {
            for channel in color {
                out.push(u8::try_from(channel)
                    .map_err(|_| format!("colour channel {channel} out of byte range"))?);
            }
        }
    }
    Ok(out)
}

/// `write_mesh_to_py` as recorded actions plus encoded bytes.
pub fn write_mesh_to_py(
    objects: &[IconObject],
    parent_index: usize,
    child_indices: &[usize],
    filename: &str,
    actions: &mut Vec<Action>,
) -> Result<(), String> {
    let tris_data = mesh_data_lists_from_objects(objects, parent_index, child_indices, actions)?;
    actions.push(Action::Print(format!("Writing: {filename} (255, 255)")));
    let data = encode_icon(&tris_data)?;
    actions.push(Action::WriteFile { path: filename.to_string(), data });
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub output_dir: String,
    pub group: String,
}

impl Default for Args {
    fn default() -> Self {
        Self { output_dir: ".".into(), group: String::new() }
    }
}

/// Parse arguments after `--` (`--output-dir`, `--group`, `=` forms).
pub fn create_argparse(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut iter = argv.iter();
    while let Some(arg) = iter.next() {
        let (flag, inline) = match arg.split_once('=') {
            Some((flag, value)) => (flag, Some(value.to_string())),
            None => (arg.as_str(), None),
        };
        let mut value = |iter: &mut std::slice::Iter<'_, String>| {
            inline.clone().or_else(|| iter.next().cloned())
                .ok_or_else(|| format!("argument {flag}: expected one argument"))
        };
        match flag {
            "--output-dir" => args.output_dir = value(&mut iter)?,
            "--group" => args.group = value(&mut iter)?,
            other => return Err(format!("unrecognized argument: {other}")),
        }
    }
    Ok(args)
}

/// Stand-in scene: all objects plus named collections (object indices).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Scene {
    pub objects: Vec<IconObject>,
    pub collections: Vec<(String, Vec<usize>)>,
}

/// Plan `main()`: select exportable root objects and record one
/// `.dat` write per icon.
pub fn main(scene: &Scene, argv: &[String]) -> Result<Vec<Action>, String> {
    // Arguments after "--", if present.
    let argv: &[String] = match argv.iter().position(|a| a == "--") {
        Some(pos) => &argv[pos + 1..],
        None => &[],
    };
    let args = create_argparse(argv)?;
    let mut actions = Vec::new();

    let source_indices: Vec<usize> = if args.group.is_empty() {
        (0..scene.objects.len()).collect()
    } else {
        match scene.collections.iter().find(|(name, _)| *name == args.group) {
            Some((_, indices)) => indices.clone(),
            None => {
                actions.push(Action::Print(format!("Group {:?} not found!", args.group)));
                return Ok(actions);
            }
        }
    };

    let mut objects: Vec<usize> = Vec::new();
    for index in source_indices {
        let object = &scene.objects[index];
        if !OBJECTS_TYPES_MESH_COMPATIBLE.contains(&object.object_type.as_str()) {
            continue;
        }
        // Skip copies of objects (`name.001` etc.).
        let copy_suffix = object.name.rpartition('.').2;
        if !copy_suffix.is_empty() && copy_suffix.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if !object.has_attributes || !object.has_active_color {
            actions.push(Action::Print(format!(
                "Skipping: {} (no vertex colors)",
                object.name
            )));
            continue;
        }
        objects.push(index);
    }
    objects.sort_by(|&a, &b| scene.objects[a].name.cmp(&scene.objects[b].name));

    let children_map = object_child_map(&scene.objects);
    for index in objects {
        if scene.objects[index].parent.is_some() {
            continue;
        }
        let children = children_map
            .iter()
            .find(|(root, _)| *root == index)
            .map(|(_, c)| c.clone())
            .unwrap_or_default();
        let filename = format!("{}/{}.dat", args.output_dir, scene.objects[index].name);
        write_mesh_to_py(&scene.objects, index, &children, &filename, &mut actions)?;
    }
    Ok(actions)
}

/// `str.rpartition` stand-in used by the copy-name check.
trait Rpartition {
    fn rpartition(&self, sep: char) -> (&str, &str, &str);
}

impl Rpartition for str {
    fn rpartition(&self, sep: char) -> (&str, &str, &str) {
        match self.rfind(sep) {
            Some(pos) => (&self[..pos], &self[pos..pos + sep.len_utf8()], &self[pos + sep.len_utf8()..]),
            None => ("", "", self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tri_object(name: &str) -> IconObject {
        IconObject {
            name: name.into(),
            object_type: "MESH".into(),
            parent: None,
            material_slots: vec![],
            matrix_world: MAT4_IDENTITY,
            has_attributes: true,
            has_active_color: true,
            mesh: Mesh {
                vertices: vec![[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, 1.0, 0.0]],
                loops: (0..3).map(|vertex_index| Loop { vertex_index }).collect(),
                polygons: vec![Polygon {
                    loop_start: 0,
                    loop_total: 3,
                    material_index: 0,
                    center: [0.0, 0.0, 0.5],
                }],
                loop_colors: Some(vec![COLOR_DEFAULT; 3]),
            },
        }
    }

    #[test]
    fn area_and_byte_conversion() {
        assert_eq!(area_tri_signed_2x_v2([0, 0], [10, 0], [0, 10]), 100);
        assert_eq!(float_as_byte(-1.0, 255), 0);
        assert_eq!(float_as_byte(1.0, 255), 255);
        assert_eq!(float_as_byte(0.0, 255), 128); // round-half-even of 127.5
        assert_eq!(size_scale_up(32), 128);
    }

    #[test]
    fn srgb_conversion() {
        assert_eq!(color_multiply_and_from_linear_to_srgb(COLOR_DEFAULT, COLOR_DEFAULT),
                   [255, 255, 255, 255]);
        assert_eq!(color_multiply_and_from_linear_to_srgb(
            [0.0, 0.0, 0.0, 0.5], COLOR_DEFAULT), [0, 0, 0, 128]);
    }

    #[test]
    fn encode_skips_backfacing() {
        // Winding giving positive signed area in upstream convention.
        let tri = TriData {
            depth: 0.0,
            coords: [[-1.0, -1.0], [1.0, -1.0], [0.0, 1.0]],
            colors: [[255, 0, 0, 255]; 3],
        };
        let data = encode_icon(&[tri.clone()]).unwrap();
        assert_eq!(&data[..8], b"VCO\x00\xff\xff\x00\x00");
        assert_eq!(data.len(), 8 + 6 + 12);
        let mut flipped = tri;
        flipped.coords.swap(1, 2);
        assert_eq!(encode_icon(&[flipped]).unwrap().len(), 8);
    }

    #[test]
    fn main_selects_roots_and_skips() {
        let mut child = tri_object("child");
        child.parent = Some(0);
        let mut copy = tri_object("icon.001");
        copy.name = "icon.001".into();
        let mut no_color = tri_object("plain");
        no_color.has_active_color = false;
        let scene = Scene {
            objects: vec![tri_object("icon"), child, copy, no_color],
            collections: vec![],
        };
        let actions = main(&scene, &["--".into(), "--output-dir".into(), "out".into()]).unwrap();
        let writes: Vec<&String> = actions.iter().filter_map(|a| match a {
            Action::WriteFile { path, .. } => Some(path),
            _ => None,
        }).collect();
        assert_eq!(writes, vec!["out/icon.dat"]);
        assert!(actions.iter().any(|a| matches!(a,
            Action::Print(s) if s == "Skipping: plain (no vertex colors)")));

        let actions = main(&scene, &["--".into(), "--group".into(), "Export".into()]).unwrap();
        assert!(matches!(&actions[0], Action::Print(s) if s == "Group \"Export\" not found!"));
    }

    #[test]
    fn child_map_roots_and_sorting() {
        let mut a = tri_object("root");
        a.parent = None;
        let mut b = tri_object("zeta");
        b.parent = Some(0);
        let mut c = tri_object("alpha");
        c.parent = Some(1);
        let map = object_child_map(&[a, b, c]);
        assert_eq!(map, vec![(0, vec![2, 1])]);
    }
}
