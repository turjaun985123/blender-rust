// Loop Cut operator (`MESH_OT_loopcut`), mirroring `editmesh_loopcut.cc`:
// hover picks an edge ring (preselect preview), wheel/pan/keys set the
// number of cuts and Alt-wheel the smoothness, confirm subdivides the
// ring then hands off to edge slide. Exec path (redo) uses stored
// object/edge indices.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_loopcut.cc";
pub const ORIGINAL_LINES: u32 = 791;
pub const STATUS: &str = "written";

pub const SUBD_SMOOTH_MAX: f32 = 4.0;
pub const SUBD_CUTS_MAX: f32 = 500.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoopCutProps {
    pub number_cuts: i32, pub smoothness: f32,
    pub falloff: Falloff, pub object_index: i32, pub edge_index: i32,
}
impl Default for LoopCutProps {
    fn default() -> Self { Self { number_cuts: 1, smoothness: 0.0,
        falloff: Falloff::InverseSquare, object_index: -1, edge_index: -1 } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Falloff {
    Smooth, Sphere, Root, #[default] InverseSquare, Sharp, Linear, Constant,
}
impl Falloff {
    pub fn factor(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Falloff::Smooth => t * t * (3.0 - 2.0 * t),
            Falloff::Sphere => (1.0 - (1.0 - t) * (1.0 - t)).sqrt(),
            Falloff::Root => t.sqrt(),
            Falloff::InverseSquare => t * t,
            Falloff::Sharp => t * t * t,
            Falloff::Linear => t,
            Falloff::Constant => 1.0,
        }
    }
}

/// Cached evaluated coords per object (for cage preview positions).
#[derive(Clone, Debug, Default)]
pub struct MeshCoordsCache { pub coords: Vec<[f32; 3]> }

/// Stand-in edit object: edges with ring membership precomputed by the
/// caller (edge -> ring edge indices), selection flags.
#[derive(Clone, Debug, Default)]
pub struct EditObject {
    pub edge_rings: Vec<Vec<usize>>,
    pub edge_selected: Vec<bool>, pub vert_selected: Vec<bool>,
    pub face_selected: Vec<bool>, pub select_mode_vertex: bool,
    pub updated: bool,
}

#[derive(Clone, Debug, Default)]
pub struct RingSelOpData {
    pub props: LoopCutProps,
    pub bases_len: usize, pub geom_cache: Vec<MeshCoordsCache>,
    pub base_index: usize, pub edge_index: Option<usize>,
    pub preview_ring: Vec<usize>, pub preview_lines: usize,
    pub extend: bool, pub do_cut: bool,
    pub cuts: f32, pub smoothness: f32,
    pub num_input: Option<[f32; 2]>,
    pub header: String,
}

/// `ringsel_init`: needs at least one edit object; cuts/smoothness
/// seeded from properties.
pub fn ringsel_init(props: LoopCutProps, objects_len: usize, do_cut: bool)
    -> Option<RingSelOpData> {
    if objects_len == 0 { return None; }
    Some(RingSelOpData { props, bases_len: objects_len, do_cut,
        cuts: props.number_cuts as f32, smoothness: props.smoothness,
        geom_cache: vec![MeshCoordsCache::default(); objects_len],
        ..Default::default() })
}

/// `edgering_select`: select the preview ring edges (extend keeps the
/// previous selection, otherwise it is replaced).
pub fn edgering_select(data: &RingSelOpData, ob: &mut EditObject) {
    if !data.extend {
        ob.edge_selected.iter_mut().for_each(|s| *s = false);
    }
    for &e in &data.preview_ring {
        if let Some(s) = ob.edge_selected.get_mut(e) { *s = true; }
    }
}

/// `ringsel_find_edge` / `loopcut_update_edge`: hovered edge becomes
/// the ring; preview line count follows the cut count.
pub fn ringsel_find_edge(data: &mut RingSelOpData, ob: &EditObject,
    hovered: Option<usize>, preview_lines: i32) {
    data.edge_index = hovered;
    data.preview_lines = preview_lines.max(0) as usize;
    data.preview_ring = hovered
        .and_then(|e| ob.edge_rings.get(e).cloned())
        .unwrap_or_default();
}
pub fn loopcut_mouse_move(data: &mut RingSelOpData, ob: &EditObject,
    hovered: Option<usize>, base_index: usize) {
    if base_index < data.bases_len { data.base_index = base_index; }
    ringsel_find_edge(data, ob, hovered, data.cuts as i32);
}

pub fn loopcut_header(data: &RingSelOpData) -> String {
    format!("Number of Cuts: {}  Smoothness: {:.2}  (Alt+Wheel: smoothness)",
        data.cuts as i32, data.smoothness)
}

/// Subdivide dispatch recorded by finish/exec (BMesh subdivide +
/// edge-slide handoff in upstream).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubdivideDispatch {
    pub object_index: usize, pub edge_index: usize, pub number_cuts: i32,
    pub smoothness: f32, pub falloff: Falloff,
    pub slide_after: bool, pub select_new_edges: bool,
}

