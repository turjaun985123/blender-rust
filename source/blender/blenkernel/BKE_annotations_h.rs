//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_annotations.h` (commit 7d892b4e).
//! Annotation data: layers, frames, strokes and their lifecycle.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_annotations.h";
pub const ORIGINAL_LINES: u32 = 224;
pub const STATUS: &str = "written-partial: bGPdata layer/frame/stroke tree reduced to points+weights; blend read is placeholder, palette/curve payloads omitted";

pub const GPENCIL_STRENGTH_MIN: f32 = 0.003;
/// Vertex weight entry (DNA `MDeformWeight` reduced).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MDeformWeight { pub def_nr: u32, pub weight: f32 }
/// Per-point deform weights.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MDeformVert { pub weights: Vec<MDeformWeight> }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BGpdStrokePoint { pub co: [f32; 3], pub pressure: f32, pub strength: f32 }
/// Edit-curve stand-in for a stroke.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BGpdCurve { pub points: Vec<[f32; 3]> }
#[derive(Clone, Debug, Default)]
pub struct BGpdStroke {
    pub points: Vec<BGpdStrokePoint>,
    pub weights: Vec<MDeformVert>,
    pub edit_curve: Option<BGpdCurve>,
    pub thickness: i16,
}
#[derive(Clone, Debug, Default)]
pub struct BGpdFrame {
    pub frame_number: i32,
    pub strokes: Vec<BGpdStroke>,
    pub key_type: i8,
}
#[derive(Clone, Debug, Default)]
pub struct BGpdLayerMask { pub name: String, pub flag: i16 }
#[derive(Clone, Debug, Default)]
pub struct BGpdLayer {
    pub name: String,
    pub frames: Vec<BGpdFrame>,
    pub masks: Vec<BGpdLayerMask>,
    pub actframe_index: Option<usize>,
    pub flag: i16,
    pub locked: bool,
    pub hidden: bool,
}
#[derive(Clone, Debug, Default)]
pub struct BGpdPalette { pub name: String, pub colors: Vec<[f32; 4]> }
#[derive(Clone, Debug, Default)]
pub struct BGpData {
    pub name: String,
    pub layers: Vec<BGpdLayer>,
    pub active_layer_index: Option<usize>,
    pub palettes: Vec<BGpdPalette>,
    pub tag: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Main { pub annotations: Vec<BGpData> }

pub fn bke_annotations_free_point_weights(dvert: &mut MDeformVert) { dvert.weights.clear(); }
pub fn bke_annotations_free_stroke_weights(gps: &mut BGpdStroke) { gps.weights.clear(); }
pub fn bke_annotations_free_stroke_editcurve(gps: &mut BGpdStroke) { gps.edit_curve = None; }
pub fn bke_annotations_free_stroke(_gps: BGpdStroke) {}
/// Free all strokes of a frame; returns whether any existed.
pub fn bke_annotations_free_strokes(gpf: &mut BGpdFrame) -> bool {
    let had = !gpf.strokes.is_empty();
    gpf.strokes.clear();
    had
}
pub fn bke_annotations_free_frames(gpl: &mut BGpdLayer) { gpl.frames.clear(); gpl.actframe_index = None; }
pub fn bke_annotations_free_layers(list: &mut Vec<BGpdLayer>) { list.clear(); }
pub fn bke_annotations_free_legacy_palette_data(list: &mut Vec<BGpdPalette>) { list.clear(); }
pub fn bke_annotations_free_data(gpd: &mut BGpData, free_all: bool) {
    bke_annotations_free_layers(&mut gpd.layers);
    gpd.active_layer_index = None;
    if free_all { bke_annotations_free_legacy_palette_data(&mut gpd.palettes); }
}
pub fn bke_annotations_free_layer_masks(gpl: &mut BGpdLayer) { gpl.masks.clear(); }
pub fn bke_annotations_tag(gpd: &mut BGpData) { gpd.tag = true; }

/// Add a new empty frame at `cframe`, keeping frames sorted; returns index.
pub fn bke_annotations_frame_addnew(gpl: &mut BGpdLayer, cframe: i32) -> usize {
    let pos = gpl.frames.iter().position(|f| f.frame_number > cframe).unwrap_or(gpl.frames.len());
    gpl.frames.insert(pos, BGpdFrame { frame_number: cframe, ..Default::default() });
    pos
}
/// Add a copy of the active (or preceding) frame at `cframe`.
pub fn bke_annotations_frame_addcopy(gpl: &mut BGpdLayer, cframe: i32) -> usize {
    let src = gpl.frames.iter().rev().find(|f| f.frame_number <= cframe).cloned();
    let pos = bke_annotations_frame_addnew(gpl, cframe);
    if let Some(mut copy) = src { copy.frame_number = cframe; gpl.frames[pos] = copy; }
    pos
}
/// Add a layer; returns its index. `add_to_header` is a UI hint upstream.
pub fn bke_annotations_layer_addnew(gpd: &mut BGpData, name: &str, setactive: bool, _add_to_header: bool) -> usize {
    gpd.layers.push(BGpdLayer { name: name.to_owned(), ..Default::default() });
    let i = gpd.layers.len() - 1;
    if setactive || gpd.active_layer_index.is_none() { gpd.active_layer_index = Some(i); }
    i
}
pub fn bke_annotations_data_addnew(bmain: &mut Main, name: &str) -> usize {
    bmain.annotations.push(BGpData { name: name.to_owned(), ..Default::default() });
    bmain.annotations.len() - 1
}
pub fn bke_annotations_frame_duplicate(gpf_src: &BGpdFrame, dup_strokes: bool) -> BGpdFrame {
    BGpdFrame { frame_number: gpf_src.frame_number, key_type: gpf_src.key_type,
        strokes: if dup_strokes { gpf_src.strokes.clone() } else { Vec::new() } }
}
pub fn bke_annotations_layer_duplicate(gpl_src: &BGpdLayer, dup_frames: bool, dup_strokes: bool) -> BGpdLayer {
    let mut out = gpl_src.clone();
    out.frames = if dup_frames {
        gpl_src.frames.iter().map(|f| bke_annotations_frame_duplicate(f, dup_strokes)).collect()
    } else { Vec::new() };
    out
}
pub fn bke_gpencil_stroke_duplicate(gps_src: &BGpdStroke, dup_points: bool, dup_curve: bool) -> BGpdStroke {
    BGpdStroke {
        points: if dup_points { gps_src.points.clone() } else { Vec::new() },
        weights: gps_src.weights.clone(),
        edit_curve: if dup_curve { gps_src.edit_curve.clone() } else { None },
        thickness: gps_src.thickness,
    }
}
pub fn bke_annotations_data_duplicate(bmain: &mut Main, gpd: &BGpData, _internal_copy: bool) -> usize {
    bmain.annotations.push(gpd.clone());
    bmain.annotations.len() - 1
}
pub fn bke_annotations_layer_is_editable(gpl: &BGpdLayer) -> bool { !gpl.locked && !gpl.hidden }

/// How to obtain a frame that does not exist yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum GpGetFrameMode {
    /// Use the preceding gp-frame (do not add anything).
    UsePrev = 0,
    /// Add a new empty/blank frame.
    AddNew = 1,
    /// Make a copy of the active frame.
    AddCopy = 2,
}
/// Get the frame for `cframe` according to `addnew`; returns its index.
pub fn bke_annotations_layer_frame_get(gpl: &mut BGpdLayer, cframe: i32, addnew: GpGetFrameMode) -> Option<usize> {
    if let Some(i) = gpl.frames.iter().position(|f| f.frame_number == cframe) { return Some(i); }
    match addnew {
        GpGetFrameMode::UsePrev => gpl.frames.iter().rposition(|f| f.frame_number < cframe),
        GpGetFrameMode::AddNew => Some(bke_annotations_frame_addnew(gpl, cframe)),
        GpGetFrameMode::AddCopy => Some(bke_annotations_frame_addcopy(gpl, cframe)),
    }
}
pub fn bke_annotations_layer_frame_find(gpl: &BGpdLayer, cframe: i32) -> Option<usize> {
    gpl.frames.iter().position(|f| f.frame_number == cframe)
}
pub fn bke_annotations_layer_frame_delete(gpl: &mut BGpdLayer, frame_index: usize) -> bool {
    if frame_index >= gpl.frames.len() { return false; }
    gpl.frames.remove(frame_index);
    true
}
pub fn bke_annotations_layer_named_get<'a>(gpd: &'a BGpData, name: &str) -> Option<&'a BGpdLayer> {
    gpd.layers.iter().find(|l| l.name == name)
}
pub fn bke_annotations_layer_active_get(gpd: &BGpData) -> Option<&BGpdLayer> {
    gpd.active_layer_index.and_then(|i| gpd.layers.get(i))
}
pub fn bke_annotations_layer_active_set(gpd: &mut BGpData, active_index: Option<usize>) {
    gpd.active_layer_index = active_index.filter(|&i| i < gpd.layers.len());
}
pub fn bke_annotations_layer_delete(gpd: &mut BGpData, layer_index: usize) {
    if layer_index < gpd.layers.len() {
        gpd.layers.remove(layer_index);
        if gpd.active_layer_index == Some(layer_index) { gpd.active_layer_index = None; }
    }
}
/// Sort frames by number; reports whether duplicates were found.
pub fn bke_annotations_layer_frames_sort(gpl: &mut BGpdLayer) -> bool {
    gpl.frames.sort_by_key(|f| f.frame_number);
    gpl.frames.windows(2).any(|w| w[0].frame_number == w[1].frame_number)
}
pub fn bke_gpencil_stroke_weights_duplicate(gps_src: &BGpdStroke, gps_dst: &mut BGpdStroke) {
    gps_dst.weights = gps_src.weights.clone();
}
/// Placeholder for BlendDataReader fixups (pointer remapping upstream).
pub fn bke_annotations_blend_read_data(_reader: &[u8], gpd: &mut BGpData) {
    for layer in &mut gpd.layers { bke_annotations_layer_frames_sort(layer); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layer_frame_lifecycle() {
        let mut gpd = BGpData::default();
        let li = bke_annotations_layer_addnew(&mut gpd, "Notes", true, false);
        assert_eq!(bke_annotations_layer_active_get(&gpd).unwrap().name, "Notes");
        let layer = &mut gpd.layers[li];
        bke_annotations_frame_addnew(layer, 10);
        assert_eq!(bke_annotations_layer_frame_get(layer, 5, GpGetFrameMode::UsePrev), None);
        let copy = bke_annotations_layer_frame_get(layer, 20, GpGetFrameMode::AddCopy).unwrap();
        assert_eq!(layer.frames[copy].frame_number, 20);
        assert!(bke_annotations_layer_frame_delete(layer, copy));
        assert_eq!(GPENCIL_STRENGTH_MIN, 0.003);
    }
}
