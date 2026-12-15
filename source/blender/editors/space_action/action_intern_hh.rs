//! Internal declarations for the Action / Dope Sheet editor.
//! Original: `source/blender/editors/space_action/action_intern.hh` (149 lines).
//! STATUS: written — operator declaration table + mode enums modelled;
//! omitted: none of substance (header is declarations only).
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_action/action_intern.hh";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written";

/// Left/right select mode (verified values from the header).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ActKeysLeftRightSelectMode { Test = 0, Left = 1, Right = 2 }
impl ActKeysLeftRightSelectMode {
    pub fn from_i32(v: i32) -> Option<Self> { match v { 0=>Some(Self::Test),1=>Some(Self::Left),2=>Some(Self::Right),_=>None } }
    pub fn identifier(self) -> &'static str { match self { Self::Test=>"TEST",Self::Left=>"LEFT",Self::Right=>"RIGHT" } }
}
/// Column-select mode (verified values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ActKeysColumnSelectMode { Keys = 0, CurrentFrame = 1, MarkersColumn = 2, MarkersBetween = 3 }
impl ActKeysColumnSelectMode {
    pub fn from_i32(v: i32) -> Option<Self> { match v { 0=>Some(Self::Keys),1=>Some(Self::CurrentFrame),2=>Some(Self::MarkersColumn),3=>Some(Self::MarkersBetween),_=>None } }
    pub fn uses_markers(self) -> bool { matches!(self, Self::MarkersColumn|Self::MarkersBetween) }
}
/// Snap mode; keep in sync with eEditKeyframes_Snap (verified: starts at 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ActKeysSnapMode { CurrentFrame = 1, NearestFrame = 2, NearestSecond = 3, NearestMarker = 4 }
impl ActKeysSnapMode {
    pub fn from_i32(v: i32) -> Option<Self> { match v { 1=>Some(Self::CurrentFrame),2=>Some(Self::NearestFrame),3=>Some(Self::NearestSecond),4=>Some(Self::NearestMarker),_=>None } }
}
/// Mirror mode; keep in sync with eEditKeyframes_Mirror (verified: starts at 1,
/// note YAXIS precedes XAXIS).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ActKeysMirrorMode { CurrentFrame = 1, YAxis = 2, XAxis = 3, Marker = 4 }
impl ActKeysMirrorMode {
    pub fn from_i32(v: i32) -> Option<Self> { match v { 1=>Some(Self::CurrentFrame),2=>Some(Self::YAxis),3=>Some(Self::XAxis),4=>Some(Self::Marker),_=>None } }
    /// Reflection centre for a frame value, given current frame / marker frame.
    pub fn centre(self, cfra: f32, marker: Option<f32>) -> Option<f32> {
        match self { Self::CurrentFrame=>Some(cfra), Self::YAxis=>Some(0.0),
                     Self::XAxis=>None, Self::Marker=>marker }
    }
    pub fn mirror_frame(self, frame: f32, cfra: f32, marker: Option<f32>) -> Option<f32> {
        self.centre(cfra, marker).map(|c| 2.0 * c - frame)
    }
}

/// Which translation unit declares an operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclaringUnit { Select, Edit, Buttons, Data, Ops }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDecl { pub idname: &'static str, pub unit: DeclaringUnit }

