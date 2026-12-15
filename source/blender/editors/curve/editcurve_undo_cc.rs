//! Edit-mode undo for legacy curves/surfaces: snapshot/restore of the
//! edit NURBS list, key-index map, drivers, active indices and shape key.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curve/editcurve_undo.cc";
pub const ORIGINAL_LINES: u32 = 323;
pub const STATUS: &str = "written";
pub const LOG_CHANNEL: &str = "undo.curve";
pub const UNDO_IDENTIFIER: &str = "EDIT_CURVE";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BezTriple { pub vec: [[f32; 3]; 3], pub radius: f32, pub weight: f32,
                       pub flags: [u8; 3], pub handle_types: [u8; 2] }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BPoint { pub vec: [f32; 4], pub radius: f32, pub weight: f32, pub flag: u8 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nurb {
    pub kind: u8, pub pntsu: usize, pub pntsv: usize, pub orderu: usize, pub orderv: usize,
    pub flag: u16, pub bezt: Vec<BezTriple>, pub bp: Vec<BPoint>,
    pub knotsu: Vec<f32>, pub knotsv: Vec<f32>,
}
impl Nurb {
    /// Byte-size accounting matching upstream `undo_size` accumulation
    /// (element sizes are the stand-ins' in-memory sizes).
    pub fn undo_size(&self) -> usize {
        self.bezt.len() * std::mem::size_of::<BezTriple>()
            + self.bp.len() * std::mem::size_of::<BPoint>()
            + (self.knotsu.len() + self.knotsv.len()) * std::mem::size_of::<f32>()
            + std::mem::size_of::<Nurb>()
    }
}

/// Opaque stand-ins cloned wholesale, as upstream duplicates them.
pub type KeyIndexMap = Vec<(u64, u64)>;
pub type FCurves = Vec<String>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditCurveState {
    pub nurbs: Vec<Nurb>,
    pub keyindex: Option<KeyIndexMap>,
    pub drivers: Option<FCurves>,
    pub actvert: i32, pub actnu: i32, pub flag: u32,
    pub shapenr: i16,
    pub needs_flush_to_id: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UndoCurve {
    pub nubase: Vec<Nurb>,
    pub actvert: i32,
    pub undo_index: Option<KeyIndexMap>,
    pub drivers: FCurves,
    pub actnu: i32,
    pub flag: u32,
    pub shapenr: i16,
    pub undo_size: usize,
}
impl UndoCurve {
    /// `undocurve_from_editcurve`.
    pub fn from_editcurve(cu: &EditCurveState) -> Self {
        let nubase = cu.nurbs.clone();
        let undo_size = nubase.iter().map(Nurb::undo_size).sum();
        Self {
            nubase, actvert: cu.actvert, actnu: cu.actnu, flag: cu.flag,
            shapenr: cu.shapenr, undo_size,
            undo_index: cu.keyindex.clone(),
            drivers: cu.drivers.clone().unwrap_or_default(),
        }
    }
    /// `undocurve_to_editcurve`: replaces edit data with a fresh copy of
    /// the snapshot (snapshot stays intact for redo), restores drivers
    /// only when the curve has animation data, returns the shape number.
    /// Caller records `UpdateAnimPaths` afterwards.
    pub fn to_editcurve(&self, cu: &mut EditCurveState) -> i16 {
        cu.nurbs = self.nubase.clone();
        if self.undo_index.is_some() { cu.keyindex = self.undo_index.clone(); }
        if cu.drivers.is_some() { cu.drivers = Some(self.drivers.clone()); }
        cu.actvert = self.actvert;
        cu.actnu = self.actnu;
        cu.flag = self.flag;
        self.shapenr
    }
    /// `undocurve_free_data`.
    pub fn free_data(&mut self) {
        self.nubase.clear(); self.undo_index = None; self.drivers.clear();
        self.undo_size = 0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind { CurvesLegacy, Surf, Font, Mesh, Other }
#[derive(Clone, Debug)]
pub struct EditObject {
    pub name: String, pub kind: ObjectKind,
    pub has_edit_nurbs: bool, pub shapenr: i16,
    pub state: EditCurveState,
}
/// `editcurve_object_from_context`: edit object must be a legacy curve or
/// surface with edit NURBS allocated.
pub fn editcurve_object_from_context(obedit: Option<&EditObject>) -> bool {
    matches!(obedit, Some(ob)
        if matches!(ob.kind, ObjectKind::CurvesLegacy | ObjectKind::Surf)
           && ob.has_edit_nurbs)
}

#[derive(Clone, Debug, Default)]
pub struct CurveUndoStepElem { pub object_name: String, pub data: UndoCurve }
#[derive(Clone, Debug, Default)]
pub struct CurveUndoStep {
    pub name: String,
    pub scene_name: String,
    pub elems: Vec<CurveUndoStepElem>,
    pub data_size: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub enum UndoAction {
    FlushMemfileUndo,
    UpdateAnimPaths { object: String },
    TagGeometryRecalc { object: String },
    SetActiveObject { object: String },
    NotifyGeometryData,
    LogInvalidUndoState { step: String, object: String },
}
pub const UNDO_TYPE_FLAGS: &[&str] = &[
    "UNDOTYPE_FLAG_NEED_CONTEXT_FOR_ENCODE",
    "UNDOTYPE_FLAG_ENCODE_PRE_MEMFILE_SUPPORTED",
];

pub fn curve_undosys_poll(obedit: Option<&EditObject>) -> bool {
    editcurve_object_from_context(obedit)
}

/// `curve_undosys_step_encode`: snapshot every edit-mode object; each is
/// marked as needing a flush to its ID.
pub fn curve_undosys_step_encode(name: &str, scene_name: &str,
                                 objects: &mut [EditObject]) -> (CurveUndoStep, Vec<UndoAction>) {
    let mut step = CurveUndoStep { name: name.into(), scene_name: scene_name.into(),
                                   ..Default::default() };
    for ob in objects.iter_mut() {
        ob.state.shapenr = ob.shapenr;
        let data = UndoCurve::from_editcurve(&ob.state);
        step.data_size += data.undo_size;
        ob.state.needs_flush_to_id = true;
        step.elems.push(CurveUndoStepElem { object_name: ob.name.clone(), data });
    }
    (step, vec![UndoAction::FlushMemfileUndo])
}

/// `curve_undosys_step_decode`: restore each element into its object
/// (objects that failed to re-enter edit mode are logged and skipped),
/// first element becomes active.
pub fn curve_undosys_step_decode(step: &CurveUndoStep,
                                 objects: &mut [EditObject]) -> Vec<UndoAction> {
    let mut actions = Vec::new();
    for elem in &step.elems {
        match objects.iter_mut().find(|o| o.name == elem.object_name) {
            Some(ob) if ob.has_edit_nurbs => {
                ob.shapenr = elem.data.to_editcurve(&mut ob.state);
                ob.state.needs_flush_to_id = true;
                actions.push(UndoAction::UpdateAnimPaths { object: ob.name.clone() });
                actions.push(UndoAction::TagGeometryRecalc { object: ob.name.clone() });
            }
            _ => actions.push(UndoAction::LogInvalidUndoState {
                step: step.name.clone(), object: elem.object_name.clone() }),
        }
    }
    if let Some(first) = step.elems.first() {
        actions.push(UndoAction::SetActiveObject { object: first.object_name.clone() });
    }
    actions.push(UndoAction::FlushMemfileUndo);
    actions.push(UndoAction::NotifyGeometryData);
    actions
}

/// `curve_undosys_step_free`.
pub fn curve_undosys_step_free(step: &mut CurveUndoStep) {
    for elem in &mut step.elems { elem.data.free_data(); }
    step.elems.clear(); step.data_size = 0;
}

/// `curve_undosys_foreach_ID_ref`: scene first, then each object.
pub fn curve_undosys_foreach_id_ref(step: &CurveUndoStep) -> Vec<String> {
    let mut refs = vec![step.scene_name.clone()];
    refs.extend(step.elems.iter().map(|e| e.object_name.clone()));
    refs
}

#[cfg(test)]
mod tests {
    use super::*;
    fn object(name: &str) -> EditObject {
        EditObject { name: name.into(), kind: ObjectKind::CurvesLegacy,
            has_edit_nurbs: true, shapenr: 2,
            state: EditCurveState { actvert: 3, actnu: 1, flag: 7,
                nurbs: vec![Nurb { pntsu: 2, bezt: vec![BezTriple::default(); 2],
                                   ..Default::default() }],
                keyindex: Some(vec![(1, 2)]), drivers: Some(vec!["d".into()]),
                ..Default::default() } }
    }
    #[test]
    fn encode_decode_round_trip() {
        let mut objects = vec![object("Curve"), object("Surf")];
        assert!(curve_undosys_poll(Some(&objects[0])));
        let (mut step, _) = curve_undosys_step_encode("op", "Scene", &mut objects);
        assert!(step.data_size > 0 && objects[0].state.needs_flush_to_id);
        objects[0].state.nurbs.clear(); objects[0].state.actvert = 99;
        let actions = curve_undosys_step_decode(&step, &mut objects);
        assert_eq!(objects[0].state.nurbs.len(), 1);
        assert_eq!(objects[0].state.actvert, 3);
        assert_eq!(objects[0].shapenr, 2);
        assert!(actions.contains(&UndoAction::SetActiveObject { object: "Curve".into() }));
        assert_eq!(curve_undosys_foreach_id_ref(&step), vec!["Scene", "Curve", "Surf"]);
        curve_undosys_step_free(&mut step);
        assert!(step.elems.is_empty());
    }
}
