// Rust equivalent of the VR location-scouting capture-review operator.
//
// Upstream the operator body only exists with OpenXR enabled, while
// its modal keymap is always registered so keymap files stay stable.
// That split is preserved here: the keymap table is unconditional and
// the review state machine models the modal behaviour over stand-in
// capture data. XR session handling itself is outside this file.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_view3d/view3d_vr_location_scouting.cc";
pub const ORIGINAL_LINES: u32 = 374;
pub const STATUS: &str = "written-partial: OpenXR session/capture storage, camera/marker creation operators, status-bar drawing, area/event plumbing";

pub const OPERATOR_IDNAME: &str = "VIEW3D_OT_vr_location_scouting_capture_review";
pub const OPERATOR_NAME: &str = "Location Scouting Capture Review";
pub const OPERATOR_DESCRIPTION: &str = "Interactively review Location Scouting VR Captures";
pub const MODAL_KEYMAP_NAME: &str = "View3D VR Location Scouting Capture Review Modal";

/// Modal actions. Values are persisted in keymap files upstream, so
/// they must never be renumbered; new actions append at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum CaptureReviewModal {
    Exit = 1,
    Previous = 2,
    Next = 3,
    AddCamera = 4,
    AddMarker = 5,
}

impl CaptureReviewModal {
    pub fn from_value(v: i32) -> Option<Self> {
        Some(match v {
            1 => Self::Exit,
            2 => Self::Previous,
            3 => Self::Next,
            4 => Self::AddCamera,
            5 => Self::AddMarker,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModalKeymapItem {
    pub value: CaptureReviewModal,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub const MODAL_ITEMS: &[ModalKeymapItem] = &[
    ModalKeymapItem {
        value: CaptureReviewModal::Exit, identifier: "EXIT",
        name: "Exit", description: "",
    },
    ModalKeymapItem {
        value: CaptureReviewModal::Previous, identifier: "PREVIOUS",
        name: "Previous Capture", description: "Switch to previous capture",
    },
    ModalKeymapItem {
        value: CaptureReviewModal::Next, identifier: "NEXT",
        name: "Next Capture", description: "Switch to next capture",
    },
    ModalKeymapItem {
        value: CaptureReviewModal::AddCamera, identifier: "ADD_CAMERA",
        name: "Add Camera", description: "Add Camera from current capture",
    },
    ModalKeymapItem {
        value: CaptureReviewModal::AddMarker, identifier: "ADD_MARKER",
        name: "Add Marker", description: "Add Marker from current capture",
    },
];

/// Stand-in for the modal keymap registry. Registration is idempotent:
/// the upstream function runs once per space type but only the first
/// call creates the map. Assignment to the operator only happens when
/// XR support is compiled in.
#[derive(Debug, Default)]
pub struct ModalKeymapRegistry {
    pub keymaps: Vec<RegisteredKeymap>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RegisteredKeymap {
    pub name: &'static str,
    pub items: &'static [ModalKeymapItem],
    pub assigned_operators: Vec<&'static str>,
}

impl ModalKeymapRegistry {
    pub fn ensure_capture_review_keymap(&mut self, xr_enabled: bool) -> &RegisteredKeymap {
        if let Some(pos) = self.keymaps.iter().position(|k| k.name == MODAL_KEYMAP_NAME) {
            return &self.keymaps[pos];
        }
        let assigned = if xr_enabled { vec![OPERATOR_IDNAME] } else { Vec::new() };
        self.keymaps.push(RegisteredKeymap {
            name: MODAL_KEYMAP_NAME,
            items: MODAL_ITEMS,
            assigned_operators: assigned,
        });
        self.keymaps.last().unwrap()
    }
}

// ---------------------------------------------------------------------------
// Review state machine
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Capture {
    pub name: String,
    /// Viewer location/rotation captured in VR.
    pub location: [f32; 3],
    pub rotation_quat: [f32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalResult {
    Running,
    Finished,
    Cancelled,
    PassThrough,
}

/// Side effects the modal handler requests from the host application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewAction {
    None,
    SwitchCapture { backward: bool },
    AddCamera,
    AddMarker,
    Exit,
}

/// Running state is stored outside the operator upstream (a window
/// manager property) so the UI can stop a running review; the operator
/// caches and polls it. Modelled here as a shared flag struct.
#[derive(Debug, Default)]
pub struct RunningState {
    pub vr_capture_review_running: bool,
}

impl RunningState {
    pub fn get(&self) -> bool {
        self.vr_capture_review_running
    }
    pub fn set(&mut self, state: bool) {
        self.vr_capture_review_running = state;
    }
}

#[derive(Debug, Clone)]
pub struct CaptureReviewData {
    pub captures: Vec<Capture>,
    pub current: usize,
    /// Area the review was invoked in; events outside it pass through.
    pub area_id: u64,
    /// View rotation is locked while reviewing so the user cannot
    /// orbit away from the capture viewpoint.
    pub rotation_locked: bool,
    pub cameras_added: usize,
    pub markers_added: usize,
}

impl CaptureReviewData {
    pub fn new(captures: Vec<Capture>, area_id: u64) -> Self {
        Self {
            captures,
            current: 0,
            area_id,
            rotation_locked: false,
            cameras_added: 0,
            markers_added: 0,
        }
    }

    pub fn current_capture(&self) -> Option<&Capture> {
        self.captures.get(self.current)
    }

    fn step(&mut self, backward: bool) {
        if self.captures.is_empty() {
            return;
        }
        let n = self.captures.len();
        self.current = if backward {
            (self.current + n - 1) % n
        } else {
            (self.current + 1) % n
        };
    }
}

/// Poll: a view3d with captures available and no review already running
/// in another area. Invoking while running instead requests exit,
/// which is handled in `invoke`.
pub fn capture_review_poll(has_view3d: bool, capture_count: usize, xr_enabled: bool) -> bool {
    xr_enabled && has_view3d && capture_count > 0
}

/// Invoke. When a review is already running, invoking again clears the
/// running flag; the modal loop notices and exits. Otherwise the
/// review starts with rotation locked.
pub fn capture_review_invoke(
    data: &mut CaptureReviewData,
    running: &mut RunningState,
) -> ModalResult {
    if running.get() {
        running.set(false);
        return ModalResult::Finished;
    }
    if data.captures.is_empty() {
        return ModalResult::Cancelled;
    }
    data.rotation_locked = true;
    running.set(true);
    ModalResult::Running
}

pub fn capture_review_exit(data: &mut CaptureReviewData, running: &mut RunningState) {
    data.rotation_locked = false;
    running.set(false);
}

pub fn capture_review_cancel(data: &mut CaptureReviewData, running: &mut RunningState) {
    capture_review_exit(data, running);
}

/// Handle one modal-map event. Returns whether it was handled plus the
/// requested side effect.
pub fn capture_review_event(
    data: &mut CaptureReviewData,
    running: &mut RunningState,
    action: CaptureReviewModal,
) -> (bool, ReviewAction) {
    match action {
        CaptureReviewModal::Exit => {
            running.set(false);
            (true, ReviewAction::Exit)
        }
        CaptureReviewModal::Previous | CaptureReviewModal::Next => {
            let backward = action == CaptureReviewModal::Previous;
            data.step(backward);
            (true, ReviewAction::SwitchCapture { backward })
        }
        CaptureReviewModal::AddCamera => {
            if data.current_capture().is_some() {
                data.cameras_added += 1;
                (true, ReviewAction::AddCamera)
            } else {
                (false, ReviewAction::None)
            }
        }
        CaptureReviewModal::AddMarker => {
            if data.current_capture().is_some() {
                data.markers_added += 1;
                (true, ReviewAction::AddMarker)
            } else {
                (false, ReviewAction::None)
            }
        }
    }
}

/// Modal loop step. Events outside the invoking area pass through;
/// once the running flag drops (exit requested via keymap or UI) the
/// operator finishes and unlocks rotation.
pub fn capture_review_modal(
    data: &mut CaptureReviewData,
    running: &mut RunningState,
    event_area_id: u64,
    action: Option<CaptureReviewModal>,
) -> (ModalResult, ReviewAction) {
    if event_area_id != data.area_id {
        return (ModalResult::PassThrough, ReviewAction::None);
    }
    let mut review_action = ReviewAction::None;
    if let Some(action) = action {
        let (_, requested) = capture_review_event(data, running, action);
        review_action = requested;
    }
    if !running.get() {
        capture_review_exit(data, running);
        return (ModalResult::Finished, review_action);
    }
    (ModalResult::Running, review_action)
}

/// Status-line text shown while reviewing.
pub fn location_scouting_review_draw_status(data: &CaptureReviewData) -> String {
    match data.current_capture() {
        Some(capture) => format!(
            "Capture {}/{}: {}",
            data.current + 1,
            data.captures.len(),
            capture.name
        ),
        None => "No captures".to_string(),
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub invoke: &'static str,
    pub modal: &'static str,
    pub cancel: &'static str,
    pub poll: &'static str,
    /// Only registered when XR support is compiled in.
    pub requires_xr: bool,
}

pub const OPERATOR: OperatorDef = OperatorDef {
    idname: OPERATOR_IDNAME,
    name: OPERATOR_NAME,
    description: OPERATOR_DESCRIPTION,
    invoke: "vr_location_scouting_capture_review_invoke",
    modal: "vr_location_scouting_capture_review_modal",
    cancel: "vr_location_scouting_capture_review_cancel",
    poll: "vr_location_scouting_capture_review_poll",
    requires_xr: true,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> CaptureReviewData {
        let captures = (0..3)
            .map(|i| Capture {
                name: format!("cap{i}"),
                location: [i as f32, 0.0, 0.0],
                rotation_quat: [1.0, 0.0, 0.0, 0.0],
            })
            .collect();
        CaptureReviewData::new(captures, 7)
    }

    #[test]
    fn keymap_values_stable_and_idempotent() {
        assert_eq!(CaptureReviewModal::Exit as i32, 1);
        assert_eq!(CaptureReviewModal::AddMarker as i32, 5);
        let mut registry = ModalKeymapRegistry::default();
        registry.ensure_capture_review_keymap(true);
        registry.ensure_capture_review_keymap(true);
        assert_eq!(registry.keymaps.len(), 1);
        assert_eq!(registry.keymaps[0].assigned_operators, vec![OPERATOR_IDNAME]);
        let mut no_xr = ModalKeymapRegistry::default();
        assert!(no_xr.ensure_capture_review_keymap(false).assigned_operators.is_empty());
    }

    #[test]
    fn invoke_toggle_and_modal_flow() {
        let mut d = data();
        let mut running = RunningState::default();
        assert!(capture_review_poll(true, 3, true));
        assert!(!capture_review_poll(true, 3, false));
        assert_eq!(capture_review_invoke(&mut d, &mut running), ModalResult::Running);
        assert!(d.rotation_locked && running.get());
        let (result, _) =
            capture_review_modal(&mut d, &mut running, 7, Some(CaptureReviewModal::Next));
        assert_eq!(result, ModalResult::Running);
        assert_eq!(d.current, 1);
        // Event in another area passes through untouched.
        let (result, _) =
            capture_review_modal(&mut d, &mut running, 9, Some(CaptureReviewModal::Next));
        assert_eq!(result, ModalResult::PassThrough);
        assert_eq!(d.current, 1);
        // Second invoke requests exit; modal loop then finishes.
        assert_eq!(capture_review_invoke(&mut d, &mut running), ModalResult::Finished);
        let (result, _) = capture_review_modal(&mut d, &mut running, 7, None);
        assert_eq!(result, ModalResult::Finished);
        assert!(!d.rotation_locked);
    }

    #[test]
    fn navigation_wraps_and_actions_count() {
        let mut d = data();
        let mut running = RunningState::default();
        capture_review_invoke(&mut d, &mut running);
        capture_review_event(&mut d, &mut running, CaptureReviewModal::Previous);
        assert_eq!(d.current, 2);
        capture_review_event(&mut d, &mut running, CaptureReviewModal::AddCamera);
        capture_review_event(&mut d, &mut running, CaptureReviewModal::AddMarker);
        assert_eq!((d.cameras_added, d.markers_added), (1, 1));
        assert_eq!(location_scouting_review_draw_status(&d), "Capture 3/3: cap2");
        capture_review_cancel(&mut d, &mut running);
        assert!(!running.get());
    }
}
