//! Core window-manager value types: operator-type flags and records,
//! events, gestures, timers, notifiers, drag-and-drop payloads,
//! tooltips and recent files. Pointer identity in the original is
//! represented here by opaque `u64` ids (0 = none); owned payloads are
//! plain values. The header also re-exports the gizmo types/API, cursor
//! and event-type headers.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/WM_types.hh";
pub const ORIGINAL_LINES: u32 = 1579;
pub const STATUS: &str = "written";

pub const REEXPORTED_HEADERS: &[&str] = &[
    "gizmo/WM_gizmo_types.hh",
    "wm_cursors.hh",
    "wm_event_types.hh",
    "gizmo/WM_gizmo_api.hh",
];

/// Log channel names declared by the header.
pub const LOG_CHANNELS: &[&str] = &[
    "WM_LOG_OPERATORS",
    "WM_LOG_EVENTS",
    "WM_LOG_TOOL_GIZMO",
    "WM_LOG_MSGBUS_PUB",
    "WM_LOG_MSGBUS_SUB",
];

/// Owned user data with an optional cleanup callback name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmGenericUserData {
    pub data_id: u64,
    pub free_fn: Option<&'static str>,
}

impl WmGenericUserData {
    pub fn is_owned(&self) -> bool {
        self.data_id != 0 && self.free_fn.is_some()
    }
}

/// A deferred callback plus its user data.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmGenericCallback {
    pub exec: Option<&'static str>,
    pub user_data_id: u64,
    pub free_user_data: Option<&'static str>,
}

/// `wmOperatorType.flag` bits.
pub mod optype_flag {
    pub const REGISTER: u16 = 1 << 0;
    pub const UNDO: u16 = 1 << 1;
    pub const BLOCKING: u16 = 1 << 2;
    pub const MACRO: u16 = 1 << 3;
    pub const GRAB_CURSOR_XY: u16 = 1 << 4;
    pub const GRAB_CURSOR_X: u16 = 1 << 5;
    pub const GRAB_CURSOR_Y: u16 = 1 << 6;
    pub const PRESET: u16 = 1 << 7;
    pub const INTERNAL: u16 = 1 << 8;
    pub const LOCK_BYPASS: u16 = 1 << 9;
    pub const UNDO_GROUPED: u16 = 1 << 10;
    pub const DEPENDS_ON_CURSOR: u16 = 1 << 11;
    pub const MODAL_PRIORITY: u16 = 1 << 12;
    pub const NODE_TOOL: u16 = 1 << 13;
}

/// Cursor-wrap axis for cursor grabbing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum CursorWrapAxis {
    #[default]
    None = 0,
    X = 1,
    Y = 2,
    Xy = 3,
}

impl CursorWrapAxis {
    pub fn wraps_x(self) -> bool {
        matches!(self, Self::X | Self::Xy)
    }
    pub fn wraps_y(self) -> bool {
        matches!(self, Self::Y | Self::Xy)
    }
}

/// Context an operator is called in; invoke variants fall back to exec
/// when no invoke callback exists, exec variants never invoke.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum OpCallContext {
    #[default]
    InvokeDefault = 0,
    InvokeRegionWin = 1,
    InvokeRegionChannels = 2,
    InvokeRegionPreview = 3,
    InvokeArea = 4,
    InvokeScreen = 5,
    ExecDefault = 6,
    ExecRegionWin = 7,
    ExecRegionChannels = 8,
    ExecRegionPreview = 9,
    ExecArea = 10,
    ExecScreen = 11,
}

impl OpCallContext {
    pub fn is_invoke(self) -> bool {
        (self as i8) < 6
    }
    /// `WM_OP_CONTEXT_HAS_AREA`: everything except screen contexts.
    pub fn has_area(self) -> bool {
        !matches!(self, Self::InvokeScreen | Self::ExecScreen)
    }
    /// `WM_OP_CONTEXT_HAS_REGION`: has area and is not an area context.
    pub fn has_region(self) -> bool {
        self.has_area() && !matches!(self, Self::InvokeArea | Self::ExecArea)
    }
}

/// Property tag marking advanced operator properties.
pub const OP_PROP_TAG_ADVANCED: u32 = 1 << 0;

