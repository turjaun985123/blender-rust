//! Default VR action maps (blender_default + gamepad): enum tables and
//! every builder call of `vr_defaults_create_default` /
//! `vr_defaults_create_default_gamepad` extracted in full as data, with
//! a replay that rebuilds the action-map structure over stand-ins.
//! Creating real XR action maps through bpy session state and
//! saving/loading via the sibling action_map module are the named
//! omissions.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/viewport_vr_preview/defaults.py";
pub const ORIGINAL_LINES: u32 = 2084;
pub const STATUS: &str = "written-partial: bpy XR session-state actionmap creation and action_map save/load (builder calls are data, replay over stand-ins)";

pub const IMPORTS: &[(&str, &[&str])] = &[
    (".", &["action_map"]),
    ("bpy", &[]),
    ("bpy.app.handlers", &["persistent"]),
    ("enum", &["Enum"]),
    ("math", &[]),
    ("os.path", &[]),
];

/// The four VRDefault* enums: (class, [(member, value)...]), complete.
pub const ENUMS: &[(&str, &[(&str, &str)])] = &[
    ("VRDefaultActionmaps", &[("DEFAULT", "blender_default"), ("GAMEPAD", "blender_default_gamepad")]),
    ("VRDefaultActions", &[("CONTROLLER_GRIP", "controller_grip"), ("CONTROLLER_AIM", "controller_aim"), ("TELEPORT", "teleport"), ("NAV_GRAB", "nav_grab"), ("FLY", "fly"), ("FLY_FORWARD", "fly_forward"), ("FLY_BACK", "fly_back"), ("FLY_LEFT", "fly_left"), ("FLY_RIGHT", "fly_right"), ("FLY_UP", "fly_up"), ("FLY_DOWN", "fly_down"), ("FLY_TURNLEFT", "fly_turnleft"), ("FLY_TURNRIGHT", "fly_turnright"), ("NAV_RESET", "nav_reset"), ("VIEWFINDER_CAPTURE", "viewfinder_capture"), ("VIEWFINDER_CYCLE_MODE", "viewfinder_cycle_mode"), ("VIEWFINDER_CYCLE_ACTION", "viewfinder_cycle_action"), ("VIEWFINDER_APPLY_ACTION_UP", "viewfinder_apply_action_up"), ("VIEWFINDER_APPLY_ACTION_DOWN", "viewfinder_apply_action_down"), ("VIEWFINDER_SWAP_HANDS", "viewfinder_swap_hands"), ("SWAP_HANDS", "swap_hands"), ("HAPTIC", "haptic"), ("HAPTIC_LEFT", "haptic_left"), ("HAPTIC_RIGHT", "haptic_right"), ("HAPTIC_LEFTTRIGGER", "haptic_lefttrigger"), ("HAPTIC_RIGHTTRIGGER", "haptic_righttrigger")]),
    ("VRDefaultActionbindings", &[("GAMEPAD", "gamepad"), ("HUAWEI", "huawei"), ("INDEX", "index"), ("OCULUS", "oculus"), ("REVERB_G2", "reverb_g2"), ("SIMPLE", "simple"), ("VIVE", "vive"), ("VIVE_COSMOS", "vive_cosmos"), ("VIVE_FOCUS", "vive_focus"), ("WMR", "wmr")]),
    ("VRDefaultActionprofiles", &[("GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), ("HUAWEI", "/interaction_profiles/huawei/controller"), ("INDEX", "/interaction_profiles/valve/index_controller"), ("OCULUS", "/interaction_profiles/oculus/touch_controller"), ("REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), ("SIMPLE", "/interaction_profiles/khr/simple_controller"), ("VIVE", "/interaction_profiles/htc/vive_controller"), ("VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), ("VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), ("WMR", "/interaction_profiles/microsoft/motion_controller")]),
];

