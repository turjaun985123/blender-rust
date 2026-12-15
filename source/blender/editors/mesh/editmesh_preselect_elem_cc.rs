//! Element preselection preview (`EditMesh_PreSelElem`), mirroring
//! `editmesh_preselect_elem.cc`: hovered vert/edge/face becomes preview
//! lines/points, plus Poly Build preview triangles/lines whose colour
//! follows the preview action (transform / create / delete).

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_preselect_elem.cc";
pub const ORIGINAL_LINES: u32 = 422;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn mid(self, o: Self) -> Self {
        Self([(self.0[0] + o.0[0]) * 0.5, (self.0[1] + o.0[1]) * 0.5,
              (self.0[2] + o.0[2]) * 0.5])
    }
    pub fn centroid(points: &[Vec3]) -> Self {
        let mut s = [0.0f32; 3];
        for p in points { for i in 0..3 { s[i] += p.0[i]; } }
        let n = points.len().max(1) as f32;
        Self([s[0] / n, s[1] / n, s[2] / n])
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreSelPreviewAction {
    #[default] Transform, Create, Delete, Dissolve,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreselectColor { Polygons, LinesOrPoints, Delete }
impl PreselectColor {
    /// Theme colour slot name used by the IMM draw.
    pub fn theme_name(self) -> &'static str {
        match self {
            PreselectColor::Polygons => "TH_PREVIEW_POLYGON",
            PreselectColor::LinesOrPoints => "TH_PREVIEW_EDGE",
            PreselectColor::Delete => "TH_PREVIEW_DELETE",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>, pub edges: Vec<(usize, usize)>,
    pub faces: Vec<Vec<usize>>, // vert loops
}
impl Mesh {
    pub fn vert_edges(&self, v: usize) -> Vec<usize> {
        self.edges.iter().enumerate()
            .filter(|(_, e)| e.0 == v || e.1 == v).map(|(i, _)| i).collect()
    }
    pub fn vert_faces(&self, v: usize) -> Vec<usize> {
        self.faces.iter().enumerate().filter(|(_, f)| f.contains(&v))
            .map(|(i, _)| i).collect()
    }
}

#[derive(Clone, Debug, Default)]
pub struct EditMeshPreSelElem {
    pub edges: Vec<[Vec3; 2]>, pub verts: Vec<Vec3>,
    pub preview_tris: Vec<[Vec3; 3]>, pub preview_lines: Vec<[Vec3; 2]>,
    pub preview_action: PreSelPreviewAction,
}
impl EditMeshPreSelElem {
    pub fn create() -> Self {
        Self { preview_action: PreSelPreviewAction::Transform, ..Default::default() }
    }
    pub fn action_set(&mut self, a: PreSelPreviewAction) { self.preview_action = a; }
    pub fn action_get(&self) -> PreSelPreviewAction { self.preview_action }
    pub fn preview_clear(&mut self) {
        self.preview_tris.clear(); self.preview_lines.clear();
    }
    pub fn clear(&mut self) {
        self.edges.clear(); self.verts.clear(); self.preview_clear();
    }
    pub fn destroy(self) {}
    pub fn is_empty(&self) -> bool {
        self.edges.is_empty() && self.verts.is_empty()
            && self.preview_tris.is_empty() && self.preview_lines.is_empty()
    }
    /// Colour choice for the draw, by preview action.
    pub fn draw_colors(&self) -> (PreselectColor, PreselectColor) {
        match self.preview_action {
            PreSelPreviewAction::Delete | PreSelPreviewAction::Dissolve =>
                (PreselectColor::Delete, PreselectColor::Delete),
            _ => (PreselectColor::Polygons, PreselectColor::LinesOrPoints),
        }
    }
    pub fn draw(&self, m: &[[f32; 4]; 4]) -> DrawBatch {
        let xf = |p: Vec3| Vec3([
            m[0][0] * p.0[0] + m[0][1] * p.0[1] + m[0][2] * p.0[2] + m[0][3],
            m[1][0] * p.0[0] + m[1][1] * p.0[1] + m[1][2] * p.0[2] + m[1][3],
            m[2][0] * p.0[0] + m[2][1] * p.0[1] + m[2][2] * p.0[2] + m[2][3]]);
        DrawBatch {
            edges: self.edges.iter().map(|s| [xf(s[0]), xf(s[1])]).collect(),
            verts: self.verts.iter().map(|&v| xf(v)).collect(),
            tris: self.preview_tris.iter()
                .map(|t| [xf(t[0]), xf(t[1]), xf(t[2])]).collect(),
            lines: self.preview_lines.iter().map(|s| [xf(s[0]), xf(s[1])]).collect(),
            colors: self.draw_colors(),
        }
    }
}
#[derive(Clone, Debug)]
pub struct DrawBatch {
    pub edges: Vec<[Vec3; 2]>, pub verts: Vec<Vec3>,
    pub tris: Vec<[Vec3; 3]>, pub lines: Vec<[Vec3; 2]>,
    pub colors: (PreselectColor, PreselectColor),
}

pub fn vcos_get(mesh: &Mesh, v: usize, cage: Option<&[Vec3]>) -> Vec3 {
    cage.and_then(|c| c.get(v).copied()).unwrap_or(mesh.verts[v])
}
pub fn vcos_get_pair(mesh: &Mesh, v: [usize; 2], cage: Option<&[Vec3]>) -> [Vec3; 2] {
    [vcos_get(mesh, v[0], cage), vcos_get(mesh, v[1], cage)]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elem { Vert(usize), Edge(usize), Face(usize) }

pub fn update_from_vert(psel: &mut EditMeshPreSelElem, mesh: &Mesh, v: usize,
    cage: Option<&[Vec3]>) {
    psel.verts = vec![vcos_get(mesh, v, cage)];
    psel.edges = mesh.vert_edges(v).iter().map(|&e| {
        let (a, b) = mesh.edges[e]; vcos_get_pair(mesh, [a, b], cage)
    }).collect();
}
pub fn update_from_edge(psel: &mut EditMeshPreSelElem, mesh: &Mesh, e: usize,
    cage: Option<&[Vec3]>) {
    let (a, b) = mesh.edges[e];
    psel.edges = vec![vcos_get_pair(mesh, [a, b], cage)];
    psel.verts = vec![vcos_get(mesh, a, cage), vcos_get(mesh, b, cage)];
}
pub fn update_from_face(psel: &mut EditMeshPreSelElem, mesh: &Mesh, f: usize,
    cage: Option<&[Vec3]>) {
    let lp = &mesh.faces[f];
    psel.verts = lp.iter().map(|&v| vcos_get(mesh, v, cage)).collect();
    psel.edges = (0..lp.len()).map(|i| {
        vcos_get_pair(mesh, [lp[i], lp[(i + 1) % lp.len()]], cage)
    }).collect();
}

/// Preview triangle fanning from a hovered vert to its incident face
/// edges (Poly Build face creation preview).
pub fn update_preview_triangle_from_vert(psel: &mut EditMeshPreSelElem,
    mesh: &Mesh, v: usize, cursor: Vec3, cage: Option<&[Vec3]>) {
    psel.preview_clear();
    let vc = vcos_get(mesh, v, cage);
    psel.preview_lines.push([vc, cursor]);
    for &f in &mesh.vert_faces(v) {
        let lp = &mesh.faces[f];
        if let Some(i) = lp.iter().position(|&x| x == v) {
            let prev = vcos_get(mesh, lp[(i + lp.len() - 1) % lp.len()], cage);
            let next = vcos_get(mesh, lp[(i + 1) % lp.len()], cage);
            psel.preview_tris.push([prev, vc, cursor]);
            psel.preview_tris.push([vc, next, cursor]);
        }
    }
}
/// Preview triangle inside a hovered face: cursor + nearest edge.
pub fn update_preview_triangle_from_face(psel: &mut EditMeshPreSelElem,
    mesh: &Mesh, f: usize, cursor: Vec3, cage: Option<&[Vec3]>) {
    psel.preview_clear();
    let lp = &mesh.faces[f];
    let centre = Vec3::centroid(
        &lp.iter().map(|&v| vcos_get(mesh, v, cage)).collect::<Vec<_>>());
    for i in 0..lp.len() {
        let a = vcos_get(mesh, lp[i], cage);
        let b = vcos_get(mesh, lp[(i + 1) % lp.len()], cage);
        psel.preview_tris.push([a, b, cursor]);
        psel.preview_lines.push([a.mid(b), centre]);
    }
}
/// Preview triangle from a hovered edge to the cursor.
pub fn update_preview_triangle_from_edge(psel: &mut EditMeshPreSelElem,
    mesh: &Mesh, e: usize, cursor: Vec3, cage: Option<&[Vec3]>) {
    psel.preview_clear();
    let (a, b) = mesh.edges[e];
    let (va, vb) = (vcos_get(mesh, a, cage), vcos_get(mesh, b, cage));
    psel.preview_tris.push([va, vb, cursor]);
    psel.preview_lines.push([va, cursor]);
    psel.preview_lines.push([vb, cursor]);
}

pub fn edbm_preselect_elem_update_from_single(psel: &mut EditMeshPreSelElem,
    mesh: &Mesh, elem: Option<Elem>, cage: Option<&[Vec3]>) {
    psel.clear();
    match elem {
        Some(Elem::Vert(v)) => update_from_vert(psel, mesh, v, cage),
        Some(Elem::Edge(e)) => update_from_edge(psel, mesh, e, cage),
        Some(Elem::Face(f)) => update_from_face(psel, mesh, f, cage),
        None => {}
    }
}
pub fn edbm_preselect_elem_update_preview(psel: &mut EditMeshPreSelElem,
    mesh: &Mesh, elem: Option<Elem>, cursor: Vec3, cage: Option<&[Vec3]>) {
    match elem {
        Some(Elem::Vert(v)) => update_preview_triangle_from_vert(psel, mesh, v, cursor, cage),
        Some(Elem::Edge(e)) => update_preview_triangle_from_edge(psel, mesh, e, cursor, cage),
        Some(Elem::Face(f)) => update_preview_triangle_from_face(psel, mesh, f, cursor, cage),
        None => psel.preview_clear(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> Mesh {
        Mesh { verts: vec![Vec3([0.0, 0.0, 0.0]), Vec3([1.0, 0.0, 0.0]),
                Vec3([1.0, 1.0, 0.0]), Vec3([0.0, 1.0, 0.0])],
            edges: vec![(0, 1), (1, 2), (2, 3), (3, 0)],
            faces: vec![vec![0, 1, 2, 3]] }
    }
    #[test]
    fn update_from_each_elem() {
        let m = quad();
        let mut p = EditMeshPreSelElem::create();
        edbm_preselect_elem_update_from_single(&mut p, &m, Some(Elem::Face(0)), None);
        assert_eq!(p.edges.len(), 4);
        assert_eq!(p.verts.len(), 4);
        edbm_preselect_elem_update_from_single(&mut p, &m, Some(Elem::Vert(0)), None);
        assert_eq!(p.edges.len(), 2);
        edbm_preselect_elem_update_from_single(&mut p, &m, None, None);
        assert!(p.is_empty());
    }
    #[test]
    fn preview_and_delete_colour() {
        let m = quad();
        let mut p = EditMeshPreSelElem::create();
        edbm_preselect_elem_update_preview(&mut p, &m, Some(Elem::Edge(0)),
            Vec3([0.5, -1.0, 0.0]), None);
        assert_eq!(p.preview_tris.len(), 1);
        assert_eq!(p.preview_lines.len(), 2);
        p.action_set(PreSelPreviewAction::Delete);
        assert_eq!(p.draw_colors().0, PreselectColor::Delete);
    }
}
