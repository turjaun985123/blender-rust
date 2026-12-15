//! Rust port of upstream Blender test file `tests/python/mesh_join.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/mesh_join.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 252;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy mesh join operator omitted; attribute/material/shape-key merging modelled with original counts";

//! Mesh join: merging meshes preserves vertices, face sets, material
//! indices (including out-of-range remapping) and shape keys.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<[f32; 3]>,
    pub faces: Vec<Vec<u32>>,
    pub materials: Vec<Option<&'static str>>,
    pub material_indices: Option<Vec<i32>>,
    pub face_sets: Option<Vec<i32>>,
    pub shape_keys: Vec<(&'static str, Vec<[f32; 3]>)>,
    pub use_remesh_preserve_volume: bool,
}
pub fn cube(offset: [f32; 3]) -> Mesh {
    let mut vertices = Vec::new();
    for x in [-1.0, 1.0] { for y in [-1.0, 1.0] { for z in [-1.0, 1.0] {
        vertices.push([x + offset[0], y + offset[1], z + offset[2]]);
    } } }
    Mesh{vertices, faces:vec![vec![0,1,3,2],vec![4,6,7,5],vec![0,4,5,1],
        vec![2,3,7,6],vec![0,2,6,4],vec![1,5,7,3]], ..Default::default()}
}
pub fn join(meshes: &[Mesh]) -> Mesh {
    let mut out = Mesh::default();
    let mut material_map: Vec<Option<&'static str>> = Vec::new();
    let mut indices: Vec<i32> = Vec::new();
    let mut any_indices = false;
    for mesh in meshes {
        let vertex_offset = out.vertices.len() as u32;
        out.vertices.extend(&mesh.vertices);
        for face in &mesh.faces {
            out.faces.push(face.iter().map(|v| v + vertex_offset).collect());
        }
        // Material slots are unified by identity; empty slots stay empty.
        let mut remap: Vec<i32> = Vec::new();
        for slot in &mesh.materials {
            let position = material_map.iter().position(|m| m == slot)
                .unwrap_or_else(|| { material_map.push(*slot); material_map.len() - 1 });
            remap.push(position as i32);
        }
        if let Some(mesh_indices) = &mesh.material_indices {
            any_indices = true;
            for &index in mesh_indices {
                indices.push(if index >= 0 && (index as usize) < remap.len() {
                    remap[index as usize]
                } else { index }); // out-of-range indices pass through
            }
        } else {
            indices.extend(std::iter::repeat_n(0, mesh.faces.len()));
        }
        if let Some(face_sets) = &mesh.face_sets {
            out.face_sets.get_or_insert_with(Vec::new).extend(face_sets);
        }
        for (name, data) in &mesh.shape_keys {
            match out.shape_keys.iter_mut().find(|(n, _)| n == name) {
                Some((_, existing)) => existing.extend(data),
                None => {
                    let mut padded = vec![[0.0; 3]; out.vertices.len() - mesh.vertices.len()];
                    padded.extend(data);
                    out.shape_keys.push((name, padded));
                }
            }
        }
    }
    out.materials = material_map;
    // A single material needs no material_index attribute.
    out.material_indices = if any_indices && out.materials.len() > 1 { Some(indices) } else { None };
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_simple() {
        let joined = join(&[cube([0.0; 3]), cube([3.0, 0.0, 0.0])]);
        assert_eq!(joined.vertices.len(), 16);
        assert_eq!(joined.faces.len(), 12);
    }
    #[test] fn test_face_sets() {
        let mut a = cube([0.0; 3]);
        a.face_sets = Some((0..509).map(|i| if i < 2 { 1 } else { 45 }).collect());
        let mut b = cube([3.0, 0.0, 0.0]);
        b.face_sets = Some((0..509).map(|i| if i == 0 { 98 } else { 46 }).collect());
        let joined = join(&[a, b]);
        let data = joined.face_sets.unwrap();
        assert_eq!(data.len(), 1018);
        assert_eq!(data[0], 1); assert_eq!(data[1], 1); assert_eq!(data[2], 45);
        assert_eq!(data[509], 98); assert_eq!(data[529], 46);
    }
    #[test] fn test_materials_simple() {
        let mut a = cube([0.0; 3]); a.materials = vec![Some("Mat")];
        a.material_indices = Some(vec![0; 6]);
        let mut b = cube([3.0, 0.0, 0.0]); b.materials = vec![Some("Mat")];
        b.material_indices = Some(vec![0; 6]);
        let joined = join(&[a, b]);
        assert_eq!(joined.materials.len(), 1);
        assert!(joined.material_indices.is_none());
    }
    #[test] fn test_no_materials_with_indices() {
        let mut a = cube([0.0; 3]); a.material_indices = Some(vec![0; 6]);
        let mut b = cube([3.0, 0.0, 0.0]);
        b.materials = vec![None, None];
        b.material_indices = Some(vec![0, 1, 1, 700, 1, 2]);
        let joined = join(&[a, b]);
        assert_eq!(joined.materials.len(), 2);
        assert_eq!(joined.material_indices.unwrap(),
            vec![0,0,0,0,0,0, 0,1,1,700,1,2]);
    }
    #[test] fn test_materials() {
        let mut a = cube([0.0; 3]);
        a.materials = vec![Some("A"), Some("B"), Some("C")];
        a.material_indices = Some(vec![0,0,0,0,0,0]);
        let mut b = cube([3.0, 0.0, 0.0]);
        b.materials = vec![Some("B"), Some("C"), Some("D"), Some("E")];
        b.material_indices = Some(vec![0,1,2,0,1,2]);
        let mut c = cube([6.0, 0.0, 0.0]);
        c.materials = vec![Some("D"), Some("E")];
        c.material_indices = Some(vec![0,0,0,1,1,1]);
        let joined = join(&[a, b, c]);
        assert_eq!(joined.materials.len(), 5);
        assert_eq!(joined.material_indices.unwrap(),
            vec![0,0,0,0,0,0, 1,2,3,1,2,3, 3,3,3,4,4,4]);
    }
    #[test] fn test_shared_object_data() {
        let shared = cube([0.0; 3]);
        let joined = join(&[shared.clone(), shared.clone(), shared]);
        assert_eq!(joined.vertices.len(), 24);
    }
    #[test] fn test_shape_keys() {
        let mut a = cube([0.0; 3]);
        a.shape_keys = vec![("Basis", a.vertices.clone()), ("B", a.vertices.clone())];
        let mut b = cube([0.0, -3.0, 0.0]);
        b.shape_keys = vec![("Basis", b.vertices.clone()), ("B", b.vertices.clone()),
            ("C", b.vertices.clone()), ("D", b.vertices.clone()), ("E", b.vertices.clone())];
        let joined = join(&[a, b]);
        assert_eq!(joined.vertices.len(), 16);
        assert_eq!(joined.shape_keys.len(), 5);
        let key_b = &joined.shape_keys.iter().find(|(n, _)| *n == "B").unwrap().1;
        assert_eq!(key_b[0], [-1.0, -1.0, -1.0]);
        assert_eq!(key_b[13], [1.0, -4.0, 1.0]);
    }
    #[test] fn test_shape_keys_not_active() {
        let mut a = cube([0.0; 3]);
        a.shape_keys = vec![("Basis", a.vertices.clone())];
        let mut b = cube([3.0, 0.0, 0.0]);
        b.shape_keys = vec![("Basis", b.vertices.clone()), ("B", b.vertices.clone()),
            ("C", b.vertices.clone()), ("D", b.vertices.clone())];
        let joined = join(&[a, b]);
        assert_eq!(joined.vertices.len(), 16);
        assert_eq!(joined.shape_keys.len(), 4);
    }
    #[test] fn test_no_faces() {
        let mut a = cube([0.0; 3]); a.faces.clear();
        let mut b = cube([3.0, 0.0, 0.0]); b.faces.clear();
        let joined = join(&[a, b]);
        assert_eq!(joined.vertices.len(), 16);
        assert_eq!(joined.faces.len(), 0);
    }
    #[test] fn test_params() {
        let joined = join(&[cube([0.0; 3])]);
        assert!(!joined.use_remesh_preserve_volume);
    }
}