/// All module functions with parameter names, in source order.
pub const FUNCTIONS: &[(&str, &[&str])] = &[
    ("vr_defaults_actionmap_add", &["session_state", "name"]),
    ("vr_defaults_action_add", &["am", "name", "user_paths", "op", "op_mode", "bimanual", "haptic_name", "haptic_match_user_paths", "haptic_duration", "haptic_frequency", "haptic_amplitude", "haptic_mode"]),
    ("vr_defaults_pose_action_add", &["am", "name", "user_paths", "is_controller_grip", "is_controller_aim"]),
    ("vr_defaults_haptic_action_add", &["am", "name", "user_paths"]),
    ("vr_defaults_actionbinding_add", &["ami", "name", "profile", "component_paths", "threshold", "axis0_region", "axis1_region"]),
    ("vr_defaults_pose_actionbinding_add", &["ami", "name", "profile", "component_paths", "location", "rotation"]),
    ("vr_defaults_haptic_actionbinding_add", &["ami", "name", "profile", "component_paths"]),
    ("vr_defaults_create_default", &["session_state"]),
    ("vr_defaults_create_default_gamepad", &["session_state"]),
    ("vr_get_default_config_path", &[]),
    ("vr_ensure_default_actionmaps", &["session_state"]),
];

/// Helper semantics: actionmap_add creates the map; action_add creates
/// a FLOAT item (op/op_mode/bimanual + haptic fields), pose_action_add
/// a POSE item (grip/aim flags), haptic_action_add a VIBRATION item;
/// the three *_actionbinding_add helpers attach bindings (threshold +
/// axis regions / pose location+rotation / plain) to an item. Each
/// returns the created object or None, and callers guard on it.