/// Modifier bits shared by keymap items and events.
pub mod modifier {
    pub const KM_SHIFT: u8 = 1 << 0;
    pub const KM_CTRL: u8 = 1 << 1;
    pub const KM_ALT: u8 = 1 << 2;
    pub const KM_OSKEY: u8 = 1 << 3;
    pub const KM_HYPER: u8 = 1 << 4;
    /// Number of modifiers a keymap item / event can use.
    pub const KM_MOD_NUM: usize = 5;
    /// All modifier bits, in keymap-item field order.
    pub const ALL: [u8; KM_MOD_NUM] = [KM_SHIFT, KM_CTRL, KM_ALT, KM_OSKEY, KM_HYPER];
}

/// Keymap item type for text input.
pub const KM_TEXTINPUT: i16 = -2;

/// Keymap item values (`wmKeyMapItem.val`).
pub mod km_value {
    pub const ANY: i8 = -1;
    pub const NOTHING: i8 = 0;
    pub const PRESS: i8 = 1;
    pub const RELEASE: i8 = 2;
    pub const CLICK: i8 = 3;
    pub const DBL_CLICK: i8 = 4;
    pub const PRESS_DRAG: i8 = 5;
    /// Modifier field value meaning "held" (equals PRESS numerically,
    /// but modifiers only compare against ANY/NOTHING/HELD).
    pub const MOD_HELD: i8 = 1;
}

/// Drag directions for press-drag keymap items (ANY = -1 ignores it).
pub mod km_direction {
    pub const N: i8 = 1;
    pub const NE: i8 = 2;
    pub const E: i8 = 3;
    pub const SE: i8 = 4;
    pub const S: i8 = 5;
    pub const SW: i8 = 6;
    pub const W: i8 = 7;
    pub const NW: i8 = 8;

    /// Direction from a drag delta in screen space (y up), octants;
    /// a zero delta has no direction.
    pub fn from_delta(dx: i32, dy: i32) -> Option<i8> {
        if dx == 0 && dy == 0 {
            return None;
        }
        let ax = dx.abs();
        let ay = dy.abs();
        let cardinal_x = ay * 12 <= ax * 5;
        let cardinal_y = ax * 12 <= ay * 5;
        Some(match (dx.signum(), dy.signum(), cardinal_x, cardinal_y) {
            (1, _, true, _) => E,
            (-1, _, true, _) => W,
            (_, 1, _, true) => N,
            (_, -1, _, true) => S,
            (1, 1, _, _) => NE,
            (1, -1, _, _) => SE,
            (-1, -1, _, _) => SW,
            _ => NW,
        })
    }
}

/// UI handler return values.
pub const WM_UI_HANDLER_CONTINUE: i32 = 0;
pub const WM_UI_HANDLER_BREAK: i32 = 1;

/// A queued notifier: category/data/subtype/action packed by level,
/// targeted at a window with an optional reference id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WmNotifier {
    pub window_id: u64,
    pub category: u32,
    pub data: u32,
    pub subtype: u32,
    pub action: u32,
    pub reference_id: u64,
}

impl WmNotifier {
    pub fn new(category: u32, data: u32, subtype: u32, action: u32) -> Self {
        Self { category, data, subtype, action, ..Default::default() }
    }
    /// The four levels OR-ed into one word.
    pub fn packed(&self) -> u32 {
        (self.category & NOTE_CATEGORY)
            | (self.data & NOTE_DATA)
            | (self.subtype & NOTE_SUBTYPE)
            | (self.action & NOTE_ACTION)
    }
    pub fn from_packed(word: u32) -> Self {
        Self {
            category: word & NOTE_CATEGORY,
            data: word & NOTE_DATA,
            subtype: word & NOTE_SUBTYPE,
            action: word & NOTE_ACTION,
            ..Default::default()
        }
    }
}

