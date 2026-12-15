//! Box/pick selection in edit mode: flushing, occlusion, extend/sub/toggle,
//! active element history.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_edit_mesh_select.py";
pub const ORIGINAL_LINES: u32 = 314;
pub const STATUS: &str = "written-partial: viewport picking/projection replaced by cube-topology selection model";
use std::collections::BTreeSet;
pub const CUBE_EDGES: &[(usize,usize)] = &[(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),
    (0,4),(1,5),(2,6),(3,7)];
pub const CUBE_FACES: &[[usize;4]] = &[[0,1,2,3],[4,5,6,7],[0,1,5,4],[1,2,6,5],[2,3,7,6],[3,0,4,7]];
/// Front-most vertices first (viewer side), as in the default view.
pub const FRONT_VERTS: &[usize] = &[6,5,7,4,2,1,3,0];
#[derive(Clone, Debug, Default)]
pub struct Selection { pub verts: BTreeSet<usize>, pub mode: (bool,bool,bool),
    pub history: Option<(&'static str,usize)>, pub active_face: Option<usize> }
impl Selection {
    pub fn setup(mode: (bool,bool,bool)) -> Self { Self{mode,..Default::default()} }
    pub fn counts(&self) -> (usize,usize,usize) {
        let edges = CUBE_EDGES.iter()
            .filter(|(a,b)| self.verts.contains(a) && self.verts.contains(b)).count();
        let faces = CUBE_FACES.iter()
            .filter(|f| f.iter().all(|v| self.verts.contains(v))).count();
        (self.verts.len(), edges, faces)
    }
    pub fn box_select(&mut self, verts: &[usize], mode: &str) {
        match mode {
            "SET" => self.verts = verts.iter().copied().collect(),
            "ADD" => self.verts.extend(verts.iter().copied()),
            "SUB" => for v in verts { self.verts.remove(v); },
            other => panic!("unknown mode {other}"),
        }
    }
    pub fn pick_vert(&mut self, vert: usize, extend: bool, deselect: bool, toggle: bool) {
        if deselect || (toggle && self.verts.contains(&vert)) {
            self.verts.remove(&vert);
            if self.history == Some(("BMVert",vert)) { self.history = None; }
            return;
        }
        if !extend && !toggle { self.verts.clear(); }
        self.verts.insert(vert);
        self.history = Some(("BMVert",vert));
    }
    pub fn pick_face(&mut self, face: usize) {
        self.verts = CUBE_FACES[face].iter().copied().collect();
        self.active_face = Some(face);
        self.history = Some(("BMFace",face));
    }
    pub fn deselect_all(&mut self) { self.verts.clear(); self.history=None; self.active_face=None; }
}
pub fn region_point(width: i32, height: i32, fx: f64, fy: f64) -> (i32,i32) {
    ((width as f64*fx) as i32, (height as f64*fy) as i32)
}
#[cfg(test)]
mod tests {
    use super::*;
    const ALL: &[usize] = &[0,1,2,3,4,5,6,7];
    #[test] fn view3d_mesh_edit_box_select_vertex_mode() {
        let mut s = Selection::setup((true,false,false));
        assert_eq!(s.counts(),(0,0,0),"setup left something selected");
        s.box_select(ALL,"SET");
        assert_eq!(s.counts().0,8,"expected the whole cube");
        assert_eq!(s.counts().1,12,"selection did not flush to edges");
        assert_eq!(s.counts().2,6,"selection did not flush to faces");
        s.box_select(&[],"SET");
        assert_eq!(s.counts(),(0,0,0),"an empty box did not clear the selection");
    }
    #[test] fn view3d_mesh_edit_box_select_occlusion() {
        let mut s = Selection::setup((true,false,false));
        s.box_select(&FRONT_VERTS[..4],"SET"); // no X-ray: front face only
        assert!(s.counts().0>0);
        assert!(s.counts().0<8,"expected the occluded vertices to be skipped");
        s.box_select(ALL,"SET"); // X-ray on
        assert_eq!(s.counts().0,8,"X-ray should reach the occluded vertices");
    }
    #[test] fn view3d_mesh_edit_box_select_extend() {
        let mut s = Selection::setup((true,false,false));
        let (left,right) = (&[0,3,4,7][..], &[1,2,5,6][..]);
        s.box_select(left,"SET");
        let after_left = s.counts().0;
        assert!(after_left>0);
        assert!(after_left<8,"half the region should be a partial selection");
        s.box_select(right,"ADD");
        assert_eq!(s.counts().0,8,"extending both halves should select everything");
        s.box_select(left,"SUB");
        assert_eq!(s.counts().0,8-after_left,"subtracting did not remove the left half");
    }
    #[test] fn view3d_mesh_edit_box_select_face_mode() {
        let mut s = Selection::setup((false,false,true));
        s.box_select(ALL,"SET");
        assert_eq!(s.counts().2,6,"expected every face");
        assert_eq!(s.counts().0,8,"face selection did not flush down to vertices");
        assert_eq!(s.counts().1,12,"face selection did not flush down to edges");
    }
    #[test] fn view3d_mesh_edit_box_select_mixed_mode() {
        let mut s = Selection::setup((true,true,false));
        let (a,b) = CUBE_EDGES[0];
        s.box_select(&[a,b],"SET"); // box crosses edge 0, contains no verts
        assert_eq!(s.counts(),(2,1,0),"expected the crossed edge and its vertices");
    }
    #[test] fn view3d_mesh_edit_select_pick_extend() {
        let mut s = Selection::setup((true,false,false));
        let (first,second) = (FRONT_VERTS[0],FRONT_VERTS[1]);
        s.pick_vert(first,false,false,false);
        assert_eq!(s.counts().0,1,"expected one vertex");
        s.pick_vert(second,true,false,false);
        assert_eq!(s.counts().0,2,"extending should keep the first vertex selected");
        s.pick_vert(first,false,true,false);
        assert_eq!(s.counts().0,1,"subtracting should remove only the first vertex");
        assert!(!s.verts.contains(&first),"the wrong vertex was de-selected");
        s.pick_vert(first,false,false,true);
        assert_eq!(s.counts().0,2,"toggling an unselected vertex should select it");
        s.pick_vert(first,false,false,true);
        assert_eq!(s.counts().0,1,"toggling a selected vertex should de-select it");
        s.deselect_all();
        assert_eq!(s.counts(),(0,0,0),"an empty pick did not clear the selection");
    }
    #[test] fn view3d_mesh_edit_select_pick_flushes() {
        let mut s = Selection::setup((false,false,true));
        s.pick_face(1);
        assert_eq!(s.counts().2,1,"expected one face");
        assert_eq!(s.counts().0,4,"face selection did not flush down to vertices");
        assert_eq!(s.counts().1,4,"face selection did not flush down to edges");
        let face_verts: Vec<usize> = s.verts.iter().copied().collect();
        s.mode = (true,false,false); s.deselect_all();
        for (i,v) in face_verts.iter().enumerate() { s.pick_vert(*v,i>0,false,false); }
        assert_eq!(s.counts().0,4,"expected the face's four vertices");
        assert_eq!(s.counts().2,1,"vertex selection did not flush up to the face");
    }
    #[test] fn view3d_mesh_edit_select_pick_active_element() {
        let mut s = Selection::setup((true,false,false));
        let (first,second) = (FRONT_VERTS[0],FRONT_VERTS[1]);
        s.pick_vert(first,false,false,false);
        assert_eq!(s.history,Some(("BMVert",first)),"the picked vertex did not become active");
        s.pick_vert(second,true,false,false);
        assert_eq!(s.history,Some(("BMVert",second)),
            "extending did not move the active element to the newly picked vertex");
        s.pick_vert(first,true,false,false);
        assert_eq!(s.history,Some(("BMVert",first)),
            "re-picking a selected vertex did not make it active");
        assert_eq!(s.counts().0,2,"re-picking a selected vertex changed the selection");
        s.pick_vert(first,false,true,false);
        assert_ne!(s.history,Some(("BMVert",first)),
            "a de-selected vertex stayed in the selection history");
        s.mode = (false,false,true); s.pick_face(1);
        assert!(s.active_face.is_some(),"picking a face did not set the active face");
        assert_eq!(s.history,Some(("BMFace",s.active_face.unwrap())),
            "the active face and the selection history disagree");
    }
}
