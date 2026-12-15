//! Transform vertices: the flat vertex snapshot transform operators
//! work on, built from an edit object (mesh/curve/lattice/armature
//! joints), written back on update, and freed afterwards. Element
//! data is a stand-in table; snapshot/apply logic is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_transverts.hh";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written-partial: edit-object element extraction recorded via stand-in tables";

pub mod index_tag {
    pub const ON: i32 = 1;
    pub const OFF: i32 = 0;
    pub const SKIP: i32 = -1;
}
pub mod mode_flag {
    pub const ALL_JOINTS: i32 = 1 << 0;
    pub const SKIP_HANDLES: i32 = 1 << 1;
    pub const CALC_NORMALS: i32 = 1 << 2;
    pub const CALC_MAPLOC: i32 = 1 << 2;
}
pub mod vert_flag {
    pub const USE_MAPLOC: i32 = 1 << 1;
    pub const USE_NORMAL: i32 = 1 << 2;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditObjectKind { Mesh, Curve, Surface, Lattice, Armature, MetaBall, Other }

/// One source element offered to the snapshot builder.
#[derive(Clone, Copy, Debug)]
pub struct SourceElement {
    pub index: usize,
    pub co: [f32; 3],
    pub normal: [f32; 3],
    pub selected: bool,
    pub is_handle: bool,
    pub is_joint: bool,
    pub index_tag: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransVert {
    pub source_index: usize,
    pub co: [f32; 3],
    pub old_co: [f32; 3],
    pub normal: [f32; 3],
    pub maploc: Option<[f32; 3]>,
    pub flag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct TransVertStore {
    pub transverts: Vec<TransVert>,
    pub mode: i32,
}
impl TransVertStore {
    pub fn total(&self) -> usize { self.transverts.len() }
    pub fn is_empty(&self) -> bool { self.transverts.is_empty() }
}

pub fn transverts_check_obedit(kind: Option<EditObjectKind>) -> bool {
    matches!(kind, Some(EditObjectKind::Mesh | EditObjectKind::Curve
        | EditObjectKind::Surface | EditObjectKind::Lattice
        | EditObjectKind::Armature | EditObjectKind::MetaBall))
}
pub fn transverts_poll(has_edit_object: bool, kind: Option<EditObjectKind>) -> bool {
    has_edit_object && transverts_check_obedit(kind)
}

/// Build the snapshot: selected elements (all joints for armatures
/// under ALL_JOINTS), honouring index tags and handle skipping.
pub fn transverts_create_from_obedit(elements: &[SourceElement], mode: i32) -> TransVertStore {
    let mut store = TransVertStore { transverts: Vec::new(), mode };
    for el in elements {
        if el.index_tag == index_tag::SKIP { continue; }
        let included = el.selected
            || (mode & mode_flag::ALL_JOINTS != 0 && el.is_joint)
            || el.index_tag == index_tag::ON;
        if !included { continue; }
        if el.is_handle && mode & mode_flag::SKIP_HANDLES != 0 && !el.selected { continue; }
        let mut flag = 0;
        let maploc = if mode & mode_flag::CALC_MAPLOC != 0 {
            flag |= vert_flag::USE_MAPLOC;
            Some(el.co)
        } else { None };
        if mode & mode_flag::CALC_NORMALS != 0 { flag |= vert_flag::USE_NORMAL; }
        store.transverts.push(TransVert {
            source_index: el.index, co: el.co, old_co: el.co,
            normal: el.normal, maploc, flag });
    }
    store
}

/// Write transformed coordinates back into the source table; returns
/// how many elements moved.
pub fn transverts_update_obedit(store: &TransVertStore, elements: &mut [SourceElement]) -> usize {
    let mut moved = 0;
    for tv in &store.transverts {
        if let Some(el) = elements.iter_mut().find(|e| e.index == tv.source_index) {
            if el.co != tv.co { moved += 1; }
            el.co = tv.co;
        }
    }
    moved
}

/// Restore original coordinates (cancel path).
pub fn transverts_restore(store: &TransVertStore, elements: &mut [SourceElement]) {
    for tv in &store.transverts {
        if let Some(el) = elements.iter_mut().find(|e| e.index == tv.source_index) {
            el.co = tv.old_co;
        }
    }
}

pub fn transverts_free(store: &mut TransVertStore) {
    store.transverts.clear();
    store.transverts.shrink_to_fit();
    store.mode = 0;
}

/// Centroid of the snapshot (transform pivot fallback).
pub fn transverts_centroid(store: &TransVertStore) -> Option<[f32; 3]> {
    if store.transverts.is_empty() { return None; }
    let mut sum = [0.0f32; 3];
    for tv in &store.transverts {
        for i in 0..3 { sum[i] += tv.co[i]; }
    }
    let n = store.transverts.len() as f32;
    Some([sum[0] / n, sum[1] / n, sum[2] / n])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn el(index: usize, selected: bool) -> SourceElement {
        SourceElement { index, co: [index as f32, 0.0, 0.0], normal: [0.0, 0.0, 1.0],
            selected, is_handle: false, is_joint: false, index_tag: index_tag::OFF }
    }
    #[test]
    fn snapshot_and_writeback() {
        let mut elements = vec![el(0, true), el(1, false), el(2, true)];
        let mut store = transverts_create_from_obedit(&elements, mode_flag::CALC_NORMALS);
        assert_eq!(store.total(), 2);
        store.transverts[0].co[0] += 10.0;
        assert_eq!(transverts_update_obedit(&store, &mut elements), 1);
        assert_eq!(elements[0].co[0], 10.0);
        transverts_restore(&store, &mut elements);
        assert_eq!(elements[0].co[0], 0.0);
        transverts_free(&mut store);
        assert!(store.is_empty());
    }
    #[test]
    fn poll_kinds() {
        assert!(transverts_poll(true, Some(EditObjectKind::Mesh)));
        assert!(!transverts_poll(true, Some(EditObjectKind::Other)));
        assert!(!transverts_poll(false, Some(EditObjectKind::Mesh)));
    }
}