/// Every operator declared in the header, in header order.
pub const OPERATOR_DECLS: &[OperatorDecl] = &[
    // action_select.cc
    OperatorDecl{idname:"ACTION_OT_select_all",unit:DeclaringUnit::Select},
    OperatorDecl{idname:"ACTION_OT_select_box",unit:DeclaringUnit::Select},
    OperatorDecl{idname:"ACTION_OT_select_lasso",unit:DeclaringUnit::Select},
    OperatorDecl{idname:"ACTION_OT_select_circle",unit:DeclaringUnit::Select},
    OperatorDecl{idname:"ACTION_OT_select_column",unit:DeclaringUnit::Select},
    OperatorDecl{idname:"ACTION_OT_select_linked",unit:DeclaringUnit::Select},
    OperatorDecl{idname:"ACTION_OT_select_more",unit:DeclaringUnit::Select},
    OperatorDecl{idname:"ACTION_OT_select_less",unit:DeclaringUnit::Select},
    OperatorDecl{idname:"ACTION_OT_select_leftright",unit:DeclaringUnit::Select},
    OperatorDecl{idname:"ACTION_OT_clickselect",unit:DeclaringUnit::Select},
    OperatorDecl{idname:"ACTION_OT_select_by_type",unit:DeclaringUnit::Select},
    // action_edit.cc
    OperatorDecl{idname:"ACTION_OT_previewrange_set",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_view_all",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_view_selected",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_view_frame",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_copy",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_paste",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_keyframe_insert",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_duplicate",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_delete",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_clean",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_bake_keys",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_keyframe_type",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_handle_type",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_interpolation_type",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_extrapolation_type",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_easing_type",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_frame_jump",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_snap",unit:DeclaringUnit::Edit},
    OperatorDecl{idname:"ACTION_OT_mirror",unit:DeclaringUnit::Edit},
    // action_data.cc (declared here, defined there)
    OperatorDecl{idname:"ACTION_OT_new",unit:DeclaringUnit::Data},
    OperatorDecl{idname:"ACTION_OT_unlink",unit:DeclaringUnit::Data},
    OperatorDecl{idname:"ACTION_OT_push_down",unit:DeclaringUnit::Data},
    OperatorDecl{idname:"ACTION_OT_stash",unit:DeclaringUnit::Data},
    OperatorDecl{idname:"ACTION_OT_stash_and_create",unit:DeclaringUnit::Data},
    OperatorDecl{idname:"ACTION_OT_layer_next",unit:DeclaringUnit::Data},
    OperatorDecl{idname:"ACTION_OT_layer_prev",unit:DeclaringUnit::Data},
    OperatorDecl{idname:"ACTION_OT_markers_make_local",unit:DeclaringUnit::Edit},
];

/// Non-operator internal entry points declared in the header.
pub const INTERNAL_FUNCTIONS: &[(&str, DeclaringUnit)] = &[
    ("action_buttons_register", DeclaringUnit::Buttons),
    ("draw_channel_names", DeclaringUnit::Buttons),
    ("draw_channel_strips", DeclaringUnit::Buttons),
    ("timeline_draw_cache", DeclaringUnit::Buttons),
    ("action_operatortypes", DeclaringUnit::Ops),
    ("action_keymap", DeclaringUnit::Ops),
];

pub fn decl_for(idname: &str) -> Option<&'static OperatorDecl> {
    OPERATOR_DECLS.iter().find(|d| d.idname == idname)
}
pub fn decls_in(unit: DeclaringUnit) -> Vec<&'static OperatorDecl> {
    OPERATOR_DECLS.iter().filter(|d| d.unit == unit).collect()
}
pub fn is_declared(idname: &str) -> bool { decl_for(idname).is_some() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_values() {
        assert_eq!(ActKeysSnapMode::CurrentFrame as i32, 1);
        assert_eq!(ActKeysMirrorMode::YAxis as i32, 2);
        assert_eq!(ActKeysMirrorMode::XAxis as i32, 3);
        assert_eq!(ActKeysColumnSelectMode::from_i32(3), Some(ActKeysColumnSelectMode::MarkersBetween));
        assert_eq!(ActKeysLeftRightSelectMode::from_i32(9), None);
    }
    #[test] fn mirror_math() {
        assert_eq!(ActKeysMirrorMode::CurrentFrame.mirror_frame(10.0, 20.0, None), Some(30.0));
        assert_eq!(ActKeysMirrorMode::Marker.mirror_frame(10.0, 20.0, None), None);
    }
    #[test] fn decl_table_unique() {
        let mut ids: Vec<_> = OPERATOR_DECLS.iter().map(|d| d.idname).collect();
        ids.sort_unstable(); ids.dedup();
        assert_eq!(ids.len(), OPERATOR_DECLS.len());
        assert_eq!(decls_in(DeclaringUnit::Select).len(), 11);
        assert!(is_declared("ACTION_OT_snap"));
    }
}
