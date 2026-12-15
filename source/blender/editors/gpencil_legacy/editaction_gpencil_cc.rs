//! Annotation keyframe editing for the action editor: frame selection,
//! delete/duplicate/key-type, copy-paste buffer, snap and mirror of
//! selected frames. Mirrors `editaction_gpencil.cc`; animation-channel
//! filtering and depsgraph tagging recorded as actions/inputs.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/gpencil_legacy/editaction_gpencil.cc";
pub const ORIGINAL_LINES: u32 = 665;
pub const STATUS: &str =
    "written-partial: ANIM_animdata_filter channel gathering and depsgraph tagging recorded as actions/inputs";

/// `GP_FRAME_SELECT`.
pub const FRAME_SELECT: i32 = 1 << 0;
/// `GP_LAYER_SELECT`.
pub const LAYER_SELECT: i32 = 1 << 0;

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub points: Vec<[f32; 3]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub framenum: i32,
    pub flag: i32,
    pub key_type: i16,
    pub strokes: Vec<Stroke>,
}

impl Frame {
    pub fn selected(&self) -> bool {
        self.flag & FRAME_SELECT != 0
    }
    /// `BKE_annotations_frame_duplicate(frame, true)`.
    pub fn duplicate(&self) -> Frame {
        self.clone()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub info: String,
    pub flag: i32,
    pub frames: Vec<Frame>,
}

impl Layer {
    /// `BKE_annotations_layer_frame_find`: exact frame number.
    pub fn frame_find(&self, framenum: i32) -> Option<usize> {
        self.frames.iter().position(|f| f.framenum == framenum)
    }

    /// `BKE_annotations_layer_frame_get(..., GP_GETFRAME_ADD_NEW)`:
    /// existing frame at `framenum`, else insert a new empty one keeping
    /// frame order. Returns the index.
    pub fn frame_get_or_add(&mut self, framenum: i32) -> usize {
        if let Some(i) = self.frame_find(framenum) {
            return i;
        }
        let pos = self
            .frames
            .iter()
            .position(|f| f.framenum > framenum)
            .unwrap_or(self.frames.len());
        self.frames.insert(
            pos,
            Frame {
                framenum,
                flag: 0,
                key_type: 0,
                strokes: Vec::new(),
            },
        );
        pos
    }
}

/// `eEditKeyframes_Select` modes handled here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode {
    Add,
    Subtract,
    Invert,
    /// Replace/extend-range/children assert unreachable upstream.
    Unsupported,
}

#[derive(Clone, Debug, PartialEq)]
pub enum EditAction {
    /// `WM_main_add_notifier(NC_GPENCIL | ND_DATA | NA_EDITED)`.
    NotifyGpencilEdited,
    /// `DEG_id_tag_update(id, ID_RECALC_TRANSFORM | ID_RECALC_GEOMETRY)`
    /// for the named layer's owner.
    TagDepsgraph { layer_info: String },
}

/// `ED_gpencil_layer_frames_looper`: stop at the first callback
/// returning true; the return value reports whether it stopped early.
pub fn layer_frames_looper(
    layer: &mut Layer,
    scene: &Scene,
    cb: impl Fn(&mut Frame, &Scene) -> bool,
) -> bool {
    for frame in &mut layer.frames {
        if cb(frame, scene) {
            return true;
        }
    }
    false
}

/// Scene data the snap/mirror callbacks read.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub cfra: i32,
    pub fps: f32,
    /// Marker frames, for nearest-marker snap / mirror.
    pub markers: Vec<i32>,
    pub first_selected_marker: Option<i32>,
}

impl Scene {
    /// `ED_markers_find_nearest_marker_time`.
    pub fn nearest_marker_time(&self, time: f32) -> i32 {
        self.markers
            .iter()
            .copied()
            .min_by_key(|m| ((*m as f32 - time).abs() * 1000.0) as i64)
            .unwrap_or(time as i32)
    }
}

