//! Metaball edit undo: snapshot encode/decode of meta elements.
pub const ORIGINAL_PATH: &str = "source/blender/editors/metaball/editmball_undo.cc";
pub const ORIGINAL_LINES: u32 = 264;
pub const STATUS: &str = "written-partial: DNA MetaBall/MetaElem layout, object/context lookup and undo-system registration omitted; snapshot encode/decode and poll logic implemented over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaElemType { Ball, Tube, Plane, Ellipsoid, Cube }
impl MetaElemType {
    pub fn code(self) -> u8 {
        match self { Self::Ball => 0, Self::Tube => 1, Self::Plane => 2, Self::Ellipsoid => 3, Self::Cube => 4 }
    }
    pub fn from_code(code: u8) -> Option<Self> {
        Some(match code { 0 => Self::Ball, 1 => Self::Tube, 2 => Self::Plane, 3 => Self::Ellipsoid, 4 => Self::Cube, _ => return None })
    }
}
pub const FLAG_SELECT: u8 = 1;
pub const FLAG_HIDDEN: u8 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct MetaElem {
    pub elem_type: MetaElemType,
    pub co: [f32; 3],
    pub quat: [f32; 4],
    pub expx: f32, pub expy: f32, pub expz: f32,
    pub rad: f32,
    pub s: f32,
    pub flag: u8,
}
impl Default for MetaElem {
    fn default() -> Self {
        Self { elem_type: MetaElemType::Ball, co: [0.0; 3], quat: [1.0, 0.0, 0.0, 0.0],
               expx: 1.0, expy: 1.0, expz: 1.0, rad: 1.0, s: 2.0, flag: FLAG_SELECT }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UndoMBall {
    pub elems: Vec<MetaElem>,
    pub actelem: i32,
    pub wiresize: f32,
    pub rendersize: f32,
    pub thresh: f32,
}
/// undomball_to_editmball / editmball_from_undomball: snapshot copies
/// are deep; restoring replaces the element list wholesale.
pub fn undomball_from_edit(elems: &[MetaElem], actelem: i32, wiresize: f32, rendersize: f32, thresh: f32) -> UndoMBall {
    UndoMBall { elems: elems.to_vec(), actelem, wiresize, rendersize, thresh }
}
pub fn edit_from_undomball(undo: &UndoMBall) -> (Vec<MetaElem>, i32) {
    (undo.elems.clone(), undo.actelem)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MBallUndoStep {
    pub objects: Vec<(String, UndoMBall)>,
    pub name: String,
}
impl MBallUndoStep {
    pub fn encode(name: &str, objects: Vec<(String, UndoMBall)>) -> Self {
        Self { objects, name: name.to_string() }
    }
    pub fn decode(&self, object: &str) -> Option<&UndoMBall> {
        self.objects.iter().find(|(n, _)| n == object).map(|(_, u)| u)
    }
    pub fn free(&mut self) { self.objects.clear(); self.name.clear(); }
    pub fn elem_count(&self) -> usize { self.objects.iter().map(|(_, u)| u.elems.len()).sum() }
}
/// mball_undosys_poll.
pub fn mball_undosys_poll(has_edit_object: bool, object_is_metaball: bool) -> bool {
    has_edit_object && object_is_metaball
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn snapshot_roundtrip() {
        let elems = vec![MetaElem::default(), MetaElem { co: [1.0, 0.0, 0.0], ..Default::default() }];
        let undo = undomball_from_edit(&elems, 1, 0.4, 0.2, 0.6);
        let (restored, act) = edit_from_undomball(&undo);
        assert_eq!(restored, elems); assert_eq!(act, 1);
        let mut step = MBallUndoStep::encode("Add", vec![("Meta".into(), undo)]);
        assert_eq!(step.elem_count(), 2);
        step.free(); assert_eq!(step.elem_count(), 0);
    }
    #[test] fn poll() { assert!(mball_undosys_poll(true, true)); assert!(!mball_undosys_poll(true, false)); }
}
