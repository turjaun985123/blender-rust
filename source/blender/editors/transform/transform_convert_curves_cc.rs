//! Rust conversion of `transform_convert_curves.cc` (new Curves geometry).
//!
//! Handles aligned-handle masks, connected proportional distances along
//! curves, handle-type updates for transform modes, and population of
//! transform data for points plus bezier handles. Shared with grease pencil.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_curves.cc";
pub const ORIGINAL_LINES: u32 = 788;
pub const STATUS: &str = "written-partial: crazyspace deformation, attribute storage and parallel evaluation are caller hooks";

pub mod tflag {
    pub const T_EDIT: i32 = 1 << 0;
    pub const T_POINTS: i32 = 1 << 1;
    pub const T_PROP_EDIT: i32 = 1 << 4;
    pub const T_PROP_CONNECTED: i32 = 1 << 5;
}
pub const TD_SELECTED: i32 = 1 << 0;

/// Bezier handle types on Curves geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType {
    Free,
    Auto,
    Vector,
    Align,
    AlignSingle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveType {
    Poly,
    Bezier,
    Nurbs,
    CatmullRom,
}

/// Transform modes relevant to handle-type updates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TfmMode {
    Translation,
    Rotation,
    Resize,
    CurveShrinkFatten,
    Tilt,
    Other,
}

#[derive(Clone, Debug, Default)]
pub struct CurvesGeometry {
    pub positions: Vec<[f32; 3]>,
    pub handle_left: Vec<[f32; 3]>,
    pub handle_right: Vec<[f32; 3]>,
    pub handle_type_left: Vec<HandleType>,
    pub handle_type_right: Vec<HandleType>,
    pub radii: Vec<f32>,
    pub tilts: Vec<f32>,
    /// (start, len, type, cyclic) per curve.
    pub curves: Vec<(usize, usize, CurveType, bool)>,
    /// Selection per attribute: points, left handles, right handles.
    pub selection: [Vec<bool>; 3],
}

impl CurvesGeometry {
    pub fn bezier_points(&self) -> Vec<bool> {
        let mut out = vec![false; self.positions.len()];
        for &(start, len, ty, _) in &self.curves {
            if ty == CurveType::Bezier {
                for i in start..(start + len).min(out.len()) {
                    out[i] = true;
                }
            }
        }
        out
    }
}

#[derive(Clone, Debug, Default)]
pub struct CurvesTransformData {
    pub positions: Vec<[f32; 3]>,
    pub layer_offsets: Vec<i32>,
    pub aligned_with_left: Vec<Vec<usize>>,
    pub aligned_with_right: Vec<Vec<usize>>,
    pub selection_by_layer: Vec<Vec<usize>>,
    pub grease_pencil_falloffs: Vec<f32>,
}

#[derive(Clone, Debug)]
pub struct TransData {
    pub attribute: usize,
    pub point: usize,
    pub iloc: [f32; 3],
    pub center: [f32; 3],
    pub flag: i32,
    pub dist: f32,
    pub ival: f32,
}

/// Masks of points whose aligned handle must follow the opposite handle.
/// `points_to_transform` is per attribute [points, left, right].
pub fn create_aligned_handles_masks(
    curves: &CurvesGeometry,
    points_to_transform: &[Vec<bool>; 3],
) -> (Vec<usize>, Vec<usize>) {
    let mut with_left = Vec::new();
    let mut with_right = Vec::new();
    for i in 0..curves.positions.len() {
        let left_aligned = matches!(
            curves.handle_type_left.get(i),
            Some(HandleType::Align | HandleType::AlignSingle)
        );
        let right_aligned = matches!(
            curves.handle_type_right.get(i),
            Some(HandleType::Align | HandleType::AlignSingle)
        );
        // Transforming the right handle of an aligned pair moves the left.
        if left_aligned
            && points_to_transform[2].get(i).copied().unwrap_or(false)
            && !points_to_transform[1].get(i).copied().unwrap_or(false)
        {
            with_left.push(i);
        }
        if right_aligned
            && points_to_transform[1].get(i).copied().unwrap_or(false)
            && !points_to_transform[2].get(i).copied().unwrap_or(false)
        {
            with_right.push(i);
        }
    }
    (with_left, with_right)
}