/// Notifier levels: category `0xFF000000`, data `0x00FF0000`,
/// subtype `0x0000FF00`, action `0x000000FF`. Data/subtype values
/// overlap between categories by design.
pub const NOTE_CATEGORY: u32 = 0xFF000000;
pub const NOTE_CATEGORY_TAG_CLEARED: u32 = NOTE_CATEGORY;
pub const NC_WM: u32 = (1 << 24);
pub const NC_WINDOW: u32 = (2 << 24);
pub const NC_WORKSPACE: u32 = (3 << 24);
pub const NC_SCREEN: u32 = (4 << 24);
pub const NC_SCENE: u32 = (5 << 24);
pub const NC_OBJECT: u32 = (6 << 24);
pub const NC_MATERIAL: u32 = (7 << 24);
pub const NC_TEXTURE: u32 = (8 << 24);
pub const NC_LAMP: u32 = (9 << 24);
pub const NC_GROUP: u32 = (10 << 24);
pub const NC_IMAGE: u32 = (11 << 24);
pub const NC_BRUSH: u32 = (12 << 24);
pub const NC_TEXT: u32 = (13 << 24);
pub const NC_WORLD: u32 = (14 << 24);
pub const NC_ANIMATION: u32 = (15 << 24);
pub const NC_SPACE: u32 = (16 << 24);
pub const NC_GEOM: u32 = (17 << 24);
pub const NC_NODE: u32 = (18 << 24);
pub const NC_ID: u32 = (19 << 24);
pub const NC_PAINTCURVE: u32 = (20 << 24);
pub const NC_MOVIECLIP: u32 = (21 << 24);
pub const NC_MASK: u32 = (22 << 24);
pub const NC_GPENCIL: u32 = (23 << 24);
pub const NC_LINESTYLE: u32 = (24 << 24);
pub const NC_CAMERA: u32 = (25 << 24);
pub const NC_LIGHTPROBE: u32 = (26 << 24);
pub const NC_ASSET: u32 = (27 << 24);
pub const NC_VIEWER_PATH: u32 = (28 << 24);
pub const NC_UI: u32 = (29 << 24);
pub const NOTE_DATA: u32 = 0x00FF0000;
pub const ND_FILEREAD: u32 = (1 << 16);
pub const ND_FILESAVE: u32 = (2 << 16);
pub const ND_DATACHANGED: u32 = (3 << 16);
pub const ND_HISTORY: u32 = (4 << 16);
pub const ND_JOB: u32 = (5 << 16);
pub const ND_UNDO: u32 = (6 << 16);
pub const ND_XR_DATA_CHANGED: u32 = (7 << 16);
pub const ND_LIB_OVERRIDE_CHANGED: u32 = (8 << 16);
pub const ND_PROJECT_CHANGED: u32 = (9 << 16);
pub const ND_DYN_OVERRIDE_CHANGED: u32 = (10 << 16);
pub const ND_LAYOUTBROWSE: u32 = (1 << 16);
pub const ND_LAYOUTDELETE: u32 = (2 << 16);
pub const ND_ANIMPLAY: u32 = (4 << 16);
pub const ND_GPENCIL: u32 = (5 << 16);
pub const ND_LAYOUTSET: u32 = (6 << 16);
pub const ND_SKETCH: u32 = (7 << 16);
pub const ND_WORKSPACE_SET: u32 = (8 << 16);
pub const ND_WORKSPACE_DELETE: u32 = (9 << 16);
pub const ND_ANIMATION_PLAYBACK: u32 = (10 << 16);
pub const ND_SCENEBROWSE: u32 = (1 << 16);
pub const ND_MARKERS: u32 = (2 << 16);
pub const ND_FRAME: u32 = (3 << 16);
pub const ND_RENDER_OPTIONS: u32 = (4 << 16);
pub const ND_NODES: u32 = (5 << 16);
pub const ND_SEQUENCER: u32 = (6 << 16);
pub const ND_OB_ACTIVE: u32 = (7 << 16);
pub const ND_OB_SELECT: u32 = (8 << 16);
pub const ND_OB_VISIBLE: u32 = (9 << 16);
pub const ND_OB_RENDER: u32 = (10 << 16);
pub const ND_MODE: u32 = (11 << 16);
pub const ND_RENDER_RESULT: u32 = (12 << 16);
pub const ND_COMPO_RESULT: u32 = (13 << 16);
pub const ND_KEYINGSET: u32 = (14 << 16);
pub const ND_TOOLSETTINGS: u32 = (15 << 16);
pub const ND_LAYER: u32 = (16 << 16);
pub const ND_FRAME_RANGE: u32 = (17 << 16);
pub const ND_WORLD: u32 = (92 << 16);
pub const ND_LAYER_CONTENT: u32 = (101 << 16);
pub const ND_TRANSFORM: u32 = (18 << 16);
pub const ND_OB_SHADING: u32 = (19 << 16);
pub const ND_POSE: u32 = (20 << 16);
pub const ND_BONE_ACTIVE: u32 = (21 << 16);
pub const ND_BONE_SELECT: u32 = (22 << 16);
pub const ND_ARMATURE_STRUCTURE: u32 = (21 << 16);
pub const ND_DRAW: u32 = (23 << 16);
pub const ND_MODIFIER: u32 = (24 << 16);
pub const ND_KEYS: u32 = (25 << 16);
pub const ND_CONSTRAINT: u32 = (26 << 16);
pub const ND_PARTICLE: u32 = (27 << 16);
pub const ND_POINTCACHE: u32 = (28 << 16);
pub const ND_PARENT: u32 = (29 << 16);
pub const ND_LOD: u32 = (30 << 16);
pub const ND_DRAW_RENDER_VIEWPORT: u32 = (31 << 16);
pub const ND_SHADERFX: u32 = (32 << 16);
pub const ND_DRAW_ANIMVIZ: u32 = (33 << 16);
pub const ND_BONE_COLLECTION: u32 = (34 << 16);
pub const ND_SEQUENCER_PREFETCH: u32 = (35 << 16);
pub const ND_SHADING: u32 = (30 << 16);
pub const ND_SHADING_DRAW: u32 = (31 << 16);
pub const ND_SHADING_LINKS: u32 = (32 << 16);
pub const ND_SHADING_PREVIEW: u32 = (33 << 16);
pub const ND_LIGHTING: u32 = (40 << 16);
pub const ND_LIGHTING_DRAW: u32 = (41 << 16);
pub const ND_WORLD_DRAW: u32 = (45 << 16);
pub const ND_CURSOR: u32 = (50 << 16);
pub const ND_DISPLAY: u32 = (51 << 16);
pub const ND_KEYFRAME: u32 = (70 << 16);
pub const ND_KEYFRAME_PROP: u32 = (71 << 16);
pub const ND_ANIMCHAN: u32 = (72 << 16);
pub const ND_NLA: u32 = (73 << 16);
pub const ND_NLA_ACTCHANGE: u32 = (74 << 16);
pub const ND_FCURVES_ORDER: u32 = (75 << 16);
pub const ND_NLA_ORDER: u32 = (76 << 16);
pub const ND_KEYFRAME_AUTO: u32 = (77 << 16);
pub const ND_GPENCIL_EDITMODE: u32 = (85 << 16);
pub const ND_SELECT: u32 = (90 << 16);
pub const ND_DATA: u32 = (91 << 16);
pub const ND_VERTEX_GROUP: u32 = (92 << 16);
pub const ND_NODE_ASSET_DATA: u32 = (1 << 16);
pub const ND_NODE_GIZMO: u32 = (2 << 16);
pub const ND_SPACE_CONSOLE: u32 = (1 << 16);
pub const ND_SPACE_INFO_REPORT: u32 = (2 << 16);
pub const ND_SPACE_INFO: u32 = (3 << 16);
pub const ND_SPACE_IMAGE: u32 = (4 << 16);
pub const ND_SPACE_FILE_PARAMS: u32 = (5 << 16);
pub const ND_SPACE_FILE_LIST: u32 = (6 << 16);
pub const ND_SPACE_ASSET_PARAMS: u32 = (7 << 16);
pub const ND_SPACE_NODE: u32 = (8 << 16);
pub const ND_SPACE_OUTLINER: u32 = (9 << 16);
pub const ND_SPACE_PROPERTIES: u32 = (11 << 16);
pub const ND_SPACE_TEXT: u32 = (12 << 16);
pub const ND_SPACE_TIME: u32 = (13 << 16);
pub const ND_SPACE_GRAPH: u32 = (14 << 16);
pub const ND_SPACE_DOPESHEET: u32 = (15 << 16);
pub const ND_SPACE_NLA: u32 = (16 << 16);
pub const ND_SPACE_SEQUENCER: u32 = (17 << 16);
pub const ND_SPACE_NODE_VIEW: u32 = (18 << 16);
pub const ND_SPACE_CHANGED: u32 = (19 << 16);
pub const ND_SPACE_CLIP: u32 = (20 << 16);
pub const ND_SPACE_FILE_PREVIEW: u32 = (21 << 16);
pub const ND_SPACE_SPREADSHEET: u32 = (22 << 16);
pub const ND_REGIONS_ASSET_SHELF: u32 = (23 << 16);
pub const ND_ASSET_LIST: u32 = (1 << 16);
pub const ND_ASSET_LIST_PREVIEW: u32 = (2 << 16);
pub const ND_ASSET_LIST_READING: u32 = (3 << 16);
pub const ND_ASSET_CATALOGS: u32 = (4 << 16);
pub const ND_UI_FONT: u32 = (1 << 16);
pub const ND_UI_LANG: u32 = (2 << 16);
pub const NOTE_SUBTYPE: u32 = 0x0000FF00;
pub const NS_MODE_OBJECT: u32 = (1 << 8);
pub const NS_EDITMODE_MESH: u32 = (2 << 8);
pub const NS_EDITMODE_CURVE: u32 = (3 << 8);
pub const NS_EDITMODE_SURFACE: u32 = (4 << 8);
pub const NS_EDITMODE_TEXT: u32 = (5 << 8);
pub const NS_EDITMODE_MBALL: u32 = (6 << 8);
pub const NS_EDITMODE_LATTICE: u32 = (7 << 8);
pub const NS_EDITMODE_ARMATURE: u32 = (8 << 8);
pub const NS_MODE_POSE: u32 = (9 << 8);
pub const NS_MODE_PARTICLE: u32 = (10 << 8);
pub const NS_EDITMODE_CURVES: u32 = (11 << 8);
pub const NS_EDITMODE_GREASE_PENCIL: u32 = (12 << 8);
pub const NS_EDITMODE_POINTCLOUD: u32 = (13 << 8);
pub const NS_LAYER_COLLECTION: u32 = (24 << 8);
pub const NOTE_ACTION: u32 = (0x000000FF);
pub const NA_EDITED: u32 = 1;
pub const NA_EVALUATED: u32 = 2;
pub const NA_ADDED: u32 = 3;
pub const NA_REMOVED: u32 = 4;
pub const NA_RENAME: u32 = 5;
pub const NA_SELECTED: u32 = 6;
pub const NA_ACTIVATED: u32 = 7;
pub const NA_PAINTING: u32 = 8;
pub const NA_JOB_FINISHED: u32 = 9;
pub const NA_DOWNLOAD_FINISHED: u32 = 10;