/// `CfraElem` produced by `ED_gpencil_layer_make_cfra_list`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CfraElem {
    pub cfra: f32,
    pub sel: i32,
}

pub fn layer_make_cfra_list(layer: &Layer, onlysel: bool) -> Vec<CfraElem> {
    layer
        .frames
        .iter()
        .filter(|f| !onlysel || f.selected())
        .map(|f| CfraElem {
            cfra: f.framenum as f32,
            sel: i32::from(f.selected()),
        })
        .collect()
}

/// `ED_gpencil_layer_frame_select_check`.
pub fn layer_frame_select_check(layer: &Layer) -> bool {
    layer.frames.iter().any(|f| f.selected())
}

/// `gpencil_frame_select`.
pub fn frame_select(frame: &mut Frame, mode: SelectMode) {
    match mode {
        SelectMode::Add => frame.flag |= FRAME_SELECT,
        SelectMode::Subtract => frame.flag &= !FRAME_SELECT,
        SelectMode::Invert => frame.flag ^= FRAME_SELECT,
        SelectMode::Unsupported => {
            debug_assert!(false, "unreachable select mode upstream");
        }
    }
}

/// `ED_gpencil_select_frames` / `ED_gpencil_layer_frame_select_set`.
pub fn select_frames(layer: &mut Layer, mode: SelectMode) {
    for frame in &mut layer.frames {
        frame_select(frame, mode);
    }
}

/// `ED_gpencil_select_frame`: frame exactly at `selx`, if any.
pub fn select_frame(layer: &mut Layer, selx: i32, mode: SelectMode) {
    if let Some(i) = layer.frame_find(selx) {
        frame_select(&mut layer.frames[i], mode);
    }
}

/// `ED_gpencil_layer_frames_select_box`: inclusive range test.
pub fn layer_frames_select_box(
    layer: &mut Layer,
    min: f32,
    max: f32,
    mode: SelectMode,
) {
    for frame in &mut layer.frames {
        let n = frame.framenum as f32;
        if n >= min && n <= max {
            frame_select(frame, mode);
        }
    }
}

/// Region tools for `ED_gpencil_layer_frames_select_region`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RegionTool {
    Lasso,
    Circle { center: [f32; 2], radius: f32 },
    Other,
}

