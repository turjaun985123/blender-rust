//! Rust port of upstream Blender `source/blender/blenkernel/intern/annotations.cc`.
//!
//! Upstream commit: 7d892b4e. Legacy grease-pencil / annotation data:
//! layers containing frames (sorted by frame number) containing strokes.
//! Ported faithfully: frame add-new (sorted insert, existing frame returned
//! on duplicate), frame add-copy of the active frame (refused on duplicate),
//! layer add-new defaults for annotation vs grease-pencil data, unique
//! naming, duplication, editable test, frame find/get with the
//! USE_PREV / ADD_NEW / ADD_COPY modes including frame-lock and paint-frame
//! shortcuts and the "don't select a first frame after the current frame"
//! rule, frame delete (previous becomes active), frame sort with duplicate
//! detection (selected frames sort last among equals), active-layer
//! get/set with autolock, and layer delete.
//!
//! Omissions (written-partial): ID/Main datablock registration, .blend
//! read/write and library foreach-id, depsgraph tagging (`BKE_annotations_tag`
//! only records the recalc flags), icon deletion, and user-preference layer
//! colour (a fixed default is used). Free functions become `clear`/drop.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/annotations.cc";
pub const ORIGINAL_LINES: u32 = 1152;
pub const STATUS: &str = "written-partial";

pub const GP_FRAME_PAINT: i32 = 1 << 0;
pub const GP_FRAME_SELECT: i32 = 1 << 1;
pub const GP_LAYER_HIDE: i32 = 1 << 0;
pub const GP_LAYER_LOCKED: i32 = 1 << 1;
pub const GP_LAYER_ACTIVE: i32 = 1 << 2;
pub const GP_LAYER_FRAMELOCK: i32 = 1 << 6;
pub const GP_LAYER_USE_LIGHTS: i32 = 1 << 11;
pub const GP_LAYER_ONIONSKIN: i32 = 1 << 0;
pub const GP_DATA_ANNOTATIONS: i32 = 1 << 0;
pub const GP_DATA_AUTOLOCK_LAYERS: i32 = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GetFrameMode {
    UsePrev = 0,
    AddNew = 1,
    AddCopy = 2,
}

#[derive(Clone, Debug, Default)]
pub struct DeformWeight {
    pub def_nr: i32,
    pub weight: f32,
}

#[derive(Clone, Debug, Default)]
pub struct StrokePoint {
    pub co: [f32; 3],
    pub pressure: f32,
    pub strength: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Stroke {
    pub points: Vec<StrokePoint>,
    /// Per-point deform weights; empty when absent (upstream `dvert`).
    pub dvert: Vec<Vec<DeformWeight>>,
    pub triangles: Vec<[u32; 3]>,
    pub has_editcurve: bool,
    pub thickness: i32,
    pub flag: i32,
}

impl Stroke {
    pub fn free_weights(&mut self) {
        self.dvert.clear();
    }
    pub fn free_editcurve(&mut self) {
        self.has_editcurve = false;
    }
    /// Upstream `BKE_gpencil_stroke_duplicate`.
    pub fn duplicate(&self, dup_points: bool) -> Stroke {
        let mut dst = self.clone();
        if !dup_points {
            dst.points.clear();
            dst.dvert.clear();
        }
        dst.has_editcurve = false;
        dst
    }
}

#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub framenum: i32,
    pub flag: i32,
    pub strokes: Vec<Stroke>,
}

impl Frame {
    /// Upstream `BKE_annotations_free_strokes`: true if any were freed.
    pub fn free_strokes(&mut self) -> bool {
        let had = !self.strokes.is_empty();
        self.strokes.clear();
        had
    }
    pub fn duplicate(&self, dup_strokes: bool) -> Frame {
        Frame {
            framenum: self.framenum,
            flag: self.flag,
            strokes: if dup_strokes {
                self.strokes.iter().map(|s| s.duplicate(true)).collect()
            } else {
                Vec::new()
            },
        }
    }
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub info: String,
    pub flag: i32,
    pub onion_flag: i32,
    pub color: [f32; 4],
    pub gcolor_prev: [f32; 3],
    pub gcolor_next: [f32; 3],
    pub opacity: f32,
    pub vertex_paint_opacity: f32,
    pub thickness: i32,
    pub location: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub frames: Vec<Frame>,
    /// Index into `frames` (upstream `actframe` pointer).
    pub actframe: Option<usize>,
    pub masks: Vec<String>,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            info: String::new(),
            flag: 0,
            onion_flag: 0,
            color: [0.0; 4],
            gcolor_prev: [0.0; 3],
            gcolor_next: [0.0; 3],
            opacity: 1.0,
            vertex_paint_opacity: 0.0,
            thickness: 0,
            location: [0.0; 3],
            rotation: [0.0; 3],
            scale: [1.0; 3],
            frames: Vec::new(),
            actframe: None,
            masks: Vec::new(),
        }
    }
}