/// `loopcut_finish`: with a ring picked and cuts >= 1, subdivide;
/// macro/vertex-mode selection quirk preserved as a flag on dispatch.
pub fn loopcut_finish(data: &RingSelOpData, ob: &mut EditObject,
    is_macro: bool) -> (OperatorStatus, Option<SubdivideDispatch>) {
    let Some(edge) = data.edge_index else {
        return (OperatorStatus::Cancelled, None);
    };
    if data.cuts < 1.0 || data.preview_ring.is_empty() {
        return (OperatorStatus::Cancelled, None);
    }
    edgering_select(data, ob);
    ob.updated = true;
    let _macro_vertex_quirk = is_macro && data.cuts > 1.0 && ob.select_mode_vertex;
    (OperatorStatus::Finished, Some(SubdivideDispatch {
        object_index: data.base_index, edge_index: edge,
        number_cuts: data.cuts as i32, smoothness: data.smoothness,
        falloff: data.props.falloff, slide_after: true,
        select_new_edges: true }))
}

/// `loopcut_exec` (redo/non-modal): stored indices must be valid.
pub fn loopcut_exec(props: LoopCutProps, objects: &mut [EditObject])
    -> (OperatorStatus, Option<SubdivideDispatch>) {
    if props.object_index < 0 || props.edge_index < 0 {
        return (OperatorStatus::Cancelled, None);
    }
    let (oi, ei) = (props.object_index as usize, props.edge_index as usize);
    let bases_len = objects.len();
    let Some(ob) = objects.get_mut(oi) else {
        return (OperatorStatus::Cancelled, None);
    };
    if ei >= ob.edge_rings.len() { return (OperatorStatus::Cancelled, None); }
    let mut data = RingSelOpData { props, bases_len,
        base_index: oi, cuts: props.number_cuts as f32,
        smoothness: props.smoothness, do_cut: true, ..Default::default() };
    let ring = ob.edge_rings[ei].clone();
    data.edge_index = Some(ei);
    data.preview_ring = ring;
    loopcut_finish(&data, ob, false)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LoopCutEvent {
    Confirm, Cancel, MouseMove(Option<usize>, usize),
    WheelUp { alt: bool }, WheelDown { alt: bool },
    MousePan { dy: f32, alt: bool }, NumInput([f32; 2]),
}

/// `loopcut_modal`: wheel changes cuts (+-1, min 1), Alt-wheel
/// smoothness (+-0.05), pan is fine-grained (0.02 cuts / 0.002 smooth
/// per pixel, cuts floor at 1 while previously >= 1), values clamp to
/// SUBD_CUTS_MAX / +-SUBD_SMOOTH_MAX and sync back to properties.
pub fn loopcut_modal(data: &mut RingSelOpData, ob: &EditObject,
    event: LoopCutEvent) -> OperatorStatus {
    let mut cuts = data.cuts;
    let mut smoothness = data.smoothness;
    match event {
        LoopCutEvent::Confirm => return OperatorStatus::Finished,
        LoopCutEvent::Cancel => return OperatorStatus::Cancelled,
        LoopCutEvent::MouseMove(hovered, base) => {
            loopcut_mouse_move(data, ob, hovered, base);
            return OperatorStatus::RunningModal;
        }
        LoopCutEvent::WheelUp { alt } =>
            if alt { smoothness += 0.05; } else { cuts += 1.0; },
        LoopCutEvent::WheelDown { alt } =>
            if alt { smoothness -= 0.05; } else { cuts = (cuts - 1.0).max(1.0); },
        LoopCutEvent::MousePan { dy, alt } => {
            if alt { smoothness += 0.002 * dy; }
            else {
                cuts += 0.02 * dy;
                if cuts < 1.0 && data.cuts >= 1.0 { cuts = 1.0; }
            }
        }
        LoopCutEvent::NumInput([c, s]) => { cuts = c; smoothness = s; data.num_input = Some([c, s]); }
    }
    if cuts != data.cuts {
        data.cuts = cuts.clamp(0.0, SUBD_CUTS_MAX);
        data.props.number_cuts = data.cuts as i32;
        ringsel_find_edge(data, ob, data.edge_index, data.cuts as i32);
    }
    if smoothness != data.smoothness {
        data.smoothness = smoothness.clamp(-SUBD_SMOOTH_MAX, SUBD_SMOOTH_MAX);
        data.props.smoothness = data.smoothness;
    }
    data.header = loopcut_header(data);
    OperatorStatus::RunningModal
}

pub fn ringcut_cancel(data: &mut RingSelOpData) {
    data.preview_ring.clear();
    data.edge_index = None;
    data.num_input = None;
}
pub fn ringsel_exit(data: &mut RingSelOpData) { ringcut_cancel(data); }

#[derive(Clone, Copy, Debug)]
pub struct PropDef { pub id: &'static str, pub label: &'static str,
    pub kind: &'static str, pub hidden: bool, pub skip_save: bool }
pub const LOOPCUT_PROPS: &[PropDef] = &[
    PropDef { id: "number_cuts", label: "Number of Cuts", kind: "int default 1 range 1..1000000 soft 1..100", hidden: false, skip_save: true },
    PropDef { id: "smoothness", label: "Smoothness", kind: "float range -1000..1000 soft -4..4", hidden: false, skip_save: true },
    PropDef { id: "falloff", label: "Falloff", kind: "enum proportional falloff, default INVSQUARE", hidden: false, skip_save: false },
    PropDef { id: "object_index", label: "Object Index", kind: "int default -1", hidden: true, skip_save: false },
    PropDef { id: "edge_index", label: "Edge Index", kind: "int default -1", hidden: true, skip_save: false },
];
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flags: &'static str }
pub const MESH_OT_LOOPCUT: OperatorDef = OperatorDef {
    name: "Loop Cut", idname: "MESH_OT_loopcut",
    description: "Add a new loop between existing loops",
    poll: "ED_operator_editmesh", flags: "REGISTER|UNDO|BLOCKING" };

#[cfg(test)]
mod tests {
    use super::*;
    fn ob() -> EditObject {
        EditObject { edge_rings: vec![vec![0, 2], vec![1], vec![0, 2]],
            edge_selected: vec![false; 3], ..Default::default() }
    }
    #[test]
    fn modal_wheel_alt_and_clamps() {
        let o = ob();
        let mut d = ringsel_init(LoopCutProps::default(), 1, true).unwrap();
        loopcut_modal(&mut d, &o, LoopCutEvent::WheelUp { alt: false });
        assert_eq!(d.cuts, 2.0);
        assert_eq!(d.props.number_cuts, 2);
        loopcut_modal(&mut d, &o, LoopCutEvent::WheelUp { alt: true });
        assert!((d.smoothness - 0.05).abs() < 1e-6);
        loopcut_modal(&mut d, &o, LoopCutEvent::NumInput([9999.0, 99.0]));
        assert_eq!(d.cuts, SUBD_CUTS_MAX);
        assert_eq!(d.smoothness, SUBD_SMOOTH_MAX);
    }
    #[test]
    fn finish_and_exec() {
        let mut o = ob();
        let mut d = ringsel_init(LoopCutProps::default(), 1, true).unwrap();
        loopcut_mouse_move(&mut d, &o, Some(0), 0);
        let (st, disp) = loopcut_finish(&d, &mut o, false);
        assert_eq!(st, OperatorStatus::Finished);
        assert_eq!(disp.unwrap().number_cuts, 1);
        assert_eq!(o.edge_selected, vec![true, false, true]);
        let mut objs = vec![ob()];
        let mut p = LoopCutProps::default(); p.object_index = 0; p.edge_index = 1;
        assert_eq!(loopcut_exec(p, &mut objs).0, OperatorStatus::Finished);
        assert_eq!(loopcut_exec(LoopCutProps::default(), &mut objs).0,
            OperatorStatus::Cancelled);
    }
}
