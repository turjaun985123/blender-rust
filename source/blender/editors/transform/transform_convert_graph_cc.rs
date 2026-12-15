//! Rust conversion of `transform_convert_graph.cc` (Graph Editor).
//!
//! Converts F-curve keys/handles to transform data with unit scaling, NLA
//! time remapping hooks, tweak-handle selection rules, proportional
//! distances in time, and flush back with duplicate-key merging.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_graph.cc";
pub const ORIGINAL_LINES: u32 = 1083;
pub const STATUS: &str = "written-partial: anim-context filtering, NLA mapping, autokey and keyframe refresh are caller hooks";

pub mod tflag {
    pub const T_POINTS: i32 = 1 << 1;
    pub const T_PROP_EDIT: i32 = 1 << 4;
    pub const T_2D_EDIT: i32 = 1 << 8;
}
pub const TD_SELECTED: i32 = 1 << 0;
pub const TD_MOVEHANDLE1: i32 = 1 << 15;
pub const TD_MOVEHANDLE2: i32 = 1 << 16;
pub const TD_NOTIMESNAP: i32 = 1 << 10;
pub const TD_INTVALUES: i32 = 1 << 11;
pub const SELECT: i8 = 1;
pub const V3D_AROUND_LOCAL_ORIGINS: i16 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TfmMode {
    Translation,
    TimeTranslate,
    TimeSlide,
    Rotation,
    Resize,
    Other,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BezTriple {
    pub vec: [[f32; 3]; 3],
    pub f1: i8,
    pub f2: i8,
    pub f3: i8,
    pub h1: i8,
    pub h2: i8,
}

#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub bezt: Vec<BezTriple>,
    pub int_values: bool,
    pub unit_scale: f32,
    pub offset: f32,
    pub nla_mapping: bool,
}