/// Point-in-polygon (even-odd) for the lasso test.
pub fn lasso_contains(polygon: &[[f32; 2]], pt: [f32; 2]) -> bool {
    let mut inside = false;
    let n = polygon.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = (polygon[i][0], polygon[i][1]);
        let (xj, yj) = (polygon[j][0], polygon[j][1]);
        if (yi > pt[1]) != (yj > pt[1]) {
            let x_intersect = xi + (pt[1] - yi) / (yj - yi) * (xj - xi);
            if pt[0] < x_intersect {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

pub fn layer_frames_select_region(
    layer: &mut Layer,
    channel_y: f32,
    tool: RegionTool,
    lasso: &[[f32; 2]],
    mode: SelectMode,
) {
    for frame in &mut layer.frames {
        let pt = [frame.framenum as f32, channel_y];
        let hit = match tool {
            RegionTool::Lasso => lasso_contains(lasso, pt),
            RegionTool::Circle { center, radius } => {
                let d = [pt[0] - center[0], pt[1] - center[1]];
                d[0] * d[0] + d[1] * d[1] <= radius * radius
            }
            RegionTool::Other => false,
        };
        if hit {
            frame_select(frame, mode);
        }
    }
}

/// `ED_gpencil_set_active_channel`: returns actions; notifier only when
/// the active layer actually changes. `active` is the current active
/// layer index within `layers`.
pub fn set_active_channel(
    layers: &mut [Layer],
    active: &mut Option<usize>,
    target: usize,
) -> Vec<EditAction> {
    layers[target].flag |= LAYER_SELECT;
    if *active != Some(target) {
        *active = Some(target);
        vec![EditAction::NotifyGpencilEdited]
    } else {
        Vec::new()
    }
}

/// `ED_gpencil_layer_frames_delete`.
pub fn layer_frames_delete(layer: &mut Layer) -> bool {
    let before = layer.frames.len();
    layer.frames.retain(|f| !f.selected());
    layer.frames.len() != before
}

/// `ED_gpencil_layer_frames_duplicate`: copy after each selected frame;
/// originals lose their selection.
pub fn layer_frames_duplicate(layer: &mut Layer) {
    let mut out: Vec<Frame> = Vec::with_capacity(layer.frames.len() * 2);
    for frame in layer.frames.drain(..) {
        if frame.selected() {
            let dup = frame.duplicate();
            let mut original = frame;
            original.flag &= !FRAME_SELECT;
            out.push(original);
            out.push(dup);
        } else {
            out.push(frame);
        }
    }
    layer.frames = out;
}

/// `ED_gpencil_layer_frames_keytype_set`.
pub fn layer_frames_keytype_set(layer: &mut Layer, key_type: i16) {
    for frame in &mut layer.frames {
        if frame.selected() {
            frame.key_type = key_type;
        }
    }
}

/// Copy buffer (`gpencil_anim_copybuf` + frame range bookkeeping).
#[derive(Clone, Debug, PartialEq)]
pub struct CopyBuffer {
    pub layers: Vec<Layer>,
    pub first_frame: i32,
    pub last_frame: i32,
    pub cfra: i32,
}

impl Default for CopyBuffer {
    fn default() -> Self {
        Self {
            layers: Vec::new(),
            first_frame: 999_999_999,
            last_frame: -999_999_999,
            cfra: 0,
        }
    }
}

impl CopyBuffer {
    /// `ED_gpencil_anim_copybuf_free`.
    pub fn free(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    /// `ED_gpencil_anim_copybuf_copy` over the host-filtered visible
    /// annotation layers: selected frames duplicated per layer, layers
    /// without selected frames skipped.
    pub fn copy(&mut self, visible_layers: &[Layer], scene_cfra: i32) -> bool {
        self.free();
        for layer in visible_layers {
            let mut copied: Vec<Frame> = Vec::new();
            for frame in &layer.frames {
                if frame.selected() {
                    copied.push(frame.duplicate());
                    self.first_frame = self.first_frame.min(frame.framenum);
                    self.last_frame = self.last_frame.max(frame.framenum);
                }
            }
            if !copied.is_empty() {
                self.layers.push(Layer {
                    info: layer.info.clone(),
                    flag: 0,
                    frames: copied,
                });
            }
        }
        self.cfra = scene_cfra;
        !self.layers.is_empty()
    }

    /// Paste offset for `KEYFRAME_PASTE_OFFSET_*` modes.
    pub fn paste_offset(&self, mode: PasteOffsetMode, scene_cfra: i32) -> i32 {
        match mode {
            PasteOffsetMode::CfraStart => scene_cfra - self.first_frame,
            PasteOffsetMode::CfraEnd => scene_cfra - self.last_frame,
            PasteOffsetMode::CfraRelative => scene_cfra - self.cfra,
            PasteOffsetMode::None => 0,
        }
    }

    /// `ED_gpencil_anim_copybuf_paste` into the host-filtered target
    /// layers (selected channels, or all editable when none selected —
    /// that filtering is the host's). With a single copied layer the
    /// name match is skipped. Pasted strokes append to the frame at the
    /// offset position, creating it if needed; a frame left empty is
    /// removed again.
    pub fn paste(
        &self,
        targets: &mut [Layer],
        mode: PasteOffsetMode,
        scene_cfra: i32,
    ) -> (bool, Vec<EditAction>) {
        if self.layers.is_empty() {
            return (false, Vec::new());
        }
        let no_name = self.layers.len() == 1;
        let offset = self.paste_offset(mode, scene_cfra);
        let mut actions = Vec::new();
        for target in targets.iter_mut() {
            let Some(source) = self
                .layers
                .iter()
                .find(|l| no_name || l.info == target.info)
            else {
                continue;
            };
            for src_frame in &source.frames {
                let framenum = src_frame.framenum + offset;
                let idx = target.frame_get_or_add(framenum);
                target.frames[idx].key_type = src_frame.key_type;
                for stroke in &src_frame.strokes {
                    target.frames[idx].strokes.push(stroke.clone());
                }
                if target.frames[idx].strokes.is_empty() {
                    target.frames.remove(idx);
                }
            }
            actions.push(EditAction::TagDepsgraph {
                layer_info: target.info.clone(),
            });
        }
        (true, actions)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteOffsetMode {
    CfraStart,
    CfraEnd,
    CfraRelative,
    None,
}

/// `SNAP_KEYS_*` modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapMode {
    NearFrame,
    CurFrame,
    NearMarker,
    NearSecond,
}

/// `ED_gpencil_layer_snap_frames`. NearFrame is a no-op upstream (frame
/// numbers are already integers).
pub fn layer_snap_frames(layer: &mut Layer, scene: &Scene, mode: SnapMode) {
    match mode {
        SnapMode::NearFrame => {}
        SnapMode::CurFrame => {
            layer_frames_looper(layer, scene, |f, s| {
                if f.selected() {
                    f.framenum = s.cfra;
                }
                false
            });
        }
        SnapMode::NearMarker => {
            layer_frames_looper(layer, scene, |f, s| {
                if f.selected() {
                    f.framenum = s.nearest_marker_time(f.framenum as f32);
                }
                false
            });
        }
        SnapMode::NearSecond => {
            layer_frames_looper(layer, scene, |f, s| {
                if f.selected() && s.fps != 0.0 {
                    f.framenum =
                        ((f.framenum as f32 / s.fps + 0.5).floor() * s.fps) as i32;
                }
                false
            });
        }
    }
}

/// `MIRROR_KEYS_*` modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MirrorMode {
    CurFrame,
    YAxis,
    XAxis,
    Marker,
}

/// `ED_gpencil_layer_mirror_frames`. Unknown modes fall back to YAxis
/// upstream; Marker mirrors over the first selected marker and does
/// nothing when there is none.
pub fn layer_mirror_frames(layer: &mut Layer, scene: &Scene, mode: MirrorMode) {
    let mirror_over = |layer: &mut Layer, center: i32| {
        layer_frames_looper(layer, scene, |f, _| {
            if f.selected() {
                let diff = center - f.framenum;
                f.framenum = center + diff;
            }
            false
        });
    };
    match mode {
        MirrorMode::CurFrame => mirror_over(layer, scene.cfra),
        MirrorMode::YAxis | MirrorMode::XAxis => mirror_over(layer, 0),
        MirrorMode::Marker => {
            if let Some(marker) = scene.first_selected_marker {
                mirror_over(layer, marker);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer() -> Layer {
        Layer {
            info: "Notes".into(),
            flag: 0,
            frames: [1, 5, 10]
                .iter()
                .map(|&n| Frame {
                    framenum: n,
                    flag: 0,
                    key_type: 0,
                    strokes: vec![Stroke { points: vec![[0.0; 3]] }],
                })
                .collect(),
        }
    }

    fn scene() -> Scene {
        Scene {
            cfra: 20,
            fps: 24.0,
            markers: vec![0, 24, 48],
            first_selected_marker: Some(24),
        }
    }

    #[test]
    fn selection_modes() {
        let mut l = layer();
        select_frames(&mut l, SelectMode::Add);
        assert!(layer_frame_select_check(&l));
        assert_eq!(layer_make_cfra_list(&l, true).len(), 3);
        select_frame(&mut l, 5, SelectMode::Subtract);
        assert!(!l.frames[1].selected());
        layer_frames_select_box(&mut l, 4.0, 10.0, SelectMode::Invert);
        assert!(l.frames[1].selected());
        assert!(!l.frames[2].selected());
        assert!(l.frames[0].selected());
    }

    #[test]
    fn region_select_circle_and_lasso() {
        let mut l = layer();
        layer_frames_select_region(
            &mut l,
            0.0,
            RegionTool::Circle { center: [5.0, 0.0], radius: 1.0 },
            &[],
            SelectMode::Add,
        );
        assert!(l.frames[1].selected() && !l.frames[0].selected());
        let poly = [[0.0, -1.0], [6.0, -1.0], [6.0, 1.0], [0.0, 1.0]];
        assert!(lasso_contains(&poly, [5.0, 0.0]));
        assert!(!lasso_contains(&poly, [10.0, 0.0]));
    }

    #[test]
    fn delete_duplicate_keytype() {
        let mut l = layer();
        select_frame(&mut l, 5, SelectMode::Add);
        layer_frames_keytype_set(&mut l, 3);
        assert_eq!(l.frames[1].key_type, 3);
        layer_frames_duplicate(&mut l);
        assert_eq!(l.frames.len(), 4);
        assert!(!l.frames[1].selected());
        assert!(l.frames[2].selected());
        assert!(layer_frames_delete(&mut l));
        assert_eq!(l.frames.len(), 3);
        assert!(!layer_frames_delete(&mut l));
    }

    #[test]
    fn copy_paste_offsets() {
        let mut src = layer();
        select_frames(&mut src, SelectMode::Add);
        let mut buf = CopyBuffer::default();
        assert!(buf.copy(&[src], 20));
        assert_eq!((buf.first_frame, buf.last_frame), (1, 10));
        assert_eq!(buf.paste_offset(PasteOffsetMode::CfraStart, 20), 19);
        assert_eq!(buf.paste_offset(PasteOffsetMode::CfraEnd, 20), 10);
        assert_eq!(buf.paste_offset(PasteOffsetMode::CfraRelative, 25), 5);
        assert_eq!(buf.paste_offset(PasteOffsetMode::None, 20), 0);

        let mut target = Layer {
            info: "Other".into(),
            flag: 0,
            frames: Vec::new(),
        };
        // Single copied layer: name match skipped.
        let (ok, actions) = buf.paste(
            std::slice::from_mut(&mut target),
            PasteOffsetMode::CfraStart,
            20,
        );
        assert!(ok);
        assert_eq!(actions.len(), 1);
        assert_eq!(
            target.frames.iter().map(|f| f.framenum).collect::<Vec<_>>(),
            vec![20, 24, 29]
        );
    }

    #[test]
    fn snap_and_mirror() {
        let mut l = layer();
        select_frames(&mut l, SelectMode::Add);
        layer_snap_frames(&mut l, &scene(), SnapMode::NearSecond);
        assert_eq!(l.frames[2].framenum, 0); // 10/24 rounds to 0s
        let mut l = layer();
        select_frames(&mut l, SelectMode::Add);
        layer_snap_frames(&mut l, &scene(), SnapMode::NearMarker);
        assert_eq!(l.frames[2].framenum, 0);
        layer_mirror_frames(&mut l, &scene(), MirrorMode::CurFrame);
        assert_eq!(l.frames[2].framenum, 40);
        let mut l = layer();
        select_frame(&mut l, 5, SelectMode::Add);
        layer_mirror_frames(&mut l, &scene(), MirrorMode::Marker);
        assert_eq!(l.frames[1].framenum, 43);
        assert_eq!(l.frames[0].framenum, 1); // unselected untouched
    }

    #[test]
    fn active_channel_notifier() {
        let mut layers = vec![layer(), layer()];
        let mut active = Some(0);
        assert!(set_active_channel(&mut layers, &mut active, 0).is_empty());
        assert_eq!(
            set_active_channel(&mut layers, &mut active, 1),
            vec![EditAction::NotifyGpencilEdited]
        );
        assert_eq!(active, Some(1));
    }
}
