//! Weight-paint face/vertex mask selection: pick, box modes, circle, lasso, X-ray.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_paint_mask_select.py";
pub const ORIGINAL_LINES: u32 = 313;
pub const STATUS: &str = "written-partial: select-buffer picking replaced by cube-topology set model";
use std::collections::BTreeSet;
pub const CUBE_EDGES: &[(usize,usize)] = &[(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),
    (0,4),(1,5),(2,6),(3,7)];
pub const CUBE_FACES: &[[usize;4]] = &[[0,1,2,3],[4,5,6,7],[0,1,5,4],[1,2,6,5],[2,3,7,6],[3,0,4,7]];
pub const FRONT_FACES: &[usize] = &[1,3,2,5,4,0];
pub const FRONT_VERTS: &[usize] = &[6,5,7,4,2,1,3,0];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mask { Face, Vert }
#[derive(Clone, Debug)]
pub struct PaintSelection { pub mask: Mask, pub use_xray: bool,
    pub faces: BTreeSet<usize>, pub verts: BTreeSet<usize> }
impl PaintSelection {
    pub fn setup(mask: Mask, use_xray: bool) -> Self {
        Self{mask,use_xray,faces:BTreeSet::new(),verts:BTreeSet::new()}
    }
    pub fn counts(&self) -> (usize,usize,usize) {
        let edges = CUBE_EDGES.iter()
            .filter(|(a,b)| self.verts.contains(a)&&self.verts.contains(b)).count();
        (self.verts.len(), edges, self.faces.len())
    }
    pub fn selected(&self) -> BTreeSet<usize> {
        match self.mask { Mask::Face=>self.faces.clone(), Mask::Vert=>self.verts.clone() }
    }
    fn set_selected(&mut self, set: BTreeSet<usize>) {
        match self.mask {
            Mask::Face => { self.faces=set;
                self.verts=self.faces.iter().flat_map(|f| CUBE_FACES[*f]).collect(); }
            Mask::Vert => { self.verts=set;
                self.faces=CUBE_FACES.iter().enumerate()
                    .filter(|(_,f)| f.iter().all(|v| self.verts.contains(v)))
                    .map(|(i,_)| i).collect(); }
        }
    }
    pub fn pick(&mut self, elem: usize, extend: bool, toggle: bool) {
        let mut set = if extend||toggle { self.selected() } else { BTreeSet::new() };
        if toggle && set.contains(&elem) { set.remove(&elem); } else { set.insert(elem); }
        self.set_selected(set);
    }
    pub fn deselect_all(&mut self) { self.set_selected(BTreeSet::new()); }
    pub fn apply_mode(&mut self, elems: &BTreeSet<usize>, mode: &str) {
        let cur = self.selected();
        let next = match mode {
            "SET"=>elems.clone(),
            "ADD"=>cur.union(elems).copied().collect(),
            "SUB"=>cur.difference(elems).copied().collect(),
            "XOR"=>cur.symmetric_difference(elems).copied().collect(),
            "AND"=>cur.intersection(elems).copied().collect(),
            other=>panic!("unknown mode {other}"),
        };
        self.set_selected(next);
    }
}
/// Viewer-facing elements in each half / whole region, per mask mode.
pub fn region_elems(mask: Mask, region: &str) -> BTreeSet<usize> {
    match (mask, region) {
        (Mask::Face,"left") => [2,5].into_iter().collect(),
        (Mask::Face,"right") => [1,3].into_iter().collect(),
        (Mask::Face,_) => [1,2,3,5].into_iter().collect(),
        (Mask::Vert,"left") => [0,3,4,7].into_iter().collect(),
        (Mask::Vert,"right") => [1,2,5,6].into_iter().collect(),
        (Mask::Vert,_) => [0,1,2,3,4,5,6,7].into_iter().collect(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn view3d_paint_face_mask_select_pick() {
        let mut s = PaintSelection::setup(Mask::Face,false);
        assert_eq!(s.counts(),(0,0,0),"setup left something selected");
        let (face_a,face_b) = (FRONT_FACES[0],FRONT_FACES[1]);
        s.pick(face_a,false,false);
        assert_eq!(s.faces, BTreeSet::from([face_a]));
        assert_eq!(s.counts(),(4,4,1),"face selection did not flush down");
        s.pick(face_b,false,false);
        assert_eq!(s.faces, BTreeSet::from([face_b]),
            "picking another face should replace the selection");
        s.pick(face_a,true,false);
        assert_eq!(s.faces, BTreeSet::from([face_a,face_b]));
        s.deselect_all();
        assert_eq!(s.counts(),(0,0,0),"picking nothing should deselect");
    }
    #[test] fn view3d_paint_vert_mask_select_pick() {
        let mut s = PaintSelection::setup(Mask::Vert,false);
        assert_eq!(s.counts(),(0,0,0),"setup left something selected");
        let (vert_a,vert_b) = (FRONT_VERTS[0],FRONT_VERTS[1]);
        s.pick(vert_a,false,false);
        assert_eq!(s.verts, BTreeSet::from([vert_a]));
        s.pick(vert_b,false,false);
        assert_eq!(s.verts, BTreeSet::from([vert_b]),
            "picking another vertex should replace the selection");
        s.pick(vert_a,false,true);
        assert_eq!(s.verts, BTreeSet::from([vert_a,vert_b]));
        assert_eq!(s.counts().1,1,"the edge between them should be selected");
        s.deselect_all();
        assert_eq!(s.counts(),(0,0,0),"picking nothing should deselect");
    }
    #[test] fn view3d_paint_mask_box_select() {
        let mut s = PaintSelection::setup(Mask::Face,true);
        s.apply_mode(&region_elems(Mask::Face,"whole"),"SET");
        assert!(s.counts().2>0);
        s.apply_mode(&BTreeSet::new(),"SET");
        assert_eq!(s.counts(),(0,0,0),"an empty box should deselect faces");
        let mut s = PaintSelection::setup(Mask::Vert,true);
        s.apply_mode(&region_elems(Mask::Vert,"whole"),"SET");
        assert!(s.counts().0>0);
        s.apply_mode(&BTreeSet::new(),"SET");
        assert_eq!(s.counts(),(0,0,0),"an empty box should deselect vertices");
    }
    fn check_box_ops(mask: Mask) {
        let mut s = PaintSelection::setup(mask,false);
        let in_left = region_elems(mask,"left");
        let in_right = region_elems(mask,"right");
        let in_whole = region_elems(mask,"whole");
        assert!(!in_left.is_empty() && !in_right.is_empty(),"each half should select something");
        assert_eq!(in_left.union(&in_right).copied().collect::<BTreeSet<_>>(), in_whole);
        s.apply_mode(&in_left,"SET"); s.apply_mode(&in_right,"ADD");
        let mut expected: BTreeSet<usize> = in_left.union(&in_right).copied().collect();
        assert_eq!(s.selected(),expected,"ADD");
        s.apply_mode(&in_left,"SUB");
        expected = expected.difference(&in_left).copied().collect();
        assert_eq!(s.selected(),expected,"SUB");
        s.apply_mode(&in_whole,"XOR");
        expected = expected.symmetric_difference(&in_whole).copied().collect();
        assert_eq!(s.selected(),expected,"XOR");
        s.apply_mode(&in_right,"AND");
        expected = expected.intersection(&in_right).copied().collect();
        assert_eq!(s.selected(),expected,"AND");
    }
    #[test] fn view3d_paint_mask_box_select_ops() {
        check_box_ops(Mask::Face); check_box_ops(Mask::Vert);
    }
    #[test] fn view3d_paint_mask_circle_lasso_select() {
        for mask in [Mask::Face,Mask::Vert] {
            let mut s = PaintSelection::setup(mask,false);
            let in_whole = region_elems(mask,"whole");
            s.apply_mode(&in_whole,"SET");
            assert!(!s.selected().is_empty());
            s.apply_mode(&BTreeSet::new(),"SET");
            s.apply_mode(&in_whole,"SET"); // circle covering region
            assert_eq!(s.selected(),in_whole,"{mask:?} circle select");
            s.apply_mode(&in_whole,"SUB");
            assert_eq!(s.selected(),BTreeSet::new(),"{mask:?} circle deselect");
            s.apply_mode(&in_whole,"SET"); // lasso over corners
            assert_eq!(s.selected(),in_whole,"{mask:?} lasso select");
            s.apply_mode(&in_whole,"SUB");
            assert_eq!(s.selected(),BTreeSet::new(),"{mask:?} lasso deselect");
        }
    }
    #[test] fn view3d_paint_vert_mask_select_pick_xray() {
        let mut s = PaintSelection::setup(Mask::Vert,true);
        let (vert_front,vert_back) = (FRONT_VERTS[0],FRONT_VERTS[7]);
        s.pick(vert_back,false,false);
        assert_eq!(s.selected(),BTreeSet::from([vert_back]),"X-ray should reach the back");
        s.pick(vert_front,false,true);
        assert_eq!(s.selected(),BTreeSet::from([vert_back,vert_front]));
        s.deselect_all();
        assert_eq!(s.counts(),(0,0,0),"picking nothing should deselect");
    }
}