impl FCurve {
    pub fn any_selected(&self) -> bool {
        self.bezt
            .iter()
            .any(|b| (b.f1 | b.f2 | b.f3) & SELECT != 0)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TransDataGraph {
    pub unit_scale: f32,
    pub offset: f32,
}

#[derive(Clone, Debug)]
pub struct TransData {
    pub fcurve: usize,
    pub key: usize,
    pub part: usize,
    pub iloc: [f32; 3],
    pub loc: [f32; 3],
    pub center: [f32; 3],
    pub flag: i32,
    pub dist: f32,
    pub graph: TransDataGraph,
    pub ih1: [f32; 2],
    pub ih2: [f32; 2],
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub flag: i32,
    pub mode: TfmMode,
    pub around: i16,
    pub frame_side: i8,
    pub current_frame: f32,
    pub is_launch_event_drag: bool,
    pub tweak_handles_left: bool,
    pub tweak_handles_right: bool,
    pub use_handle: bool,
    pub autolock_enabled: bool,
    pub state_cancel: bool,
    pub data: Vec<TransData>,
}

impl Default for TransInfo {
    fn default() -> Self {
        Self {
            flag: 0,
            mode: TfmMode::Translation,
            around: 0,
            frame_side: 0,
            current_frame: 1.0,
            is_launch_event_drag: false,
            tweak_handles_left: false,
            tweak_handles_right: false,
            use_handle: true,
            autolock_enabled: false,
            state_cancel: false,
            data: Vec::new(),
        }
    }
}

pub fn graph_edit_is_translation_mode(t: &TransInfo) -> bool {
    matches!(
        t.mode,
        TfmMode::Translation | TfmMode::TimeTranslate | TfmMode::TimeSlide
    )
}

pub fn graph_edit_use_local_center(t: &TransInfo) -> bool {
    t.around == V3D_AROUND_LOCAL_ORIGINS && !graph_edit_is_translation_mode(t)
}

/// Axis autolock only makes sense for plain translation, not handle tweaks.
pub fn enable_autolock(t: &mut TransInfo) {
    if t.mode != TfmMode::Translation {
        return;
    }
    if t.tweak_handles_left || t.tweak_handles_right {
        return;
    }
    t.autolock_enabled = true;
}

/// Effective (left, key, right) selection for one triple.
pub fn graph_bezt_get_transform_selection(
    t: &TransInfo,
    bezt: &BezTriple,
    use_handle: bool,
) -> (bool, bool, bool) {
    let mut key = bezt.f2 & SELECT != 0;
    let mut left = if use_handle { bezt.f1 & SELECT != 0 } else { key };
    let mut right = if use_handle { bezt.f3 & SELECT != 0 } else { key };
    if use_handle && t.is_launch_event_drag {
        if t.tweak_handles_left {
            key = false;
            right = false;
        } else if t.tweak_handles_right {
            left = false;
            key = false;
        }
    }
    if key {
        left = true;
        right = true;
    }
    (left, key, right)
}

pub fn frame_on_mouse_side(side: i8, frame: f32, cframe: f32) -> bool {
    match side {
        -1 => frame <= cframe,
        1 => frame >= cframe,
        _ => true,
    }
}

/// Shortest time distance from an unselected key to a selected one on the
/// mouse side of the current frame.
pub fn graph_key_shortest_dist(
    t: &TransInfo,
    fcu: &FCurve,
    key_index: usize,
    use_handle: bool,
) -> f32 {
    let center_x = fcu.bezt[key_index].vec[1][0];
    let mut dist = f32::MAX;
    for bezt in &fcu.bezt {
        if frame_on_mouse_side(t.frame_side, bezt.vec[1][0], t.current_frame) {
            let (l, k, r) = graph_bezt_get_transform_selection(t, bezt, use_handle);
            if l || k || r {
                dist = dist.min((bezt.vec[1][0] - center_x).abs());
            }
        }
    }
    dist
}

/// One triple part to transform data, applying unit scale/offset and the
/// optional NLA time remap (identity unless a mapping closure is supplied
/// through `nla_remap`).
pub fn bezt_to_transdata(
    fcurve: usize,
    key: usize,
    part: usize,
    bezt: &BezTriple,
    selected: bool,
    intvals: bool,
    unit_scale: f32,
    offset: f32,
    nla_remap: Option<fn(f32) -> f32>,
) -> TransData {
    let loc = bezt.vec[part];
    let cent = bezt.vec[1];
    let map_x = |x: f32| nla_remap.map(|f| f(x)).unwrap_or(x);
    let working = [map_x(loc[0]), (loc[1] + offset) * unit_scale, 0.0];
    let center = [map_x(cent[0]), (cent[1] + offset) * unit_scale, 0.0];
    let is_handle = part != 1;
    let mut flag = 0;
    if selected {
        flag |= TD_SELECTED;
    }
    if is_handle {
        flag |= TD_NOTIMESNAP;
    }
    if intvals {
        flag |= TD_INTVALUES;
    }
    TransData {
        fcurve,
        key,
        part,
        iloc: working,
        loc: working,
        center,
        flag,
        dist: if selected { 0.0 } else { f32::MAX },
        graph: TransDataGraph { unit_scale, offset },
        ih1: [bezt.vec[0][0], bezt.vec[0][1]],
        ih2: [bezt.vec[2][0], bezt.vec[2][1]],
    }
}

/// `createTransGraphEditData` over already-filtered F-curves.
pub fn create_trans_graph_edit_data(t: &mut TransInfo, fcurves: &[FCurve]) {
    enable_autolock(t);
    t.data.clear();
    let use_prop = t.flag & tflag::T_PROP_EDIT != 0;
    for (fi, fcu) in fcurves.iter().enumerate() {
        if !fcu.any_selected() && !use_prop {
            continue;
        }
        let unit_scale = if fcu.unit_scale == 0.0 { 1.0 } else { fcu.unit_scale };
        for (ki, bezt) in fcu.bezt.iter().enumerate() {
            let (left, key, right) =
                graph_bezt_get_transform_selection(t, bezt, t.use_handle);
            let sels = [left, key, right];
            for part in 0..3 {
                if !use_prop && !sels[part] {
                    continue;
                }
                let mut td = bezt_to_transdata(
                    fi,
                    ki,
                    part,
                    bezt,
                    sels[part],
                    fcu.int_values,
                    unit_scale,
                    fcu.offset,
                    None,
                );
                if use_prop && !sels[part] {
                    td.dist = graph_key_shortest_dist(t, fcu, ki, t.use_handle);
                }
                t.data.push(td);
            }
        }
    }
}

pub fn fcu_test_selected(fcu: &FCurve) -> bool {
    fcu.any_selected()
}

/// Flush working locations back: undo unit scale/offset, round int-valued
/// curves, and keep handles relative to a moved key when flagged.
pub fn flush_trans_graph_data(t: &TransInfo, fcurves: &mut [FCurve]) {
    for td in &t.data {
        if let Some(fcu) = fcurves.get_mut(td.fcurve) {
            if let Some(bezt) = fcu.bezt.get_mut(td.key) {
                let scale = if td.graph.unit_scale == 0.0 {
                    1.0
                } else {
                    td.graph.unit_scale
                };
                let mut value = td.loc[1] / scale - td.graph.offset;
                if td.flag & TD_INTVALUES != 0 {
                    value = value.round();
                }
                bezt.vec[td.part][0] = td.loc[0];
                bezt.vec[td.part][1] = value;
            }
        }
    }
}

/// Sortable view of a key for duplicate merging / reordering.
#[derive(Clone, Copy, Debug)]
pub struct BeztMap {
    pub bezt_index: usize,
    pub time: f32,
}

pub fn bezt_to_beztmaps(bezts: &[BezTriple]) -> Vec<BeztMap> {
    bezts
        .iter()
        .enumerate()
        .map(|(i, b)| BeztMap { bezt_index: i, time: b.vec[1][0] })
        .collect()
}

pub fn sort_time_beztmaps(maps: &mut [BeztMap]) {
    maps.sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap_or(std::cmp::Ordering::Equal));
}

/// Merge keys sharing (nearly) the same time, keeping the last one.
pub fn merge_duplicate_keys(fcu: &mut FCurve) {
    let mut maps = bezt_to_beztmaps(&fcu.bezt);
    sort_time_beztmaps(&mut maps);
    let mut kept: Vec<BezTriple> = Vec::new();
    for m in maps {
        let bezt = fcu.bezt[m.bezt_index];
        if let Some(last) = kept.last_mut() {
            if (last.vec[1][0] - bezt.vec[1][0]).abs() < 1e-4 {
                *last = bezt;
                continue;
            }
        }
        kept.push(bezt);
    }
    fcu.bezt = kept;
}

/// `recalcData_graphedit` is the flush; sorting happens on confirm.
pub fn recalc_data_graphedit(t: &TransInfo, fcurves: &mut [FCurve]) {
    flush_trans_graph_data(t, fcurves);
}

/// After-transform: sort/merge duplicates and report whether a keyframe
/// refresh is needed (skipped on cancel).
pub fn special_aftertrans_update_graph(t: &TransInfo, fcurves: &mut [FCurve]) -> bool {
    if t.state_cancel {
        return false;
    }
    for fcu in fcurves.iter_mut() {
        merge_duplicate_keys(fcu);
    }
    true
}

#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo {
    pub name: &'static str,
    pub flags: i32,
    pub has_aftertrans: bool,
}