/// Calls of `vr_defaults_create_default`, in source order, complete.
pub const CREATE_DEFAULT_CALLS: &[Call] = &[
    Call { helper: "vr_defaults_actionmap_add", args: &[Arg::Name("session_state"), Arg::Enum("VRDefaultActionmaps.DEFAULT", "blender_default")] },
    Call { helper: "vr_defaults_pose_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.CONTROLLER_GRIP", "controller_grip"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")]), Arg::Bool(true), Arg::Bool(false)] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/grip/pose"), Arg::Str("/input/grip/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/grip/pose"), Arg::Str("/input/grip/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/grip/pose"), Arg::Str("/input/grip/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/grip/pose"), Arg::Str("/input/grip/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.SIMPLE", "simple"), Arg::Enum("VRDefaultActionprofiles.SIMPLE", "/interaction_profiles/khr/simple_controller"), Arg::List(&[Arg::Str("/input/grip/pose"), Arg::Str("/input/grip/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/grip/pose"), Arg::Str("/input/grip/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/grip/pose"), Arg::Str("/input/grip/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/grip/pose"), Arg::Str("/input/grip/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/grip/pose"), Arg::Str("/input/grip/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.CONTROLLER_AIM", "controller_aim"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")]), Arg::Bool(false), Arg::Bool(true)] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/aim/pose"), Arg::Str("/input/aim/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/aim/pose"), Arg::Str("/input/aim/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/aim/pose"), Arg::Str("/input/aim/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/aim/pose"), Arg::Str("/input/aim/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.SIMPLE", "simple"), Arg::Enum("VRDefaultActionprofiles.SIMPLE", "/interaction_profiles/khr/simple_controller"), Arg::List(&[Arg::Str("/input/aim/pose"), Arg::Str("/input/aim/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/aim/pose"), Arg::Str("/input/aim/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/aim/pose"), Arg::Str("/input/aim/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/aim/pose"), Arg::Str("/input/aim/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_pose_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/aim/pose"), Arg::Str("/input/aim/pose")]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)]), Arg::List(&[Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0)])] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.TELEPORT", "teleport"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")]), Arg::Str("wm.xr_navigation_teleport"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.SIMPLE", "simple"), Arg::Enum("VRDefaultActionprofiles.SIMPLE", "/interaction_profiles/khr/simple_controller"), Arg::List(&[Arg::Str("/input/select/click"), Arg::Str("/input/select/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.NAV_GRAB", "nav_grab"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")]), Arg::Str("wm.xr_navigation_grab"), Arg::Str("MODAL"), Arg::Bool(true), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trackpad/click"), Arg::Str("/input/trackpad/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/squeeze/force"), Arg::Str("/input/squeeze/force")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/squeeze/value"), Arg::Str("/input/squeeze/value")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/squeeze/value"), Arg::Str("/input/squeeze/value")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.SIMPLE", "simple"), Arg::Enum("VRDefaultActionprofiles.SIMPLE", "/interaction_profiles/khr/simple_controller"), Arg::List(&[Arg::Str("/input/menu/click"), Arg::Str("/input/menu/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/squeeze/click"), Arg::Str("/input/squeeze/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/squeeze/click"), Arg::Str("/input/squeeze/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/squeeze/click"), Arg::Str("/input/squeeze/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/squeeze/click"), Arg::Str("/input/squeeze/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_FORWARD", "fly_forward"), Arg::List(&[Arg::Str("/user/hand/left")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trackpad/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/trackpad/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_BACK", "fly_back"), Arg::List(&[Arg::Str("/user/hand/left")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trackpad/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/trackpad/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_LEFT", "fly_left"), Arg::List(&[Arg::Str("/user/hand/left")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trackpad/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/trackpad/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_RIGHT", "fly_right"), Arg::List(&[Arg::Str("/user/hand/left")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trackpad/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/trackpad/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_UP", "fly_up"), Arg::List(&[Arg::Str("/user/hand/right")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trackpad/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/trackpad/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_DOWN", "fly_down"), Arg::List(&[Arg::Str("/user/hand/right")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trackpad/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/trackpad/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/thumbstick/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_TURNLEFT", "fly_turnleft"), Arg::List(&[Arg::Str("/user/hand/right")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trackpad/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/trackpad/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_TURNRIGHT", "fly_turnright"), Arg::List(&[Arg::Str("/user/hand/right")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trackpad/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/trackpad/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.NAV_RESET", "nav_reset"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")]), Arg::Str("wm.xr_navigation_reset"), Arg::Str("PRESS"), Arg::Bool(false), Arg::Str("haptic"), Arg::Bool(true), Arg::Num(0.3), Arg::Num(3000.0), Arg::Num(0.5), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/back/click"), Arg::Str("/input/back/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/a/click"), Arg::Str("/input/a/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/x/click"), Arg::Str("/input/a/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/x/click"), Arg::Str("/input/a/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/menu/click"), Arg::Str("/input/menu/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/x/click"), Arg::Str("/input/a/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/x/click"), Arg::Str("/input/a/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/menu/click"), Arg::Str("/input/menu/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.VIEWFINDER_CAPTURE", "viewfinder_capture"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")]), Arg::Str("view3d.vr_location_scouting_viewfinder_capture"), Arg::Str("PRESS"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.SIMPLE", "simple"), Arg::Enum("VRDefaultActionprofiles.SIMPLE", "/interaction_profiles/khr/simple_controller"), Arg::List(&[Arg::Str("/input/select/click"), Arg::Str("/input/select/click")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/trigger/value"), Arg::Str("/input/trigger/value")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.VIEWFINDER_CYCLE_MODE", "viewfinder_cycle_mode"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")]), Arg::Str("view3d.vr_location_scouting_viewfinder_cycle_mode"), Arg::Str("PRESS"), Arg::Bool(false), Arg::Str("haptic"), Arg::Bool(true), Arg::Num(0.3), Arg::Num(3000.0), Arg::Num(0.5), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trackpad/click"), Arg::Str("/input/trackpad/click")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/squeeze/force"), Arg::Str("/input/squeeze/force")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/squeeze/value"), Arg::Str("/input/squeeze/value")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/squeeze/value"), Arg::Str("/input/squeeze/value")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.SIMPLE", "simple"), Arg::Enum("VRDefaultActionprofiles.SIMPLE", "/interaction_profiles/khr/simple_controller"), Arg::List(&[Arg::Str("/input/menu/click"), Arg::Str("/input/menu/click")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/squeeze/click"), Arg::Str("/input/squeeze/click")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/squeeze/click"), Arg::Str("/input/squeeze/click")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/squeeze/click"), Arg::Str("/input/squeeze/click")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/squeeze/click"), Arg::Str("/input/squeeze/click")]), Arg::Num(0.5), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.VIEWFINDER_CYCLE_ACTION", "viewfinder_cycle_action"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")]), Arg::Str("view3d.vr_location_scouting_viewfinder_cycle_action"), Arg::Str("PRESS"), Arg::Bool(false), Arg::Str("haptic"), Arg::Bool(true), Arg::Num(0.3), Arg::Num(3000.0), Arg::Num(0.5), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trackpad/x"), Arg::Str("/input/trackpad/x")]), Arg::Num(0.65), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x"), Arg::Str("/input/thumbstick/x")]), Arg::Num(0.65), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x"), Arg::Str("/input/thumbstick/x")]), Arg::Num(0.65), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x"), Arg::Str("/input/thumbstick/x")]), Arg::Num(0.65), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/trackpad/x"), Arg::Str("/input/trackpad/x")]), Arg::Num(0.65), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x"), Arg::Str("/input/thumbstick/x")]), Arg::Num(0.65), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x"), Arg::Str("/input/thumbstick/x")]), Arg::Num(0.65), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/thumbstick/x"), Arg::Str("/input/thumbstick/x")]), Arg::Num(0.65), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.VIEWFINDER_APPLY_ACTION_UP", "viewfinder_apply_action_up"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")]), Arg::Str("view3d.vr_location_scouting_viewfinder_apply_action"), Arg::Str("PRESS"), Arg::Bool(false), Arg::Str("haptic"), Arg::Bool(true), Arg::Num(0.3), Arg::Num(3000.0), Arg::Num(0.5), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/home/click"), Arg::Str("/input/home/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/b/click"), Arg::Str("/input/b/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/y/click"), Arg::Str("/input/b/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/y/click"), Arg::Str("/input/b/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/menu/click"), Arg::Str("/input/menu/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/y/click"), Arg::Str("/input/b/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/y/click"), Arg::Str("/input/b/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/menu/click"), Arg::Str("/input/menu/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.VIEWFINDER_APPLY_ACTION_DOWN", "viewfinder_apply_action_down"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")]), Arg::Str("view3d.vr_location_scouting_viewfinder_apply_action"), Arg::Str("PRESS"), Arg::Bool(false), Arg::Str("haptic"), Arg::Bool(true), Arg::Num(0.3), Arg::Num(3000.0), Arg::Num(0.5), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/back/click"), Arg::Str("/input/back/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/a/click"), Arg::Str("/input/a/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/x/click"), Arg::Str("/input/a/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/x/click"), Arg::Str("/input/a/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/menu/click"), Arg::Str("/input/menu/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/x/click"), Arg::Str("/input/a/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/x/click"), Arg::Str("/input/a/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/menu/click"), Arg::Str("/input/menu/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.VIEWFINDER_SWAP_HANDS", "viewfinder_swap_hands"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")]), Arg::Str("view3d.vr_location_scouting_viewfinder_swap_hands"), Arg::Str("PRESS"), Arg::Bool(false), Arg::Str("haptic"), Arg::Bool(true), Arg::Num(0.3), Arg::Num(3000.0), Arg::Num(0.5), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/input/trackpad/click"), Arg::Str("/input/trackpad/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/thumbstick/click"), Arg::Str("/input/thumbstick/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/thumbstick/click"), Arg::Str("/input/thumbstick/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/thumbstick/click"), Arg::Str("/input/thumbstick/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/input/trackpad/click"), Arg::Str("/input/trackpad/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/thumbstick/click"), Arg::Str("/input/thumbstick/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/thumbstick/click"), Arg::Str("/input/thumbstick/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/input/thumbstick/click"), Arg::Str("/input/thumbstick/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.SWAP_HANDS", "swap_hands"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")]), Arg::Str("wm.xr_navigation_swap_hands"), Arg::Str("PRESS"), Arg::Bool(false), Arg::Str("haptic"), Arg::Bool(true), Arg::Num(0.3), Arg::Num(3000.0), Arg::Num(0.5), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/input/b/click"), Arg::Str("/input/b/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/input/y/click"), Arg::Str("/input/b/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/input/y/click"), Arg::Str("/input/b/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/input/y/click"), Arg::Str("/input/b/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/input/y/click"), Arg::Str("/input/b/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_haptic_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.HAPTIC", "haptic"), Arg::List(&[Arg::Str("/user/hand/left"), Arg::Str("/user/hand/right")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.HUAWEI", "huawei"), Arg::Enum("VRDefaultActionprofiles.HUAWEI", "/interaction_profiles/huawei/controller"), Arg::List(&[Arg::Str("/output/haptic"), Arg::Str("/output/haptic")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.INDEX", "index"), Arg::Enum("VRDefaultActionprofiles.INDEX", "/interaction_profiles/valve/index_controller"), Arg::List(&[Arg::Str("/output/haptic"), Arg::Str("/output/haptic")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.OCULUS", "oculus"), Arg::Enum("VRDefaultActionprofiles.OCULUS", "/interaction_profiles/oculus/touch_controller"), Arg::List(&[Arg::Str("/output/haptic"), Arg::Str("/output/haptic")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.REVERB_G2", "reverb_g2"), Arg::Enum("VRDefaultActionprofiles.REVERB_G2", "/interaction_profiles/hp/mixed_reality_controller"), Arg::List(&[Arg::Str("/output/haptic"), Arg::Str("/output/haptic")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.SIMPLE", "simple"), Arg::Enum("VRDefaultActionprofiles.SIMPLE", "/interaction_profiles/khr/simple_controller"), Arg::List(&[Arg::Str("/output/haptic"), Arg::Str("/output/haptic")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE", "vive"), Arg::Enum("VRDefaultActionprofiles.VIVE", "/interaction_profiles/htc/vive_controller"), Arg::List(&[Arg::Str("/output/haptic"), Arg::Str("/output/haptic")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_COSMOS", "vive_cosmos"), Arg::Enum("VRDefaultActionprofiles.VIVE_COSMOS", "/interaction_profiles/htc/vive_cosmos_controller"), Arg::List(&[Arg::Str("/output/haptic"), Arg::Str("/output/haptic")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.VIVE_FOCUS", "vive_focus"), Arg::Enum("VRDefaultActionprofiles.VIVE_FOCUS", "/interaction_profiles/htc/vive_focus3_controller"), Arg::List(&[Arg::Str("/output/haptic"), Arg::Str("/output/haptic")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.WMR", "wmr"), Arg::Enum("VRDefaultActionprofiles.WMR", "/interaction_profiles/microsoft/motion_controller"), Arg::List(&[Arg::Str("/output/haptic"), Arg::Str("/output/haptic")])] },
];

/// Calls of `vr_defaults_create_default_gamepad`, in source order, complete.
pub const CREATE_GAMEPAD_CALLS: &[Call] = &[
    Call { helper: "vr_defaults_actionmap_add", args: &[Arg::Name("session_state"), Arg::Enum("VRDefaultActionmaps.GAMEPAD", "blender_default_gamepad")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.TELEPORT", "teleport"), Arg::List(&[Arg::Str("/user/gamepad")]), Arg::Str("wm.xr_navigation_teleport"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/input/trigger_right/value")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY", "fly"), Arg::List(&[Arg::Str("/user/gamepad")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/input/trigger_left/value")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_FORWARD", "fly_forward"), Arg::List(&[Arg::Str("/user/gamepad")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/input/thumbstick_left/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_BACK", "fly_back"), Arg::List(&[Arg::Str("/user/gamepad")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/input/thumbstick_left/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_LEFT", "fly_left"), Arg::List(&[Arg::Str("/user/gamepad")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/input/thumbstick_left/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_RIGHT", "fly_right"), Arg::List(&[Arg::Str("/user/gamepad")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/input/thumbstick_left/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_UP", "fly_up"), Arg::List(&[Arg::Str("/user/gamepad")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/input/thumbstick_right/y")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_DOWN", "fly_down"), Arg::List(&[Arg::Str("/user/gamepad")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/input/thumbstick_right/y")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_TURNLEFT", "fly_turnleft"), Arg::List(&[Arg::Str("/user/gamepad")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/input/thumbstick_right/x")]), Arg::Num(0.3), Arg::Str("NEGATIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.FLY_TURNRIGHT", "fly_turnright"), Arg::List(&[Arg::Str("/user/gamepad")]), Arg::Str("wm.xr_navigation_fly"), Arg::Str("MODAL"), Arg::Bool(false), Arg::Str(""), Arg::Bool(false), Arg::Num(0.0), Arg::Num(0.0), Arg::Num(0.0), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/input/thumbstick_right/x")]), Arg::Num(0.3), Arg::Str("POSITIVE"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.NAV_RESET", "nav_reset"), Arg::List(&[Arg::Str("/user/gamepad")]), Arg::Str("wm.xr_navigation_reset"), Arg::Str("PRESS"), Arg::Bool(false), Arg::Str("haptic_right"), Arg::Bool(true), Arg::Num(0.3), Arg::Num(3000.0), Arg::Num(0.5), Arg::Str("PRESS")] },
    Call { helper: "vr_defaults_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/input/a/click")]), Arg::Num(0.3), Arg::Str("ANY"), Arg::Str("ANY")] },
    Call { helper: "vr_defaults_haptic_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.HAPTIC_LEFT", "haptic_left"), Arg::List(&[Arg::Str("/user/gamepad")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/output/haptic_left")])] },
    Call { helper: "vr_defaults_haptic_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.HAPTIC_RIGHT", "haptic_right"), Arg::List(&[Arg::Str("/user/gamepad")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/output/haptic_right")])] },
    Call { helper: "vr_defaults_haptic_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.HAPTIC_LEFTTRIGGER", "haptic_lefttrigger"), Arg::List(&[Arg::Str("/user/gamepad")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/output/haptic_left_trigger")])] },
    Call { helper: "vr_defaults_haptic_action_add", args: &[Arg::Name("am"), Arg::Enum("VRDefaultActions.HAPTIC_RIGHTTRIGGER", "haptic_righttrigger"), Arg::List(&[Arg::Str("/user/gamepad")])] },
    Call { helper: "vr_defaults_haptic_actionbinding_add", args: &[Arg::Name("ami"), Arg::Enum("VRDefaultActionbindings.GAMEPAD", "gamepad"), Arg::Enum("VRDefaultActionprofiles.GAMEPAD", "/interaction_profiles/microsoft/xbox_controller"), Arg::List(&[Arg::Str("/output/haptic_right_trigger")])] },
];

/// One argument of a defaults-builder call. `Enum` keeps both the
/// source reference (`VRDefaultActions.TELEPORT`) and its value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arg {
    Str(&'static str),
    Num(f64),
    Bool(bool),
    None,
    Name(&'static str),
    Enum(&'static str, &'static str),
    List(&'static [Arg]),
    Neg(&'static Arg),
}

impl Arg {
    pub fn as_str(&self) -> Option<&'static str> {
        match self { Arg::Str(s) => Some(s), Arg::Enum(_, v) => Some(v), _ => None }
    }
    pub fn as_list(&self) -> &[Arg] {
        match self { Arg::List(l) => l, _ => &[] }
    }
}

/// One `vr_defaults_*_add` call, in source order. The first argument
/// is the parent handle name (`session_state`, `am` or `ami`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Call {
    pub helper: &'static str,
    pub args: &'static [Arg],
}

pub fn enum_value(class: &str, member: &str) -> Option<&'static str> {
    ENUMS.iter().find(|(c, _)| *c == class)
        .and_then(|(_, members)| members.iter().find(|(m, _)| *m == member).map(|(_, v)| *v))
}

/// Default action-map names that must all exist for the defaults to
/// count as loaded (`vr_ensure_default_actionmaps`).
pub fn default_actionmap_names() -> Vec<&'static str> {
    ENUMS.iter().find(|(c, _)| *c == "VRDefaultActionmaps")
        .map(|(_, m)| m.iter().map(|(_, v)| *v).collect()).unwrap_or_default()
}

/// `vr_ensure_default_actionmaps` decision logic over stand-ins:
/// already loaded -> true; config file missing -> create both maps,
/// save, then load; otherwise just load. Returns the steps taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnsureStep { AlreadyLoaded, CreateDefault, CreateGamepad, Save, Load }

pub fn ensure_steps(existing_actionmaps: &[&str], config_file_exists: bool) -> Vec<EnsureStep> {
    let loaded = default_actionmap_names().iter().all(|n| existing_actionmaps.contains(n));
    if loaded { return vec![EnsureStep::AlreadyLoaded]; }
    if !config_file_exists {
        vec![EnsureStep::CreateDefault, EnsureStep::CreateGamepad,
             EnsureStep::Save, EnsureStep::Load]
    } else {
        vec![EnsureStep::Load]
    }
}

/// `vr_get_default_config_path`: <addon dir>/configs/default.py
pub fn default_config_path(addon_dir: &str) -> String {
    format!("{}/configs/default.py", addon_dir.trim_end_matches('/'))
}

// ---- Rebuilding the action maps from the call tables ----

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Binding {
    pub name: String,
    pub profile: String,
    pub component_paths: Vec<String>,
    pub threshold: Option<f64>,
    pub axis0_region: Option<String>,
    pub axis1_region: Option<String>,
    pub pose_location: Option<String>,
    pub pose_rotation: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActionItem {
    pub name: String,
    /// FLOAT (action), POSE, or VIBRATION (haptic).
    pub item_type: &'static str,
    pub user_paths: Vec<String>,
    pub op: Option<String>,
    pub op_mode: Option<String>,
    pub bimanual: Option<bool>,
    pub haptic_name: Option<String>,
    pub pose_is_controller_grip: Option<bool>,
    pub pose_is_controller_aim: Option<bool>,
    pub bindings: Vec<Binding>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActionMap {
    pub name: String,
    pub items: Vec<ActionItem>,
}

fn s(arg: &Arg) -> String { arg.as_str().unwrap_or_default().to_string() }
fn paths(arg: &Arg) -> Vec<String> { arg.as_list().iter().map(s).collect() }
fn boolean(arg: &Arg) -> Option<bool> {
    match arg { Arg::Bool(b) => Some(*b), _ => None }
}

/// Replay a create-function call table into an action map, mirroring
/// the helper semantics: actionmap_add starts the map, *_action_add
/// appends an item (FLOAT/POSE/VIBRATION), *_actionbinding_add appends
/// a binding to the most recent item. Haptic fields beyond the name
/// (match paths, duration, frequency, amplitude, mode) ride in the
/// call args; the name is lifted onto the item.
pub fn build_actionmap(calls: &[Call]) -> ActionMap {
    let mut map = ActionMap::default();
    for call in calls {
        let a = call.args;
        match call.helper {
            "vr_defaults_actionmap_add" => { map.name = s(&a[1]); }
            "vr_defaults_action_add" => {
                map.items.push(ActionItem {
                    name: s(&a[1]), item_type: "FLOAT", user_paths: paths(&a[2]),
                    op: Some(s(&a[3])), op_mode: Some(s(&a[4])),
                    bimanual: boolean(&a[5]), haptic_name: Some(s(&a[6])),
                    ..Default::default()
                });
            }
            "vr_defaults_pose_action_add" => {
                map.items.push(ActionItem {
                    name: s(&a[1]), item_type: "POSE", user_paths: paths(&a[2]),
                    pose_is_controller_grip: boolean(&a[3]),
                    pose_is_controller_aim: boolean(&a[4]),
                    ..Default::default()
                });
            }
            "vr_defaults_haptic_action_add" => {
                map.items.push(ActionItem {
                    name: s(&a[1]), item_type: "VIBRATION", user_paths: paths(&a[2]),
                    ..Default::default()
                });
            }
            "vr_defaults_actionbinding_add" | "vr_defaults_pose_actionbinding_add"
            | "vr_defaults_haptic_actionbinding_add" => {
                let mut binding = Binding {
                    name: s(&a[1]), profile: s(&a[2]), component_paths: paths(&a[3]),
                    ..Default::default()
                };
                if call.helper == "vr_defaults_actionbinding_add" {
                    if let Arg::Num(t) = a[4] { binding.threshold = Some(t); }
                    binding.axis0_region = Some(s(&a[5]));
                    binding.axis1_region = Some(s(&a[6]));
                } else if call.helper == "vr_defaults_pose_actionbinding_add" {
                    binding.pose_location = Some(format!("{:?}", a[4]));
                    binding.pose_rotation = Some(format!("{:?}", a[5]));
                }
                if let Some(item) = map.items.last_mut() { item.bindings.push(binding); }
            }
            _ => {}
        }
    }
    map
}

pub fn default_actionmap() -> ActionMap { build_actionmap(CREATE_DEFAULT_CALLS) }
pub fn gamepad_actionmap() -> ActionMap { build_actionmap(CREATE_GAMEPAD_CALLS) }

impl ActionMap {
    pub fn item(&self, name: &str) -> Option<&ActionItem> {
        self.items.iter().find(|i| i.name == name)
    }
    pub fn binding_count(&self) -> usize {
        self.items.iter().map(|i| i.bindings.len()).sum()
    }
    /// Profiles bound anywhere in the map, deduplicated, first-use order.
    pub fn profiles(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for item in &self.items {
            for b in &item.bindings {
                if !out.contains(&b.profile.as_str()) { out.push(&b.profile); }
            }
        }
        out
    }
}

/// Consistency: both maps build, names match the enum, every item has
/// user paths, every binding has a profile and component paths.
pub fn validate() -> Result<(), &'static str> {
    for (map, expect) in [(default_actionmap(), "blender_default"),
                          (gamepad_actionmap(), "blender_default_gamepad")] {
        if map.name != expect { return Err("actionmap name mismatch"); }
        if map.items.is_empty() { return Err("empty actionmap"); }
        for item in &map.items {
            if item.user_paths.is_empty() { return Err("item without user paths"); }
            for b in &item.bindings {
                if b.profile.is_empty() || b.component_paths.is_empty() {
                    return Err("binding without profile/paths");
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_build_and_validate() {
        assert_eq!(validate(), Ok(()));
        let map = default_actionmap();
        assert!(map.item("controller_grip").is_some());
        assert_eq!(map.item("controller_grip").unwrap().item_type, "POSE");
        assert!(map.binding_count() > 0);
        assert!(map.profiles().iter().any(|p| p.contains("oculus")));
    }
    #[test]
    fn ensure_logic() {
        assert_eq!(ensure_steps(&["blender_default", "blender_default_gamepad"], false),
            [EnsureStep::AlreadyLoaded]);
        assert_eq!(ensure_steps(&[], false).len(), 4);
        assert_eq!(ensure_steps(&["blender_default"], true), [EnsureStep::Load]);
        assert_eq!(default_config_path("/addons/vr/"), "/addons/vr/configs/default.py");
    }
    #[test]
    fn enum_tables() {
        assert_eq!(enum_value("VRDefaultActions", "TELEPORT"), Some("teleport"));
        assert_eq!(enum_value("VRDefaultActionprofiles", "INDEX"),
            Some("/interaction_profiles/valve/index_controller"));
    }
}
