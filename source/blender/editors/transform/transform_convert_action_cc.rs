//! Rust conversion of `transform_convert_action.cc` (Action / Dope Sheet).
//!
//! Time-domain transform data for F-curve keys, grease-pencil frames and
//! mask shape frames, filtered by mouse side of the current frame, with
//! proportional editing in time and post-transform cleanup/sorting.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_action.cc";
pub const ORIGINAL_LINES: u32 = 1419;
pub const STATUS: &str = "written-partial: anim-context filtering, NLA mapping, markers and keyframe refresh are caller hooks";

pub mod tflag {
    pub const T_POINTS: i32 = 1 << 1;
    pub const T_PROP_EDIT: i32 = 1 << 4;
    pub const T_2D_EDIT: i32 = 1 << 8;
}
pub const TD_SELECTED: i32 = 1 << 0;
pub const TD_NO_LOC: i32 = 1 << 9;
pub const TD_INTVALUES: i32 = 1 << 11;
pub const TD_MOVEHANDLE1: i32 = 1 << 15;
pub const TD_MOVEHANDLE2: i32 = 1 << 16;
pub const TD_GREASE_PENCIL_FRAME: i32 = 1 << 19;
pub const SELECT: i8 = 1;
pub const GP_FRAME_SELECT: i32 = 1 << 0;
pub const MASK_SHAPE_SELECT: i32 = 1 << 0;

/// Frame-side codes: 'L', 'R', 'B' (both).
pub mod side {
    pub const LEFT: i8 = b'L' as i8;
    pub const RIGHT: i8 = b'R' as i8;
    pub const BOTH: i8 = b'B' as i8;
}