/// Gesture kinds (`wmGesture.type`).
pub mod gesture_type {
    pub const LINES: i32 = 1;
    pub const RECT: i32 = 2;
    pub const CROSS_RECT: i32 = 3;
    pub const LASSO: i32 = 4;
    pub const CIRCLE: i32 = 5;
    pub const STRAIGHTLINE: i32 = 6;
    pub const POLYLINE: i32 = 7;
    /// Click radius for polyline gestures, in pixels.
    pub const POLYLINE_CLICK_RADIUS: f32 = 15.0;
}

/// Rectangle in window coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

impl RectI {
    pub fn width(&self) -> i32 {
        self.xmax - self.xmin
    }
    pub fn height(&self) -> i32 {
        self.ymax - self.ymin
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
}

/// A modal gesture registered on a window. `custom_rect` interpretation
/// depends on `gesture_type`: border/circle/straight-line store a rect
/// (circle: xmin/ymin is the center, xmax the radius).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmGesture {
    pub event_type: i32,
    pub event_modifier: u8,
    pub event_keymodifier: i16,
    pub gesture_type: i32,
    pub winrct: RectI,
    pub modal_state: i32,
    pub draw_active_side: bool,
    pub mval: [i32; 2],
    pub init_mval_view: [f32; 2],
    pub is_active: bool,
    pub is_active_prev: bool,
    pub wait_for_input: bool,
    pub move_: bool,
    pub use_snap: bool,
    pub use_flip: bool,
    pub use_smooth: bool,
    pub custom_rect: Option<RectI>,
    pub lasso_points: Vec<[f32; 2]>,
    pub polyline_points: Vec<[i16; 2]>,
    pub user_data: WmGenericUserData,
    pub edge_pan_data_id: u64,
}

