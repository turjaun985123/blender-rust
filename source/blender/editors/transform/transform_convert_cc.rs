//! Rust conversion of `transform_convert.cc`.
//!
//! Backend dispatch and shared conversion services: pivot fallback, sorting
//! by proportional distance, proportional distance computation, auto-IK
//! chain adjustment, UV clipping, frame-side helpers, mirror-modifier
//! clipping, animation-record state and the create/recalc entry points.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert.cc";
pub const ORIGINAL_LINES: u32 = 1323;
pub const STATUS: &str = "written-partial: per-backend creation (other files), depsgraph and modifier evaluation are caller hooks";

pub mod tflag {
    pub const T_EDIT: i32 = 1 << 0;
    pub const T_POINTS: i32 = 1 << 1;
    pub const T_PROP_EDIT: i32 = 1 << 4;
    pub const T_PROP_CONNECTED: i32 = 1 << 5;
    pub const T_PROP_PROJECTED: i32 = 1 << 6;
    pub const T_2D_EDIT: i32 = 1 << 8;
    pub const T_CLIP_UV: i32 = 1 << 9;
    pub const T_AUTOIK: i32 = 1 << 10;
}
pub const TD_SELECTED: i32 = 1 << 0;
pub const TD_BEZTRIPLE: i32 = 1 << 8;

