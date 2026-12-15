//! Gathering every mesh array UV selection needs: face layout, corner
//! mappings, hidden-face flags and the active UV map.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_uvselect.cc";
pub const ORIGINAL_LINES: usize = 34;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupedSpan {
    pub offsets: Vec<i32>,
    pub indices: Vec<i32>,
}

impl GroupedSpan {
    pub fn group(&self, i: usize) -> &[i32] {
        &self.indices[self.offsets[i] as usize..self.offsets[i + 1] as usize]
    }
    pub fn groups_num(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }
}

/// Invert an index array: group item positions by held value.
pub fn build_groups_from_indices(values: &[i32], groups_num: usize) -> GroupedSpan {
    let mut offsets = vec![0i32; groups_num + 1];
    for &v in values {
        if v >= 0 && (v as usize) < groups_num {
            offsets[v as usize + 1] += 1;
        }
    }
    for i in 0..groups_num {
        offsets[i + 1] += offsets[i];
    }
    let mut indices = vec![0i32; offsets[groups_num] as usize];
    let mut cursor = offsets.clone();
    for (item, &v) in values.iter().enumerate() {
        if v >= 0 && (v as usize) < groups_num {
            indices[cursor[v as usize] as usize] = item as i32;
            cursor[v as usize] += 1;
        }
    }
    GroupedSpan { offsets, indices }
}

pub fn build_corner_to_face_map(face_offsets: &[i32]) -> Vec<i32> {
    let corners = face_offsets.last().copied().unwrap_or(0).max(0) as usize;
    let mut map = vec![-1i32; corners];
    for face in 0..face_offsets.len().saturating_sub(1) {
        for corner in face_offsets[face]..face_offsets[face + 1] {
            if corner >= 0 && (corner as usize) < corners {
                map[corner as usize] = face as i32;
            }
        }
    }
    map
}

/// Local stand-in for the source mesh data.
#[derive(Clone, Debug, Default)]
pub struct MeshUvData {
    pub verts_num: usize,
    pub edges_num: usize,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub hide_poly: Vec<bool>,
    pub active_uv_map_name: String,
    pub uv_maps: Vec<(String, Vec<[f32; 2]>)>,
}

#[derive(Clone, Debug, Default)]
pub struct UvSelectTopology {
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub corner_to_face: Vec<i32>,
    pub vert_to_corner: GroupedSpan,
    pub edge_to_corner: GroupedSpan,
    pub hide_poly: Vec<bool>,
    pub uv_map: Vec<[f32; 2]>,
}

impl UvSelectTopology {
    pub fn from_mesh(mesh: &MeshUvData) -> UvSelectTopology {
        let faces_num = mesh.face_offsets.len().saturating_sub(1);
        let mut hide_poly = mesh.hide_poly.clone();
        hide_poly.resize(faces_num, false);
        let uv_map = if mesh.active_uv_map_name.is_empty() {
            Vec::new()
        } else {
            mesh.uv_maps
                .iter()
                .find(|(name, _)| name == &mesh.active_uv_map_name)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        UvSelectTopology {
            corner_to_face: build_corner_to_face_map(&mesh.face_offsets),
            vert_to_corner: build_groups_from_indices(&mesh.corner_verts, mesh.verts_num),
            edge_to_corner: build_groups_from_indices(&mesh.corner_edges, mesh.edges_num),
            face_offsets: mesh.face_offsets.clone(),
            corner_verts: mesh.corner_verts.clone(),
            corner_edges: mesh.corner_edges.clone(),
            hide_poly,
            uv_map,
        }
    }

    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn face_corners(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face] as usize..self.face_offsets[face + 1] as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> MeshUvData {
        MeshUvData {
            verts_num: 4,
            edges_num: 4,
            face_offsets: vec![0, 4],
            corner_verts: vec![0, 1, 2, 3],
            corner_edges: vec![0, 1, 2, 3],
            hide_poly: vec![],
            active_uv_map_name: "UVMap".into(),
            uv_maps: vec![("UVMap".into(), vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]])],
        }
    }

    #[test]
    fn gathers_maps_and_uvs() {
        let t = UvSelectTopology::from_mesh(&quad());
        assert_eq!(t.faces_num(), 1);
        assert_eq!(t.corner_to_face, vec![0, 0, 0, 0]);
        assert_eq!(t.vert_to_corner.group(2), &[2]);
        assert_eq!(t.hide_poly, vec![false]);
        assert_eq!(t.uv_map.len(), 4);
    }

    #[test]
    fn no_active_uv_map_is_empty() {
        let mut m = quad();
        m.active_uv_map_name.clear();
        assert!(UvSelectTopology::from_mesh(&m).uv_map.is_empty());
    }
}