fn seg_len(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Distance from each point to the nearest selected point along the curve.
/// `selected` marks sources (distance zero).
pub fn curve_connected_point_distances(
    positions: &[[f32; 3]],
    selected: &[bool],
    cyclic: bool,
) -> Vec<f32> {
    let n = positions.len();
    let mut dist = vec![f32::MAX; n];
    for i in 0..n {
        if selected.get(i).copied().unwrap_or(false) {
            dist[i] = 0.0;
        }
    }
    // Forward and backward sweeps; twice for the cyclic wrap.
    let passes = if cyclic { 2 } else { 1 };
    for _ in 0..passes {
        for i in 1..n {
            let cand = dist[i - 1] + seg_len(positions[i - 1], positions[i]);
            if cand < dist[i] {
                dist[i] = cand;
            }
        }
        if cyclic && n > 1 {
            let cand = dist[n - 1] + seg_len(positions[n - 1], positions[0]);
            if cand < dist[0] {
                dist[0] = cand;
            }
        }
        for i in (0..n.saturating_sub(1)).rev() {
            let cand = dist[i + 1] + seg_len(positions[i], positions[i + 1]);
            if cand < dist[i] {
                dist[i] = cand;
            }
        }
        if cyclic && n > 1 {
            let cand = dist[0] + seg_len(positions[n - 1], positions[0]);
            if cand < dist[n - 1] {
                dist[n - 1] = cand;
            }
        }
    }
    dist.iter()
        .map(|d| if *d == f32::MAX { 0.0 } else { *d })
        .collect()
}

pub fn cyclic_curve_connected_point_distances(
    positions: &[[f32; 3]],
    selected: &[bool],
) -> Vec<f32> {
    curve_connected_point_distances(positions, selected, true)
}

pub fn handles_by_type(
    handle_types: &[HandleType],
    mask: &[bool],
    wanted: HandleType,
) -> Vec<usize> {
    handle_types
        .iter()
        .enumerate()
        .filter(|(i, ty)| **ty == wanted && mask.get(*i).copied().unwrap_or(false))
        .map(|(i, _)| i)
        .collect()
}

/// Selected auto handles become aligned before transforming (they would
/// otherwise be recomputed and fight the transform).
pub fn update_auto_handle_types(
    curves: &mut CurvesGeometry,
    selection: &[Vec<bool>; 3],
    bezier_points: &[bool],
) -> bool {
    let mut changed = false;
    for i in 0..curves.positions.len() {
        if !bezier_points.get(i).copied().unwrap_or(false) {
            continue;
        }
        if selection[1].get(i).copied().unwrap_or(false)
            && curves.handle_type_left.get(i) == Some(&HandleType::Auto)
        {
            curves.handle_type_left[i] = HandleType::Align;
            changed = true;
        }
        if selection[2].get(i).copied().unwrap_or(false)
            && curves.handle_type_right.get(i) == Some(&HandleType::Auto)
        {
            curves.handle_type_right[i] = HandleType::Align;
            changed = true;
        }
    }
    changed
}

/// Vector handles of selected points become free when the knot moves alone.
pub fn update_vector_handle_types(
    curves: &mut CurvesGeometry,
    selection: &[Vec<bool>; 3],
    bezier_points: &[bool],
) -> bool {
    let mut changed = false;
    for i in 0..curves.positions.len() {
        if !bezier_points.get(i).copied().unwrap_or(false) {
            continue;
        }
        let knot = selection[0].get(i).copied().unwrap_or(false);
        if knot
            && !selection[1].get(i).copied().unwrap_or(false)
            && curves.handle_type_left.get(i) == Some(&HandleType::Vector)
        {
            curves.handle_type_left[i] = HandleType::Free;
            changed = true;
        }
        if knot
            && !selection[2].get(i).copied().unwrap_or(false)
            && curves.handle_type_right.get(i) == Some(&HandleType::Vector)
        {
            curves.handle_type_right[i] = HandleType::Free;
            changed = true;
        }
    }
    changed
}

pub fn update_handle_types_for_transform(
    mode: TfmMode,
    selection: &[Vec<bool>; 3],
    bezier_points: &[bool],
    curves: &mut CurvesGeometry,
) -> bool {
    match mode {
        // Radius/tilt transforms do not move handles.
        TfmMode::CurveShrinkFatten | TfmMode::Tilt => false,
        _ => {
            let a = update_auto_handle_types(curves, selection, bezier_points);
            let b = update_vector_handle_types(curves, selection, bezier_points);
            a || b
        }
    }
}

/// Recompute one aligned handle from its partner, preserving its length.
pub fn calculate_single_aligned_handle(
    knot: [f32; 3],
    moved_handle: [f32; 3],
    other_handle: [f32; 3],
) -> [f32; 3] {
    let dir = [
        knot[0] - moved_handle[0],
        knot[1] - moved_handle[1],
        knot[2] - moved_handle[2],
    ];
    let dir_len = seg_len(dir, [0.0; 3]);
    let other_len = seg_len(other_handle, knot);
    if dir_len < 1e-8 {
        return other_handle;
    }
    [
        knot[0] + dir[0] / dir_len * other_len,
        knot[1] + dir[1] / dir_len * other_len,
        knot[2] + dir[2] / dir_len * other_len,
    ]
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub flag: i32,
    pub mode: TfmMode,
    pub use_individual_origins: bool,
    pub data: Vec<TransData>,
    pub custom: CurvesTransformData,
}

impl Default for TransInfo {
    fn default() -> Self {
        Self {
            flag: 0,
            mode: TfmMode::Translation,
            use_individual_origins: false,
            data: Vec::new(),
            custom: CurvesTransformData::default(),
        }
    }
}

/// Populate transform entries for points/handles of one curves geometry.
/// Returns the number of entries created.
pub fn curve_populate_trans_data_structs(
    t: &mut TransInfo,
    curves: &mut CurvesGeometry,
    transform: [[f32; 4]; 4],
    use_connected_only: bool,
) -> usize {
    let bezier = curves.bezier_points();
    let mut selection = curves.selection.clone();
    // Selecting a bezier knot pulls both handles along.
    for i in 0..curves.positions.len() {
        if bezier[i] && selection[0].get(i).copied().unwrap_or(false) {
            if i < selection[1].len() {
                selection[1][i] = true;
            }
            if i < selection[2].len() {
                selection[2][i] = true;
            }
        }
    }
    update_handle_types_for_transform(t.mode, &selection, &bezier, curves);

    let use_prop = t.flag & tflag::T_PROP_EDIT != 0;
    let (with_left, with_right) = create_aligned_handles_masks(curves, &selection);
    t.custom.aligned_with_left = vec![with_left];
    t.custom.aligned_with_right = vec![with_right];
    t.custom.layer_offsets = vec![0];
    t.data.clear();
    t.custom.positions.clear();

    let apply = |p: [f32; 3]| -> [f32; 3] {
        [
            transform[0][0] * p[0] + transform[1][0] * p[1] + transform[2][0] * p[2] + transform[3][0],
            transform[0][1] * p[0] + transform[1][1] * p[1] + transform[2][1] * p[2] + transform[3][1],
            transform[0][2] * p[0] + transform[1][2] * p[1] + transform[2][2] * p[2] + transform[3][2],
        ]
    };

    for attr in 0..3 {
        let src = match attr {
            0 => &curves.positions,
            1 => &curves.handle_left,
            _ => &curves.handle_right,
        };
        for i in 0..curves.positions.len() {
            if attr > 0 && !bezier[i] {
                continue;
            }
            let selected = selection[attr].get(i).copied().unwrap_or(false);
            if !use_prop && !selected {
                continue;
            }
            let loc = apply(src.get(i).copied().unwrap_or(curves.positions[i]));
            t.custom.positions.push(loc);
            t.data.push(TransData {
                attribute: attr,
                point: i,
                iloc: loc,
                center: if t.use_individual_origins {
                    apply(curves.positions[i])
                } else {
                    loc
                },
                flag: if selected { TD_SELECTED } else { 0 },
                dist: 0.0,
                ival: match t.mode {
                    TfmMode::CurveShrinkFatten => curves.radii.get(i).copied().unwrap_or(0.0),
                    TfmMode::Tilt => curves.tilts.get(i).copied().unwrap_or(0.0),
                    _ => 0.0,
                },
            });
        }
    }

    if use_connected_only {
        // Per-curve chain distances for the point attribute entries.
        for &(start, len, _ty, cyclic) in &curves.curves {
            let end = (start + len).min(curves.positions.len());
            if end <= start {
                continue;
            }
            let dists = curve_connected_point_distances(
                &curves.positions[start..end],
                &selection[0][start..end],
                cyclic,
            );
            for td in t.data.iter_mut().filter(|td| td.attribute == 0) {
                if td.point >= start && td.point < end {
                    td.dist = dists[td.point - start];
                }
            }
        }
    }
    t.data.len()
}

pub fn create_trans_curves_verts(t: &mut TransInfo, curves: &mut CurvesGeometry) -> usize {
    let connected = t.flag & tflag::T_PROP_CONNECTED != 0;
    let identity = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    curve_populate_trans_data_structs(t, curves, identity, connected)
}

/// Flush working positions back and fix aligned handles.
pub fn recalc_data_curves(t: &mut TransInfo, curves: &mut CurvesGeometry) {
    let positions = t.custom.positions.clone();
    for (td, loc) in t.data.iter().zip(positions.iter()) {
        let dst = match td.attribute {
            0 => &mut curves.positions,
            1 => &mut curves.handle_left,
            _ => &mut curves.handle_right,
        };
        if td.point < dst.len() {
            dst[td.point] = *loc;
        }
    }
    for layer in 0..t.custom.aligned_with_left.len() {
        for &i in &t.custom.aligned_with_left[layer].clone() {
            if i < curves.positions.len() {
                curves.handle_left[i] = calculate_single_aligned_handle(
                    curves.positions[i],
                    curves.handle_right[i],
                    curves.handle_left[i],
                );
            }
        }
        for &i in &t.custom.aligned_with_right[layer].clone() {
            if i < curves.positions.len() {
                curves.handle_right[i] = calculate_single_aligned_handle(
                    curves.positions[i],
                    curves.handle_left[i],
                    curves.handle_right[i],
                );
            }
        }
    }
}

pub fn create_curves_transform_custom_data() -> CurvesTransformData {
    CurvesTransformData::default()
}

pub fn copy_positions_from_curves_transform_custom_data(
    custom: &CurvesTransformData,
    layer: usize,
    dst: &mut [[f32; 3]],
) {
    let start = custom.layer_offsets.get(layer).copied().unwrap_or(0) as usize;
    for (i, slot) in dst.iter_mut().enumerate() {
        if let Some(p) = custom.positions.get(start + i) {
            *slot = *p;
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo {
    pub name: &'static str,
    pub flags: i32,
    pub has_aftertrans: bool,
}

pub const TRANS_CONVERT_TYPE_CURVES: TransConvertTypeInfo = TransConvertTypeInfo {
    name: "Curves",
    flags: tflag::T_EDIT | tflag::T_POINTS,
    has_aftertrans: false,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn curves() -> CurvesGeometry {
        CurvesGeometry {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            handle_left: vec![[-0.5, 0.0, 0.0], [0.5, 0.0, 0.0], [1.5, 0.0, 0.0]],
            handle_right: vec![[0.5, 0.0, 0.0], [1.5, 0.0, 0.0], [2.5, 0.0, 0.0]],
            handle_type_left: vec![HandleType::Auto; 3],
            handle_type_right: vec![HandleType::Align; 3],
            radii: vec![0.1; 3],
            tilts: vec![0.0; 3],
            curves: vec![(0, 3, CurveType::Bezier, false)],
            selection: [vec![true, false, false], vec![false; 3], vec![false; 3]],
        }
    }

    #[test]
    fn populate_pulls_handles_and_converts_auto() {
        let mut c = curves();
        let mut t = TransInfo::default();
        assert_eq!(create_trans_curves_verts(&mut t, &mut c), 3);
        assert_eq!(c.handle_type_left[0], HandleType::Align);
    }

    #[test]
    fn connected_distances_chain() {
        let pos = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [3.0, 0.0, 0.0]];
        let d = curve_connected_point_distances(&pos, &[true, false, false], false);
        assert_eq!(d, vec![0.0, 1.0, 3.0]);
        let dc = cyclic_curve_connected_point_distances(&pos, &[true, false, false]);
        assert_eq!(dc[2], 3.0);
    }

    #[test]
    fn aligned_handle_mirror() {
        let out = calculate_single_aligned_handle([0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [-2.0, 0.0, 0.0]);
        assert!((out[0] + 1.414).abs() < 0.01 && (out[1] + 1.414).abs() < 0.01);
    }
}
