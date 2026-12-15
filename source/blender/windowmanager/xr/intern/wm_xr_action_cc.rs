//! Rust equivalent of the XR action API: action sets, actions,
//! bindings, controller pose actions, state queries and haptics.
//! The GHOST/OpenXR registry is modelled as owned collections.

pub const ORIGINAL_PATH: &str =
    "source/blender/windowmanager/xr/intern/wm_xr_action.cc";
pub const ORIGINAL_LINES: u32 = 562;
pub const STATUS: &str =
    "written-partial: GHOST/OpenXR action creation modelled as registry state";

pub const XR_BOOLEAN_INPUT: i8 = 1;
pub const XR_FLOAT_INPUT: i8 = 2;
pub const XR_VECTOR2F_INPUT: i8 = 3;
pub const XR_POSE_INPUT: i8 = 4;
pub const XR_VIBRATION_OUTPUT: i8 = 100;
pub const XR_OP_PRESS: i16 = 0;
pub const XR_OP_RELEASE: i16 = 1;
pub const XR_OP_MODAL: i16 = 2;
pub const XR_ACTION_BIMANUAL: i16 = 1 << 0;
pub const XR_HAPTIC_MATCHUSERPATHS: i16 = 1 << 0;
pub const XR_HAPTIC_PRESS: i16 = 1 << 1;
pub const XR_HAPTIC_RELEASE: i16 = 1 << 2;
pub const XR_HAPTIC_REPEAT: i16 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrPose { pub position: [f32; 3], pub orientation_quat: [f32; 4] }
impl Default for XrPose {
    fn default() -> Self {
        Self { position: [0.0; 3], orientation_quat: [1.0, 0.0, 0.0, 0.0] }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum XrActionStates {
    Boolean(Vec<bool>), Float(Vec<f32>),
    Vector2f(Vec<[f32; 2]>), Pose(Vec<XrPose>), Vibration,
}
impl XrActionStates {
    pub fn zeroed(action_type: i8, count: usize) -> Self {
        match action_type {
            XR_BOOLEAN_INPUT => Self::Boolean(vec![false; count]),
            XR_FLOAT_INPUT => Self::Float(vec![0.0; count]),
            XR_VECTOR2F_INPUT => Self::Vector2f(vec![[0.0; 2]; count]),
            XR_POSE_INPUT => Self::Pose(vec![XrPose::default(); count]),
            _ => Self::Vibration,
        }
    }
}

#[derive(Clone, Debug)]
pub struct WmXrAction {
    pub name: String,
    pub action_type: i8,
    pub subaction_paths: Vec<String>,
    pub states: XrActionStates,
    pub states_prev: XrActionStates,
    pub float_thresholds: Vec<f32>,
    pub axis_flags: Vec<i16>,
    pub active_modal_path: Option<String>,
    pub operator_idname: Option<String>,
    pub has_op_properties: bool,
    pub haptic_name: Option<String>,
    pub haptic_duration: i64,
    pub haptic_frequency: f32,
    pub haptic_amplitude: f32,
    pub op_flag: i16,
    pub action_flag: i16,
    pub haptic_flag: i16,
    pub bindings: Vec<XrActionBinding>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct XrActionBinding {
    pub profile_path: String,
    pub user_paths: Vec<String>,
    pub component_paths: Vec<String>,
    pub float_threshold: f32,
    pub axis_flag: i16,
    pub pose: XrPose,
}

#[derive(Clone, Debug)]
pub struct WmXrHapticAction {
    pub action_name: String,
    pub subaction_path: String,
    pub time_start: i64,
}

#[derive(Clone, Debug, Default)]
pub struct WmXrActionSet {
    pub name: String,
    pub actions: Vec<WmXrAction>,
    pub controller_grip_action: Option<String>,
    pub controller_aim_action: Option<String>,
    pub active_modal_actions: Vec<String>,
    pub active_haptic_actions: Vec<WmXrHapticAction>,
}
impl WmXrActionSet {
    pub fn action(&self, name: &str) -> Option<&WmXrAction> {
        self.actions.iter().find(|a| a.name == name)
    }
    pub fn action_mut(&mut self, name: &str) -> Option<&mut WmXrAction> {
        self.actions.iter_mut().find(|a| a.name == name)
    }
}

#[derive(Clone, Debug, Default)]
pub struct XrSessionState {
    pub active_action_set: Option<String>,
    pub active_action_set_next: String,
    pub controllers_populated: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WmXrData {
    pub action_sets: Vec<WmXrActionSet>,
    pub session_state: XrSessionState,
    pub haptics_applied: Vec<(String, String, String)>,
}
impl WmXrData {
    pub fn action_set(&self, name: &str) -> Option<&WmXrActionSet> {
        self.action_sets.iter().find(|s| s.name == name)
    }
    pub fn action_set_mut(&mut self, name: &str) -> Option<&mut WmXrActionSet> {
        self.action_sets.iter_mut().find(|s| s.name == name)
    }
}

fn action_set_create(name: &str) -> WmXrActionSet {
    WmXrActionSet { name: name.into(), ..Default::default() }
}

#[allow(clippy::too_many_arguments)]
fn action_create(
    name: &str, action_type: i8, user_paths: &[String],
    operator_idname: Option<&str>, has_op_properties: bool,
    haptic: Option<(&str, i64, f32, f32)>,
    op_flag: i16, action_flag: i16, haptic_flag: i16,
) -> WmXrAction {
    let count = user_paths.len();
    let is_float = matches!(action_type, XR_FLOAT_INPUT | XR_VECTOR2F_INPUT);
    let is_button = is_float || action_type == XR_BOOLEAN_INPUT;
    let mut action = WmXrAction {
        name: name.into(), action_type,
        subaction_paths: user_paths.to_vec(),
        states: XrActionStates::zeroed(action_type, count),
        states_prev: XrActionStates::zeroed(action_type, count),
        float_thresholds: if is_float { vec![0.0; count] } else { Vec::new() },
        axis_flags: if is_button { vec![0; count] } else { Vec::new() },
        active_modal_path: None,
        operator_idname: operator_idname.map(Into::into),
        has_op_properties,
        haptic_name: None, haptic_duration: 0,
        haptic_frequency: 0.0, haptic_amplitude: 0.0,
        op_flag, action_flag, haptic_flag,
        bindings: Vec::new(),
    };
    if action_type == XR_VIBRATION_OUTPUT {
        // Vibration outputs carry no state/threshold arrays upstream.
        return action;
    }
    if let Some((haptic_name, duration, frequency, amplitude)) = haptic {
        debug_assert!(is_button);
        action.haptic_name = Some(haptic_name.into());
        action.haptic_duration = duration;
        action.haptic_frequency = frequency;
        action.haptic_amplitude = amplitude;
    }
    action
}

pub fn wm_xr_action_set_create(xr: &mut WmXrData, action_set_name: &str) -> bool {
    if xr.action_set(action_set_name).is_some() { return false; }
    xr.action_sets.push(action_set_create(action_set_name));
    true
}

pub fn wm_xr_action_set_destroy(xr: &mut WmXrData, action_set_name: &str) {
    let Some(index) = xr.action_sets.iter().position(|s| s.name == action_set_name)
    else { return; };
    if xr.session_state.active_action_set.as_deref() == Some(action_set_name) {
        let set = &mut xr.action_sets[index];
        if set.controller_grip_action.is_some() || set.controller_aim_action.is_some() {
            xr.session_state.controllers_populated = false;
            set.controller_grip_action = None;
            set.controller_aim_action = None;
        }
        set.active_modal_actions.clear();
        set.active_haptic_actions.clear();
        xr.session_state.active_action_set = None;
    }
    xr.action_sets.remove(index);
}

#[allow(clippy::too_many_arguments)]
pub fn wm_xr_action_create(
    xr: &mut WmXrData, action_set_name: &str, action_name: &str,
    action_type: i8, user_paths: &[String], operator_idname: Option<&str>,
    has_op_properties: bool, haptic: Option<(&str, i64, f32, f32)>,
    op_flag: i16, action_flag: i16, haptic_flag: i16,
) -> bool {
    let Some(set) = xr.action_set_mut(action_set_name) else { return false; };
    if set.action(action_name).is_some() { return false; }
    set.actions.push(action_create(action_name, action_type, user_paths,
        operator_idname, has_op_properties, haptic,
        op_flag, action_flag, haptic_flag));
    true
}

pub fn wm_xr_action_destroy(
    xr: &mut WmXrData, action_set_name: &str, action_name: &str) {
    let is_active = xr.session_state.active_action_set.as_deref()
        == Some(action_set_name);
    let Some(set) = xr.action_set_mut(action_set_name) else { return; };
    if set.action(action_name).is_none() { return; }
    let is_controller = set.controller_grip_action.as_deref() == Some(action_name)
        || set.controller_aim_action.as_deref() == Some(action_name);
    if is_controller {
        if is_active {
            // Controller data is cleared by the session layer.
        }
        set.controller_grip_action = None;
        set.controller_aim_action = None;
    }
    set.active_modal_actions.retain(|name| name != action_name);
    set.active_haptic_actions.retain(|ha| ha.action_name != action_name);
    set.actions.retain(|a| a.name != action_name);
    if is_controller && is_active {
        xr.session_state.controllers_populated = false;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn wm_xr_action_binding_create(
    xr: &mut WmXrData, action_set_name: &str, action_name: &str,
    profile_path: &str, user_paths: &[String], component_paths: &[String],
    float_threshold: f32, axis_flag: i16, pose: XrPose,
) -> bool {
    debug_assert_eq!(user_paths.len(), component_paths.len());
    if user_paths.len() != component_paths.len() { return false; }
    let Some(set) = xr.action_set_mut(action_set_name) else { return false; };
    let Some(action) = set.action_mut(action_name) else { return false; };
    action.bindings.retain(|b| b.profile_path != profile_path);
    action.bindings.push(XrActionBinding {
        profile_path: profile_path.into(),
        user_paths: user_paths.to_vec(),
        component_paths: component_paths.to_vec(),
        float_threshold, axis_flag, pose,
    });
    true
}

pub fn wm_xr_action_binding_destroy(
    xr: &mut WmXrData, action_set_name: &str, action_name: &str, profile_path: &str) {
    if let Some(set) = xr.action_set_mut(action_set_name) {
        if let Some(action) = set.action_mut(action_name) {
            action.bindings.retain(|b| b.profile_path != profile_path);
        }
    }
}

pub fn wm_xr_active_action_set_set(
    xr: &mut WmXrData, action_set_name: &str, delayed: bool) -> bool {
    if xr.action_set(action_set_name).is_none() { return false; }
    if delayed {
        // Truncated to the 64-byte MAX_NAME buffer upstream.
        xr.session_state.active_action_set_next =
            action_set_name.chars().take(63).collect();
        return true;
    }
    if let Some(active) = xr.session_state.active_action_set.clone() {
        if let Some(set) = xr.action_set_mut(&active) {
            set.active_modal_actions.clear();
            set.active_haptic_actions.clear();
        }
    }
    xr.session_state.active_action_set = Some(action_set_name.into());
    let has_pose_actions = xr.action_set(action_set_name).map_or(false, |set| {
        set.controller_grip_action.is_some() && set.controller_aim_action.is_some()
    });
    xr.session_state.controllers_populated = has_pose_actions;
    true
}

pub fn wm_xr_controller_pose_actions_set(
    xr: &mut WmXrData, action_set_name: &str,
    grip_action_name: &str, aim_action_name: &str,
) -> bool {
    let Some(set) = xr.action_set(action_set_name) else { return false; };
    let (Some(grip), Some(aim)) =
        (set.action(grip_action_name), set.action(aim_action_name))
    else { return false; };
    if grip.subaction_paths != aim.subaction_paths { return false; }
    let is_active = xr.session_state.active_action_set.as_deref()
        == Some(action_set_name);
    let set = xr.action_set_mut(action_set_name).unwrap();
    set.controller_grip_action = Some(grip_action_name.into());
    set.controller_aim_action = Some(aim_action_name.into());
    if is_active { xr.session_state.controllers_populated = true; }
    true
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum XrActionStateValue {
    Boolean(bool), Float(f32), Vector2f([f32; 2]), Pose(XrPose),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WmXrActionState {
    pub action_type: i8,
    pub value: XrActionStateValue,
}

pub fn wm_xr_action_state_get(
    xr: &WmXrData, action_set_name: &str, action_name: &str,
    subaction_path: &str,
) -> Option<WmXrActionState> {
    let action = xr.action_set(action_set_name)?.action(action_name)?;
    let index = action.subaction_paths.iter().position(|p| p == subaction_path)?;
    let value = match &action.states {
        XrActionStates::Boolean(v) => XrActionStateValue::Boolean(v[index]),
        XrActionStates::Float(v) => XrActionStateValue::Float(v[index]),
        XrActionStates::Vector2f(v) => XrActionStateValue::Vector2f(v[index]),
        XrActionStates::Pose(v) => XrActionStateValue::Pose(v[index]),
        XrActionStates::Vibration => return None,
    };
    Some(WmXrActionState { action_type: action.action_type, value })
}

pub fn wm_xr_haptic_action_apply(
    xr: &mut WmXrData, action_set_name: &str, action_name: &str,
    subaction_path: &str, _duration: Option<i64>,
    _frequency: Option<f32>, _amplitude: Option<f32>,
) -> bool {
    let exists = xr.action_set(action_set_name)
        .map_or(false, |set| set.action(action_name).is_some());
    if exists {
        xr.haptics_applied.push((action_set_name.into(), action_name.into(),
                                 subaction_path.into()));
    }
    exists
}

pub fn wm_xr_haptic_action_stop(
    xr: &mut WmXrData, action_set_name: &str, action_name: &str, subaction_path: &str) {
    xr.haptics_applied.retain(|(set, action, path)| {
        !(set == action_set_name && action == action_name && path == subaction_path)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn paths() -> Vec<String> {
        vec!["/user/hand/left".into(), "/user/hand/right".into()]
    }
    #[test]
    fn set_action_binding_state() {
        let mut xr = WmXrData::default();
        assert!(wm_xr_action_set_create(&mut xr, "default"));
        assert!(!wm_xr_action_set_create(&mut xr, "default"));
        assert!(wm_xr_action_create(&mut xr, "default", "trigger",
            XR_FLOAT_INPUT, &paths(), Some("WM_OT_x"), true,
            Some(("buzz", 100, 0.5, 1.0)), XR_OP_PRESS, 0, XR_HAPTIC_PRESS));
        assert!(!wm_xr_action_create(&mut xr, "default", "trigger",
            XR_FLOAT_INPUT, &paths(), None, false, None, 0, 0, 0));
        let action = xr.action_set("default").unwrap().action("trigger").unwrap();
        assert_eq!(action.float_thresholds.len(), 2);
        assert_eq!(action.axis_flags.len(), 2);
        assert!(wm_xr_action_binding_create(&mut xr, "default", "trigger",
            "/interaction_profiles/khr/simple_controller", &paths(),
            &["/input/trigger/value".into(), "/input/trigger/value".into()],
            0.3, 0, XrPose::default()));
        // Set a state and read it back per subaction path.
        if let XrActionStates::Float(values) =
            &mut xr.action_set_mut("default").unwrap()
                .action_mut("trigger").unwrap().states {
            values[1] = 0.75;
        }
        let state = wm_xr_action_state_get(
            &xr, "default", "trigger", "/user/hand/right").unwrap();
        assert_eq!(state.value, XrActionStateValue::Float(0.75));
        assert!(wm_xr_action_state_get(&xr, "default", "trigger", "/user/head").is_none());
        wm_xr_action_binding_destroy(&mut xr, "default", "trigger",
            "/interaction_profiles/khr/simple_controller");
        assert!(xr.action_set("default").unwrap()
            .action("trigger").unwrap().bindings.is_empty());
    }
    #[test]
    fn pose_actions_active_set_haptics() {
        let mut xr = WmXrData::default();
        wm_xr_action_set_create(&mut xr, "nav");
        for name in ["grip", "aim"] {
            wm_xr_action_create(&mut xr, "nav", name, XR_POSE_INPUT,
                &paths(), None, false, None, 0, 0, 0);
        }
        assert!(wm_xr_controller_pose_actions_set(&mut xr, "nav", "grip", "aim"));
        assert!(wm_xr_active_action_set_set(&mut xr, "nav", true));
        assert_eq!(xr.session_state.active_action_set_next, "nav");
        assert!(wm_xr_active_action_set_set(&mut xr, "nav", false));
        assert!(xr.session_state.controllers_populated);
        assert!(wm_xr_haptic_action_apply(&mut xr, "nav", "grip",
            "/user/hand/left", None, None, None));
        wm_xr_haptic_action_stop(&mut xr, "nav", "grip", "/user/hand/left");
        assert!(xr.haptics_applied.is_empty());
        wm_xr_action_destroy(&mut xr, "nav", "grip");
        assert!(!xr.session_state.controllers_populated);
        wm_xr_action_set_destroy(&mut xr, "nav");
        assert!(xr.action_sets.is_empty());
        assert!(xr.session_state.active_action_set.is_none());
    }
}
