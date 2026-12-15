//! Rust conversion of `transform_convert_grease_pencil.cc`.
//!
//! Creates transform data for editable grease-pencil drawings across layers,
//! with multi-frame falloff, autokey duplicate-frame handling, bezier handle
//! inclusion, and cancel-time removal of duplicated keyframes.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/transform/transform_convert_grease_pencil.cc";
pub const ORIGINAL_LINES: u32 = 318;
pub const STATUS: &str = "written-partial: depsgraph/crazyspace deformation, drawing retrieval and handle-type updates are caller hooks";

pub mod tflag {
    pub const T_EDIT: i32 = 1 << 0;
    pub const T_POINTS: i32 = 1 << 1;
    pub const T_PROP_EDIT: i32 = 1 << 4;
    pub const T_PROP_CONNECTED: i32 = 1 << 5;
    pub const T_PROP_PROJECTED: i32 = 1 << 6;
    pub const T_DUPLICATED_KEYFRAMES: i32 = 1 << 26;
    pub const PROP_EDIT_ALL: i32 = T_PROP_EDIT | T_PROP_CONNECTED | T_PROP_PROJECTED;
}
pub const TD_SELECTED: i32 = 1 << 0;
pub const V3D_AROUND_LOCAL_ORIGINS: i16 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveType {
    Poly,
    Bezier,
    Nurbs,
    CatmullRom,
}

#[derive(Clone, Debug, Default)]
pub struct Drawing {
    pub layer_index: usize,
    pub falloff: f32,
    pub positions: Vec<[f32; 3]>,
    pub handle_left: Vec<[f32; 3]>,
    pub handle_right: Vec<[f32; 3]>,
    /// Per-point selection for [points, handle_left, handle_right].
    pub selection: [Vec<bool>; 3],
    pub editable_points: Vec<bool>,
    /// Curve index per point; bezier membership per curve.
    pub curve_of_point: Vec<usize>,
    pub curve_types: Vec<CurveType>,
    pub opacities: Vec<f32>,
    pub radii: Vec<f32>,
}

