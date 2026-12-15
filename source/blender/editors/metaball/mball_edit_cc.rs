//! Metaball editing: primitive creation, select all/similar/random,
//! duplicate, delete, hide/reveal and picking over stand-in elements.
pub const ORIGINAL_PATH: &str = "source/blender/editors/metaball/mball_edit.cc";
pub const ORIGINAL_LINES: u32 = 955;
pub const STATUS: &str = "written-partial: DNA MetaBall storage, RNA operator plumbing, view3d picking internals and depsgraph tagging omitted; element editing and selection logic implemented over stand-ins";

pub const FLAG_SELECT: u8 = 1;
pub const FLAG_HIDDEN: u8 = 2;
pub const POLL: &str = "ED_operator_editmball";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaElemType { Ball, Tube, Plane, Ellipsoid, Cube }
#[derive(Clone, Debug, PartialEq)]
pub struct MetaElem {
    pub elem_type: MetaElemType,
    pub co: [f32; 3],
    pub quat: [f32; 4],
    pub expx: f32, pub expy: f32, pub expz: f32,
    pub rad: f32,
    /// Stiffness.
    pub s: f32,
    pub flag: u8,
}
impl MetaElem {
    pub fn new(elem_type: MetaElemType, co: [f32; 3]) -> Self {
        Self { elem_type, co, quat: [1.0, 0.0, 0.0, 0.0],
               expx: 1.0, expy: 1.0, expz: 1.0, rad: 1.0, s: 2.0, flag: FLAG_SELECT }
    }
    pub fn selected(&self) -> bool { self.flag & FLAG_SELECT != 0 }
    pub fn hidden(&self) -> bool { self.flag & FLAG_HIDDEN != 0 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditMBall {
    pub elems: Vec<MetaElem>,
    pub actelem: i32,
}
impl EditMBall {
    /// ED_mball_editmball_make / _free stand-ins.
    pub fn make(elems: Vec<MetaElem>) -> Self { Self { elems, actelem: -1 } }
    pub fn free(&mut self) { self.elems.clear(); self.actelem = -1; }
    /// ED_mball_add_primitive: deselect all (except ellipsoid keeps
    /// prior selection behavior), add selected primitive at location.
    pub fn add_primitive(&mut self, elem_type: MetaElemType, co: [f32; 3], radius: f32) -> usize {
        if elem_type != MetaElemType::Ellipsoid {
            for e in &mut self.elems { e.flag &= !FLAG_SELECT; }
        }
        let mut elem = MetaElem::new(elem_type, co);
        elem.rad = radius;
        elem.expx = radius; elem.expy = radius; elem.expz = radius;
        self.elems.push(elem);
        self.actelem = (self.elems.len() - 1) as i32;
        self.elems.len() - 1
    }
    pub fn deselect_all(&mut self) -> bool {
        let mut changed = false;
        for e in &mut self.elems {
            if e.selected() { e.flag &= !FLAG_SELECT; changed = true; }
        }
        changed
    }
    /// MBALL_OT_select_all actions.
    pub fn select_all(&mut self, action: SelectAllAction) -> usize {
        let any_unselected = self.elems.iter().any(|e| !e.hidden() && !e.selected());
        let mut changed = 0;
        for e in &mut self.elems {
            if e.hidden() { continue; }
            let want = match action {
                SelectAllAction::Select => true,
                SelectAllAction::Deselect => false,
                SelectAllAction::Invert => !e.selected(),
                SelectAllAction::Toggle => any_unselected,
            };
            if want != e.selected() {
                if want { e.flag |= FLAG_SELECT; } else { e.flag &= !FLAG_SELECT; }
                changed += 1;
            }
        }
        changed
    }
    /// MBALL_OT_select_similar.
    pub fn select_similar(&mut self, kind: SimilarKind, threshold: f32) -> usize {
        let reference: Vec<MetaElem> = self.elems.iter().filter(|e| e.selected()).cloned().collect();
        if reference.is_empty() { return 0; }
        let mut changed = 0;
        for e in &mut self.elems {
            if e.hidden() || e.selected() { continue; }
            let similar = reference.iter().any(|r| match kind {
                SimilarKind::Type => e.elem_type == r.elem_type,
                SimilarKind::Radius => (e.rad - r.rad).abs() <= threshold,
                SimilarKind::Stiffness => (e.s - r.s).abs() <= threshold,
                SimilarKind::Rotation => {
                    // Quaternion angle between orientations.
                    let dot: f32 = e.quat.iter().zip(&r.quat).map(|(a, b)| a * b).sum::<f32>().abs().clamp(0.0, 1.0);
                    2.0 * dot.acos() <= threshold
                }
            });
            if similar { e.flag |= FLAG_SELECT; changed += 1; }
        }
        changed
    }
    /// MBALL_OT_select_random_metaelems (seeded, deterministic).
    pub fn select_random(&mut self, ratio: f32, seed: u32, deselect_others: bool) -> usize {
        let mut state = seed.max(1);
        let mut next = move || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 8) as f32 / (1u32 << 24) as f32
        };
        let mut changed = 0;
        for e in &mut self.elems {
            if e.hidden() { continue; }
            if next() < ratio {
                if !e.selected() { e.flag |= FLAG_SELECT; changed += 1; }
            } else if deselect_others && e.selected() {
                e.flag &= !FLAG_SELECT; changed += 1;
            }
        }
        changed
    }
    /// MBALL_OT_duplicate_metaelems: copies become the selection.
    pub fn duplicate_selected(&mut self) -> usize {
        let copies: Vec<MetaElem> = self.elems.iter().filter(|e| e.selected() && !e.hidden()).cloned().collect();
        if copies.is_empty() { return 0; }
        for e in &mut self.elems { e.flag &= !FLAG_SELECT; }
        let n = copies.len();
        self.elems.extend(copies);
        self.actelem = (self.elems.len() - 1) as i32;
        n
    }
    /// MBALL_OT_delete_metaelems.
    pub fn delete_selected(&mut self) -> usize {
        let before = self.elems.len();
        self.elems.retain(|e| !e.selected());
        let removed = before - self.elems.len();
        if self.actelem as usize >= self.elems.len() { self.actelem = self.elems.len() as i32 - 1; }
        removed
    }
    /// MBALL_OT_hide_metaelems.
    pub fn hide_selected(&mut self, unselected: bool) -> usize {
        let mut n = 0;
        for e in &mut self.elems {
            if e.selected() != unselected && !e.hidden() { e.flag |= FLAG_HIDDEN; n += 1; }
        }
        n
    }
    /// MBALL_OT_reveal_metaelems.
    pub fn reveal_hidden(&mut self, select: bool) -> usize {
        let mut n = 0;
        for e in &mut self.elems {
            if e.hidden() {
                e.flag &= !FLAG_HIDDEN;
                if select { e.flag |= FLAG_SELECT; }
                n += 1;
            }
        }
        n
    }
    /// ED_mball_select_pick stand-in: nearest visible elem center to a
    /// projected mouse position within distance; sets active + select.
    pub fn select_pick(&mut self, projected: &[[f32; 2]], mouse: [f32; 2], dist_px: f32, extend: bool) -> Option<usize> {
        let hit = projected.iter().enumerate()
            .filter(|(i, _)| self.elems.get(*i).map(|e| !e.hidden()).unwrap_or(false))
            .map(|(i, p)| (i, (p[0]-mouse[0]).powi(2) + (p[1]-mouse[1]).powi(2)))
            .filter(|(_, d)| *d <= dist_px * dist_px)
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .map(|(i, _)| i)?;
        if !extend { self.deselect_all(); }
        self.elems[hit].flag |= FLAG_SELECT;
        self.actelem = hit as i32;
        Some(hit)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAllAction { Toggle, Select, Deselect, Invert }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimilarKind { Type, Radius, Stiffness, Rotation }
impl SimilarKind {
    pub fn identifier(self) -> &'static str {
        match self { Self::Type => "TYPE", Self::Radius => "RADIUS", Self::Stiffness => "STIFFNESS", Self::Rotation => "ROTATION" }
    }
    pub fn value(self) -> i32 {
        match self { Self::Type => 1, Self::Radius => 2, Self::Stiffness => 3, Self::Rotation => 4 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str, pub description: &'static str }
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "MBALL_OT_select_all", name: "(De)select All", description: "Change selection of all metaball elements" },
    OperatorDef { idname: "MBALL_OT_select_similar", name: "Select Similar", description: "Select similar metaballs by property types" },
    OperatorDef { idname: "MBALL_OT_select_random_metaelems", name: "Select Random", description: "Randomly select metaball elements" },
    OperatorDef { idname: "MBALL_OT_duplicate_metaelems", name: "Duplicate Metaball Elements", description: "Duplicate selected metaball element(s)" },
    OperatorDef { idname: "MBALL_OT_delete_metaelems", name: "Delete", description: "Delete selected metaball element(s)" },
    OperatorDef { idname: "MBALL_OT_hide_metaelems", name: "Hide Selected", description: "Hide (un)selected metaball element(s)" },
    OperatorDef { idname: "MBALL_OT_reveal_metaelems", name: "Reveal Hidden", description: "Reveal all hidden metaball elements" },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn three() -> EditMBall {
        let mut m = EditMBall::default();
        m.add_primitive(MetaElemType::Ball, [0.0; 3], 1.0);
        m.add_primitive(MetaElemType::Cube, [2.0, 0.0, 0.0], 1.0);
        m.add_primitive(MetaElemType::Ball, [4.0, 0.0, 0.0], 2.0);
        m
    }
    #[test] fn primitive_selection() {
        let m = three();
        assert_eq!(m.elems.iter().filter(|e| e.selected()).count(), 1);
        assert_eq!(m.actelem, 2);
    }
    #[test] fn similar_and_duplicate_delete() {
        let mut m = three();
        m.select_all(SelectAllAction::Deselect);
        m.elems[0].flag |= FLAG_SELECT;
        assert_eq!(m.select_similar(SimilarKind::Type, 0.0), 1);
        assert_eq!(m.duplicate_selected(), 2);
        assert_eq!(m.elems.len(), 5);
        assert_eq!(m.delete_selected(), 2);
        assert_eq!(m.elems.len(), 3);
    }
    #[test] fn hide_reveal_random() {
        let mut m = three();
        m.select_all(SelectAllAction::Select);
        assert_eq!(m.hide_selected(false), 3);
        assert_eq!(m.reveal_hidden(false), 3);
        m.select_all(SelectAllAction::Deselect);
        let n = m.select_random(1.0, 42, false);
        assert_eq!(n, 3);
    }
}