pub fn frame_on_mouse_side(side: i8, frame: f32, cframe: f32) -> bool {
    match side {
        side::LEFT => frame <= cframe,
        side::RIGHT => frame >= cframe,
        _ => true,
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BezTriple {
    pub vec: [[f32; 3]; 3],
    pub f2: i8,
}

#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub bezt: Vec<BezTriple>,
    pub int_values: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct GpFrame {
    pub framenum: i32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct GpLayer {
    pub frames: Vec<GpFrame>,
    /// Fake drawing users held during transform.
    pub fake_users: i32,
    pub trans_data_frame: Option<i32>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MaskLayerShape {
    pub frame: i32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct MaskLayer {
    pub shapes: Vec<MaskLayerShape>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    FCurveKey,
    GpFrame,
    GreasePencilFrame,
    MaskShape,
}

#[derive(Clone, Debug)]
pub struct TransData {
    pub kind: SourceKind,
    pub source: usize,
    pub index: usize,
    pub iloc: [f32; 3],
    pub loc: [f32; 3],
    pub center: [f32; 3],
    pub flag: i32,
    pub dist: f32,
    pub int_value: bool,
}

pub fn is_td2d_int(td: &TransData) -> bool {
    td.int_value || td.flag & TD_INTVALUES != 0
}

/// Hold drawings alive while their frames are being moved.
pub fn grease_pencil_transdata_add_fake_drawing_users(layers: &mut [GpLayer]) {
    for layer in layers.iter_mut() {
        layer.fake_users += 1;
    }
}

pub fn grease_pencil_transdata_remove_fake_drawing_users(layers: &mut [GpLayer]) {
    for layer in layers.iter_mut() {
        layer.fake_users = (layer.fake_users - 1).max(0);
    }
}

/// Layer trans-data bookkeeping: initialize/reset/update/apply the frame
/// currently being transformed.
pub fn grease_pencil_layer_initialize_trans_data(layer: &mut GpLayer, frame: i32) -> bool {
    if layer.frames.iter().any(|f| f.framenum == frame) {
        layer.trans_data_frame = Some(frame);
        true
    } else {
        false
    }
}

pub fn grease_pencil_layer_reset_trans_data(layer: &mut GpLayer) -> bool {
    layer.trans_data_frame.take().is_some()
}

pub fn grease_pencil_layer_update_trans_data(layer: &mut GpLayer, new_frame: i32) -> bool {
    if layer.trans_data_frame.is_some() {
        layer.trans_data_frame = Some(new_frame);
        true
    } else {
        false
    }
}

pub fn grease_pencil_layer_apply_trans_data(layer: &mut GpLayer, from: i32) -> bool {
    if let Some(to) = layer.trans_data_frame.take() {
        for f in layer.frames.iter_mut() {
            if f.framenum == from {
                f.framenum = to;
                layer.frames.sort_by_key(|f| f.framenum);
                return true;
            }
        }
    }
    false
}

fn count_selected<T>(
    items: &[T],
    side: i8,
    cfra: f32,
    is_prop_edit: bool,
    frame_of: impl Fn(&T) -> f32,
    selected: impl Fn(&T) -> bool,
) -> usize {
    let mut count = 0;
    let mut any_selected = false;
    for item in items {
        if frame_on_mouse_side(side, frame_of(item), cfra) {
            if selected(item) {
                any_selected = true;
                count += 1;
            } else if is_prop_edit {
                count += 1;
            }
        }
    }
    // Proportional editing only expands a non-empty selection.
    if is_prop_edit && !any_selected {
        // Original counts all on-side items, then the caller drops the
        // container when nothing is selected; mirror by returning count
        // only when a selection exists somewhere on-side.
        return 0;
    }
    count
}

pub fn count_fcurve_keys(fcu: &FCurve, side: i8, cfra: f32, is_prop_edit: bool) -> usize {
    count_selected(
        &fcu.bezt,
        side,
        cfra,
        is_prop_edit,
        |b| b.vec[1][0],
        |b| b.f2 & SELECT != 0,
    )
}

pub fn count_gplayer_frames(gpl: &GpLayer, side: i8, cfra: f32, is_prop_edit: bool) -> usize {
    count_selected(
        &gpl.frames,
        side,
        cfra,
        is_prop_edit,
        |f| f.framenum as f32,
        |f| f.flag & GP_FRAME_SELECT != 0,
    )
}

pub fn count_grease_pencil_frames(
    layer: &GpLayer,
    side: i8,
    cfra: f32,
    is_prop_edit: bool,
    selected_frames: &[i32],
) -> usize {
    count_selected(
        &layer.frames,
        side,
        cfra,
        is_prop_edit,
        |f| f.framenum as f32,
        |f| selected_frames.contains(&f.framenum),
    )
}

pub fn count_masklayer_frames(
    masklay: &MaskLayer,
    side: i8,
    cfra: f32,
    is_prop_edit: bool,
) -> usize {
    count_selected(
        &masklay.shapes,
        side,
        cfra,
        is_prop_edit,
        |s| s.frame as f32,
        |s| s.flag & MASK_SHAPE_SELECT != 0,
    )
}

/// Build one time-domain entry. Handles move with the key; the value axis
/// is locked (`TD_NO_LOC` semantics are handled by the mode, x is time).
pub fn time_to_trans_data(
    kind: SourceKind,
    source: usize,
    index: usize,
    time: f32,
    selected: bool,
    int_value: bool,
) -> TransData {
    let mut flag = TD_MOVEHANDLE1 | TD_MOVEHANDLE2;
    if selected {
        flag |= TD_SELECTED;
    }
    if int_value {
        flag |= TD_INTVALUES;
    }
    if kind == SourceKind::GreasePencilFrame {
        flag |= TD_GREASE_PENCIL_FRAME;
    }
    TransData {
        kind,
        source,
        index,
        iloc: [time, 0.0, 0.0],
        loc: [time, 0.0, 0.0],
        center: [time, 0.0, 0.0],
        flag,
        dist: if selected { 0.0 } else { f32::MAX },
        int_value,
    }
}

fn fill_distances(data: &mut [TransData]) {
    let selected_times: Vec<f32> = data
        .iter()
        .filter(|td| td.flag & TD_SELECTED != 0)
        .map(|td| td.iloc[0])
        .collect();
    for td in data.iter_mut() {
        if td.flag & TD_SELECTED == 0 {
            td.dist = selected_times
                .iter()
                .map(|s| (s - td.iloc[0]).abs())
                .fold(f32::MAX, f32::min);
            if td.dist == f32::MAX {
                td.dist = 0.0;
            }
        }
    }
}

pub fn action_fcurve_to_trans_data(
    out: &mut Vec<TransData>,
    source: usize,
    fcu: &FCurve,
    side: i8,
    cfra: f32,
    is_prop_edit: bool,
) {
    let start = out.len();
    for (i, bezt) in fcu.bezt.iter().enumerate() {
        if !frame_on_mouse_side(side, bezt.vec[1][0], cfra) {
            continue;
        }
        let selected = bezt.f2 & SELECT != 0;
        if !selected && !is_prop_edit {
            continue;
        }
        out.push(time_to_trans_data(
            SourceKind::FCurveKey,
            source,
            i,
            bezt.vec[1][0],
            selected,
            fcu.int_values,
        ));
    }
    fill_distances(&mut out[start..]);
}

pub fn gp_layer_to_trans_data(
    out: &mut Vec<TransData>,
    source: usize,
    gpl: &GpLayer,
    side: i8,
    cfra: f32,
    is_prop_edit: bool,
) -> usize {
    let start = out.len();
    for (i, f) in gpl.frames.iter().enumerate() {
        if !frame_on_mouse_side(side, f.framenum as f32, cfra) {
            continue;
        }
        let selected = f.flag & GP_FRAME_SELECT != 0;
        if !selected && !is_prop_edit {
            continue;
        }
        out.push(time_to_trans_data(
            SourceKind::GpFrame,
            source,
            i,
            f.framenum as f32,
            selected,
            true,
        ));
    }
    fill_distances(&mut out[start..]);
    out.len() - start
}

pub fn grease_pencil_layer_to_trans_data(
    out: &mut Vec<TransData>,
    source: usize,
    layer: &GpLayer,
    side: i8,
    cfra: f32,
    is_prop_edit: bool,
    selected_frames: &[i32],
) -> usize {
    let start = out.len();
    for (i, f) in layer.frames.iter().enumerate() {
        if !frame_on_mouse_side(side, f.framenum as f32, cfra) {
            continue;
        }
        let selected = selected_frames.contains(&f.framenum);
        if !selected && !is_prop_edit {
            continue;
        }
        out.push(time_to_trans_data(
            SourceKind::GreasePencilFrame,
            source,
            i,
            f.framenum as f32,
            selected,
            true,
        ));
    }
    fill_distances(&mut out[start..]);
    out.len() - start
}

pub fn mask_layer_to_trans_data(
    out: &mut Vec<TransData>,
    source: usize,
    masklay: &MaskLayer,
    side: i8,
    cfra: f32,
    is_prop_edit: bool,
) -> usize {
    let start = out.len();
    for (i, s) in masklay.shapes.iter().enumerate() {
        if !frame_on_mouse_side(side, s.frame as f32, cfra) {
            continue;
        }
        let selected = s.flag & MASK_SHAPE_SELECT != 0;
        if !selected && !is_prop_edit {
            continue;
        }
        out.push(time_to_trans_data(
            SourceKind::MaskShape,
            source,
            i,
            s.frame as f32,
            selected,
            true,
        ));
    }
    fill_distances(&mut out[start..]);
    out.len() - start
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapMode {
    None,
    Frame,
    Second,
    Marker,
    NearestFrameStep,
}

pub fn invert_snap(snap: SnapMode) -> SnapMode {
    // Toggling snap in the action editor swaps frame snapping on/off.
    match snap {
        SnapMode::None => SnapMode::Frame,
        SnapMode::Frame => SnapMode::None,
        other => other,
    }
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub flag: i32,
    pub frame_side: i8,
    pub current_frame: f32,
    pub data: Vec<TransData>,
    pub state_cancel: bool,
    pub mode_is_time_translate: bool,
    pub mode_is_time_scale: bool,
    pub values_final: [f32; 4],
}

impl Default for TransInfo {
    fn default() -> Self {
        Self {
            flag: 0,
            frame_side: side::BOTH,
            current_frame: 1.0,
            data: Vec::new(),
            state_cancel: false,
            mode_is_time_translate: false,
            mode_is_time_scale: false,
            values_final: [0.0; 4],
        }
    }
}

/// `createTransActionData` over pre-filtered sources.
pub fn create_trans_action_data(
    t: &mut TransInfo,
    fcurves: &[FCurve],
    gp_layers: &[GpLayer],
    mask_layers: &[MaskLayer],
) {
    let is_prop = t.flag & tflag::T_PROP_EDIT != 0;
    t.data.clear();
    for (i, fcu) in fcurves.iter().enumerate() {
        if count_fcurve_keys(fcu, t.frame_side, t.current_frame, is_prop) > 0 {
            action_fcurve_to_trans_data(
                &mut t.data,
                i,
                fcu,
                t.frame_side,
                t.current_frame,
                is_prop,
            );
        }
    }
    for (i, gpl) in gp_layers.iter().enumerate() {
        gp_layer_to_trans_data(&mut t.data, i, gpl, t.frame_side, t.current_frame, is_prop);
    }
    for (i, ml) in mask_layers.iter().enumerate() {
        mask_layer_to_trans_data(&mut t.data, i, ml, t.frame_side, t.current_frame, is_prop);
    }
}

/// Flush times back (rounded for int sources), shifting F-curve handles by
/// the same delta as their key.
pub fn recalc_data_actedit(
    t: &TransInfo,
    fcurves: &mut [FCurve],
    gp_layers: &mut [GpLayer],
    mask_layers: &mut [MaskLayer],
) {
    for td in &t.data {
        let delta = td.loc[0] - td.iloc[0];
        match td.kind {
            SourceKind::FCurveKey => {
                if let Some(bezt) = fcurves
                    .get_mut(td.source)
                    .and_then(|f| f.bezt.get_mut(td.index))
                {
                    for part in 0..3 {
                        bezt.vec[part][0] += delta;
                    }
                }
            }
            SourceKind::GpFrame | SourceKind::GreasePencilFrame => {
                if let Some(f) = gp_layers
                    .get_mut(td.source)
                    .and_then(|l| l.frames.get_mut(td.index))
                {
                    f.framenum = td.loc[0].round() as i32;
                }
            }
            SourceKind::MaskShape => {
                if let Some(s) = mask_layers
                    .get_mut(td.source)
                    .and_then(|l| l.shapes.get_mut(td.index))
                {
                    s.frame = td.loc[0].round() as i32;
                }
            }
        }
    }
}

pub fn masklay_shape_cmp_frame(a: &MaskLayerShape, b: &MaskLayerShape) -> std::cmp::Ordering {
    a.frame.cmp(&b.frame)
}

pub fn posttrans_mask_clean(mask_layers: &mut [MaskLayer]) {
    for ml in mask_layers.iter_mut() {
        ml.shapes.sort_by(masklay_shape_cmp_frame);
        ml.shapes.dedup_by_key(|s| s.frame);
    }
}

pub fn posttrans_gpd_clean(gp_layers: &mut [GpLayer]) {
    for gpl in gp_layers.iter_mut() {
        gpl.frames.sort_by_key(|f| f.framenum);
        gpl.frames.dedup_by_key(|f| f.framenum);
    }
}

pub fn posttrans_action_clean(fcurves: &mut [FCurve]) {
    for fcu in fcurves.iter_mut() {
        fcu.bezt
            .sort_by(|a, b| a.vec[1][0].partial_cmp(&b.vec[1][0]).unwrap_or(std::cmp::Ordering::Equal));
    }
}

/// After-transform cleanup; returns whether markers should be post-applied.
pub fn special_aftertrans_update_actedit(
    t: &TransInfo,
    fcurves: &mut [FCurve],
    gp_layers: &mut [GpLayer],
    mask_layers: &mut [MaskLayer],
) -> bool {
    posttrans_action_clean(fcurves);
    posttrans_gpd_clean(gp_layers);
    posttrans_mask_clean(mask_layers);
    !t.state_cancel && (t.mode_is_time_translate || t.mode_is_time_scale)
}

#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo {
    pub name: &'static str,
    pub flags: i32,
    pub has_aftertrans: bool,
}

pub const TRANS_CONVERT_TYPE_ACTION: TransConvertTypeInfo = TransConvertTypeInfo {
    name: "Action",
    flags: tflag::T_POINTS | tflag::T_2D_EDIT,
    has_aftertrans: true,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_filter_and_counts() {
        let fcu = FCurve {
            bezt: vec![
                BezTriple { vec: [[0.0; 3], [5.0, 0.0, 0.0], [0.0; 3]], f2: SELECT },
                BezTriple { vec: [[0.0; 3], [20.0, 0.0, 0.0], [0.0; 3]], f2: SELECT },
            ],
            int_values: false,
        };
        assert_eq!(count_fcurve_keys(&fcu, side::RIGHT, 10.0, false), 1);
        assert_eq!(count_fcurve_keys(&fcu, side::BOTH, 10.0, false), 2);
    }

    #[test]
    fn create_flush_and_clean() {
        let mut fcu = FCurve {
            bezt: vec![BezTriple {
                vec: [[4.0, 0.0, 0.0], [5.0, 1.0, 0.0], [6.0, 0.0, 0.0]],
                f2: SELECT,
            }],
            int_values: false,
        };
        let mut t = TransInfo::default();
        create_trans_action_data(&mut t, &[fcu.clone()], &[], &[]);
        assert_eq!(t.data.len(), 1);
        t.data[0].loc[0] = 8.0;
        recalc_data_actedit(&t, std::slice::from_mut(&mut fcu), &mut [], &mut []);
        assert_eq!(fcu.bezt[0].vec[1][0], 8.0);
        assert_eq!(fcu.bezt[0].vec[0][0], 7.0);
    }

    #[test]
    fn fake_users_and_snap_invert() {
        let mut layers = vec![GpLayer::default()];
        grease_pencil_transdata_add_fake_drawing_users(&mut layers);
        assert_eq!(layers[0].fake_users, 1);
        grease_pencil_transdata_remove_fake_drawing_users(&mut layers);
        assert_eq!(layers[0].fake_users, 0);
        assert_eq!(invert_snap(SnapMode::Frame), SnapMode::None);
    }
}