impl Layer {
    pub fn is_editable(&self) -> bool {
        self.flag & (GP_LAYER_HIDE | GP_LAYER_LOCKED) == 0
    }

    /// Upstream `BKE_annotations_frame_addnew`: sorted insert; an existing
    /// frame at `cframe` is returned instead of creating a duplicate.
    pub fn frame_addnew(&mut self, cframe: i32) -> usize {
        for (i, frame) in self.frames.iter().enumerate() {
            if frame.framenum == cframe {
                return i;
            }
            if frame.framenum > cframe {
                self.frames.insert(i, Frame { framenum: cframe, ..Default::default() });
                if let Some(active) = self.actframe {
                    if active >= i {
                        self.actframe = Some(active + 1);
                    }
                }
                return i;
            }
        }
        self.frames.push(Frame { framenum: cframe, ..Default::default() });
        self.frames.len() - 1
    }

    /// Upstream `BKE_annotations_frame_addcopy`: duplicate the active frame
    /// at `cframe`; `None` if a frame already exists there. With no active
    /// frame this degrades to add-new.
    pub fn frame_addcopy(&mut self, cframe: i32) -> Option<usize> {
        let Some(active) = self.actframe else {
            return Some(self.frame_addnew(cframe));
        };
        let mut new_frame = self.frames[active].duplicate(true);
        for (i, frame) in self.frames.iter().enumerate() {
            if frame.framenum == cframe {
                return None;
            }
            if frame.framenum > cframe {
                new_frame.framenum = cframe;
                self.frames.insert(i, new_frame);
                self.actframe = Some(i);
                return Some(i);
            }
        }
        new_frame.framenum = cframe;
        self.frames.push(new_frame);
        let idx = self.frames.len() - 1;
        self.actframe = Some(idx);
        Some(idx)
    }

    pub fn frame_find(&self, cframe: i32) -> Option<usize> {
        // Upstream searches in reverse so later duplicates win.
        self.frames.iter().rposition(|f| f.framenum == cframe)
    }

    /// Upstream `BKE_annotations_layer_frame_get`.
    pub fn frame_get(&mut self, cframe: i32, mode: GetFrameMode) -> Option<usize> {
        if let Some(active) = self.actframe {
            if self.flag & GP_LAYER_FRAMELOCK != 0 {
                return Some(active);
            }
            if self.frames[active].flag & GP_FRAME_PAINT != 0 {
                return Some(active);
            }
            // Candidate: last frame at or before cframe, scanning from the
            // active frame in the appropriate direction (equivalent result
            // for the sorted frame list upstream maintains).
            let candidate = self.frames.iter().rposition(|f| f.framenum <= cframe);
            match mode {
                GetFrameMode::UsePrev => {
                    self.actframe = candidate.or(if self.frames.is_empty() {
                        None
                    } else if self.frames[active].framenum < cframe {
                        Some(self.frames.len() - 1)
                    } else {
                        Some(0)
                    });
                }
                GetFrameMode::AddNew | GetFrameMode::AddCopy => {
                    if let Some(i) = candidate {
                        if self.frames[i].framenum == cframe {
                            self.actframe = Some(i);
                        } else if mode == GetFrameMode::AddCopy {
                            self.actframe = Some(i);
                            self.actframe = self.frame_addcopy(cframe);
                        } else {
                            self.actframe = Some(self.frame_addnew(cframe));
                        }
                    } else if mode == GetFrameMode::AddCopy && !self.frames.is_empty() {
                        // Copy from the first frame when cframe precedes all.
                        self.actframe = Some(0);
                        self.actframe = self.frame_addcopy(cframe);
                    } else {
                        self.actframe = Some(self.frame_addnew(cframe));
                    }
                }
            }
        } else if !self.frames.is_empty() {
            let candidate = self.frames.iter().rposition(|f| f.framenum <= cframe);
            match mode {
                GetFrameMode::UsePrev => {
                    self.actframe = candidate.or(Some(0));
                }
                _ => {
                    if let Some(i) = candidate {
                        if self.frames[i].framenum == cframe {
                            self.actframe = Some(i);
                        } else {
                            // No active frame: upstream add-new even in copy mode.
                            self.actframe = Some(self.frame_addnew(cframe));
                        }
                    } else {
                        self.actframe = Some(self.frame_addnew(cframe));
                    }
                }
            }
        } else if mode != GetFrameMode::UsePrev {
            self.actframe = Some(self.frame_addnew(cframe));
        }
        // Don't select the first frame if it is after the current frame.
        if let Some(active) = self.actframe {
            if active == 0 && self.frames[0].framenum > cframe {
                self.actframe = None;
            }
        }
        self.actframe
    }