impl WmGesture {
    pub fn set_active(&mut self, active: bool) {
        self.is_active_prev = self.is_active;
        self.is_active = active;
    }
    pub fn just_activated(&self) -> bool {
        self.is_active && !self.is_active_prev
    }
}

/// Event flag bits.
pub mod event_flag {
    pub const SCROLL_INVERT: u32 = 1 << 0;
    pub const IS_REPEAT: u32 = 1 << 1;
    pub const IS_CONSECUTIVE: u32 = 1 << 2;
    pub const FORCE_DRAG_THRESHOLD: u32 = 1 << 3;
}

/// Tablet state attached to mouse events.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WmTabletData {
    /// 0 = none, 1 = stylus, 2 = eraser.
    pub active: i32,
    pub pressure: f32,
    pub tilt: [f32; 2],
    pub is_motion_absolute: bool,
}

impl WmTabletData {
    pub fn is_tablet(&self) -> bool {
        self.active != 0
    }
}

/// One input event with previous-event and previous-press state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WmEvent {
    pub event_type: i16,
    pub val: i16,
    pub xy: [i32; 2],
    pub mval: [i32; 2],
    /// Single UTF-8 character, not null terminated; all zero = unset.
    pub utf8_buf: [u8; 4],
    pub modifier: u8,
    pub direction: i8,
    pub keymodifier: i16,
    pub tablet: WmTabletData,
    pub flag: u32,
    pub custom: i16,
    pub customdata_free: bool,
    pub customdata_id: u64,
    pub prev_type: i16,
    pub prev_val: i16,
    pub prev_xy: [i32; 2],
    pub prev_press_type: i16,
    pub prev_press_xy: [i32; 2],
    pub prev_press_modifier: u8,
    pub prev_press_keymodifier: i16,
}

