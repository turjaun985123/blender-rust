//! Rust equivalent of upstream `source/blender/editors/util/ed_transverts.cc`.
//! Self-contained: local stand-in types replace Object/BMesh/curve/armature DNA.

pub const ORIGINAL_PATH: &str = "source/blender/editors/util/ed_transverts.cc";
pub const ORIGINAL_LINES: u32 = 589;
pub const STATUS: &str = "written-partial: evaluated-object maploc, curve/armature/lattice/mesh edit-data extraction replaced by stand-in element lists";

pub const TM_INDEX_ON: i32 = 1;
pub const TM_INDEX_OFF: i32 = 0;
pub const TM_INDEX_SKIP: i32 = -1;
pub const TM_ALL_JOINTS: i32 = 1 << 0;
pub const TM_SKIP_HANDLES: i32 = 1 << 1;
pub const TM_CALC_NORMALS: i32 = 1 << 2;
pub const TM_CALC_MAPLOC: i32 = 1 << 2;
pub const SELECT: i32 = 1 << 0;
pub const TX_VERT_USE_MAPLOC: i32 = 1 << 1;
pub const TX_VERT_USE_NORMAL: i32 = 1 << 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransVert {
    pub source: usize,
    pub loc: [f32; 3],
    pub oldloc: [f32; 3],
    pub maploc: [f32; 3],
    pub normal: [f32; 3],
    pub flag: i32,
}
#[derive(Clone, Debug, Default)]
pub struct TransVertStore { pub transverts: Vec<TransVert>, pub mode: i32 }
impl TransVertStore {
    pub fn tot(&self) -> usize { self.transverts.len() }
    pub fn free(&mut self) { self.transverts.clear(); self.mode = 0; }
}
#[derive(Clone, Copy, Debug)]
pub struct EditElement {
    pub co: [f32; 3], pub normal: [f32; 3], pub selected: bool,
    pub index_tag: i32, pub is_handle: bool, pub control_selected: bool,
    pub mapped_co: Option<[f32; 3]>,
}
impl EditElement {
    pub fn vert(co: [f32; 3], selected: bool) -> Self {
        Self { co, normal: [0.0, 0.0, 1.0], selected, index_tag: TM_INDEX_ON,
               is_handle: false, control_selected: false, mapped_co: None }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditObjectKind { Mesh, Curve, Surface, MetaBall, Lattice, Armature, Other }
#[derive(Clone, Debug)]
pub struct EditObject { pub kind: EditObjectKind, pub elements: Vec<EditElement>, pub has_edit_data: bool }

pub fn ed_transverts_check_obedit(ob: Option<&EditObject>) -> bool {
    matches!(ob, Some(o) if o.has_edit_data && o.kind != EditObjectKind::Other)
}
pub fn ed_transverts_poll(active: Option<&EditObject>) -> bool { ed_transverts_check_obedit(active) }

fn element_wanted(el: &EditElement, mode: i32, kind: EditObjectKind) -> bool {
    if el.index_tag == TM_INDEX_SKIP { return false; }
    if kind == EditObjectKind::Armature && mode & TM_ALL_JOINTS != 0 { return true; }
    if !el.selected { return false; }
    !(mode & TM_SKIP_HANDLES != 0 && el.is_handle && el.control_selected)
}
pub fn ed_transverts_create_from_obedit(tvs: &mut TransVertStore, ob: &EditObject, mode: i32) {
    tvs.free(); tvs.mode = mode;
    for (i, el) in ob.elements.iter().enumerate() {
        if !element_wanted(el, mode, ob.kind) { continue; }
        let mut flag = SELECT;
        let mut maploc = el.co;
        if mode & TM_CALC_MAPLOC != 0 {
            if let Some(m) = el.mapped_co { maploc = m; flag |= TX_VERT_USE_MAPLOC; }
        }
        let mut normal = [0.0; 3];
        if mode & TM_CALC_NORMALS != 0 { normal = el.normal; flag |= TX_VERT_USE_NORMAL; }
        tvs.transverts.push(TransVert { source: i, loc: el.co, oldloc: el.co, maploc, normal, flag });
    }
}
pub fn ed_transverts_update_obedit(tvs: &TransVertStore, ob: &mut EditObject) {
    for tv in &tvs.transverts {
        if let Some(el) = ob.elements.get_mut(tv.source) { el.co = tv.loc; }
    }
}
pub fn ed_transverts_free(tvs: &mut TransVertStore) { tvs.free(); }
pub fn translate(tvs: &mut TransVertStore, delta: [f32; 3]) {
    for tv in &mut tvs.transverts { for a in 0..3 { tv.loc[a] = tv.oldloc[a] + delta[a]; } }
}
pub fn restore(tvs: &mut TransVertStore) { for tv in &mut tvs.transverts { tv.loc = tv.oldloc; } }
pub fn centroid(tvs: &TransVertStore) -> Option<[f32; 3]> {
    if tvs.transverts.is_empty() { return None; }
    let mut c = [0.0f32; 3];
    for tv in &tvs.transverts { for a in 0..3 { c[a] += tv.oldloc[a]; } }
    let n = tvs.transverts.len() as f32;
    Some([c[0] / n, c[1] / n, c[2] / n])
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ob() -> EditObject {
        EditObject { kind: EditObjectKind::Mesh, has_edit_data: true, elements: vec![
            EditElement::vert([0.0, 0.0, 0.0], true),
            EditElement::vert([2.0, 0.0, 0.0], false),
            EditElement::vert([4.0, 0.0, 0.0], true)] }
    }
    #[test] fn only_selected() {
        let mut t = TransVertStore::default();
        ed_transverts_create_from_obedit(&mut t, &ob(), 0);
        assert_eq!(t.tot(), 2); assert_eq!(centroid(&t), Some([2.0, 0.0, 0.0]));
    }
    #[test] fn write_back() {
        let mut o = ob(); let mut t = TransVertStore::default();
        ed_transverts_create_from_obedit(&mut t, &o, TM_CALC_NORMALS);
        assert!(t.transverts[0].flag & TX_VERT_USE_NORMAL != 0);
        translate(&mut t, [0.0, 1.0, 0.0]); ed_transverts_update_obedit(&t, &mut o);
        assert_eq!(o.elements[0].co, [0.0, 1.0, 0.0]);
        assert_eq!(o.elements[1].co, [2.0, 0.0, 0.0]);
        restore(&mut t); assert_eq!(t.transverts[0].loc, [0.0, 0.0, 0.0]);
        ed_transverts_free(&mut t); assert_eq!(t.tot(), 0);
    }
    #[test] fn poll_skip() {
        assert!(!ed_transverts_poll(None));
        let mut o = ob(); o.elements[0].is_handle = true; o.elements[0].control_selected = true;
        let mut t = TransVertStore::default();
        ed_transverts_create_from_obedit(&mut t, &o, TM_SKIP_HANDLES);
        assert_eq!(t.tot(), 1);
    }
}
