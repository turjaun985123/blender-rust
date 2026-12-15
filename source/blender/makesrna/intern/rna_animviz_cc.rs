//! Animation visualization RNA: motion-path settings, cached path points,
//! enum tables and the frame-range setters with their clamping rules.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_animviz.cc";
pub const ORIGINAL_LINES: usize = 388;
pub const STATUS: &str = "written";

pub const MAXFRAME: i32 = 1_048_574;

// DNA_action_types.h values.
pub const MOTIONPATH_VERT_SEL: i32 = 1 << 0;
pub const MOTIONPATH_FLAG_BHEAD: i32 = 1 << 0;
pub const MOTIONPATH_FLAG_EDIT: i32 = 1 << 1;
pub const MOTIONPATH_FLAG_CUSTOM: i32 = 1 << 2;
pub const MOTIONPATH_FLAG_LINES: i32 = 1 << 3;
pub const MOTIONPATH_FLAG_BAKE_CAMERA: i32 = 1 << 4;
pub const MOTIONPATH_TYPE_RANGE: i32 = 0;
pub const MOTIONPATH_TYPE_ACFRA: i32 = 1;
pub const MOTIONPATH_RANGE_SCENE: i32 = 0;
pub const MOTIONPATH_RANGE_KEYS_SELECTED: i32 = 1;
pub const MOTIONPATH_RANGE_KEYS_ALL: i32 = 2;
pub const MOTIONPATH_RANGE_MANUAL: i32 = 3;
pub const MOTIONPATH_VIEW_FNUMS: i32 = 1 << 0;
pub const MOTIONPATH_VIEW_KFRAS: i32 = 1 << 1;
pub const MOTIONPATH_VIEW_KFNOS: i32 = 1 << 2;
pub const MOTIONPATH_VIEW_KFACT: i32 = 1 << 3;
pub const MOTIONPATH_BAKE_HEADS: i32 = 1 << 1;
pub const MOTIONPATH_BAKE_HAS_PATHS: i32 = 1 << 2;
pub const MOTIONPATH_BAKE_CAMERA_SPACE: i32 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}
const fn item(value: i32, identifier: &'static str, name: &'static str, description: &'static str) -> EnumItem {
    EnumItem { value, identifier, name, description }
}