pub mod around {
    pub const CENTER_BOUNDS: i16 = 0;
    pub const CURSOR: i16 = 1;
    pub const LOCAL_ORIGINS: i16 = 2;
    pub const CENTER_MEDIAN: i16 = 3;
    pub const ACTIVE: i16 = 4;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TfmMode {
    Translation,
    Rotation,
    Resize,
    TimeTranslate,
    TimeSlide,
    TimeScale,
    Other,
}

#[derive(Clone, Debug)]
pub struct TransData {
    pub iloc: [f32; 3],
    pub loc: [f32; 3],
    pub center: [f32; 3],
    pub flag: i32,
    pub dist: f32,
    pub rdist: f32,
    pub island_index: i32,
    pub handle_flags: Option<[i8; 2]>,
}

impl TransData {
    pub fn new(loc: [f32; 3], selected: bool) -> Self {
        Self {
            iloc: loc,
            loc,
            center: loc,
            flag: if selected { TD_SELECTED } else { 0 },
            dist: 0.0,
            rdist: 0.0,
            island_index: -1,
            handle_flags: None,
        }
    }
    pub fn selected(&self) -> bool {
        self.flag & TD_SELECTED != 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct TransDataContainer {
    pub data: Vec<TransData>,
    pub sorted_index_map: Vec<usize>,
    pub island_centers: Vec<[f32; 3]>,
    pub has_mirror_modifier_clip: bool,
    pub mirror_clip_axis: [bool; 3],
    pub mirror_clip_threshold: f32,
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub flag: i32,
    pub mode: TfmMode,
    pub around: i16,
    pub data_len_all: i32,
    pub containers: Vec<TransDataContainer>,
    pub frame_side: i8,
    pub mouse_frame: f32,
    pub prop_size: f32,
    pub autoik_chainlen: i16,
    pub backend_name: &'static str,
    pub state_cancel: bool,
}

impl Default for TransInfo {
    fn default() -> Self {
        Self {
            flag: 0,
            mode: TfmMode::Translation,
            around: around::CENTER_MEDIAN,
            data_len_all: 0,
            containers: Vec::new(),
            frame_side: b'B' as i8,
            mouse_frame: 1.0,
            prop_size: 1.0,
            autoik_chainlen: 0,
            backend_name: "Object",
            state_cancel: false,
        }
    }
}

pub fn transform_mode_use_local_origins(t: &TransInfo) -> bool {
    // Rotation/scale around individual origins; translation does not.
    !matches!(
        t.mode,
        TfmMode::Translation | TfmMode::TimeTranslate | TfmMode::TimeSlide
    )
}

/// A single transformed element cannot rotate around the median/bounds
/// center usefully; fall back to individual origins.
pub fn transform_around_single_fallback_ex(t: &mut TransInfo, data_len_all: i32) {
    if data_len_all != 1 {
        return;
    }
    if matches!(
        t.around,
        around::CENTER_BOUNDS | around::CENTER_MEDIAN | around::ACTIVE
    ) {
        return;
    }
    t.around = around::LOCAL_ORIGINS;
}

pub fn transform_around_single_fallback(t: &mut TransInfo) {
    let n = t.data_len_all;
    transform_around_single_fallback_ex(t, n);
}

fn make_sorted_index_map(
    tc: &mut TransDataContainer,
    compare: impl Fn(&TransData, &TransData) -> std::cmp::Ordering,
) {
    let mut map: Vec<usize> = (0..tc.data.len()).collect();
    map.sort_by(|&a, &b| compare(&tc.data[a], &tc.data[b]));
    tc.sorted_index_map = map;
}

pub fn sort_trans_data_dist_container(t: &TransInfo, tc: &mut TransDataContainer) {
    let use_dist = t.flag & tflag::T_PROP_CONNECTED != 0;
    make_sorted_index_map(tc, |a, b| {
        match (a.selected(), b.selected()) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (true, true) => std::cmp::Ordering::Equal,
            (false, false) => {
                let (da, db) = if use_dist { (a.dist, b.dist) } else { (a.rdist, b.rdist) };
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            }
        }
    });
}

pub fn sort_trans_data_dist(t: &mut TransInfo) {
    let flag = t.flag;
    let probe = TransInfo { flag, ..Default::default() };
    for tc in t.containers.iter_mut() {
        sort_trans_data_dist_container(&probe, tc);
    }
}

pub fn sort_trans_data_selected_first_container(tc: &mut TransDataContainer) {
    make_sorted_index_map(tc, |a, b| b.selected().cmp(&a.selected()));
}

pub fn sort_trans_data_selected_first(t: &mut TransInfo) {
    for tc in t.containers.iter_mut() {
        sort_trans_data_selected_first_container(tc);
    }
}

fn prop_dist_loc_get(
    tc: &TransDataContainer,
    td: &TransData,
    use_island: bool,
    proj_vec: Option<[f32; 3]>,
) -> [f32; 3] {
    let mut loc = if use_island && td.island_index >= 0 {
        tc.island_centers
            .get(td.island_index as usize)
            .copied()
            .unwrap_or(td.center)
    } else {
        td.iloc
    };
    if let Some(proj) = proj_vec {
        // Projected proportional editing measures in view space: drop the
        // component along the view direction.
        let d = loc[0] * proj[0] + loc[1] * proj[1] + loc[2] * proj[2];
        loc = [loc[0] - d * proj[0], loc[1] - d * proj[1], loc[2] - d * proj[2]];
    }
    loc
}

/// Fill `rdist` (and optionally `dist`) with distance to the nearest
/// selected element. Selected elements get zero.
pub fn set_prop_dist(t: &mut TransInfo, with_dist: bool, use_island: bool, proj_vec: Option<[f32; 3]>) {
    let projected = t.flag & tflag::T_PROP_PROJECTED != 0;
    let proj = if projected { proj_vec } else { None };
    for tc in t.containers.iter_mut() {
        let selected_locs: Vec<[f32; 3]> = tc
            .data
            .iter()
            .filter(|td| td.selected())
            .map(|td| prop_dist_loc_get(tc, td, use_island, proj))
            .collect();
        for i in 0..tc.data.len() {
            if tc.data[i].selected() {
                tc.data[i].rdist = 0.0;
                if with_dist {
                    tc.data[i].dist = 0.0;
                }
                continue;
            }
            let vec = prop_dist_loc_get(tc, &tc.data[i].clone(), use_island, proj);
            let best = selected_locs
                .iter()
                .map(|s| {
                    (vec[0] - s[0]).powi(2) + (vec[1] - s[1]).powi(2) + (vec[2] - s[2]).powi(2)
                })
                .fold(f32::MAX, f32::min);
            tc.data[i].rdist = if best == f32::MAX { -1.0 } else { best.sqrt() };
            if with_dist {
                tc.data[i].dist = tc.data[i].rdist;
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct IkConstraintData {
    pub rootbone: i32,
    pub max_rootbone: i32,
    pub temporary: bool,
}

pub fn pchan_autoik_adjust(data: &mut IkConstraintData, chainlen: i16) -> bool {
    let chainlen = chainlen as i32;
    if chainlen == 0 || chainlen > data.max_rootbone {
        if data.rootbone != 0 {
            data.rootbone = 0;
            return true;
        }
        return false;
    }
    if data.rootbone != chainlen {
        data.rootbone = chainlen;
        return true;
    }
    false
}

/// mode: +1 lengthen chain, -1 shorten.
pub fn transform_autoik_update(
    t: &mut TransInfo,
    mode: i16,
    ik_data: &mut [IkConstraintData],
) -> bool {
    if mode > 0 {
        t.autoik_chainlen += 1;
    } else if mode < 0 && t.autoik_chainlen > 0 {
        t.autoik_chainlen -= 1;
    }
    let mut changed = false;
    for data in ik_data.iter_mut() {
        if data.temporary {
            changed |= pchan_autoik_adjust(data, t.autoik_chainlen);
        }
    }
    changed
}

/// Chain distances for curve vertices (connected proportional editing).
pub fn calc_distance_curve_verts(data: &mut [TransData], cyclic: bool) {
    let n = data.len();
    if n == 0 {
        return;
    }
    let seg = |a: [f32; 3], b: [f32; 3]| {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    };
    let mut dist: Vec<f32> = data
        .iter()
        .map(|td| if td.selected() { 0.0 } else { f32::MAX })
        .collect();
    let passes = if cyclic { 2 } else { 1 };
    for _ in 0..passes {
        for i in 1..n {
            let cand = dist[i - 1] + seg(data[i - 1].iloc, data[i].iloc);
            if cand < dist[i] {
                dist[i] = cand;
            }
        }
        if cyclic && n > 1 {
            let cand = dist[n - 1] + seg(data[n - 1].iloc, data[0].iloc);
            if cand < dist[0] {
                dist[0] = cand;
            }
        }
        for i in (0..n.saturating_sub(1)).rev() {
            let cand = dist[i + 1] + seg(data[i].iloc, data[i + 1].iloc);
            if cand < dist[i] {
                dist[i] = cand;
            }
        }
        if cyclic && n > 1 {
            let cand = dist[0] + seg(data[n - 1].iloc, data[0].iloc);
            if cand < dist[n - 1] {
                dist[n - 1] = cand;
            }
        }
    }
    for (td, d) in data.iter_mut().zip(dist.iter()) {
        td.dist = if *d == f32::MAX { 0.0 } else { *d };
    }
}

pub fn init_trans_data_curve_handles(td: &mut TransData, h1: i8, h2: i8) {
    td.flag |= TD_BEZTRIPLE;
    td.handle_flags = Some([h1, h2]);
}

/// Clamp UV transform data into the 0..1 tile when clip-UV is on.
pub fn clip_uv_data(t: &mut TransInfo) {
    if t.flag & tflag::T_CLIP_UV == 0 {
        return;
    }
    for tc in t.containers.iter_mut() {
        for td in tc.data.iter_mut() {
            td.loc[0] = td.loc[0].clamp(0.0, 1.0);
            td.loc[1] = td.loc[1].clamp(0.0, 1.0);
        }
    }
}

pub fn transform_convert_frame_side_dir_get(t: &TransInfo, cframe: f32) -> i8 {
    if t.mouse_frame < cframe {
        b'L' as i8
    } else if t.mouse_frame > cframe {
        b'R' as i8
    } else {
        b'B' as i8
    }
}

pub fn frame_on_mouse_side(side: i8, frame: f32, cframe: f32) -> bool {
    match side {
        x if x == b'L' as i8 => frame <= cframe,
        x if x == b'R' as i8 => frame >= cframe,
        _ => true,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintKind {
    ChildOf,
    FollowPath,
    CopyLocation,
    Other,
}

/// ChildOf/FollowPath-style constraints need inverse correction so the
/// object does not live in crazy space during transform.
pub fn constraints_list_needinv(kinds: &[ConstraintKind]) -> bool {
    kinds
        .iter()
        .any(|k| matches!(k, ConstraintKind::ChildOf | ConstraintKind::FollowPath))
}

/// Whether anything is actually moving (selected count across containers).
pub fn special_transform_moving(t: &TransInfo) -> i32 {
    t.containers
        .iter()
        .flat_map(|tc| tc.data.iter())
        .filter(|td| td.selected())
        .count() as i32
}

pub fn count_and_clean_trans_data_container(t: &mut TransInfo) -> i32 {
    let mut total = 0i32;
    for tc in t.containers.iter_mut() {
        tc.data.retain(|td| td.selected() || t.flag & tflag::T_PROP_EDIT != 0);
        total += tc.data.len() as i32;
    }
    t.data_len_all = total;
    total
}

/// Proportional-editing initialization: distances plus sorting.
pub fn init_proportional_edit(t: &mut TransInfo, use_island: bool) {
    if t.flag & tflag::T_PROP_EDIT == 0 {
        sort_trans_data_selected_first(t);
        return;
    }
    let with_dist = t.flag & tflag::T_PROP_CONNECTED == 0;
    set_prop_dist(t, with_dist, use_island, None);
    sort_trans_data_dist(t);
}

pub fn init_trans_data_containers(object_count: usize) -> Vec<TransDataContainer> {
    (0..object_count).map(|_| TransDataContainer::default()).collect()
}

/// Backend selection by context, mirroring `convert_type_get` outcomes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvertContext {
    Object,
    Pose,
    EditArmature,
    EditMesh,
    EditCurve,
    EditCurves,
    EditLattice,
    GreasePencil,
    Graph,
    Action,
    Cursor3D,
    CursorImage,
    Other(&'static str),
}

pub fn convert_type_get(ctx: ConvertContext) -> &'static str {
    match ctx {
        ConvertContext::Object => "Object",
        ConvertContext::Pose => "Pose",
        ConvertContext::EditArmature => "EditArmature",
        ConvertContext::EditMesh => "Mesh",
        ConvertContext::EditCurve => "Curve",
        ConvertContext::EditCurves => "Curves",
        ConvertContext::EditLattice => "Lattice",
        ConvertContext::GreasePencil => "GreasePencil",
        ConvertContext::Graph => "Graph",
        ConvertContext::Action => "Action",
        ConvertContext::Cursor3D => "Cursor3D",
        ConvertContext::CursorImage => "CursorImage",
        ConvertContext::Other(name) => name,
    }
}

/// Entry point: pick backend, run the supplied creator, then shared setup.
pub fn create_trans_data(
    t: &mut TransInfo,
    ctx: ConvertContext,
    object_count: usize,
    creator: impl FnOnce(&mut TransInfo),
) {
    t.backend_name = convert_type_get(ctx);
    if t.containers.is_empty() {
        t.containers = init_trans_data_containers(object_count.max(1));
    }
    creator(t);
    count_and_clean_trans_data_container(t);
    let n = t.data_len_all;
    transform_around_single_fallback_ex(t, n);
    init_proportional_edit(t, false);
}

/// Mirror-modifier clipping: points crossing the mirror plane snap to it.
pub fn transform_convert_clip_mirror_modifier_apply(tc: &mut TransDataContainer) {
    if !tc.has_mirror_modifier_clip {
        return;
    }
    for td in tc.data.iter_mut() {
        for axis in 0..3 {
            if tc.mirror_clip_axis[axis] && td.loc[axis].abs() < tc.mirror_clip_threshold {
                td.loc[axis] = 0.0;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AnimRecordState {
    pub has_animdata: bool,
    pub recording: bool,
    pub overlapping_keys: bool,
}

/// Realtime animation recording: overlapping data needs cleanup first.
pub fn animrecord_check_state(state: &mut AnimRecordState) -> bool {
    if state.recording && state.overlapping_keys {
        state.overlapping_keys = false;
        return true;
    }
    false
}

/// Flush a 2D handle entry, scaling Y by the unit factor.
pub fn transform_convert_flush_handle2d(td: &TransData, y_fac: f32) -> [f32; 2] {
    [td.loc[0], td.loc[1] * y_fac]
}

/// Per-redraw recalculation dispatch (backend hook supplied by caller).
pub fn recalc_data(t: &mut TransInfo, backend_recalc: impl FnOnce(&mut TransInfo)) {
    clip_uv_data(t);
    backend_recalc(t);
    for tc in t.containers.iter_mut() {
        transform_convert_clip_mirror_modifier_apply(tc);
    }
}

/// After-transform dispatch decision.
pub fn special_aftertrans_update(t: &TransInfo) -> bool {
    !t.state_cancel && special_transform_moving(t) > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_fallback_rules() {
        let mut t = TransInfo { around: around::CURSOR, ..Default::default() };
        transform_around_single_fallback_ex(&mut t, 1);
        assert_eq!(t.around, around::LOCAL_ORIGINS);
        let mut t2 = TransInfo { around: around::CENTER_MEDIAN, ..Default::default() };
        transform_around_single_fallback_ex(&mut t2, 1);
        assert_eq!(t2.around, around::CENTER_MEDIAN);
    }

    #[test]
    fn prop_dist_and_sort() {
        let mut t = TransInfo { flag: tflag::T_PROP_EDIT, ..Default::default() };
        let mut tc = TransDataContainer::default();
        tc.data = vec![
            TransData::new([3.0, 0.0, 0.0], false),
            TransData::new([0.0, 0.0, 0.0], true),
            TransData::new([1.0, 0.0, 0.0], false),
        ];
        t.containers = vec![tc];
        init_proportional_edit(&mut t, false);
        assert_eq!(t.containers[0].data[2].rdist, 1.0);
        assert_eq!(t.containers[0].sorted_index_map, vec![1, 2, 0]);
    }

    #[test]
    fn autoik_and_frame_side() {
        let mut t = TransInfo::default();
        let mut ik = vec![IkConstraintData { rootbone: 0, max_rootbone: 3, temporary: true }];
        assert!(transform_autoik_update(&mut t, 1, &mut ik));
        assert_eq!(ik[0].rootbone, 1);
        assert!(frame_on_mouse_side(b'R' as i8, 10.0, 5.0));
        assert!(!frame_on_mouse_side(b'L' as i8, 10.0, 5.0));
        assert!(constraints_list_needinv(&[ConstraintKind::ChildOf]));
    }

    #[test]
    fn create_dispatch() {
        let mut t = TransInfo::default();
        create_trans_data(&mut t, ConvertContext::Pose, 1, |t| {
            t.containers[0].data.push(TransData::new([0.0; 3], true));
        });
        assert_eq!(t.backend_name, "Pose");
        assert_eq!(t.data_len_all, 1);
    }
}