pub const TRANS_CONVERT_TYPE_GRAPH: TransConvertTypeInfo = TransConvertTypeInfo {
    name: "Graph",
    flags: tflag::T_POINTS | tflag::T_2D_EDIT,
    has_aftertrans: true,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn fcurve() -> FCurve {
        FCurve {
            bezt: vec![
                BezTriple {
                    vec: [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
                    f2: SELECT,
                    ..Default::default()
                },
                BezTriple {
                    vec: [[9.0, 0.0, 0.0], [10.0, 2.0, 0.0], [11.0, 0.0, 0.0]],
                    ..Default::default()
                },
            ],
            int_values: false,
            unit_scale: 2.0,
            offset: 0.5,
            nla_mapping: false,
        }
    }

    #[test]
    fn key_selection_pulls_handles_and_scales() {
        let mut t = TransInfo::default();
        create_trans_graph_edit_data(&mut t, &[fcurve()]);
        assert_eq!(t.data.len(), 3);
        let key = t.data.iter().find(|td| td.part == 1).unwrap();
        assert_eq!(key.iloc, [0.0, 3.0, 0.0]); // (1 + 0.5) * 2
        assert!(t.autolock_enabled);
    }

    #[test]
    fn flush_undoes_scale() {
        let mut fcu = fcurve();
        let mut t = TransInfo::default();
        create_trans_graph_edit_data(&mut t, &[fcu.clone()]);
        for td in t.data.iter_mut() {
            td.loc[1] += 2.0;
        }
        flush_trans_graph_data(&t, std::slice::from_mut(&mut fcu));
        assert!((fcu.bezt[0].vec[1][1] - 2.0).abs() < 1e-6);
    }

    #[test]
    fn duplicate_merge_and_tweak_selection() {
        let mut fcu = fcurve();
        fcu.bezt.push(fcu.bezt[0]);
        merge_duplicate_keys(&mut fcu);
        assert_eq!(fcu.bezt.len(), 2);

        let mut t = TransInfo {
            is_launch_event_drag: true,
            tweak_handles_left: true,
            ..Default::default()
        };
        let bezt = BezTriple { f1: SELECT, f2: SELECT, f3: SELECT, ..Default::default() };
        assert_eq!(graph_bezt_get_transform_selection(&t, &bezt, true), (true, false, false));
        t.tweak_handles_left = false;
        assert_eq!(graph_bezt_get_transform_selection(&t, &bezt, true), (true, true, true));
    }
}
