//! Mesh join: merge several objects' geometry into one — positions,
//! normals, vertex groups, shape keys, generic attributes, materials
//! and face sets — over stand-in per-object mesh data.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/mesh_join.cc";
pub const ORIGINAL_LINES: u32 = 809;
pub const STATUS: &str = "written-partial: DNA/Main object handling, depsgraph evaluated meshes, modifier/shape-key RNA plumbing and attribute domain conversion omitted; join logic for geometry, groups, materials, shape keys and attributes implemented over stand-ins";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct JoinObject {
    pub name: String,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub faces: Vec<Vec<u32>>,
    pub face_material: Vec<i32>,
    pub materials: Vec<String>,
    pub vertex_groups: Vec<String>,
    /// Per-vert group weights: (group index in this object, weight).
    pub group_weights: Vec<Vec<(usize, f32)>>,
    pub shape_keys: Vec<(String, Vec<[f32; 3]>)>,
    pub face_sets: Vec<i32>,
    /// Generic attributes: name -> per-vert scalar values.
    pub attributes: Vec<(String, Vec<f32>)>,
    /// Object transform applied to positions/normals on join.
    pub matrix: [[f32; 4]; 4],
}
impl JoinObject {
    pub fn identity(name: &str) -> Self {
        Self { name: name.to_string(),
               matrix: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]],
               ..Default::default() }
    }
}
fn transform_point(m: &[[f32; 4]; 4], p: [f32; 3]) -> [f32; 3] {
    [m[0][0]*p[0] + m[0][1]*p[1] + m[0][2]*p[2] + m[0][3],
     m[1][0]*p[0] + m[1][1]*p[1] + m[1][2]*p[2] + m[1][3],
     m[2][0]*p[0] + m[2][1]*p[1] + m[2][2]*p[2] + m[2][3]]
}
fn transform_dir(m: &[[f32; 4]; 4], p: [f32; 3]) -> [f32; 3] {
    let d = [m[0][0]*p[0] + m[0][1]*p[1] + m[0][2]*p[2],
             m[1][0]*p[0] + m[1][1]*p[1] + m[1][2]*p[2],
             m[2][0]*p[0] + m[2][1]*p[1] + m[2][2]*p[2]];
    let len = (d[0]*d[0] + d[1]*d[1] + d[2]*d[2]).sqrt();
    if len > 1e-12 { [d[0]/len, d[1]/len, d[2]/len] } else { d }
}