impl Drawing {
    pub fn is_bezier_point(&self, point: usize) -> bool {
        self.curve_of_point
            .get(point)
            .and_then(|c| self.curve_types.get(*c))
            == Some(&CurveType::Bezier)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Layer {
    pub frames: Vec<i32>,
}

impl Layer {
    pub fn start_frame_at(&self, frame: i32) -> Option<i32> {
        self.frames.iter().copied().filter(|f| *f <= frame).max()
    }
    pub fn insert_duplicate_frame(&mut self, _src: i32, dst: i32) -> bool {
        if self.frames.contains(&dst) {
            return false;
        }
        self.frames.push(dst);
        self.frames.sort_unstable();
        true
    }
    pub fn remove_frame(&mut self, frame: i32) {
        self.frames.retain(|f| *f != frame);
    }
}

#[derive(Clone, Debug)]
pub struct TransData {
    pub drawing: usize,
    pub attribute: usize,
    pub point: usize,
    pub iloc: [f32; 3],
    pub center: [f32; 3],
    pub flag: i32,
    pub dist: f32,
    pub ival: f32,
}

#[derive(Clone, Debug, Default)]
pub struct CurvesTransformData {
    pub drawings: Vec<Drawing>,
    pub duplicate_layer_keyframes: Vec<(usize, i32)>,
    pub layer_offsets: Vec<i32>,
    pub grease_pencil_falloffs: Vec<f32>,
    pub positions: Vec<[f32; 3]>,
    pub aligned_with_left: Vec<Vec<usize>>,
    pub aligned_with_right: Vec<Vec<usize>>,
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub flag: i32,
    pub around: i16,
    pub mode_is_shrinkfatten: bool,
    pub mode_is_gp_opacity: bool,
    pub scale_thickness_setting: bool,
    pub autokey_on: bool,
    pub current_frame: i32,
    pub state_cancel: bool,
    pub data: Vec<TransData>,
    pub custom: CurvesTransformData,
}

impl Default for TransInfo {
    fn default() -> Self {
        Self {
            flag: 0,
            around: 0,
            mode_is_shrinkfatten: false,
            mode_is_gp_opacity: false,
            scale_thickness_setting: false,
            autokey_on: false,
            current_frame: 1,
            state_cancel: false,
            data: Vec::new(),
            custom: CurvesTransformData::default(),
        }
    }
}

impl TransInfo {
    pub fn is_scale_thickness(&self) -> bool {
        self.mode_is_shrinkfatten || self.scale_thickness_setting
    }
}

/// Autokey step: duplicate the active frame onto the current frame when the
/// drawing does not already start there. Returns true if any duplicate was
/// inserted (and records it for cancel cleanup).
pub fn autokey_duplicate_frames(t: &mut TransInfo, layers: &mut [Layer]) -> bool {
    if !t.autokey_on {
        return false;
    }
    let mut inserted = false;
    let layer_indices: Vec<usize> = t.custom.drawings.iter().map(|d| d.layer_index).collect();
    for layer_index in layer_indices {
        if let Some(layer) = layers.get_mut(layer_index) {
            if let Some(start) = layer.start_frame_at(t.current_frame) {
                if start != t.current_frame
                    && layer.insert_duplicate_frame(start, t.current_frame)
                {
                    t.flag |= tflag::T_DUPLICATED_KEYFRAMES;
                    t.custom
                        .duplicate_layer_keyframes
                        .push((layer_index, t.current_frame));
                    inserted = true;
                }
            }
        }
    }
    inserted
}

/// Selection masks per attribute after the bezier rule: selecting a bezier
/// control point also transforms both of its handles.
pub fn selection_with_bezier_handles(d: &Drawing) -> [Vec<bool>; 3] {
    let mut sel = d.selection.clone();
    for p in 0..d.positions.len() {
        let editable = d.editable_points.get(p).copied().unwrap_or(false);
        for attr in sel.iter_mut() {
            if p < attr.len() && !editable {
                attr[p] = false;
            }
        }
        if editable && d.is_bezier_point(p) && sel[0].get(p).copied().unwrap_or(false) {
            if p < sel[1].len() {
                sel[1][p] = true;
            }
            if p < sel[2].len() {
                sel[2][p] = true;
            }
        }
    }
    sel
}

/// `createTransGreasePencilVerts` over already-retrieved drawings.
pub fn create_trans_grease_pencil_verts(t: &mut TransInfo, layers: &mut [Layer]) {
    autokey_duplicate_frames(t, layers);
    let use_prop = t.flag & tflag::PROP_EDIT_ALL != 0;
    t.data.clear();
    t.custom.positions.clear();
    t.custom.layer_offsets.clear();
    t.custom.grease_pencil_falloffs.clear();
    let drawings = t.custom.drawings.clone();
    for (di, d) in drawings.iter().enumerate() {
        t.custom.layer_offsets.push(t.data.len() as i32);
        t.custom.grease_pencil_falloffs.push(d.falloff);
        let sel = selection_with_bezier_handles(d);
        let has_handles = d.selection[1].iter().any(|v| *v) || !d.handle_left.is_empty();
        let attr_count = if has_handles { 3 } else { 1 };
        for attr in 0..attr_count {
            let src = match attr {
                0 => &d.positions,
                1 => &d.handle_left,
                _ => &d.handle_right,
            };
            for p in 0..d.positions.len() {
                let editable = d.editable_points.get(p).copied().unwrap_or(false);
                if !editable {
                    continue;
                }
                if attr > 0 && !d.is_bezier_point(p) {
                    continue;
                }
                let selected = sel[attr].get(p).copied().unwrap_or(false);
                if !use_prop && !selected {
                    continue;
                }
                let loc = src.get(p).copied().unwrap_or(d.positions[p]);
                let ival = if t.mode_is_gp_opacity {
                    d.opacities.get(p).copied().unwrap_or(1.0)
                } else if t.is_scale_thickness() {
                    d.radii.get(p).copied().unwrap_or(0.0)
                } else {
                    0.0
                };
                t.custom.positions.push(loc);
                t.data.push(TransData {
                    drawing: di,
                    attribute: attr,
                    point: p,
                    iloc: loc,
                    center: if t.around == V3D_AROUND_LOCAL_ORIGINS {
                        d.positions[p]
                    } else {
                        loc
                    },
                    flag: if selected { TD_SELECTED } else { 0 },
                    dist: 0.0,
                    ival,
                });
            }
        }
    }
}

/// `recalcData_grease_pencil`: flush working positions back to drawings.
pub fn recalc_data_grease_pencil(t: &mut TransInfo) {
    let positions = t.custom.positions.clone();
    for (td, loc) in t.data.iter().zip(positions.iter()) {
        if let Some(d) = t.custom.drawings.get_mut(td.drawing) {
            let dst = match td.attribute {
                0 => &mut d.positions,
                1 => &mut d.handle_left,
                _ => &mut d.handle_right,
            };
            if td.point < dst.len() {
                dst[td.point] = *loc;
            }
        }
    }
}

/// Cancel cleanup: remove autokey-duplicated frames.
pub fn special_aftertrans_update_grease_pencil(t: &mut TransInfo, layers: &mut [Layer]) {
    if !t.state_cancel || t.flag & tflag::T_DUPLICATED_KEYFRAMES == 0 {
        return;
    }
    for (layer_index, frame) in t.custom.duplicate_layer_keyframes.drain(..) {
        if let Some(layer) = layers.get_mut(layer_index) {
            layer.remove_frame(frame);
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo {
    pub name: &'static str,
    pub flags: i32,
    pub has_aftertrans: bool,
}

pub const TRANS_CONVERT_TYPE_GREASE_PENCIL: TransConvertTypeInfo = TransConvertTypeInfo {
    name: "GreasePencil",
    flags: tflag::T_EDIT | tflag::T_POINTS,
    has_aftertrans: true,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn drawing() -> Drawing {
        Drawing {
            layer_index: 0,
            falloff: 0.5,
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
            handle_left: vec![[-0.5, 0.0, 0.0], [0.5, 0.0, 0.0]],
            handle_right: vec![[0.5, 0.0, 0.0], [1.5, 0.0, 0.0]],
            selection: [vec![true, false], vec![false, false], vec![false, false]],
            editable_points: vec![true, true],
            curve_of_point: vec![0, 0],
            curve_types: vec![CurveType::Bezier],
            opacities: vec![1.0, 1.0],
            radii: vec![0.1, 0.2],
        }
    }

    #[test]
    fn bezier_point_pulls_handles() {
        let mut t = TransInfo::default();
        t.custom.drawings = vec![drawing()];
        let mut layers = vec![Layer { frames: vec![1] }];
        create_trans_grease_pencil_verts(&mut t, &mut layers);
        // Selected point + both handles.
        assert_eq!(t.data.len(), 3);
        assert!(t.data.iter().all(|td| td.flag & TD_SELECTED != 0));
    }

    #[test]
    fn autokey_duplicate_and_cancel_removal() {
        let mut t = TransInfo { autokey_on: true, current_frame: 10, ..Default::default() };
        t.custom.drawings = vec![drawing()];
        let mut layers = vec![Layer { frames: vec![1] }];
        create_trans_grease_pencil_verts(&mut t, &mut layers);
        assert_eq!(layers[0].frames, vec![1, 10]);
        t.state_cancel = true;
        special_aftertrans_update_grease_pencil(&mut t, &mut layers);
        assert_eq!(layers[0].frames, vec![1]);
    }

    #[test]
    fn prop_edit_includes_all_editable() {
        let mut t = TransInfo { flag: tflag::T_PROP_EDIT, ..Default::default() };
        t.custom.drawings = vec![drawing()];
        let mut layers = vec![Layer::default()];
        create_trans_grease_pencil_verts(&mut t, &mut layers);
        assert_eq!(t.data.len(), 6);
        assert_eq!(t.custom.grease_pencil_falloffs, vec![0.5]);
    }
}