impl WmEvent {
    pub fn utf8_char(&self) -> Option<char> {
        if self.utf8_buf[0] == 0 {
            return None;
        }
        let len = self.utf8_buf.iter().position(|&b| b == 0).unwrap_or(4);
        std::str::from_utf8(&self.utf8_buf[..len]).ok()?.chars().next()
    }
    pub fn is_repeat(&self) -> bool {
        self.flag & event_flag::IS_REPEAT != 0
    }
    pub fn press_drag_delta(&self) -> [i32; 2] {
        [self.xy[0] - self.prev_press_xy[0], self.xy[1] - self.prev_press_xy[1]]
    }
}

/// Cursor-motion threshold breaking consecutive-event chains.
pub fn event_cursor_motion_threshold(move_threshold: f32, ui_scale_fac: f32) -> f32 {
    move_threshold * ui_scale_fac
}

/// Progress state of a continuous (NDOF) motion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum WmProgress {
    #[default]
    NotStarted = 0,
    Starting = 1,
    InProgress = 2,
    Finishing = 3,
    Finished = 4,
}

/// 6-DOF device motion payload.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WmNdofMotionData {
    pub tvec: [f32; 3],
    pub rvec: [f32; 3],
    pub time_delta: f32,
    pub progress: WmProgress,
}

/// XR pose: position plus orientation quaternion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WmXrPose {
    pub position: [f32; 3],
    pub orientation_quat: [f32; 4],
}

/// XR action state; the active field is selected by action type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WmXrActionState {
    Boolean(bool),
    Float(f32),
    Vector2f([f32; 2]),
    Pose(WmXrPose),
}

/// XR action event payload (names truncated to 63 chars upstream).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmXrActionData {
    pub action_set: String,
    pub action: String,
    pub user_path: String,
    pub user_path_other: String,
    pub action_type: i32,
    pub state: [f32; 2],
    pub state_other: [f32; 2],
    pub float_threshold: f32,
    pub controller_loc: [f32; 3],
    pub controller_rot: [f32; 4],
    pub controller_loc_other: [f32; 3],
    pub controller_rot_other: [f32; 4],
    pub operator_type_id: u64,
    pub op_properties_id: u64,
    pub bimanual: bool,
}

/// Timer flag bits.
pub mod timer_flag {
    pub const NO_FREE_CUSTOM_DATA: u32 = 1 << 0;
    pub const TAGGED_FOR_REMOVAL: u32 = 1 << 16;
}

/// A repeating timer bound to a window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WmTimer {
    pub window_id: u64,
    pub time_step: f64,
    pub event_type: i16,
    pub flags: u32,
    pub customdata_id: u64,
    pub time_duration: f64,
    pub time_delta: f64,
    pub time_last: f64,
    pub time_next: f64,
    pub time_start: f64,
    pub sleep: bool,
}

impl WmTimer {
    pub fn new(window_id: u64, event_type: i16, time_step: f64, now: f64) -> Self {
        Self {
            window_id,
            event_type,
            time_step,
            time_start: now,
            time_last: now,
            time_next: now + time_step,
            ..Default::default()
        }
    }
    pub fn is_due(&self, now: f64) -> bool {
        !self.sleep && now >= self.time_next
    }
    /// Fire: update bookkeeping, schedule next tick, return duration.
    pub fn fire(&mut self, now: f64) -> f64 {
        self.time_delta = now - self.time_last;
        self.time_last = now;
        self.time_duration = now - self.time_start;
        self.time_next = now + self.time_step;
        self.time_duration
    }
    pub fn tag_for_removal(&mut self) {
        self.flags |= timer_flag::TAGGED_FOR_REMOVAL;
    }
    pub fn is_tagged_for_removal(&self) -> bool {
        self.flags & timer_flag::TAGGED_FOR_REMOVAL != 0
    }
}

/// Operator popup size / position choices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum WmPopupSize {
    #[default]
    Small = 0,
    Large = 1,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum WmPopupPosition {
    #[default]
    Mouse = 0,
    Center = 1,
}