/// Union of vertex-group names in first-seen order.
pub fn join_vertex_groups(objects: &[JoinObject]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for o in objects {
        for g in &o.vertex_groups { if !out.contains(g) { out.push(g.clone()); } }
    }
    out
}
/// Union of materials in first-seen order (empty slot = "").
pub fn join_materials(objects: &[JoinObject]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for o in objects {
        for m in &o.materials { if !out.contains(m) { out.push(m.clone()); } }
    }
    out
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JoinedMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub faces: Vec<Vec<u32>>,
    pub face_material: Vec<i32>,
    pub materials: Vec<String>,
    pub vertex_groups: Vec<String>,
    pub group_weights: Vec<Vec<(usize, f32)>>,
    pub shape_keys: Vec<(String, Vec<[f32; 3]>)>,
    pub face_sets: Vec<i32>,
    pub attributes: Vec<(String, Vec<f32>)>,
    /// Vert offset of each source object in the result.
    pub vert_offsets: Vec<usize>,
}
/// join_objects_exec stand-in. Shape keys: union by name; objects
/// missing a key contribute their basis positions. Attributes: union
/// by name; missing values default to 0. Face sets are offset so ids
/// from different objects never collide (0 stays 0 = none).
pub fn join_objects(objects: &[JoinObject]) -> JoinedMesh {
    let materials = join_materials(objects);
    let vertex_groups = join_vertex_groups(objects);
    let total_verts: usize = objects.iter().map(|o| o.positions.len()).sum();
    let mut out = JoinedMesh { materials: materials.clone(), vertex_groups: vertex_groups.clone(), ..Default::default() };
    let mut face_set_offset = 0i32;
    for o in objects {
        let offset = out.positions.len();
        out.vert_offsets.push(offset);
        out.positions.extend(o.positions.iter().map(|p| transform_point(&o.matrix, *p)));
        if o.normals.len() == o.positions.len() {
            out.normals.extend(o.normals.iter().map(|n| transform_dir(&o.matrix, *n)));
        } else {
            out.normals.extend(std::iter::repeat([0.0, 0.0, 1.0]).take(o.positions.len()));
        }
        for f in &o.faces {
            out.faces.push(f.iter().map(|&i| i + offset as u32).collect());
        }
        for (i, _) in o.faces.iter().enumerate() {
            let local = o.face_material.get(i).copied().unwrap_or(-1);
            let joined = if local >= 0 {
                o.materials.get(local as usize)
                    .and_then(|name| materials.iter().position(|m| m == name))
                    .map(|p| p as i32).unwrap_or(-1)
            } else { -1 };
            out.face_material.push(joined);
        }
        for weights in &o.group_weights {
            out.group_weights.push(weights.iter().filter_map(|(g, w)| {
                o.vertex_groups.get(*g)
                    .and_then(|name| vertex_groups.iter().position(|n| n == name))
                    .map(|p| (p, *w))
            }).collect());
        }
        while out.group_weights.len() < out.positions.len() { out.group_weights.push(Vec::new()); }
        let max_set = o.face_sets.iter().copied().max().unwrap_or(0);
        for &s in &o.face_sets {
            out.face_sets.push(if s == 0 { 0 } else { s + face_set_offset });
        }
        while out.face_sets.len() < out.faces.len() { out.face_sets.push(0); }
        face_set_offset += max_set;
    }
    // Shape keys by name union.
    let mut key_names: Vec<String> = Vec::new();
    for o in objects { for (name, _) in &o.shape_keys { if !key_names.contains(name) { key_names.push(name.clone()); } } }
    for name in key_names {
        let mut positions = Vec::with_capacity(total_verts);
        for o in objects {
            match o.shape_keys.iter().find(|(n, _)| n == &name) {
                Some((_, pos)) => positions.extend(pos.iter().map(|p| transform_point(&o.matrix, *p))),
                None => positions.extend(o.positions.iter().map(|p| transform_point(&o.matrix, *p))),
            }
        }
        out.shape_keys.push((name, positions));
    }
    // Generic attributes by name union, zero-filled where absent.
    let mut attr_names: Vec<String> = Vec::new();
    for o in objects { for (name, _) in &o.attributes { if !attr_names.contains(name) { attr_names.push(name.clone()); } } }
    for name in attr_names {
        let mut values = Vec::with_capacity(total_verts);
        for o in objects {
            match o.attributes.iter().find(|(n, _)| n == &name) {
                Some((_, vals)) => { values.extend_from_slice(vals); values.resize(values.len() + o.positions.len().saturating_sub(vals.len()), 0.0); }
                None => values.extend(std::iter::repeat(0.0).take(o.positions.len())),
            }
        }
        out.attributes.push((name, values));
    }
    out
}
/// try_join_single_value_attribute: true when every object has the
/// attribute with one identical value (can stay a single value).
pub fn try_join_single_value_attribute(objects: &[JoinObject], name: &str) -> Option<f32> {
    let mut value: Option<f32> = None;
    for o in objects {
        let (_, vals) = o.attributes.iter().find(|(n, _)| n == name)?;
        if vals.iter().any(|v| Some(*v) != vals.first().copied()) { return None; }
        match value {
            None => value = vals.first().copied(),
            Some(v) if Some(v) != vals.first().copied() => return None,
            _ => {}
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cube(name: &str, mat: &str, x: f32) -> JoinObject {
        let mut o = JoinObject::identity(name);
        o.positions = vec![[x, 0.0, 0.0], [x + 1.0, 0.0, 0.0], [x + 1.0, 1.0, 0.0], [x, 1.0, 0.0]];
        o.faces = vec![vec![0, 1, 2, 3]];
        o.materials = vec![mat.to_string()];
        o.face_material = vec![0];
        o.vertex_groups = vec!["Group".to_string()];
        o.group_weights = vec![vec![(0, 1.0)]; 4];
        o.face_sets = vec![1];
        o
    }
    #[test] fn join_two() {
        let joined = join_objects(&[cube("A", "Red", 0.0), cube("B", "Blue", 2.0)]);
        assert_eq!(joined.positions.len(), 8);
        assert_eq!(joined.faces[1], vec![4, 5, 6, 7]);
        assert_eq!(joined.materials, vec!["Red", "Blue"]);
        assert_eq!(joined.face_material, vec![0, 1]);
        assert_eq!(joined.face_sets, vec![1, 2]);
        assert_eq!(joined.vert_offsets, vec![0, 4]);
    }
    #[test] fn single_value_attr() {
        let mut a = cube("A", "Red", 0.0); a.attributes = vec![("w".into(), vec![0.5; 4])];
        let mut b = cube("B", "Red", 2.0); b.attributes = vec![("w".into(), vec![0.5; 4])];
        assert_eq!(try_join_single_value_attribute(&[a, b], "w"), Some(0.5));
    }
}
