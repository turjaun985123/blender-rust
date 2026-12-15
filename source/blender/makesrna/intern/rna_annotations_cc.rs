//! Annotation (legacy Grease Pencil data) RNA: layers, frames, strokes and
//! stroke points, their property definitions, collection APIs and the
//! add/remove/copy/active-layer behaviour over stand-in DNA structs.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_annotations.cc";
pub const ORIGINAL_LINES: usize = 839;
pub const STATUS: &str = "written-partial: DEG/WM update tagging, icon generation and animdata path fixing on rename need depsgraph/WM runtime";

pub const MAXFRAME: i32 = 1_048_574;
pub const MINAFRAME: i32 = -1_048_574;
pub const MAX_NAME: usize = 64;

// DNA_gpencil_legacy_types.h values.
pub const GP_STROKE_3DSPACE: i32 = 1 << 0;
pub const GP_STROKE_2DSPACE: i32 = 1 << 1;
pub const GP_STROKE_2DIMAGE: i32 = 1 << 2;
pub const GP_STROKE_SELECT: i32 = 1 << 3;
pub const GP_FRAME_SELECT: i32 = 1 << 1;
pub const GP_LAYER_HIDE: i32 = 1 << 0;
pub const GP_LAYER_LOCKED: i32 = 1 << 1;
pub const GP_LAYER_ACTIVE: i32 = 1 << 2;
pub const GP_LAYER_SELECT: i32 = 1 << 5;
pub const GP_LAYER_FRAMELOCK: i32 = 1 << 6;
pub const GP_LAYER_NO_XRAY: i32 = 1 << 7;
pub const GP_LAYER_IS_RULER: i32 = 1 << 14;
pub const GP_LAYER_ONIONSKIN: i32 = 1 << 0;
pub const GP_LAYER_ONIONSKIN_CUSTOM_COLOR: i32 = 1 << 1;
pub const GP_DATA_ANNOTATIONS: i32 = 1 << 0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}
pub const STROKE_DISPLAY_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: GP_STROKE_3DSPACE, identifier: "3DSPACE", name: "3D Space", description: "Stroke is in 3D space" },
    EnumItem { value: GP_STROKE_2DSPACE, identifier: "2DSPACE", name: "2D Space", description: "Stroke is in 2D space, locked to the camera view" },
    EnumItem { value: GP_STROKE_2DIMAGE, identifier: "2DIMAGE", name: "2D Image", description: "Stroke is in 2D image/UV space" },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    pub kind: &'static str,
    pub subtype: &'static str,
    pub sdna: &'static str,
    pub flag_bit: i32,
    pub negative: bool,
    pub label: &'static str,
    pub description: &'static str,
    pub range: Option<(f64, f64)>,
    pub editable: bool,
    pub animatable: bool,
}
const fn prop(identifier: &'static str, kind: &'static str, sdna: &'static str,
              label: &'static str, description: &'static str) -> PropDef {
    PropDef { identifier, kind, subtype: "", sdna, flag_bit: 0, negative: false,
              label, description, range: None, editable: true, animatable: true }
}
const fn flag_prop(identifier: &'static str, sdna: &'static str, bit: i32,
                   label: &'static str, description: &'static str) -> PropDef {
    PropDef { flag_bit: bit, ..prop(identifier, "bool", sdna, label, description) }
}