/// Worker-thread status shared with a background job.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WmJobWorkerStatus {
    pub do_update: bool,
    pub stop: bool,
    pub progress: f32,
    pub reports_id: u64,
}

/// One macro step of an operator type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmOperatorTypeMacro {
    pub operator_type_id: u64,
    pub properties_id: u64,
}

/// Operator type record: identity, callbacks (by name), RNA handles,
/// macro steps and flags.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmOperatorType {
    pub name: String,
    pub idname: String,
    pub translation_context: Option<String>,
    pub description: Option<String>,
    pub undo_group: Option<String>,
    pub exec: Option<&'static str>,
    pub check: Option<&'static str>,
    pub invoke: Option<&'static str>,
    pub cancel: Option<&'static str>,
    pub modal: Option<&'static str>,
    pub poll: Option<&'static str>,
    pub poll_property: Option<&'static str>,
    pub ui: Option<&'static str>,
    pub ui_poll: Option<&'static str>,
    pub get_name: Option<&'static str>,
    pub get_description: Option<&'static str>,
    pub depends_on_cursor: Option<&'static str>,
    pub srna_id: u64,
    pub last_properties_id: u64,
    pub prop_id: u64,
    pub macro_steps: Vec<WmOperatorTypeMacro>,
    pub modalkeymap_id: u64,
    pub pyop_poll: Option<&'static str>,
    pub custom_data_id: u64,
    pub rna_ext_id: u64,
    pub cursor_pending: i32,
    pub flag: u16,
}

impl WmOperatorType {
    pub fn has_flag(&self, flag: u16) -> bool {
        self.flag & flag != 0
    }
    pub fn registers_for_redo(&self) -> bool {
        self.has_flag(optype_flag::REGISTER)
    }
    pub fn description_or_name(&self) -> &str {
        self.description.as_deref().unwrap_or(&self.name)
    }
}

/// Parameters bundling an operator call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WmOperatorCallParams {
    pub operator_type_id: u64,
    pub opptr_id: u64,
    pub opcontext: OpCallContext,
}

/// IME composition state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmImeData {
    pub result: String,
    pub composite: String,
    pub cursor_pos: i32,
    pub sel_start: i32,
    pub sel_end: i32,
}

/// Cursor overlay drawn for a space/region type while its poll passes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WmCursorOverlay {
    pub customdata_id: u64,
    pub poll: Option<&'static str>,
    pub draw: Option<&'static str>,
    pub space_type: i16,
    pub region_type: i16,
}

/// Drag payload kinds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum DragDataType {
    #[default]
    Id = 0,
    Asset = 1,
    AssetList = 2,
    Rna = 3,
    Path = 4,
    Name = 5,
    String = 6,
    Color = 7,
    Datastack = 8,
    AssetCatalog = 9,
    GreasePencilLayer = 10,
    GreasePencilGroup = 11,
    NodeTreeInterface = 12,
    BoneCollection = 13,
    ShapeKey = 14,
    DynamicOverrideRule = 15,
}

pub const WM_DRAG_NOP: u32 = 0;
pub const WM_DRAG_FREE_DATA: u32 = 1;

/// One dragged data-block, optionally with its parent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WmDragId {
    pub id: u64,
    pub from_parent: u64,
}

/// Dragged external asset plus import settings id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WmDragAsset {
    pub asset_id: u64,
    pub import_settings_id: u64,
}

/// Dragged asset catalog (UUID bytes plus library id).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WmDragAssetCatalog {
    pub catalog_uuid: [u8; 16],
    pub library_id: u64,
}

/// One item of a dragged asset list: local ID or external asset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WmDragAssetListItem {
    Local(u64),
    External(WmDragAsset),
}

impl WmDragAssetListItem {
    pub fn is_external(&self) -> bool {
        matches!(self, Self::External(_))
    }
}

/// Dragged file paths with per-path file types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmDragPath {
    pub paths: Vec<String>,
    pub file_types: Vec<i32>,
    pub file_types_bit_flag: i32,
    pub tooltip: String,
}

impl WmDragPath {
    pub fn single_path(&self) -> Option<&str> {
        if self.paths.len() == 1 {
            Some(&self.paths[0])
        } else {
            None
        }
    }
    pub fn has_file_type(&self, file_type: i32) -> bool {
        self.file_types.contains(&file_type)
    }
}

/// Dragged grease-pencil layer/tree node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WmDragGreasePencilLayer {
    pub grease_pencil_id: u64,
    pub node_id: u64,
}

