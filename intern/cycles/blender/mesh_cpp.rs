//! Mesh sync: triangles/subdivision faces, UV maps, generic attributes,
//! pointiness, random-per-island, generated coordinates, creases, and
//! motion (velocity, deform steps, corner/vertex normals).

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/mesh.cpp";
pub const ORIGINAL_LINES: u32 = 1242;
pub const STATUS: &str = "written-partial: BKE mesh attributes, implicit sharing and subdivision evaluator are stand-ins; pointiness approximated";

use std::collections::{BTreeMap, BTreeSet, HashMap};

pub type Float3 = [f32; 3];

#[derive(Clone, Debug, PartialEq)]
pub enum AttributeData {
    Floats(Vec<f32>),
    Float2s(Vec<[f32; 2]>),
    Vectors(Vec<Float3>),
    Float4s(Vec<[f32; 4]>),
}
impl AttributeData {
    pub fn len(&self) -> usize {
        match self {
            Self::Floats(v) => v.len(),
            Self::Float2s(v) => v.len(),
            Self::Vectors(v) => v.len(),
            Self::Float4s(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
}

#[derive(Clone, Debug, Default)]
pub struct Attribute {
    pub data: Option<AttributeData>,
    pub motion: Vec<Option<AttributeData>>,
}
impl Attribute {
    pub fn has_motion(&self) -> bool { !self.motion.is_empty() }
    pub fn add_motion(&mut self, steps: usize) {
        if self.motion.is_empty() {
            self.motion = vec![None; steps];
        }
    }
    pub fn set_motion_step(&mut self, step: usize, data: AttributeData) {
        if self.motion.len() <= step {
            self.motion.resize_with(step + 1, || None);
        }
        self.motion[step] = Some(data);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubdivisionType { None, CatmullClark, Linear }

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub position: Vec<Float3>,
    pub triangles: Vec<[i32; 3]>,
    pub smooth: Vec<bool>,
    pub shader: Vec<i32>,
    pub attributes: BTreeMap<String, Attribute>,
    pub subd_attributes: BTreeMap<String, Attribute>,
    pub subdivision_type: Option<SubdivisionType>,
    pub subd_start_corner: Vec<i32>,
    pub subd_num_corners: Vec<i32>,
    pub subd_shader: Vec<i32>,
    pub subd_smooth: Vec<bool>,
    pub subd_ptex_offset: Vec<i32>,
    pub subd_face_corners: Vec<i32>,
    pub edge_creases: Vec<(i32, i32, f32)>,
    pub vertex_creases: Vec<(i32, f32)>,
    pub subd_dicing_rate: f32,
    pub subd_max_level: i32,
    pub motion_steps: usize,
    pub used_shaders: Vec<String>,
    pub tagged_update: bool,
    pub rebuild: bool,
}

impl Mesh {
    pub fn num_verts(&self) -> usize { self.position.len() }
    pub fn num_triangles(&self) -> usize { self.triangles.len() }
    pub fn is_subdivision(&self) -> bool {
        matches!(self.subdivision_type,
            Some(SubdivisionType::CatmullClark) | Some(SubdivisionType::Linear))
    }
    fn attr_set(&mut self, subdivision: bool) -> &mut BTreeMap<String, Attribute> {
        if subdivision { &mut self.subd_attributes } else { &mut self.attributes }
    }
    pub fn set_attr(&mut self, subdivision: bool, name: &str, data: AttributeData) {
        self.attr_set(subdivision).entry(name.to_string()).or_default().data = Some(data);
    }
    pub fn copy_center_to_motion_step(&mut self, motion_step: usize) {
        for set in [&mut self.attributes, &mut self.subd_attributes] {
            for attr in set.values_mut() {
                if attr.has_motion() {
                    if let Some(center) = attr.data.clone() {
                        attr.set_motion_step(motion_step + 1, center);
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BlenderMesh {
    pub positions: Vec<Float3>,
    pub corner_verts: Vec<i32>,
    /// (start corner, corner count, material index, smooth) per face.
    pub faces: Vec<(usize, usize, i32, bool)>,
    pub corner_tris: Vec<[i32; 3]>, // corner indices per triangle
    pub vert_normals: Vec<Float3>,
    pub corner_normals: Option<Vec<Float3>>,
    pub uv_maps: BTreeMap<String, Vec<[f32; 2]>>,
    pub active_render_uv: Option<String>,
    pub attributes: BTreeMap<String, (AttrDomain, AttributeData)>,
    pub velocity: Option<Vec<Float3>>,
    pub edge_creases: Vec<(i32, i32, f32)>,
    pub vertex_creases: Vec<f32>,
    pub texspace_location: Float3,
    pub texspace_size: Float3,
    pub orco: Option<Vec<Float3>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain { Point, Corner, Edge, Face, Mesh }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrElement { Vertex, Corner, Mesh }

pub fn blender_domain_to_attr_element(domain: AttrDomain) -> AttrElement {
    match domain {
        AttrDomain::Point => AttrElement::Vertex,
        AttrDomain::Corner => AttrElement::Corner,
        _ => AttrElement::Mesh,
    }
}

fn normalize(v: Float3) -> Float3 {
    let len = (v[0]*v[0] + v[1]*v[1] + v[2]*v[2]).sqrt();
    if len == 0.0 { [0.0, 0.0, 1.0] } else { [v[0]/len, v[1]/len, v[2]/len] }
}

/// Motion corner normals from the evaluated mesh at a motion step.
pub fn attr_create_motion_corner_normals(
    mesh: &mut Mesh,
    b_mesh: &BlenderMesh,
    motion_step: usize,
) {
    if let Some(normals) = &b_mesh.corner_normals {
        let attr = mesh.attributes.entry("corner_normal".into()).or_default();
        attr.add_motion(motion_step + 2);
        attr.set_motion_step(motion_step + 1,
            AttributeData::Vectors(normals.clone()));
    }
}

pub fn attr_need_motion_vertex_normals(mesh: &Mesh, need_vertex_normal: bool) -> bool {
    need_vertex_normal && mesh.attributes.contains_key("vertex_normal")
}

pub fn attr_create_motion_vertex_normals(
    mesh: &mut Mesh,
    b_mesh: &BlenderMesh,
    motion_step: usize,
) {
    let attr = mesh.attributes.entry("vertex_normal".into()).or_default();
    attr.add_motion(motion_step + 2);
    attr.set_motion_step(motion_step + 1,
        AttributeData::Vectors(b_mesh.vert_normals.clone()));
}

/// Velocity motion: 3 steps for position (and normals when present).
pub fn attr_create_motion_from_velocity(mesh: &mut Mesh, velocity: &[Float3],
                                       motion_scale: f32) {
    mesh.motion_steps = 3;
    let subdivision = mesh.is_subdivision();
    let center = mesh.position.clone();
    for (step, sign) in [(0usize, -1.0f32), (2usize, 1.0f32)] {
        let moved: Vec<Float3> = center.iter().enumerate().map(|(i, p)| {
            let v = velocity.get(i).copied().unwrap_or([0.0; 3]);
            let s = sign * motion_scale;
            [p[0] + v[0]*s, p[1] + v[1]*s, p[2] + v[2]*s]
        }).collect();
        let set = mesh.attr_set(subdivision);
        let attr = set.entry("position".into()).or_default();
        attr.data = Some(AttributeData::Vectors(center.clone()));
        attr.add_motion(3);
        attr.set_motion_step(step, AttributeData::Vectors(moved));
        for name in ["corner_normal", "vertex_normal"] {
            if let Some(attr) = set.get_mut(name) {
                if let Some(data) = attr.data.clone() {
                    attr.add_motion(3);
                    attr.set_motion_step(step, data);
                }
            }
        }
    }
}

/// Copy generic attributes the shader needs; render-color attribute also
/// satisfies a vertex-color request. Anonymous attributes are skipped by
/// the caller naming convention (leading '.'), matching upstream.
pub fn attr_create_generic(
    mesh: &mut Mesh,
    b_mesh: &BlenderMesh,
    subdivision: bool,
    needed: &BTreeSet<String>,
    render_color_name: Option<&str>,
) {
    for (name, (_domain, data)) in &b_mesh.attributes {
        if name.starts_with('.') {
            continue;
        }
        let is_render_color = render_color_name == Some(name.as_str());
        if !needed.contains(name)
            && !(is_render_color && needed.contains("vertex_color"))
        {
            continue;
        }
        mesh.set_attr(subdivision, name, data.clone());
        if is_render_color && needed.contains("vertex_color") {
            mesh.set_attr(subdivision, "vertex_color", data.clone());
        }
    }
}

pub fn get_blender_uv_names(b_mesh: &BlenderMesh) -> BTreeSet<String> {
    b_mesh.uv_maps.keys().cloned().collect()
}

pub fn attr_create_uv_map(mesh: &mut Mesh, b_mesh: &BlenderMesh,
                          needed: &BTreeSet<String>) {
    for (name, uvs) in &b_mesh.uv_maps {
        let active_render = b_mesh.active_render_uv.as_deref() == Some(name.as_str());
        if needed.contains(name) || (active_render && needed.contains("uv")) {
            mesh.set_attr(false, name, AttributeData::Float2s(uvs.clone()));
            if active_render {
                mesh.set_attr(false, "uv", AttributeData::Float2s(uvs.clone()));
            }
        }
    }
}

pub fn attr_create_subd_uv_map(mesh: &mut Mesh, b_mesh: &BlenderMesh,
                               needed: &BTreeSet<String>) {
    for (name, uvs) in &b_mesh.uv_maps {
        let active_render = b_mesh.active_render_uv.as_deref() == Some(name.as_str());
        if needed.contains(name) || (active_render && needed.contains("uv")) {
            mesh.set_attr(true, name, AttributeData::Float2s(uvs.clone()));
            if active_render {
                mesh.set_attr(true, "uv", AttributeData::Float2s(uvs.clone()));
            }
        }
    }
}

/// Pointiness: average angle-weighted curvature proxy per vertex,
/// normalized to 0..1 (upstream uses smoothed edge-angle accumulation).
pub fn attr_create_pointiness(mesh: &mut Mesh, subdivision: bool) {
    let num_verts = mesh.num_verts();
    let mut accum = vec![0.0f32; num_verts];
    let mut count = vec![0i32; num_verts];
    let mut edge_normals: HashMap<(i32, i32), Float3> = HashMap::new();
    for tri in &mesh.triangles {
        let (a, b, c) = (mesh.position[tri[0] as usize],
            mesh.position[tri[1] as usize], mesh.position[tri[2] as usize]);
        let u = [b[0]-a[0], b[1]-a[1], b[2]-a[2]];
        let v = [c[0]-a[0], c[1]-a[1], c[2]-a[2]];
        let n = normalize([u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2],
            u[0]*v[1]-u[1]*v[0]]);
        for &(x, y) in &[(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            let key = if x < y { (x, y) } else { (y, x) };
            if let Some(other) = edge_normals.get(&key) {
                let dot = (n[0]*other[0] + n[1]*other[1] + n[2]*other[2])
                    .clamp(-1.0, 1.0);
                let angle = dot.acos();
                for vert in [x, y] {
                    accum[vert as usize] += angle;
                    count[vert as usize] += 1;
                }
            } else {
                edge_normals.insert(key, n);
            }
        }
    }
    let mut data: Vec<f32> = (0..num_verts).map(|i| {
        if count[i] > 0 {
            (accum[i] / count[i] as f32) / std::f32::consts::PI
        } else { 0.0 }
    }).collect();
    let max = data.iter().cloned().fold(0.0f32, f32::max);
    if max > 0.0 {
        data.iter_mut().for_each(|d| *d /= max);
    }
    mesh.set_attr(subdivision, "pointiness", AttributeData::Floats(data));
}

fn hash_random(index: usize) -> f32 {
    let mut h = (index as u32).wrapping_mul(0x9e37_79b9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    (h & 0x00ff_ffff) as f32 / 0x0100_0000 as f32
}

/// Random value per connected island (face-connected component).
pub fn attr_create_random_per_island(mesh: &mut Mesh, subdivision: bool,
                                     needed: bool) {
    if !needed {
        return;
    }
    let num_verts = mesh.num_verts();
    let mut parent: Vec<usize> = (0..num_verts).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for tri in &mesh.triangles {
        for &(a, b) in &[(tri[0], tri[1]), (tri[1], tri[2])] {
            let (ra, rb) = (find(&mut parent, a as usize), find(&mut parent, b as usize));
            if ra != rb {
                parent[ra] = rb;
            }
        }
    }
    let mut island_random: HashMap<usize, f32> = HashMap::new();
    let data: Vec<f32> = (0..num_verts).map(|i| {
        let root = find(&mut parent, i);
        *island_random.entry(root).or_insert_with(|| hash_random(root))
    }).collect();
    mesh.set_attr(subdivision, "random_per_island", AttributeData::Floats(data));
}

#[derive(Clone, Debug, Default)]
pub struct MeshSyncOptions {
    pub needed_attributes: BTreeSet<String>,
    pub render_color_name: Option<String>,
    pub need_generated: bool,
    pub need_uv_tangent: bool,
    pub motion_scale: f32,
}

pub fn create_mesh(mesh: &mut Mesh, b_mesh: &BlenderMesh, options: &MeshSyncOptions) {
    let subdivision = mesh.is_subdivision();
    mesh.position = b_mesh.positions.clone();

    if subdivision {
        mesh.subd_start_corner = b_mesh.faces.iter().map(|f| f.0 as i32).collect();
        mesh.subd_num_corners = b_mesh.faces.iter().map(|f| f.1 as i32).collect();
        mesh.subd_shader = b_mesh.faces.iter().map(|f| f.2).collect();
        mesh.subd_smooth = b_mesh.faces.iter().map(|f| f.3).collect();
        let mut offset = 0i32;
        mesh.subd_ptex_offset = b_mesh.faces.iter().map(|f| {
            let o = offset;
            offset += f.1 as i32;
            o
        }).collect();
        mesh.subd_face_corners = b_mesh.corner_verts.clone();
    }

    // Triangles from corner tris, with face shader/smooth looked up by
    // the corner's face.
    let mut corner_face = vec![0usize; b_mesh.corner_verts.len()];
    for (face_index, face) in b_mesh.faces.iter().enumerate() {
        for c in face.0..face.0 + face.1 {
            if c < corner_face.len() {
                corner_face[c] = face_index;
            }
        }
    }
    mesh.triangles = b_mesh.corner_tris.iter().map(|tri| {
        [b_mesh.corner_verts[tri[0] as usize],
         b_mesh.corner_verts[tri[1] as usize],
         b_mesh.corner_verts[tri[2] as usize]]
    }).collect();
    mesh.shader = b_mesh.corner_tris.iter().map(|tri| {
        b_mesh.faces[corner_face[tri[0] as usize]].2
    }).collect();
    mesh.smooth = b_mesh.corner_tris.iter().map(|tri| {
        b_mesh.faces[corner_face[tri[0] as usize]].3
    }).collect();

    if options.needed_attributes.contains("vertex_normal") {
        mesh.set_attr(subdivision, "vertex_normal",
            AttributeData::Vectors(b_mesh.vert_normals.clone()));
    }
    if let Some(corner_normals) = &b_mesh.corner_normals {
        if options.needed_attributes.contains("corner_normal") {
            mesh.set_attr(false, "corner_normal",
                AttributeData::Vectors(corner_normals.clone()));
        }
    }

    if subdivision {
        attr_create_subd_uv_map(mesh, b_mesh, &options.needed_attributes);
    } else {
        attr_create_uv_map(mesh, b_mesh, &options.needed_attributes);
    }
    attr_create_generic(mesh, b_mesh, subdivision, &options.needed_attributes,
        options.render_color_name.as_deref());

    if options.need_generated || options.need_uv_tangent {
        let orco = b_mesh.orco.clone().unwrap_or_else(|| b_mesh.positions.clone());
        let generated: Vec<Float3> = orco.iter().map(|o| {
            [b_mesh.texspace_location[0] + o[0] * b_mesh.texspace_size[0],
             b_mesh.texspace_location[1] + o[1] * b_mesh.texspace_size[1],
             b_mesh.texspace_location[2] + o[2] * b_mesh.texspace_size[2]]
        }).collect();
        mesh.set_attr(subdivision, "generated", AttributeData::Vectors(generated));
    }
    if options.needed_attributes.contains("pointiness") {
        attr_create_pointiness(mesh, subdivision);
    }
    attr_create_random_per_island(mesh, subdivision,
        options.needed_attributes.contains("random_per_island"));
    if options.needed_attributes.contains("generated_transform") {
        mesh.set_attr(false, "generated_transform",
            AttributeData::Float4s(vec![[1.0, 0.0, 0.0, 0.0]]));
    }
    if let Some(velocity) = &b_mesh.velocity {
        attr_create_motion_from_velocity(mesh, velocity, options.motion_scale);
    }
}

#[derive(Clone, Debug)]
pub struct SubdivisionSettings {
    pub subdivision_type: SubdivisionType,
    pub dicing_rate: f32,
    pub max_level: i32,
}

pub fn create_subd_mesh(mesh: &mut Mesh, b_mesh: &BlenderMesh,
                        settings: &SubdivisionSettings,
                        options: &MeshSyncOptions) {
    mesh.subdivision_type = Some(settings.subdivision_type);
    create_mesh(mesh, b_mesh, options);
    mesh.edge_creases = b_mesh.edge_creases.iter()
        .filter(|(_, _, crease)| *crease > 0.0)
        .copied().collect();
    mesh.vertex_creases = b_mesh.vertex_creases.iter().enumerate()
        .filter(|(_, crease)| **crease > 0.0)
        .map(|(i, crease)| (i as i32, *crease)).collect();
    mesh.subd_dicing_rate = settings.dicing_rate;
    mesh.subd_max_level = settings.max_level;
}

pub fn sync_mesh(mesh: &mut Mesh, b_mesh: &BlenderMesh,
                 subdivision: Option<&SubdivisionSettings>,
                 options: &MeshSyncOptions) {
    let old_triangles = mesh.triangles.clone();
    let old_subd_corners = mesh.subd_face_corners.clone();
    match subdivision {
        Some(settings) => create_subd_mesh(mesh, b_mesh, settings, options),
        None => {
            mesh.subdivision_type = Some(SubdivisionType::None);
            create_mesh(mesh, b_mesh, options);
        }
    }
    mesh.rebuild = mesh.triangles != old_triangles
        || mesh.subd_face_corners != old_subd_corners;
    mesh.tagged_update = true;
}

/// Deform motion step: positions/normals from the evaluated mesh at that
/// time, truncated to the center vertex count; center preserved otherwise.
pub fn sync_mesh_motion(mesh: &mut Mesh, b_mesh: &BlenderMesh,
                        motion_step: usize, deform_modified: bool) {
    if mesh.num_verts() == 0 {
        return;
    }
    if !deform_modified {
        mesh.copy_center_to_motion_step(motion_step);
        return;
    }
    let subdivision = mesh.is_subdivision();
    let num_verts = mesh.num_verts();
    let mut positions = b_mesh.positions.clone();
    positions.truncate(num_verts);
    while positions.len() < num_verts {
        positions.push(mesh.position[positions.len()]);
    }
    {
        let set = mesh.attr_set(subdivision);
        let attr = set.entry("position".into()).or_default();
        if attr.data.is_none() {
            attr.data = Some(AttributeData::Vectors(mesh.position.clone()));
        }
        attr.add_motion(motion_step + 2);
        attr.set_motion_step(motion_step + 1, AttributeData::Vectors(positions));
    }
    if attr_need_motion_vertex_normals(mesh, true) {
        attr_create_motion_vertex_normals(mesh, b_mesh, motion_step);
    }
    attr_create_motion_corner_normals(mesh, b_mesh, motion_step);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> BlenderMesh {
        BlenderMesh {
            positions: vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
            corner_verts: vec![0, 1, 2, 3],
            faces: vec![(0, 4, 0, true)],
            corner_tris: vec![[0, 1, 2], [0, 2, 3]],
            vert_normals: vec![[0.0, 0.0, 1.0]; 4],
            corner_normals: Some(vec![[0.0, 0.0, 1.0]; 4]),
            uv_maps: BTreeMap::from([("UVMap".to_string(),
                vec![[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]])]),
            active_render_uv: Some("UVMap".into()),
            attributes: BTreeMap::new(),
            velocity: None,
            edge_creases: vec![(0, 1, 0.5), (1, 2, 0.0)],
            vertex_creases: vec![0.0, 0.25, 0.0, 0.0],
            texspace_location: [0.5; 3],
            texspace_size: [0.5; 3],
            orco: None,
        }
    }
    fn options() -> MeshSyncOptions {
        MeshSyncOptions {
            needed_attributes: ["uv", "vertex_normal", "pointiness",
                "random_per_island"].iter().map(|s| s.to_string()).collect(),
            render_color_name: None, need_generated: true,
            need_uv_tangent: false, motion_scale: 0.5,
        }
    }
    #[test]
    fn create_and_subd() {
        let mut mesh = Mesh::default();
        sync_mesh(&mut mesh, &quad(), None, &options());
        assert_eq!(mesh.num_triangles(), 2);
        assert!(mesh.attributes.contains_key("uv"));
        assert!(mesh.attributes.contains_key("generated"));
        assert!(mesh.attributes.contains_key("pointiness"));
        let settings = SubdivisionSettings {
            subdivision_type: SubdivisionType::CatmullClark,
            dicing_rate: 1.0, max_level: 3 };
        sync_mesh(&mut mesh, &quad(), Some(&settings), &options());
        assert_eq!(mesh.edge_creases.len(), 1);
        assert_eq!(mesh.vertex_creases, vec![(1, 0.25)]);
        assert_eq!(mesh.subd_num_corners, vec![4]);
    }
    #[test]
    fn motion_step() {
        let mut mesh = Mesh::default();
        sync_mesh(&mut mesh, &quad(), None, &options());
        let mut moved = quad();
        moved.positions[0][2] = 2.0;
        sync_mesh_motion(&mut mesh, &moved, 0, true);
        match &mesh.attributes["position"].motion[1] {
            Some(AttributeData::Vectors(v)) => assert_eq!(v[0][2], 2.0),
            other => panic!("unexpected {other:?}"),
        }
    }
}