pub const STROKE_POINT_PROPS: &[PropDef] = &[
    PropDef { subtype: "XYZ", ..prop("co", "float_array[3]", "x", "Coordinates", "") },
];
pub const STROKE_PROPS: &[PropDef] = &[
    prop("points", "collection<AnnotationStrokePoint>", "points", "Stroke Points", "Stroke data points"),
    prop("display_mode", "enum_bitflag", "flag", "Display Mode", "Coordinate space that stroke is in"),
];
pub const FRAME_PROPS: &[PropDef] = &[
    prop("strokes", "collection<AnnotationStroke>", "strokes", "Strokes", "Freehand curves defining the sketch on this frame"),
    PropDef { range: Some((-(MAXFRAME as f64), MAXFRAME as f64)),
              ..prop("frame_number", "int", "framenum", "Frame Number", "The frame on which this sketch appears") },
    flag_prop("select", "flag", GP_FRAME_SELECT, "Select", "Frame is selected for editing in the Dope Sheet"),
];
pub const LAYER_PROPS: &[PropDef] = &[
    prop("info", "string", "info", "Info", "Layer name"),
    prop("frames", "collection<AnnotationFrame>", "frames", "Frames", "Sketches for this layer on different frames"),
    prop("active_frame", "pointer<AnnotationFrame>", "actframe", "Active Frame", "Frame currently being displayed for this layer"),
    PropDef { range: Some((0.0, 1.0)), animatable: false,
              ..prop("annotation_opacity", "float", "opacity", "Opacity", "Annotation Layer Opacity") },
    PropDef { subtype: "COLOR_GAMMA", range: Some((0.0, 1.0)), animatable: false,
              ..prop("color", "float_array[3]", "color", "Color", "Color for all strokes in this layer") },
    PropDef { subtype: "PIXEL", range: Some((1.0, 10.0)), animatable: false,
              ..prop("thickness", "int", "thickness", "Thickness", "Thickness of annotation strokes") },
    PropDef { animatable: false, ..flag_prop("use_annotation_onion_skinning", "onion_flag", GP_LAYER_ONIONSKIN, "Onion Skinning", "Display annotation onion skins before and after the current frame") },
    PropDef { range: Some((-1.0, 120.0)), animatable: false,
              ..prop("annotation_onion_before_range", "int", "gstep", "Frames Before", "Maximum number of frames to show before current frame") },
    PropDef { range: Some((-1.0, 120.0)), animatable: false,
              ..prop("annotation_onion_after_range", "int", "gstep_next", "Frames After", "Maximum number of frames to show after current frame") },
    PropDef { subtype: "COLOR_GAMMA", range: Some((0.0, 1.0)), animatable: false,
              ..prop("annotation_onion_before_color", "float_array[3]", "gcolor_prev", "Before Color", "Base color for ghosts before the active frame") },
    PropDef { subtype: "COLOR_GAMMA", range: Some((0.0, 1.0)), animatable: false,
              ..prop("annotation_onion_after_color", "float_array[3]", "gcolor_next", "After Color", "Base color for ghosts after the active frame") },
    PropDef { animatable: false, ..flag_prop("annotation_onion_use_custom_color", "onion_flag", GP_LAYER_ONIONSKIN_CUSTOM_COLOR, "Custom Onion Skin Colors", "Use custom colors for onion skinning instead of the theme") },
    PropDef { animatable: false, ..flag_prop("annotation_hide", "flag", GP_LAYER_HIDE, "Hide", "Set annotation Visibility") },
    flag_prop("lock", "flag", GP_LAYER_LOCKED, "Locked", "Protect layer from further editing and/or frame changes"),
    PropDef { animatable: false, ..flag_prop("lock_frame", "flag", GP_LAYER_FRAMELOCK, "Frame Locked", "Lock current frame displayed by layer") },
    PropDef { editable: false, ..flag_prop("is_ruler", "flag", GP_LAYER_IS_RULER, "Ruler", "This is a special ruler layer") },
    flag_prop("select", "flag", GP_LAYER_SELECT, "Select", "Layer is selected for editing in the Dope Sheet"),
    PropDef { negative: true, ..flag_prop("show_in_front", "flag", GP_LAYER_NO_XRAY, "In Front", "Make the layer display in front of objects") },
];
pub const LAYERS_API_PROPS: &[PropDef] = &[
    PropDef { subtype: "UNSIGNED", ..prop("active_index", "int", "", "Active Layer Index", "Index of active annotation layer") },
    prop("active_note", "enum", "", "Active Note", "Note/Layer to add annotation strokes to"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructDef {
    pub identifier: &'static str,
    pub base: &'static str,
    pub sdna: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub props: &'static [PropDef],
}
pub const STRUCTS: &[StructDef] = &[
    StructDef { identifier: "Annotation", base: "ID", sdna: "bGPdata", label: "Annotation",
        description: "Freehand annotation sketchbook",
        props: &[prop("layers", "collection<AnnotationLayer>", "layers", "Layers", "")] },
    StructDef { identifier: "AnnotationLayers", base: "", sdna: "bGPdata", label: "Annotation Layers",
        description: "Collection of annotation layers", props: LAYERS_API_PROPS },
    StructDef { identifier: "AnnotationLayer", base: "", sdna: "bGPDlayer", label: "Annotation Layer",
        description: "Collection of related sketches", props: LAYER_PROPS },
    StructDef { identifier: "AnnotationFrames", base: "", sdna: "bGPDlayer", label: "Annotation Frames",
        description: "Collection of annotation frames", props: &[] },
    StructDef { identifier: "AnnotationFrame", base: "", sdna: "bGPDframe", label: "Annotation Frame",
        description: "Collection of related sketches on a particular frame", props: FRAME_PROPS },
    StructDef { identifier: "AnnotationStrokes", base: "", sdna: "bGPDframe", label: "Annotation Strokes",
        description: "Collection of annotation strokes", props: &[] },
    StructDef { identifier: "AnnotationStroke", base: "", sdna: "bGPDstroke", label: "Annotation Stroke",
        description: "Freehand curve defining part of a sketch", props: STROKE_PROPS },
    StructDef { identifier: "AnnotationStrokePoints", base: "", sdna: "bGPDstroke",
        label: "Annotation Stroke Points", description: "Collection of annotation stroke points", props: &[] },
    StructDef { identifier: "AnnotationStrokePoint", base: "", sdna: "bGPDspoint",
        label: "Annotation Stroke Point", description: "Data point for freehand stroke curve", props: STROKE_POINT_PROPS },
];

/// Collection function definitions: (struct, function, description).
pub const FUNCTIONS: &[(&str, &str, &str)] = &[
    ("AnnotationStrokes", "new", "Add a new annotation stroke"),
    ("AnnotationStrokes", "remove", "Remove an annotation stroke"),
    ("AnnotationStrokePoints", "add", "Add point(s) to the stroke"),
    ("AnnotationStrokePoints", "remove", "Remove a point from the stroke"),
    ("AnnotationFrames", "new", "Add a new annotation frame"),
    ("AnnotationFrames", "remove", "Remove an annotation frame"),
    ("AnnotationFrames", "copy", "Copy an annotation frame"),
    ("AnnotationLayers", "new", "Add a new annotation layer"),
    ("AnnotationLayers", "remove", "Remove a annotation layer"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportList { pub errors: Vec<String> }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokePoint {
    pub co: [f32; 3],
    pub pressure: f32,
    pub strength: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub points: Vec<StrokePoint>,
    pub flag: i32,
    pub thickness: i32,
    pub fill_opacity_fac: f32,
    pub hardness: f32,
}
impl Stroke {
    pub fn new() -> Self {
        Self { points: Vec::new(), flag: GP_STROKE_3DSPACE, thickness: 1,
               fill_opacity_fac: 1.0, hardness: 1.0 }
    }
    pub fn display_mode(&self) -> i32 {
        self.flag & (GP_STROKE_3DSPACE | GP_STROKE_2DSPACE | GP_STROKE_2DIMAGE)
    }
    pub fn set_display_mode(&mut self, value: i32) {
        self.flag = (self.flag & !(GP_STROKE_3DSPACE | GP_STROKE_2DSPACE | GP_STROKE_2DIMAGE))
            | (value & (GP_STROKE_3DSPACE | GP_STROKE_2DSPACE | GP_STROKE_2DIMAGE));
    }
    /// Append `count` points (defaults pressure/strength 1) at origin.
    pub fn points_add(&mut self, count: i32, pressure: f32, strength: f32) {
        for _ in 0..count.max(0) {
            self.points.push(StrokePoint { co: [0.0; 3],
                pressure: pressure.max(0.0), strength: strength.clamp(0.0, 1.0) });
        }
    }
    pub fn points_remove(&mut self, index: i32, reports: &mut ReportList) {
        if index < 0 || index as usize >= self.points.len() {
            reports.errors.push("Point not found in stroke".into());
            return;
        }
        self.points.remove(index as usize);
    }
}
impl Default for Stroke { fn default() -> Self { Self::new() } }

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub framenum: i32,
    pub flag: i32,
    pub strokes: Vec<Stroke>,
}
impl Frame {
    pub fn select(&self) -> bool { self.flag & GP_FRAME_SELECT != 0 }
    pub fn stroke_new(&mut self) -> usize {
        self.strokes.push(Stroke::new());
        self.strokes.len() - 1
    }
    pub fn stroke_remove(&mut self, index: usize, reports: &mut ReportList) {
        if index >= self.strokes.len() {
            reports.errors.push("Stroke not found in frame".into());
            return;
        }
        self.strokes.remove(index);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub info: String,
    pub frames: Vec<Frame>,
    pub active_frame: Option<usize>,
    pub opacity: f32,
    pub color: [f32; 3],
    pub thickness: i32,
    pub onion_flag: i32,
    pub gstep: i32,
    pub gstep_next: i32,
    pub gcolor_prev: [f32; 3],
    pub gcolor_next: [f32; 3],
    pub flag: i32,
}
impl Layer {
    pub fn new(name: &str) -> Self {
        Self { info: name.to_string(), frames: Vec::new(), active_frame: None,
               opacity: 1.0, color: [0.0; 3], thickness: 3, onion_flag: 0,
               gstep: 0, gstep_next: 0, gcolor_prev: [0.0; 3], gcolor_next: [0.0; 3], flag: 0 }
    }
    pub fn path(&self) -> String {
        format!("layers[\"{}\"]", self.info.replace('\\', "\\\\").replace('"', "\\\""))
    }
    pub fn active_frame_editable(&self) -> bool { self.flag & GP_LAYER_LOCKED == 0 }
    pub fn show_in_front(&self) -> bool { self.flag & GP_LAYER_NO_XRAY == 0 }
    pub fn set_show_in_front(&mut self, v: bool) {
        if v { self.flag &= !GP_LAYER_NO_XRAY; } else { self.flag |= GP_LAYER_NO_XRAY; }
    }
    pub fn set_opacity(&mut self, v: f32) { self.opacity = v.clamp(0.0, 1.0); }
    pub fn set_thickness(&mut self, v: i32) { self.thickness = v.clamp(1, 10); }

    pub fn frame_find(&self, framenum: i32) -> Option<usize> {
        self.frames.iter().position(|f| f.framenum == framenum)
    }
    /// Frame at or before `framenum` (GP_GETFRAME_USE_PREV).
    pub fn frame_get_prev(&self, framenum: i32) -> Option<usize> {
        self.frames.iter().enumerate()
            .filter(|(_, f)| f.framenum <= framenum)
            .max_by_key(|(_, f)| f.framenum).map(|(i, _)| i)
    }
    pub fn frame_new(&mut self, reports: &mut ReportList, frame_number: i32, active: bool)
        -> Option<usize>
    {
        if self.frame_find(frame_number).is_some() {
            reports.errors.push(format!("Frame already exists on this frame number {frame_number}"));
            return None;
        }
        self.frames.push(Frame { framenum: frame_number, flag: 0, strokes: Vec::new() });
        let index = self.frames.len() - 1;
        if active { self.active_frame = self.frame_get_prev(frame_number); }
        Some(index)
    }
    pub fn frame_remove(&mut self, reports: &mut ReportList, index: usize) {
        if index >= self.frames.len() {
            reports.errors.push("Frame not found in annotation layer".into());
            return;
        }
        self.frames.remove(index);
        if let Some(active) = self.active_frame {
            if active == index { self.active_frame = None; }
            else if active > index { self.active_frame = Some(active - 1); }
        }
    }
    /// Duplicate a frame, bumping its number until free.
    pub fn frame_copy(&mut self, source: usize) -> Option<usize> {
        let mut frame = self.frames.get(source)?.clone();
        while self.frame_find(frame.framenum).is_some() { frame.framenum += 1; }
        self.frames.push(frame);
        Some(self.frames.len() - 1)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AnnotationData {
    pub flag: i32,
    pub layers: Vec<Layer>,
}
impl AnnotationData {
    pub fn new() -> Self { Self { flag: GP_DATA_ANNOTATIONS, layers: Vec::new() } }
    /// Poll for annotation data-blocks.
    pub fn poll(&self) -> bool { self.flag & GP_DATA_ANNOTATIONS != 0 }

    pub fn layer_new(&mut self, name: &str, set_active: bool) -> usize {
        let unique = unique_name(&self.layers.iter().map(|l| l.info.as_str()).collect::<Vec<_>>(), name);
        self.layers.push(Layer::new(&unique));
        let index = self.layers.len() - 1;
        if set_active { self.set_active_layer_index(index as i32); }
        index
    }
    pub fn layer_remove(&mut self, reports: &mut ReportList, index: usize) {
        if index >= self.layers.len() {
            reports.errors.push("Layer not found in annotation data".into());
            return;
        }
        self.layers.remove(index);
    }
    pub fn active_layer_index(&self) -> i32 {
        self.layers.iter().position(|l| l.flag & GP_LAYER_ACTIVE != 0)
            .map(|i| i as i32).unwrap_or(-1)
    }
    pub fn set_active_layer_index(&mut self, value: i32) {
        for (i, layer) in self.layers.iter_mut().enumerate() {
            if i as i32 == value { layer.flag |= GP_LAYER_ACTIVE; }
            else { layer.flag &= !GP_LAYER_ACTIVE; }
        }
    }
    pub fn active_layer_index_range(&self) -> (i32, i32) {
        (0, (self.layers.len() as i32 - 1).max(0))
    }
    /// Dynamic enum items for active_note: (value, identifier, name).
    pub fn active_layer_items(&self) -> Vec<(i32, String, String)> {
        self.layers.iter().enumerate()
            .map(|(i, l)| (i as i32, l.info.clone(), l.info.clone())).collect()
    }
    /// Rename with uniquification against sibling layers.
    pub fn layer_info_set(&mut self, index: usize, value: &str) {
        if index >= self.layers.len() { return; }
        let others: Vec<&str> = self.layers.iter().enumerate()
            .filter(|(i, _)| *i != index).map(|(_, l)| l.info.as_str()).collect();
        let unique = unique_name(&others, value);
        self.layers[index].info = unique;
    }
}
impl Default for AnnotationData { fn default() -> Self { Self::new() } }

/// BLI_uniquename-style: append .001, .002, ... until unused.
pub fn unique_name(existing: &[&str], name: &str) -> String {
    if !existing.contains(&name) { return name.to_string(); }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !existing.contains(&candidate.as_str()) { return candidate; }
    }
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defs_and_enums() {
        assert_eq!(STRUCTS.len(), 9);
        assert_eq!(FUNCTIONS.len(), 9);
        assert_eq!(STROKE_DISPLAY_MODE_ITEMS[1].value, 2);
        assert!(LAYER_PROPS.iter().any(|p| p.identifier == "show_in_front" && p.negative));
    }
    #[test]
    fn layer_frame_stroke_flow() {
        let mut data = AnnotationData::new();
        assert!(data.poll());
        let li = data.layer_new("Layer", true);
        assert_eq!(data.active_layer_index(), 0);
        let li2 = data.layer_new("Layer", false);
        assert_eq!(data.layers[li2].info, "Layer.001");
        data.layer_info_set(li2, "Layer");
        assert_eq!(data.layers[li2].info, "Layer.001");
        let mut rep = ReportList::default();
        let layer = &mut data.layers[li];
        let fi = layer.frame_new(&mut rep, 10, true).unwrap();
        assert_eq!(layer.active_frame, Some(fi));
        assert!(layer.frame_new(&mut rep, 10, false).is_none());
        assert_eq!(rep.errors.len(), 1);
        let copy = layer.frame_copy(fi).unwrap();
        assert_eq!(layer.frames[copy].framenum, 11);
        let si = layer.frames[fi].stroke_new();
        let stroke = &mut layer.frames[fi].strokes[si];
        assert_eq!(stroke.display_mode(), GP_STROKE_3DSPACE);
        stroke.points_add(3, 0.5, 2.0);
        assert_eq!(stroke.points.len(), 3);
        assert_eq!(stroke.points[0].strength, 1.0);
        stroke.points_remove(9, &mut rep);
        assert_eq!(rep.errors.len(), 2);
        layer.frame_remove(&mut rep, fi);
        assert_eq!(layer.active_frame, None);
    }
    #[test]
    fn active_items_and_flags() {
        let mut data = AnnotationData::new();
        data.layer_new("A", true);
        data.layer_new("B", false);
        assert_eq!(data.active_layer_items().len(), 2);
        assert_eq!(data.active_layer_index_range(), (0, 1));
        data.set_active_layer_index(1);
        assert_eq!(data.active_layer_index(), 1);
        let layer = &mut data.layers[0];
        assert!(layer.show_in_front() && layer.active_frame_editable());
        layer.set_show_in_front(false);
        assert!(!layer.show_in_front());
        layer.flag |= GP_LAYER_LOCKED;
        assert!(!layer.active_frame_editable());
        assert_eq!(layer.path(), "layers[\"A\"]");
    }
}