    /// Upstream `BKE_annotations_layer_frame_delete`: returns whether the
    /// frame held strokes; the previous frame becomes active.
    pub fn frame_delete(&mut self, index: usize) -> bool {
        if index >= self.frames.len() {
            return false;
        }
        if self.actframe == Some(index) {
            self.actframe = index.checked_sub(1);
        } else if let Some(active) = self.actframe {
            if active > index {
                self.actframe = Some(active - 1);
            }
        }
        let mut frame = self.frames.remove(index);
        frame.free_strokes()
    }

    /// Upstream `BKE_annotations_layer_frames_sort`; returns duplicate flag.
    pub fn frames_sort(&mut self) -> bool {
        let active_num = self.actframe.map(|i| self.frames[i].framenum);
        let mut has_duplicate = false;
        // Stable sort by framenum, selected frames last among equals.
        self.frames.sort_by(|a, b| {
            let ord = a.framenum.cmp(&b.framenum);
            if ord != std::cmp::Ordering::Equal {
                return ord;
            }
            let a_sel = a.flag & GP_FRAME_SELECT != 0;
            let b_sel = b.flag & GP_FRAME_SELECT != 0;
            a_sel.cmp(&b_sel)
        });
        for pair in self.frames.windows(2) {
            if pair[0].framenum == pair[1].framenum {
                has_duplicate = true;
            }
        }
        if let Some(num) = active_num {
            self.actframe = self.frames.iter().position(|f| f.framenum == num);
        }
        has_duplicate
    }

    pub fn duplicate(&self, dup_frames: bool, dup_strokes: bool) -> Layer {
        let mut dst = self.clone();
        if dup_frames {
            dst.frames = self.frames.iter().map(|f| f.duplicate(dup_strokes)).collect();
            dst.actframe = self.actframe;
        } else {
            dst.frames.clear();
            dst.actframe = None;
        }
        dst
    }

    pub fn free_frames(&mut self) {
        self.frames.clear();
        self.actframe = None;
    }
    pub fn free_layer_masks(&mut self) {
        self.masks.clear();
    }
}

#[derive(Clone, Debug)]
pub struct GpData {
    pub name: String,
    pub flag: i32,
    pub layers: Vec<Layer>,
    pub palettes: Vec<String>,
    pub line_color: [f32; 4],
    pub pixfactor: f32,
    pub zdepth_offset: f32,
    pub onion_factor: f32,
    pub gcolor_prev: [f32; 3],
    pub gcolor_next: [f32; 3],
    pub gstep: i32,
    pub gstep_next: i32,
    /// Recorded by `tag()` in place of a depsgraph update.
    pub recalc_flags: i32,
}

impl GpData {
    /// Upstream `BKE_annotations_data_addnew` defaults.
    pub fn addnew(name: &str) -> Self {
        Self {
            name: name.to_string(),
            flag: 0,
            layers: Vec::new(),
            palettes: Vec::new(),
            line_color: [0.6, 0.6, 0.6, 0.5],
            pixfactor: 1.0,
            zdepth_offset: 0.150,
            onion_factor: 0.5,
            gcolor_prev: [0.145098, 0.419608, 0.137255],
            gcolor_next: [0.125490, 0.082353, 0.529412],
            gstep: 1,
            gstep_next: 1,
            recalc_flags: 0,
        }
    }

    pub fn tag(&mut self) {
        // ID_RECALC_TRANSFORM | ID_RECALC_GEOMETRY
        self.recalc_flags |= (1 << 0) | (1 << 1);
    }

    pub fn free_data(&mut self) {
        self.layers.clear();
        self.palettes.clear();
    }

    pub fn layer_active_get(&self) -> Option<usize> {
        self.layers.iter().position(|l| l.flag & GP_LAYER_ACTIVE != 0)
    }

    pub fn layer_active_set(&mut self, active: usize) {
        if active >= self.layers.len() || self.layers.is_empty() {
            return;
        }
        for layer in &mut self.layers {
            layer.flag &= !GP_LAYER_ACTIVE;
            if self.flag & GP_DATA_AUTOLOCK_LAYERS != 0 {
                layer.flag |= GP_LAYER_LOCKED;
            }
        }
        self.layers[active].flag |= GP_LAYER_ACTIVE;
        if self.flag & GP_DATA_AUTOLOCK_LAYERS != 0 {
            self.layers[active].flag &= !GP_LAYER_LOCKED;
        }
    }

    pub fn layer_named_get(&self, name: &str) -> Option<usize> {
        if name.is_empty() {
            return None;
        }
        self.layers.iter().position(|l| l.info == name)
    }