pub const ENUM_BAKE_LOCATION: &[EnumItem] = &[
    item(MOTIONPATH_BAKE_HEADS, "HEADS", "Heads", "Calculate bone paths from heads"),
    item(0, "TAILS", "Tails", "Calculate bone paths from tails"),
];
pub const ENUM_DISPLAY_TYPE: &[EnumItem] = &[
    item(MOTIONPATH_TYPE_ACFRA, "CURRENT_FRAME", "Around Frame",
         "Display Paths of poses within a fixed number of frames around the current frame"),
    item(MOTIONPATH_TYPE_RANGE, "RANGE", "In Range",
         "Display Paths of poses within specified range"),
];
pub const ENUM_RANGE: &[EnumItem] = &[
    item(MOTIONPATH_RANGE_KEYS_ALL, "KEYS_ALL", "All Keys", "From the first keyframe to the last"),
    item(MOTIONPATH_RANGE_KEYS_SELECTED, "KEYS_SELECTED", "Selected Keys",
         "From the first selected keyframe to the last"),
    item(MOTIONPATH_RANGE_SCENE, "SCENE", "Scene Frame Range", "The entire Scene / Preview range"),
    item(MOTIONPATH_RANGE_MANUAL, "MANUAL", "Manual Range", "Manually determined frame range"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    pub kind: &'static str,
    pub subtype: &'static str,
    pub sdna: &'static str,
    pub flag_bit: i32,
    pub label: &'static str,
    pub description: &'static str,
    pub range: Option<(f64, f64)>,
    pub editable: bool,
    pub overridable_library: bool,
}
const fn prop(identifier: &'static str, kind: &'static str, sdna: &'static str,
              label: &'static str, description: &'static str) -> PropDef {
    PropDef { identifier, kind, subtype: "", sdna, flag_bit: 0, label, description,
              range: None, editable: true, overridable_library: false }
}
const fn flag_prop(identifier: &'static str, sdna: &'static str, bit: i32,
                   label: &'static str, description: &'static str) -> PropDef {
    PropDef { flag_bit: bit, ..prop(identifier, "bool", sdna, label, description) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructDef {
    pub identifier: &'static str,
    pub sdna: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub props: &'static [PropDef],
}

pub const MOTION_PATH_VERT_PROPS: &[PropDef] = &[
    PropDef { subtype: "XYZ", ..prop("co", "float_array[3]", "x", "Coordinates", "") },
    flag_prop("select", "flag", MOTIONPATH_VERT_SEL, "Select", "Path point is selected for editing"),
];

pub const MOTION_PATH_PROPS: &[PropDef] = &[
    prop("points", "collection<MotionPathVert>", "points", "Motion Path Points", "Cached positions per frame"),
    PropDef { subtype: "TIME", editable: false, ..prop("frame_start", "int", "start_frame", "Start Frame", "Starting frame of the stored range") },
    PropDef { subtype: "TIME", editable: false, ..prop("frame_end", "int", "end_frame", "End Frame", "End frame of the stored range") },
    PropDef { subtype: "TIME", editable: false, ..prop("length", "int", "", "Length", "Number of frames cached") },
    PropDef { subtype: "COLOR_GAMMA", overridable_library: true, ..prop("color", "float_array[3]", "color", "Color Pre", "Custom color for motion path before the current frame") },
    PropDef { subtype: "COLOR_GAMMA", overridable_library: true, ..prop("color_post", "float_array[3]", "color_post", "Color Post", "Custom color for motion path after the current frame") },
    PropDef { range: Some((1.0, 6.0)), overridable_library: true, ..prop("line_thickness", "int", "line_thickness", "Line Thickness", "Line thickness for motion path") },
    PropDef { editable: false, ..flag_prop("use_bone_head", "flag", MOTIONPATH_FLAG_BHEAD, "Use Bone Heads", "For PoseBone paths, use the bone head location when calculating this path") },
    flag_prop("is_modified", "flag", MOTIONPATH_FLAG_EDIT, "Edit Path", "Path is being edited"),
    PropDef { overridable_library: true, ..flag_prop("use_custom_color", "flag", MOTIONPATH_FLAG_CUSTOM, "Custom Colors", "Use custom color for this motion path") },
    flag_prop("lines", "flag", MOTIONPATH_FLAG_LINES, "Lines", "Use straight lines between keyframe points"),
];

pub const ANIMVIZ_MOTION_PATHS_PROPS: &[PropDef] = &[
    prop("type", "enum", "path_type", "Paths Type", "Type of range to show for Motion Paths"),
    prop("range", "enum", "path_range", "Paths Range", "Type of range to calculate for Motion Paths"),
    prop("bake_location", "enum_bitflag", "path_bakeflag", "Bake Location", "When calculating Bone Paths, use Head or Tips"),
    flag_prop("show_frame_numbers", "path_viewflag", MOTIONPATH_VIEW_FNUMS, "Show Frame Numbers", "Show frame numbers on Motion Paths"),
    flag_prop("show_keyframe_highlight", "path_viewflag", MOTIONPATH_VIEW_KFRAS, "Highlight Keyframes", "Emphasize position of keyframes on Motion Paths"),
    flag_prop("show_keyframe_numbers", "path_viewflag", MOTIONPATH_VIEW_KFNOS, "Show Keyframe Numbers", "Show frame numbers of Keyframes on Motion Paths"),
    flag_prop("show_keyframe_action_all", "path_viewflag", MOTIONPATH_VIEW_KFACT, "All Action Keyframes", "For bone motion paths, search whole Action for keyframes instead of in group with matching name only (is slower)"),
    PropDef { range: Some((1.0, 100.0)), ..prop("frame_step", "int", "path_step", "Frame Step", "Number of frames between paths shown (not for 'On Keyframes' Onion-skinning method)") },
    PropDef { subtype: "TIME", ..prop("frame_start", "int", "path_sf", "Start Frame", "Starting frame of range of paths to display/calculate (not for 'Around Frame' Onion-skinning method)") },
    PropDef { subtype: "TIME", ..prop("frame_end", "int", "path_ef", "End Frame", "End frame of range of paths to display/calculate (not for 'Around Frame' Onion-skinning method)") },
    PropDef { subtype: "TIME", range: Some((1.0, MAXFRAME as f64 / 2.0)), ..prop("frame_before", "int", "path_bc", "Before Current", "Number of frames to show before the current frame (only for 'Around Frame' Onion-skinning method)") },
    PropDef { subtype: "TIME", range: Some((1.0, MAXFRAME as f64 / 2.0)), ..prop("frame_after", "int", "path_ac", "After Current", "Number of frames to show after the current frame (only for 'Around Frame' Onion-skinning method)") },
    PropDef { editable: false, ..flag_prop("has_motion_paths", "path_bakeflag", MOTIONPATH_BAKE_HAS_PATHS, "Has Motion Paths", "Are there any bone paths that will need updating (read-only)") },
    flag_prop("use_camera_space_bake", "path_bakeflag", MOTIONPATH_BAKE_CAMERA_SPACE, "Bake to active Camera", "Motion path points will be baked into the camera space of the active camera. This means they will only look right when looking through that camera. Switching cameras using markers is not supported."),
];

pub const STRUCTS: &[StructDef] = &[
    StructDef { identifier: "AnimViz", sdna: "bAnimVizSettings", label: "Animation Visualization",
        description: "Settings for the visualization of motion",
        props: &[prop("motion_path", "pointer<AnimVizMotionPaths>", "", "Motion Paths", "Motion Path settings for visualization")] },
    StructDef { identifier: "AnimVizMotionPaths", sdna: "bAnimVizSettings", label: "Motion Path Settings",
        description: "Motion Path settings for animation visualization", props: ANIMVIZ_MOTION_PATHS_PROPS },
    StructDef { identifier: "MotionPath", sdna: "bMotionPath", label: "Motion Path",
        description: "Cache of the world-space positions of an element over a frame range", props: MOTION_PATH_PROPS },
    StructDef { identifier: "MotionPathVert", sdna: "bMotionPathVert", label: "Motion Path Cache Point",
        description: "Cached location on path", props: MOTION_PATH_VERT_PROPS },
];

/// Common pointer added to owners (Object/PoseBone): `motion_path`.
pub const MOTIONPATH_COMMON: PropDef =
    prop("motion_path", "pointer<MotionPath>", "mpath", "Motion Path", "Motion Path for this element");
/// Common pointer added to data-blocks: `animation_visualization`.
pub const ANIMVIZ_COMMON: PropDef = PropDef { overridable_library: true,
    ..prop("animation_visualization", "pointer<AnimViz>", "avs", "Animation Visualization", "Animation data for this data-block") };

#[derive(Clone, Debug, PartialEq)]
pub struct MotionPathVert {
    pub co: [f32; 3],
    pub flag: i32,
}
impl MotionPathVert {
    pub fn select(&self) -> bool { self.flag & MOTIONPATH_VERT_SEL != 0 }
    pub fn set_select(&mut self, v: bool) {
        if v { self.flag |= MOTIONPATH_VERT_SEL; } else { self.flag &= !MOTIONPATH_VERT_SEL; }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MotionPath {
    pub points: Vec<MotionPathVert>,
    pub start_frame: i32,
    pub end_frame: i32,
    pub color: [f32; 3],
    pub color_post: [f32; 3],
    pub line_thickness: i32,
    pub flag: i32,
}
impl MotionPath {
    pub fn length(&self) -> usize { self.points.len() }
    pub fn use_bone_head(&self) -> bool { self.flag & MOTIONPATH_FLAG_BHEAD != 0 }
    pub fn is_modified(&self) -> bool { self.flag & MOTIONPATH_FLAG_EDIT != 0 }
    pub fn use_custom_color(&self) -> bool { self.flag & MOTIONPATH_FLAG_CUSTOM != 0 }
    pub fn lines(&self) -> bool { self.flag & MOTIONPATH_FLAG_LINES != 0 }
    pub fn set_line_thickness(&mut self, v: i32) { self.line_thickness = v.clamp(1, 6); }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AnimVizSettings {
    pub path_type: i32,
    pub path_range: i32,
    pub path_bakeflag: i32,
    pub path_viewflag: i32,
    pub path_step: i32,
    pub path_sf: i32,
    pub path_ef: i32,
    pub path_bc: i32,
    pub path_ac: i32,
}
impl Default for AnimVizSettings {
    fn default() -> Self {
        Self { path_type: MOTIONPATH_TYPE_RANGE, path_range: MOTIONPATH_RANGE_SCENE,
               path_bakeflag: MOTIONPATH_BAKE_HEADS,
               path_viewflag: MOTIONPATH_VIEW_KFRAS | MOTIONPATH_VIEW_KFNOS,
               path_step: 1, path_sf: 1, path_ef: 250, path_bc: 10, path_ac: 10 }
    }
}
impl AnimVizSettings {
    pub fn has_motion_paths(&self) -> bool { self.path_bakeflag & MOTIONPATH_BAKE_HAS_PATHS != 0 }
    pub fn bake_location_heads(&self) -> bool { self.path_bakeflag & MOTIONPATH_BAKE_HEADS != 0 }
    pub fn set_bake_location(&mut self, value: i32) {
        // Bitflag enum: only the heads bit is owned by this property.
        self.path_bakeflag = (self.path_bakeflag & !MOTIONPATH_BAKE_HEADS) | (value & MOTIONPATH_BAKE_HEADS);
    }
    pub fn set_frame_step(&mut self, v: i32) { self.path_step = v.clamp(1, 100); }

    /// Start setter: clamp to frame minimum, then keep end in
    /// [start+1, MAXFRAME/2].
    pub fn set_path_start_frame(&mut self, value: i32) {
        self.path_sf = value.max(-MAXFRAME);
        self.path_ef = self.path_ef.clamp(self.path_sf + 1, MAXFRAME / 2);
    }
    /// End setter: pull start below end; with the no-negative-frames user
    /// preference, both are clamped to non-negative (end at least 1).
    pub fn set_path_end_frame(&mut self, value: i32, user_nonegframes: bool) {
        self.path_ef = value;
        self.path_sf = self.path_sf.min(self.path_ef - 1);
        if user_nonegframes {
            self.path_sf = self.path_sf.max(0);
            self.path_ef = self.path_ef.max(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enums_exact() {
        assert_eq!(ENUM_BAKE_LOCATION[0].value, 2);
        assert_eq!(ENUM_BAKE_LOCATION[1].value, 0);
        assert_eq!(ENUM_DISPLAY_TYPE[0].value, MOTIONPATH_TYPE_ACFRA);
        assert_eq!(ENUM_RANGE.iter().map(|e| e.value).collect::<Vec<_>>(), vec![2, 1, 0, 3]);
        assert_eq!(STRUCTS.len(), 4);
    }
    #[test]
    fn start_setter_clamps_end() {
        let mut s = AnimVizSettings::default();
        s.set_path_start_frame(300);
        assert_eq!((s.path_sf, s.path_ef), (300, 301));
        s.set_path_start_frame(-2_000_000);
        assert_eq!(s.path_sf, -MAXFRAME);
    }
    #[test]
    fn end_setter_and_noneg() {
        let mut s = AnimVizSettings::default();
        s.set_path_end_frame(0, false);
        assert_eq!((s.path_sf, s.path_ef), (-1, 0));
        s.set_path_end_frame(-5, true);
        assert_eq!((s.path_sf, s.path_ef), (0, 1));
    }
    #[test]
    fn flags_and_ranges() {
        let mut s = AnimVizSettings::default();
        assert!(s.bake_location_heads() && !s.has_motion_paths());
        s.set_bake_location(0);
        assert!(!s.bake_location_heads());
        s.set_frame_step(500);
        assert_eq!(s.path_step, 100);
        let mut mp = MotionPath { points: vec![MotionPathVert { co: [0.0; 3], flag: 0 }],
            start_frame: 1, end_frame: 1, color: [0.0; 3], color_post: [0.0; 3],
            line_thickness: 1, flag: MOTIONPATH_FLAG_LINES };
        assert!(mp.lines() && mp.length() == 1);
        mp.set_line_thickness(99);
        assert_eq!(mp.line_thickness, 6);
        mp.points[0].set_select(true);
        assert!(mp.points[0].select());
    }
}