/// Dragged dynamic-override rule.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WmDragDynamicOverrideRule {
    pub dynoverride_id: u64,
    pub rule_id: u64,
}

/// State of the drop box currently hovered during a drag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmDragActiveDropState {
    pub active_dropbox_id: u64,
    pub area_from_id: u64,
    pub region_from_id: u64,
    pub ui_context_id: u64,
    pub disabled_info: Option<String>,
    pub tooltip: String,
}

impl WmDragActiveDropState {
    pub fn is_enabled(&self) -> bool {
        self.active_dropbox_id != 0 && self.disabled_info.is_none()
    }
}

/// An in-flight drag: payload kind, preview image/icon and items.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmDrag {
    pub icon: i32,
    pub data_type: DragDataType,
    pub poin_id: u64,
    pub imbuf_id: u64,
    pub imbuf_scale: f32,
    pub preview_icon_id: i32,
    pub drop_state: WmDragActiveDropState,
    pub flags: u32,
    pub ids: Vec<WmDragId>,
    pub asset_items: Vec<WmDragAssetListItem>,
}

impl WmDrag {
    pub fn frees_data(&self) -> bool {
        self.flags & WM_DRAG_FREE_DATA != 0
    }
}

/// A drop target: callbacks (by name) plus the operator it runs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmDropBox {
    pub poll: Option<&'static str>,
    pub on_drag_start: Option<&'static str>,
    pub on_enter: Option<&'static str>,
    pub on_exit: Option<&'static str>,
    pub copy: Option<&'static str>,
    pub cancel: Option<&'static str>,
    pub draw_droptip: Option<&'static str>,
    pub draw_in_view: Option<&'static str>,
    pub on_event_while_hover: Option<&'static str>,
    pub draw_data_id: u64,
    pub tooltip: Option<&'static str>,
    pub operator_type_id: u64,
    pub opname: String,
    pub properties_id: u64,
    pub ptr_id: u64,
    pub timer_id: u64,
}

/// Pending/active tooltip state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WmTooltipState {
    pub timer_id: u64,
    pub area_from_id: u64,
    pub region_from_id: u64,
    pub region_id: u64,
    pub init: Option<&'static str>,
    pub exit_on_event: bool,
    pub event_xy: [i32; 2],
    pub pass: i32,
}

/// One entry of the recent-files list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentFile {
    pub filepath: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn op_context_helpers() {
        assert!(OpCallContext::InvokeRegionWin.has_region());
        assert!(OpCallContext::ExecArea.has_area());
        assert!(!OpCallContext::ExecArea.has_region());
        assert!(!OpCallContext::InvokeScreen.has_area());
        assert!(OpCallContext::InvokeDefault.is_invoke());
        assert!(!OpCallContext::ExecDefault.is_invoke());
    }

    #[test]
    fn notifier_packing() {
        let n = WmNotifier::new(NC_SCENE, ND_FRAME, NS_MODE_OBJECT, NA_EDITED);
        let packed = n.packed();
        assert_eq!(packed, NC_SCENE | ND_FRAME | NS_MODE_OBJECT | NA_EDITED);
        assert_eq!(WmNotifier::from_packed(packed).category, NC_SCENE);
        assert_eq!(NC_WM, 1 << 24);
        assert_eq!(ND_LAYER_CONTENT, 101 << 16);
    }

    #[test]
    fn directions_and_timer() {
        assert_eq!(km_direction::from_delta(10, 1), Some(km_direction::E));
        assert_eq!(km_direction::from_delta(10, 10), Some(km_direction::NE));
        assert_eq!(km_direction::from_delta(0, -5), Some(km_direction::S));
        assert_eq!(km_direction::from_delta(0, 0), None);
        let mut timer = WmTimer::new(1, 42, 0.5, 10.0);
        assert!(!timer.is_due(10.4));
        assert!(timer.is_due(10.5));
        assert_eq!(timer.fire(10.5), 0.5);
        assert_eq!(timer.time_next, 11.0);
    }

    #[test]
    fn event_and_drag_helpers() {
        let mut ev = WmEvent { prev_press_xy: [3, 4], xy: [10, 4], ..Default::default() };
        ev.utf8_buf = [b'a', 0, 0, 0];
        assert_eq!(ev.utf8_char(), Some('a'));
        assert_eq!(ev.press_drag_delta(), [7, 0]);
        let path = WmDragPath {
            paths: vec!["a.blend".into()],
            file_types: vec![1],
            ..Default::default()
        };
        assert_eq!(path.single_path(), Some("a.blend"));
        assert!(path.has_file_type(1));
    }
}