    /// Upstream `BKE_annotations_layer_addnew`.
    pub fn layer_addnew(&mut self, name: &str, setactive: bool, add_to_header: bool) -> usize {
        let mut layer = Layer::default();
        if self.flag & GP_DATA_ANNOTATIONS != 0 {
            layer.color = [0.0, 0.0, 0.0, 1.0];
            layer.opacity = 1.0;
            layer.thickness = 3;
            layer.gcolor_prev = [0.302, 0.851, 0.302];
            layer.gcolor_next = [0.250, 0.1, 1.0];
        } else {
            layer.thickness = 0;
            layer.opacity = 1.0;
            layer.color = [0.2, 0.2, 0.2, 0.0];
            layer.vertex_paint_opacity = 1.0;
            layer.onion_flag |= GP_LAYER_ONIONSKIN;
        }
        layer.info = name.to_string();
        let default_name = if self.flag & GP_DATA_ANNOTATIONS != 0 { "Note" } else { "GP_Layer" };
        if layer.info.is_empty() {
            layer.info = default_name.to_string();
        }
        // Uniquify against existing layers with `.NNN` suffixes.
        if self.layers.iter().any(|l| l.info == layer.info) {
            let base = layer.info.clone();
            for n in 1..1000 {
                let candidate = format!("{base}.{n:03}");
                if !self.layers.iter().any(|l| l.info == candidate) {
                    layer.info = candidate;
                    break;
                }
            }
        }
        layer.flag |= GP_LAYER_USE_LIGHTS;
        let index = if add_to_header {
            self.layers.insert(0, layer);
            0
        } else if let Some(active) = self.layer_active_get() {
            self.layers.insert(active + 1, layer);
            active + 1
        } else {
            self.layers.push(layer);
            self.layers.len() - 1
        };
        if setactive {
            self.layer_active_set(index);
        }
        index
    }

    pub fn layer_delete(&mut self, index: usize) {
        if index < self.layers.len() {
            let mut layer = self.layers.remove(index);
            layer.free_frames();
            layer.free_layer_masks();
        }
    }

    pub fn duplicate(&self) -> GpData {
        self.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_addnew_sorted_and_duplicate() {
        let mut layer = Layer::default();
        layer.frame_addnew(10);
        layer.frame_addnew(1);
        let dup = layer.frame_addnew(10);
        assert_eq!(layer.frames.len(), 2);
        assert_eq!(layer.frames[dup].framenum, 10);
        assert_eq!(layer.frames[0].framenum, 1);
    }
    #[test]
    fn frame_get_modes() {
        let mut layer = Layer::default();
        layer.frame_addnew(1);
        layer.frames[0].strokes.push(Stroke::default());
        layer.actframe = Some(0);
        // UsePrev at frame 5 stays on frame 1.
        assert_eq!(layer.frame_get(5, GetFrameMode::UsePrev), Some(0));
        // AddCopy duplicates strokes to frame 5.
        let idx = layer.frame_get(5, GetFrameMode::AddCopy).unwrap();
        assert_eq!(layer.frames[idx].framenum, 5);
        assert_eq!(layer.frames[idx].strokes.len(), 1);
        // Before the first frame: nothing selected in UsePrev.
        layer.actframe = Some(0);
        assert_eq!(layer.frame_get(0, GetFrameMode::UsePrev), None);
    }
    #[test]
    fn layer_defaults_active_autolock() {
        let mut gpd = GpData::addnew("Note");
        gpd.flag |= GP_DATA_ANNOTATIONS | GP_DATA_AUTOLOCK_LAYERS;
        let a = gpd.layer_addnew("Note", true, false);
        let b = gpd.layer_addnew("Note", true, false);
        assert_eq!(gpd.layers[b].info, "Note.001");
        assert_eq!(gpd.layers[b].thickness, 3);
        assert_eq!(gpd.layer_active_get(), Some(b));
        assert!(gpd.layers[a].flag & GP_LAYER_LOCKED != 0);
        assert!(gpd.layers[b].is_editable());
        assert_eq!(gpd.layer_named_get(""), None);
    }
    #[test]
    fn sort_detects_duplicates() {
        let mut layer = Layer::default();
        layer.frames = vec![
            Frame { framenum: 5, flag: GP_FRAME_SELECT, ..Default::default() },
            Frame { framenum: 1, ..Default::default() },
            Frame { framenum: 5, ..Default::default() },
        ];
        assert!(layer.frames_sort());
        assert_eq!(layer.frames[1].flag & GP_FRAME_SELECT, 0);
        assert_eq!(layer.frames[2].flag & GP_FRAME_SELECT, GP_FRAME_SELECT);
    }
}
