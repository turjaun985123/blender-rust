//! Theme color ids (`ThemeColorID`), static icon ids and the theme
//! color access API: get/blend/shade colors in float and byte form,
//! per-space-type variants, icon colors, axis colors, theme state
//! store/restore and frame-buffer clear.
//!
//! The actual `bTheme` storage lives elsewhere; colors are supplied
//! through a [`ThemePalette`] stand-in and frame-buffer/theme swaps
//! are recorded as actions. All blend/shade arithmetic is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/UI_resources.hh";
pub const ORIGINAL_LINES: u32 = 525;
pub const STATUS: &str = "written-partial: bTheme storage and GPU frame-buffer clear recorded/symbolic; ICON_* ids from UI_icons.hh symbolic";

/// Intentionally unset theme color.
pub const TH_UNDEFINED: i32 = -1;
/// First static icon id (`ICON_NONE`); dynamic preview icons get ids
/// above `BIFICONID_LAST_STATIC`.
pub const BIFICONID_FIRST: i32 = 0;
pub type BifIconId = i32;
pub fn is_dynamic_icon(id: BifIconId, last_static: i32) -> bool { id > last_static }

/// `ThemeColorID` in upstream order; discriminants are the ids.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ThemeColorId {
    None = 0,
    Black = 1,
    White = 2,
    Redalert = 3,
    Error = 4,
    Warning = 5,
    Info = 6,
    Success = 7,
    Link = 8,
    Themeui = 9,
    Back = 10,
    BackGrad = 11,
    Text = 12,
    TextHi = 13,
    TabText = 14,
    TabTextHi = 15,
    TabActive = 16,
    TabInactive = 17,
    TabBack = 18,
    TabOutline = 19,
    TabOutlineActive = 20,
    Header = 21,
    PanelHeader = 22,
    PanelBack = 23,
    PanelSubBack = 24,
    PanelOutline = 25,
    PanelActive = 26,
    Shade1 = 27,
    Shade2 = 28,
    Hilite = 29,
    Grid = 30,
    GridMajor = 31,
    Wire = 32,
    WireInner = 33,
    WireEdit = 34,
    Select = 35,
    Active = 36,
    Group = 37,
    GroupActive = 38,
    Transform = 39,
    Vertex = 40,
    VertexSelect = 41,
    VertexActive = 42,
    VertexUnreferenced = 43,
    VertexSize = 44,
    EdgeWidth = 45,
    OutlineWidth = 46,
    ObcenterDia = 47,
    Edge = 48,
    EdgeSelect = 49,
    EdgeModeSelect = 50,
    Face = 51,
    FaceSelect = 52,
    FaceModeSelect = 53,
    FaceRetopology = 54,
    FaceBack = 55,
    FaceFront = 56,
    Normal = 57,
    Vnormal = 58,
    Lnormal = 59,
    FacedotSize = 60,
    Cframe = 61,
    FrameBefore = 62,
    FrameAfter = 63,
    TimeScrubBackground = 64,
    TimeScrubText = 65,
    TimeMarkerLine = 66,
    TimeMarkerLineSelected = 67,
    TimeGpKeyframe = 68,
    NurbUline = 69,
    NurbVline = 70,
    NurbSelUline = 71,
    NurbSelVline = 72,
    HandleFree = 73,
    HandleAuto = 74,
    HandleVect = 75,
    HandleAlign = 76,
    HandleAutoclamp = 77,
    HandleSelFree = 78,
    HandleSelAuto = 79,
    HandleSelVect = 80,
    HandleSelAlign = 81,
    HandleSelAutoclamp = 82,
    SyntaxB = 83,
    SyntaxV = 84,
    SyntaxR = 85,
    SyntaxC = 86,
    SyntaxL = 87,
    SyntaxD = 88,
    SyntaxN = 89,
    SyntaxS = 90,
    Linenumbers = 91,
    BoneSolid = 92,
    BonePose = 93,
    BonePoseActive = 94,
    BoneLockedWeight = 95,
    Strip = 96,
    StripSelect = 97,
    Channel = 98,
    ChannelSelect = 99,
    Longkey = 100,
    LongkeySelect = 101,
    KeytypeKeyframe = 102,
    KeytypeKeyframeSelect = 103,
    KeytypeExtreme = 104,
    KeytypeExtremeSelect = 105,
    KeytypeBreakdown = 106,
    KeytypeBreakdownSelect = 107,
    KeytypeJitter = 108,
    KeytypeJitterSelect = 109,
    KeytypeMovehold = 110,
    KeytypeMoveholdSelect = 111,
    KeytypeGenerated = 112,
    KeytypeGeneratedSelect = 113,
    Keyborder = 114,
    KeyborderSelect = 115,
    Light = 116,
    Speaker = 117,
    Camera = 118,
    Empty = 119,
    Node = 120,
    NodeOutline = 121,
    NodeInput = 122,
    NodeOutput = 123,
    NodeColor = 124,
    NodeFilter = 125,
    NodeVector = 126,
    NodeTexture = 127,
    NodeScript = 128,
    NodeShader = 129,
    NodeInterface = 130,
    NodeConverter = 131,
    NodeGroup = 132,
    NodeFrame = 133,
    NodeMatte = 134,
    NodeDistort = 135,
    NodeGeometry = 136,
    NodeAttribute = 137,
    NodeZoneSimulation = 138,
    NodeZoneRepeat = 139,
    NodeZoneForeachGeometryElement = 140,
    NodeZoneClosure = 141,
    SimulatedFrames = 142,
    ConsoleOutput = 143,
    ConsoleInput = 144,
    ConsoleInfo = 145,
    ConsoleError = 146,
    ConsoleCursor = 147,
    ConsoleSelect = 148,
    SeqMovie = 149,
    SeqMovieclip = 150,
    SeqMask = 151,
    SeqImage = 152,
    SeqScene = 153,
    SeqAudio = 154,
    SeqEffect = 155,
    SeqTransition = 156,
    SeqMeta = 157,
    SeqText = 158,
    SeqPreview = 159,
    SeqColor = 160,
    SeqActive = 161,
    SeqSelected = 162,
    SeqTextCursor = 163,
    SeqSelectedText = 164,
    EditmeshActive = 165,
    HandleVertex = 166,
    HandleVertexSelect = 167,
    HandleVertexSize = 168,
    GpWireEdit = 169,
    GpVertex = 170,
    GpVertexSelect = 171,
    GpVertexSize = 172,
    DopesheetChannelob = 173,
    DopesheetChannelsubob = 174,
    DopesheetIpoline = 175,
    DopesheetIpoconst = 176,
    DopesheetIpoother = 177,
    PreviewBack = 178,
    DrawextraEdgelen = 179,
    DrawextraEdgeang = 180,
    DrawextraFacearea = 181,
    DrawextraFaceang = 182,
    NodeGridLevels = 183,
    MarkerOutline = 184,
    Marker = 185,
    ActMarker = 186,
    SelMarker = 187,
    BundleSolid = 188,
    DisMarker = 189,
    PathBefore = 190,
    PathAfter = 191,
    PathKeyframeBefore = 192,
    PathKeyframeAfter = 193,
    CameraPath = 194,
    CameraPassepartout = 195,
    LockMarker = 196,
    StitchPreviewFace = 197,
    StitchPreviewEdge = 198,
    StitchPreviewVert = 199,
    StitchPreviewStitchable = 200,
    StitchPreviewUnstitchable = 201,
    StitchPreviewActive = 202,
    UvShadow = 203,
    Match = 204,
    SelectHighlight = 205,
    SelectActive = 206,
    SelectedObject = 207,
    ActiveObject = 208,
    EditedObject = 209,
    RowAlternate = 210,
    SkinRoot = 211,
    AnimActive = 212,
    AnimInactive = 213,
    AnimPreviewRange = 214,
    AnimSceneStripRange = 215,
    IconScene = 216,
    IconCollection = 217,
    IconObject = 218,
    IconObjectData = 219,
    IconModifier = 220,
    IconShading = 221,
    IconFolder = 222,
    IconAutokey = 223,
    IconFund = 224,
    ScrollText = 225,
    NlaTweak = 226,
    NlaTweakDupli = 227,
    NlaTrack = 228,
    NlaTransition = 229,
    NlaTransitionSel = 230,
    NlaMeta = 231,
    NlaMetaSel = 232,
    NlaSound = 233,
    NlaSoundSel = 234,
    WidgetEmboss = 235,
    WidgetTextCursor = 236,
    WidgetTextSelection = 237,
    WidgetTextHighlight = 238,
    EditorOutline = 239,
    EditorOutlineActive = 240,
    EditorBorder = 241,
    TransparentCheckerPrimary = 242,
    TransparentCheckerSecondary = 243,
    TransparentCheckerSize = 244,
    AxisX = 245,
    AxisY = 246,
    AxisZ = 247,
    AxisW = 248,
    GizmoHi = 249,
    GizmoPrimary = 250,
    GizmoSecondary = 251,
    GizmoViewAlign = 252,
    GizmoA = 253,
    GizmoB = 254,
    BackgroundType = 255,
    InfoSelected = 256,
    InfoSelectedText = 257,
    InfoErrorText = 258,
    InfoWarningText = 259,
    InfoInfoText = 260,
    InfoDebug = 261,
    InfoDebugText = 262,
    InfoProperty = 263,
    InfoPropertyText = 264,
    InfoOperator = 265,
    InfoOperatorText = 266,
    ViewOverlay = 267,
    V3DClippingBorder = 268,
    MetadataBg = 269,
    MetadataText = 270,
    Bevel = 271,
    Crease = 272,
    Seam = 273,
    Sharp = 274,
    Freestyle = 275,
}

pub const THEME_COLOR_NAMES: &[&str] = &[
    "TH_NONE",
    "TH_BLACK",
    "TH_WHITE",
    "TH_REDALERT",
    "TH_ERROR",
    "TH_WARNING",
    "TH_INFO",
    "TH_SUCCESS",
    "TH_LINK",
    "TH_THEMEUI",
    "TH_BACK",
    "TH_BACK_GRAD",
    "TH_TEXT",
    "TH_TEXT_HI",
    "TH_TAB_TEXT",
    "TH_TAB_TEXT_HI",
    "TH_TAB_ACTIVE",
    "TH_TAB_INACTIVE",
    "TH_TAB_BACK",
    "TH_TAB_OUTLINE",
    "TH_TAB_OUTLINE_ACTIVE",
    "TH_HEADER",
    "TH_PANEL_HEADER",
    "TH_PANEL_BACK",
    "TH_PANEL_SUB_BACK",
    "TH_PANEL_OUTLINE",
    "TH_PANEL_ACTIVE",
    "TH_SHADE1",
    "TH_SHADE2",
    "TH_HILITE",
    "TH_GRID",
    "TH_GRID_MAJOR",
    "TH_WIRE",
    "TH_WIRE_INNER",
    "TH_WIRE_EDIT",
    "TH_SELECT",
    "TH_ACTIVE",
    "TH_GROUP",
    "TH_GROUP_ACTIVE",
    "TH_TRANSFORM",
    "TH_VERTEX",
    "TH_VERTEX_SELECT",
    "TH_VERTEX_ACTIVE",
    "TH_VERTEX_UNREFERENCED",
    "TH_VERTEX_SIZE",
    "TH_EDGE_WIDTH",
    "TH_OUTLINE_WIDTH",
    "TH_OBCENTER_DIA",
    "TH_EDGE",
    "TH_EDGE_SELECT",
    "TH_EDGE_MODE_SELECT",
    "TH_FACE",
    "TH_FACE_SELECT",
    "TH_FACE_MODE_SELECT",
    "TH_FACE_RETOPOLOGY",
    "TH_FACE_BACK",
    "TH_FACE_FRONT",
    "TH_NORMAL",
    "TH_VNORMAL",
    "TH_LNORMAL",
    "TH_FACEDOT_SIZE",
    "TH_CFRAME",
    "TH_FRAME_BEFORE",
    "TH_FRAME_AFTER",
    "TH_TIME_SCRUB_BACKGROUND",
    "TH_TIME_SCRUB_TEXT",
    "TH_TIME_MARKER_LINE",
    "TH_TIME_MARKER_LINE_SELECTED",
    "TH_TIME_GP_KEYFRAME",
    "TH_NURB_ULINE",
    "TH_NURB_VLINE",
    "TH_NURB_SEL_ULINE",
    "TH_NURB_SEL_VLINE",
    "TH_HANDLE_FREE",
    "TH_HANDLE_AUTO",
    "TH_HANDLE_VECT",
    "TH_HANDLE_ALIGN",
    "TH_HANDLE_AUTOCLAMP",
    "TH_HANDLE_SEL_FREE",
    "TH_HANDLE_SEL_AUTO",
    "TH_HANDLE_SEL_VECT",
    "TH_HANDLE_SEL_ALIGN",
    "TH_HANDLE_SEL_AUTOCLAMP",
    "TH_SYNTAX_B",
    "TH_SYNTAX_V",
    "TH_SYNTAX_R",
    "TH_SYNTAX_C",
    "TH_SYNTAX_L",
    "TH_SYNTAX_D",
    "TH_SYNTAX_N",
    "TH_SYNTAX_S",
    "TH_LINENUMBERS",
    "TH_BONE_SOLID",
    "TH_BONE_POSE",
    "TH_BONE_POSE_ACTIVE",
    "TH_BONE_LOCKED_WEIGHT",
    "TH_STRIP",
    "TH_STRIP_SELECT",
    "TH_CHANNEL",
    "TH_CHANNEL_SELECT",
    "TH_LONGKEY",
    "TH_LONGKEY_SELECT",
    "TH_KEYTYPE_KEYFRAME",
    "TH_KEYTYPE_KEYFRAME_SELECT",
    "TH_KEYTYPE_EXTREME",
    "TH_KEYTYPE_EXTREME_SELECT",
    "TH_KEYTYPE_BREAKDOWN",
    "TH_KEYTYPE_BREAKDOWN_SELECT",
    "TH_KEYTYPE_JITTER",
    "TH_KEYTYPE_JITTER_SELECT",
    "TH_KEYTYPE_MOVEHOLD",
    "TH_KEYTYPE_MOVEHOLD_SELECT",
    "TH_KEYTYPE_GENERATED",
    "TH_KEYTYPE_GENERATED_SELECT",
    "TH_KEYBORDER",
    "TH_KEYBORDER_SELECT",
    "TH_LIGHT",
    "TH_SPEAKER",
    "TH_CAMERA",
    "TH_EMPTY",
    "TH_NODE",
    "TH_NODE_OUTLINE",
    "TH_NODE_INPUT",
    "TH_NODE_OUTPUT",
    "TH_NODE_COLOR",
    "TH_NODE_FILTER",
    "TH_NODE_VECTOR",
    "TH_NODE_TEXTURE",
    "TH_NODE_SCRIPT",
    "TH_NODE_SHADER",
    "TH_NODE_INTERFACE",
    "TH_NODE_CONVERTER",
    "TH_NODE_GROUP",
    "TH_NODE_FRAME",
    "TH_NODE_MATTE",
    "TH_NODE_DISTORT",
    "TH_NODE_GEOMETRY",
    "TH_NODE_ATTRIBUTE",
    "TH_NODE_ZONE_SIMULATION",
    "TH_NODE_ZONE_REPEAT",
    "TH_NODE_ZONE_FOREACH_GEOMETRY_ELEMENT",
    "TH_NODE_ZONE_CLOSURE",
    "TH_SIMULATED_FRAMES",
    "TH_CONSOLE_OUTPUT",
    "TH_CONSOLE_INPUT",
    "TH_CONSOLE_INFO",
    "TH_CONSOLE_ERROR",
    "TH_CONSOLE_CURSOR",
    "TH_CONSOLE_SELECT",
    "TH_SEQ_MOVIE",
    "TH_SEQ_MOVIECLIP",
    "TH_SEQ_MASK",
    "TH_SEQ_IMAGE",
    "TH_SEQ_SCENE",
    "TH_SEQ_AUDIO",
    "TH_SEQ_EFFECT",
    "TH_SEQ_TRANSITION",
    "TH_SEQ_META",
    "TH_SEQ_TEXT",
    "TH_SEQ_PREVIEW",
    "TH_SEQ_COLOR",
    "TH_SEQ_ACTIVE",
    "TH_SEQ_SELECTED",
    "TH_SEQ_TEXT_CURSOR",
    "TH_SEQ_SELECTED_TEXT",
    "TH_EDITMESH_ACTIVE",
    "TH_HANDLE_VERTEX",
    "TH_HANDLE_VERTEX_SELECT",
    "TH_HANDLE_VERTEX_SIZE",
    "TH_GP_WIRE_EDIT",
    "TH_GP_VERTEX",
    "TH_GP_VERTEX_SELECT",
    "TH_GP_VERTEX_SIZE",
    "TH_DOPESHEET_CHANNELOB",
    "TH_DOPESHEET_CHANNELSUBOB",
    "TH_DOPESHEET_IPOLINE",
    "TH_DOPESHEET_IPOCONST",
    "TH_DOPESHEET_IPOOTHER",
    "TH_PREVIEW_BACK",
    "TH_DRAWEXTRA_EDGELEN",
    "TH_DRAWEXTRA_EDGEANG",
    "TH_DRAWEXTRA_FACEAREA",
    "TH_DRAWEXTRA_FACEANG",
    "TH_NODE_GRID_LEVELS",
    "TH_MARKER_OUTLINE",
    "TH_MARKER",
    "TH_ACT_MARKER",
    "TH_SEL_MARKER",
    "TH_BUNDLE_SOLID",
    "TH_DIS_MARKER",
    "TH_PATH_BEFORE",
    "TH_PATH_AFTER",
    "TH_PATH_KEYFRAME_BEFORE",
    "TH_PATH_KEYFRAME_AFTER",
    "TH_CAMERA_PATH",
    "TH_CAMERA_PASSEPARTOUT",
    "TH_LOCK_MARKER",
    "TH_STITCH_PREVIEW_FACE",
    "TH_STITCH_PREVIEW_EDGE",
    "TH_STITCH_PREVIEW_VERT",
    "TH_STITCH_PREVIEW_STITCHABLE",
    "TH_STITCH_PREVIEW_UNSTITCHABLE",
    "TH_STITCH_PREVIEW_ACTIVE",
    "TH_UV_SHADOW",
    "TH_MATCH",
    "TH_SELECT_HIGHLIGHT",
    "TH_SELECT_ACTIVE",
    "TH_SELECTED_OBJECT",
    "TH_ACTIVE_OBJECT",
    "TH_EDITED_OBJECT",
    "TH_ROW_ALTERNATE",
    "TH_SKIN_ROOT",
    "TH_ANIM_ACTIVE",
    "TH_ANIM_INACTIVE",
    "TH_ANIM_PREVIEW_RANGE",
    "TH_ANIM_SCENE_STRIP_RANGE",
    "TH_ICON_SCENE",
    "TH_ICON_COLLECTION",
    "TH_ICON_OBJECT",
    "TH_ICON_OBJECT_DATA",
    "TH_ICON_MODIFIER",
    "TH_ICON_SHADING",
    "TH_ICON_FOLDER",
    "TH_ICON_AUTOKEY",
    "TH_ICON_FUND",
    "TH_SCROLL_TEXT",
    "TH_NLA_TWEAK",
    "TH_NLA_TWEAK_DUPLI",
    "TH_NLA_TRACK",
    "TH_NLA_TRANSITION",
    "TH_NLA_TRANSITION_SEL",
    "TH_NLA_META",
    "TH_NLA_META_SEL",
    "TH_NLA_SOUND",
    "TH_NLA_SOUND_SEL",
    "TH_WIDGET_EMBOSS",
    "TH_WIDGET_TEXT_CURSOR",
    "TH_WIDGET_TEXT_SELECTION",
    "TH_WIDGET_TEXT_HIGHLIGHT",
    "TH_EDITOR_OUTLINE",
    "TH_EDITOR_OUTLINE_ACTIVE",
    "TH_EDITOR_BORDER",
    "TH_TRANSPARENT_CHECKER_PRIMARY",
    "TH_TRANSPARENT_CHECKER_SECONDARY",
    "TH_TRANSPARENT_CHECKER_SIZE",
    "TH_AXIS_X",
    "TH_AXIS_Y",
    "TH_AXIS_Z",
    "TH_AXIS_W",
    "TH_GIZMO_HI",
    "TH_GIZMO_PRIMARY",
    "TH_GIZMO_SECONDARY",
    "TH_GIZMO_VIEW_ALIGN",
    "TH_GIZMO_A",
    "TH_GIZMO_B",
    "TH_BACKGROUND_TYPE",
    "TH_INFO_SELECTED",
    "TH_INFO_SELECTED_TEXT",
    "TH_INFO_ERROR_TEXT",
    "TH_INFO_WARNING_TEXT",
    "TH_INFO_INFO_TEXT",
    "TH_INFO_DEBUG",
    "TH_INFO_DEBUG_TEXT",
    "TH_INFO_PROPERTY",
    "TH_INFO_PROPERTY_TEXT",
    "TH_INFO_OPERATOR",
    "TH_INFO_OPERATOR_TEXT",
    "TH_VIEW_OVERLAY",
    "TH_V3D_CLIPPING_BORDER",
    "TH_METADATA_BG",
    "TH_METADATA_TEXT",
    "TH_BEVEL",
    "TH_CREASE",
    "TH_SEAM",
    "TH_SHARP",
    "TH_FREESTYLE",
];

impl ThemeColorId {
    pub fn id(self) -> i32 { self as i32 }
    pub fn name(self) -> &'static str { THEME_COLOR_NAMES[self as usize] }
    pub fn from_id(id: i32) -> Option<Self> {
        if id < 0 || id as usize >= THEME_COLOR_NAMES.len() { return None; }
        // SAFETY-free lookup via name table index; enum is contiguous from 0.
        Self::from_name(THEME_COLOR_NAMES[id as usize])
    }
    pub fn from_name(name: &str) -> Option<Self> {
        THEME_COLOR_NAMES.iter().position(|n| *n == name).map(|i| ALL[i])
    }
}
pub const ALL: &[ThemeColorId] = &[
    ThemeColorId::None,
    ThemeColorId::Black,
    ThemeColorId::White,
    ThemeColorId::Redalert,
    ThemeColorId::Error,
    ThemeColorId::Warning,
    ThemeColorId::Info,
    ThemeColorId::Success,
    ThemeColorId::Link,
    ThemeColorId::Themeui,
    ThemeColorId::Back,
    ThemeColorId::BackGrad,
    ThemeColorId::Text,
    ThemeColorId::TextHi,
    ThemeColorId::TabText,
    ThemeColorId::TabTextHi,
    ThemeColorId::TabActive,
    ThemeColorId::TabInactive,
    ThemeColorId::TabBack,
    ThemeColorId::TabOutline,
    ThemeColorId::TabOutlineActive,
    ThemeColorId::Header,
    ThemeColorId::PanelHeader,
    ThemeColorId::PanelBack,
    ThemeColorId::PanelSubBack,
    ThemeColorId::PanelOutline,
    ThemeColorId::PanelActive,
    ThemeColorId::Shade1,
    ThemeColorId::Shade2,
    ThemeColorId::Hilite,
    ThemeColorId::Grid,
    ThemeColorId::GridMajor,
    ThemeColorId::Wire,
    ThemeColorId::WireInner,
    ThemeColorId::WireEdit,
    ThemeColorId::Select,
    ThemeColorId::Active,
    ThemeColorId::Group,
    ThemeColorId::GroupActive,
    ThemeColorId::Transform,
    ThemeColorId::Vertex,
    ThemeColorId::VertexSelect,
    ThemeColorId::VertexActive,
    ThemeColorId::VertexUnreferenced,
    ThemeColorId::VertexSize,
    ThemeColorId::EdgeWidth,
    ThemeColorId::OutlineWidth,
    ThemeColorId::ObcenterDia,
    ThemeColorId::Edge,
    ThemeColorId::EdgeSelect,
    ThemeColorId::EdgeModeSelect,
    ThemeColorId::Face,
    ThemeColorId::FaceSelect,
    ThemeColorId::FaceModeSelect,
    ThemeColorId::FaceRetopology,
    ThemeColorId::FaceBack,
    ThemeColorId::FaceFront,
    ThemeColorId::Normal,
    ThemeColorId::Vnormal,
    ThemeColorId::Lnormal,
    ThemeColorId::FacedotSize,
    ThemeColorId::Cframe,
    ThemeColorId::FrameBefore,
    ThemeColorId::FrameAfter,
    ThemeColorId::TimeScrubBackground,
    ThemeColorId::TimeScrubText,
    ThemeColorId::TimeMarkerLine,
    ThemeColorId::TimeMarkerLineSelected,
    ThemeColorId::TimeGpKeyframe,
    ThemeColorId::NurbUline,
    ThemeColorId::NurbVline,
    ThemeColorId::NurbSelUline,
    ThemeColorId::NurbSelVline,
    ThemeColorId::HandleFree,
    ThemeColorId::HandleAuto,
    ThemeColorId::HandleVect,
    ThemeColorId::HandleAlign,
    ThemeColorId::HandleAutoclamp,
    ThemeColorId::HandleSelFree,
    ThemeColorId::HandleSelAuto,
    ThemeColorId::HandleSelVect,
    ThemeColorId::HandleSelAlign,
    ThemeColorId::HandleSelAutoclamp,
    ThemeColorId::SyntaxB,
    ThemeColorId::SyntaxV,
    ThemeColorId::SyntaxR,
    ThemeColorId::SyntaxC,
    ThemeColorId::SyntaxL,
    ThemeColorId::SyntaxD,
    ThemeColorId::SyntaxN,
    ThemeColorId::SyntaxS,
    ThemeColorId::Linenumbers,
    ThemeColorId::BoneSolid,
    ThemeColorId::BonePose,
    ThemeColorId::BonePoseActive,
    ThemeColorId::BoneLockedWeight,
    ThemeColorId::Strip,
    ThemeColorId::StripSelect,
    ThemeColorId::Channel,
    ThemeColorId::ChannelSelect,
    ThemeColorId::Longkey,
    ThemeColorId::LongkeySelect,
    ThemeColorId::KeytypeKeyframe,
    ThemeColorId::KeytypeKeyframeSelect,
    ThemeColorId::KeytypeExtreme,
    ThemeColorId::KeytypeExtremeSelect,
    ThemeColorId::KeytypeBreakdown,
    ThemeColorId::KeytypeBreakdownSelect,
    ThemeColorId::KeytypeJitter,
    ThemeColorId::KeytypeJitterSelect,
    ThemeColorId::KeytypeMovehold,
    ThemeColorId::KeytypeMoveholdSelect,
    ThemeColorId::KeytypeGenerated,
    ThemeColorId::KeytypeGeneratedSelect,
    ThemeColorId::Keyborder,
    ThemeColorId::KeyborderSelect,
    ThemeColorId::Light,
    ThemeColorId::Speaker,
    ThemeColorId::Camera,
    ThemeColorId::Empty,
    ThemeColorId::Node,
    ThemeColorId::NodeOutline,
    ThemeColorId::NodeInput,
    ThemeColorId::NodeOutput,
    ThemeColorId::NodeColor,
    ThemeColorId::NodeFilter,
    ThemeColorId::NodeVector,
    ThemeColorId::NodeTexture,
    ThemeColorId::NodeScript,
    ThemeColorId::NodeShader,
    ThemeColorId::NodeInterface,
    ThemeColorId::NodeConverter,
    ThemeColorId::NodeGroup,
    ThemeColorId::NodeFrame,
    ThemeColorId::NodeMatte,
    ThemeColorId::NodeDistort,
    ThemeColorId::NodeGeometry,
    ThemeColorId::NodeAttribute,
    ThemeColorId::NodeZoneSimulation,
    ThemeColorId::NodeZoneRepeat,
    ThemeColorId::NodeZoneForeachGeometryElement,
    ThemeColorId::NodeZoneClosure,
    ThemeColorId::SimulatedFrames,
    ThemeColorId::ConsoleOutput,
    ThemeColorId::ConsoleInput,
    ThemeColorId::ConsoleInfo,
    ThemeColorId::ConsoleError,
    ThemeColorId::ConsoleCursor,
    ThemeColorId::ConsoleSelect,
    ThemeColorId::SeqMovie,
    ThemeColorId::SeqMovieclip,
    ThemeColorId::SeqMask,
    ThemeColorId::SeqImage,
    ThemeColorId::SeqScene,
    ThemeColorId::SeqAudio,
    ThemeColorId::SeqEffect,
    ThemeColorId::SeqTransition,
    ThemeColorId::SeqMeta,
    ThemeColorId::SeqText,
    ThemeColorId::SeqPreview,
    ThemeColorId::SeqColor,
    ThemeColorId::SeqActive,
    ThemeColorId::SeqSelected,
    ThemeColorId::SeqTextCursor,
    ThemeColorId::SeqSelectedText,
    ThemeColorId::EditmeshActive,
    ThemeColorId::HandleVertex,
    ThemeColorId::HandleVertexSelect,
    ThemeColorId::HandleVertexSize,
    ThemeColorId::GpWireEdit,
    ThemeColorId::GpVertex,
    ThemeColorId::GpVertexSelect,
    ThemeColorId::GpVertexSize,
    ThemeColorId::DopesheetChannelob,
    ThemeColorId::DopesheetChannelsubob,
    ThemeColorId::DopesheetIpoline,
    ThemeColorId::DopesheetIpoconst,
    ThemeColorId::DopesheetIpoother,
    ThemeColorId::PreviewBack,
    ThemeColorId::DrawextraEdgelen,
    ThemeColorId::DrawextraEdgeang,
    ThemeColorId::DrawextraFacearea,
    ThemeColorId::DrawextraFaceang,
    ThemeColorId::NodeGridLevels,
    ThemeColorId::MarkerOutline,
    ThemeColorId::Marker,
    ThemeColorId::ActMarker,
    ThemeColorId::SelMarker,
    ThemeColorId::BundleSolid,
    ThemeColorId::DisMarker,
    ThemeColorId::PathBefore,
    ThemeColorId::PathAfter,
    ThemeColorId::PathKeyframeBefore,
    ThemeColorId::PathKeyframeAfter,
    ThemeColorId::CameraPath,
    ThemeColorId::CameraPassepartout,
    ThemeColorId::LockMarker,
    ThemeColorId::StitchPreviewFace,
    ThemeColorId::StitchPreviewEdge,
    ThemeColorId::StitchPreviewVert,
    ThemeColorId::StitchPreviewStitchable,
    ThemeColorId::StitchPreviewUnstitchable,
    ThemeColorId::StitchPreviewActive,
    ThemeColorId::UvShadow,
    ThemeColorId::Match,
    ThemeColorId::SelectHighlight,
    ThemeColorId::SelectActive,
    ThemeColorId::SelectedObject,
    ThemeColorId::ActiveObject,
    ThemeColorId::EditedObject,
    ThemeColorId::RowAlternate,
    ThemeColorId::SkinRoot,
    ThemeColorId::AnimActive,
    ThemeColorId::AnimInactive,
    ThemeColorId::AnimPreviewRange,
    ThemeColorId::AnimSceneStripRange,
    ThemeColorId::IconScene,
    ThemeColorId::IconCollection,
    ThemeColorId::IconObject,
    ThemeColorId::IconObjectData,
    ThemeColorId::IconModifier,
    ThemeColorId::IconShading,
    ThemeColorId::IconFolder,
    ThemeColorId::IconAutokey,
    ThemeColorId::IconFund,
    ThemeColorId::ScrollText,
    ThemeColorId::NlaTweak,
    ThemeColorId::NlaTweakDupli,
    ThemeColorId::NlaTrack,
    ThemeColorId::NlaTransition,
    ThemeColorId::NlaTransitionSel,
    ThemeColorId::NlaMeta,
    ThemeColorId::NlaMetaSel,
    ThemeColorId::NlaSound,
    ThemeColorId::NlaSoundSel,
    ThemeColorId::WidgetEmboss,
    ThemeColorId::WidgetTextCursor,
    ThemeColorId::WidgetTextSelection,
    ThemeColorId::WidgetTextHighlight,
    ThemeColorId::EditorOutline,
    ThemeColorId::EditorOutlineActive,
    ThemeColorId::EditorBorder,
    ThemeColorId::TransparentCheckerPrimary,
    ThemeColorId::TransparentCheckerSecondary,
    ThemeColorId::TransparentCheckerSize,
    ThemeColorId::AxisX,
    ThemeColorId::AxisY,
    ThemeColorId::AxisZ,
    ThemeColorId::AxisW,
    ThemeColorId::GizmoHi,
    ThemeColorId::GizmoPrimary,
    ThemeColorId::GizmoSecondary,
    ThemeColorId::GizmoViewAlign,
    ThemeColorId::GizmoA,
    ThemeColorId::GizmoB,
    ThemeColorId::BackgroundType,
    ThemeColorId::InfoSelected,
    ThemeColorId::InfoSelectedText,
    ThemeColorId::InfoErrorText,
    ThemeColorId::InfoWarningText,
    ThemeColorId::InfoInfoText,
    ThemeColorId::InfoDebug,
    ThemeColorId::InfoDebugText,
    ThemeColorId::InfoProperty,
    ThemeColorId::InfoPropertyText,
    ThemeColorId::InfoOperator,
    ThemeColorId::InfoOperatorText,
    ThemeColorId::ViewOverlay,
    ThemeColorId::V3DClippingBorder,
    ThemeColorId::MetadataBg,
    ThemeColorId::MetadataText,
    ThemeColorId::Bevel,
    ThemeColorId::Crease,
    ThemeColorId::Seam,
    ThemeColorId::Sharp,
    ThemeColorId::Freestyle,
];

use std::collections::BTreeMap;

/// Stand-in for `bTheme`: RGBA byte colors per (spacetype, colorid),
/// spacetype 0 = common/UI colors, plus scalar theme values.
#[derive(Clone, Debug, Default)]
pub struct ThemePalette {
    pub colors: BTreeMap<(i32, i32), [u8; 4]>,
    pub values: BTreeMap<(i32, i32), i32>,
    pub menu_shadow_width: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BThemeState { pub theme_name: String, pub spacetype: i32, pub regionid: i32 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThemeAction {
    FrameBufferClear { colorid: i32 },
    ThemeSet { spacetype: i32, regionid: i32 },
    ThemeStore,
    ThemeRestore { spacetype: i32, regionid: i32 },
}

/// Current theme + active space/region, mirroring `ui::theme` globals.
#[derive(Clone, Debug, Default)]
pub struct Theme {
    pub palette: ThemePalette,
    pub theme_name: String,
    pub spacetype: i32,
    pub regionid: i32,
    pub actions: Vec<ThemeAction>,
}

fn clamp_u8(v: i32) -> u8 { v.clamp(0, 255) as u8 }
fn shade_channel(c: u8, offset: i32) -> u8 { clamp_u8(c as i32 + offset) }
fn blend_channel(a: u8, b: u8, fac: f32) -> u8 {
    clamp_u8((a as f32 * (1.0 - fac) + b as f32 * fac).round() as i32)
}

impl Theme {
    pub fn theme_set(&mut self, spacetype: i32, regionid: i32) {
        self.spacetype = spacetype; self.regionid = regionid;
        self.actions.push(ThemeAction::ThemeSet { spacetype, regionid });
    }
    pub fn theme_get(&self) -> &str { &self.theme_name }
    pub fn theme_store(&mut self) -> BThemeState {
        self.actions.push(ThemeAction::ThemeStore);
        BThemeState { theme_name: self.theme_name.clone(),
                      spacetype: self.spacetype, regionid: self.regionid }
    }
    pub fn theme_restore(&mut self, state: &BThemeState) {
        self.theme_name = state.theme_name.clone();
        self.spacetype = state.spacetype; self.regionid = state.regionid;
        self.actions.push(ThemeAction::ThemeRestore { spacetype: state.spacetype, regionid: state.regionid });
    }
    pub fn get_menu_shadow_width(&self) -> i32 { self.palette.menu_shadow_width }
    pub fn frame_buffer_clear(&mut self, colorid: i32) {
        self.actions.push(ThemeAction::FrameBufferClear { colorid });
    }

    fn raw(&self, spacetype: i32, colorid: i32) -> [u8; 4] {
        if colorid == TH_UNDEFINED { return [0, 0, 0, 0]; }
        self.palette.colors.get(&(spacetype, colorid))
            .or_else(|| self.palette.colors.get(&(0, colorid)))
            .copied().unwrap_or([0, 0, 0, 255])
    }
    pub fn get_value(&self, colorid: i32) -> i32 { self.get_value_type(colorid, self.spacetype) }
    pub fn get_value_f(&self, colorid: i32) -> f32 { self.get_value(colorid) as f32 }
    pub fn get_value_type(&self, colorid: i32, spacetype: i32) -> i32 {
        self.palette.values.get(&(spacetype, colorid))
            .or_else(|| self.palette.values.get(&(0, colorid))).copied().unwrap_or(0)
    }
    pub fn get_value_type_f(&self, colorid: i32, spacetype: i32) -> f32 {
        self.get_value_type(colorid, spacetype) as f32
    }

    pub fn get_color_4ubv(&self, colorid: i32) -> [u8; 4] { self.raw(self.spacetype, colorid) }
    pub fn get_color_3ubv(&self, colorid: i32) -> [u8; 3] {
        let c = self.get_color_4ubv(colorid); [c[0], c[1], c[2]]
    }
    pub fn get_color_type_4ubv(&self, colorid: i32, spacetype: i32) -> [u8; 4] {
        self.raw(spacetype, colorid)
    }
    pub fn get_color_type_3ubv(&self, colorid: i32, spacetype: i32) -> [u8; 3] {
        let c = self.get_color_type_4ubv(colorid, spacetype); [c[0], c[1], c[2]]
    }
    pub fn get_color_4fv(&self, colorid: i32) -> [f32; 4] { ubv_to_fv(self.get_color_4ubv(colorid)) }
    pub fn get_color_3fv(&self, colorid: i32) -> [f32; 3] {
        let c = self.get_color_4fv(colorid); [c[0], c[1], c[2]]
    }
    pub fn get_color_type_4fv(&self, colorid: i32, spacetype: i32) -> [f32; 4] {
        ubv_to_fv(self.get_color_type_4ubv(colorid, spacetype))
    }
    pub fn get_color_type_3fv(&self, colorid: i32, spacetype: i32) -> [f32; 3] {
        let c = self.get_color_type_4fv(colorid, spacetype); [c[0], c[1], c[2]]
    }
    /// Color pointer for theme-editor buttons; `None` when unset.
    pub fn get_color_ptr(&self, spacetype: i32, colorid: i32) -> Option<[u8; 4]> {
        self.palette.colors.get(&(spacetype, colorid)).copied()
    }
    /// Monochrome icon color; false when the id has no icon color.
    pub fn get_icon_color_4ubv(&self, colorid: i32) -> Option<[u8; 4]> {
        // Icon colors live in the common (spacetype 0) table upstream.
        self.palette.colors.get(&(0, colorid)).copied()
    }

    pub fn get_color_shade_3ubv(&self, colorid: i32, offset: i32) -> [u8; 3] {
        shade_3ubv(self.get_color_3ubv(colorid), offset)
    }
    pub fn get_color_shade_4ubv(&self, colorid: i32, offset: i32) -> [u8; 4] {
        let c = self.get_color_4ubv(colorid);
        [shade_channel(c[0], offset), shade_channel(c[1], offset), shade_channel(c[2], offset), c[3]]
    }
    pub fn get_color_shade_3fv(&self, colorid: i32, offset: i32) -> [f32; 3] {
        let c = self.get_color_shade_3ubv(colorid, offset);
        [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
    }
    pub fn get_color_shade_4fv(&self, colorid: i32, offset: i32) -> [f32; 4] {
        ubv_to_fv(self.get_color_shade_4ubv(colorid, offset))
    }
    pub fn get_color_shade_alpha_4ubv(&self, colorid: i32, col_offset: i32, alpha_offset: i32) -> [u8; 4] {
        let mut c = self.get_color_shade_4ubv(colorid, col_offset);
        c[3] = shade_channel(c[3], alpha_offset);
        c
    }
    pub fn get_color_shade_alpha_4fv(&self, colorid: i32, col_offset: i32, alpha_offset: i32) -> [f32; 4] {
        ubv_to_fv(self.get_color_shade_alpha_4ubv(colorid, col_offset, alpha_offset))
    }

    pub fn get_color_blend_3ubv(&self, id1: i32, id2: i32, fac: f32) -> [u8; 3] {
        blend_3ubv(self.get_color_3ubv(id1), self.get_color_3ubv(id2), fac)
    }
    pub fn get_color_blend_3f(&self, id1: i32, id2: i32, fac: f32) -> [f32; 3] {
        let c = self.get_color_blend_3ubv(id1, id2, fac);
        [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
    }
    pub fn get_color_blend_4f(&self, id1: i32, id2: i32, fac: f32) -> [f32; 4] {
        let a = self.get_color_4ubv(id1); let b = self.get_color_4ubv(id2);
        ubv_to_fv([blend_channel(a[0], b[0], fac), blend_channel(a[1], b[1], fac),
                   blend_channel(a[2], b[2], fac), blend_channel(a[3], b[3], fac)])
    }
    pub fn get_color_blend_shade_3ubv(&self, id1: i32, id2: i32, fac: f32, offset: i32) -> [u8; 3] {
        shade_3ubv(self.get_color_blend_3ubv(id1, id2, fac), offset)
    }
    pub fn get_color_blend_shade_3fv(&self, id1: i32, id2: i32, fac: f32, offset: i32) -> [f32; 3] {
        let c = self.get_color_blend_shade_3ubv(id1, id2, fac, offset);
        [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
    }
    pub fn get_color_blend_shade_4fv(&self, id1: i32, id2: i32, fac: f32, offset: i32) -> [f32; 4] {
        let c = self.get_color_blend_shade_3ubv(id1, id2, fac, offset);
        [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0]
    }
}

pub fn ubv_to_fv(c: [u8; 4]) -> [f32; 4] {
    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, c[3] as f32 / 255.0]
}
pub fn shade_3ubv(cp: [u8; 3], offset: i32) -> [u8; 3] {
    [shade_channel(cp[0], offset), shade_channel(cp[1], offset), shade_channel(cp[2], offset)]
}
pub fn blend_3ubv(a: [u8; 3], b: [u8; 3], fac: f32) -> [u8; 3] {
    [blend_channel(a[0], b[0], fac), blend_channel(a[1], b[1], fac), blend_channel(a[2], b[2], fac)]
}
pub fn blend_shade_3ubv(cp1: [u8; 3], cp2: [u8; 3], fac: f32, offset: i32) -> [u8; 3] {
    shade_3ubv(blend_3ubv(cp1, cp2, fac), offset)
}
/// Blend float colors, offsetting only alpha.
pub fn get_color_blend_alpha_4fv(cp1: [f32; 4], cp2: [f32; 4], fac: f32, alpha_offset: f32) -> [f32; 4] {
    let mut out = [0.0; 4];
    for i in 0..4 { out[i] = cp1[i] * (1.0 - fac) + cp2[i] * fac; }
    out[3] = (out[3] + alpha_offset).clamp(0.0, 1.0);
    out
}
/// Axis-tinted color: keep the axis channel, dim the others.
pub fn make_axis_color(col: [u8; 3], axis: char) -> [u8; 3] {
    let keep = match axis { 'x' | 'X' => 0, 'y' | 'Y' => 1, 'z' | 'Z' => 2, _ => return col };
    let mut out = col;
    for i in 0..3 { if i != keep { out[i] = (col[i] as f32 * 0.4) as u8; } }
    out
}
/// In-place blend toward a state color.
pub fn color_blend_3ubv_3ubv(col: &mut [u8; 3], col_state: [u8; 3], fac: f32) {
    *col = blend_3ubv(*col, col_state, fac);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn theme() -> Theme {
        let mut t = Theme::default();
        t.palette.colors.insert((0, ThemeColorId::Back.id()), [64, 64, 64, 255]);
        t.palette.colors.insert((0, ThemeColorId::Text.id()), [255, 255, 255, 255]);
        t.palette.values.insert((0, ThemeColorId::VertexSize.id()), 3);
        t
    }
    #[test]
    fn ids_and_names_roundtrip() {
        assert_eq!(ThemeColorId::None.id(), 0);
        assert_eq!(ThemeColorId::from_name("TH_REDALERT"), Some(ThemeColorId::Redalert));
        assert_eq!(ThemeColorId::Redalert.name(), "TH_REDALERT");
        assert_eq!(ThemeColorId::from_id(-1), None);
        assert_eq!(ALL.len(), THEME_COLOR_NAMES.len());
    }
    #[test]
    fn blend_and_shade() {
        let t = theme();
        assert_eq!(t.get_color_blend_3ubv(ThemeColorId::Back.id(), ThemeColorId::Text.id(), 0.0),
                   [64, 64, 64]);
        assert_eq!(t.get_color_shade_3ubv(ThemeColorId::Back.id(), 10), [74, 74, 74]);
        assert_eq!(t.get_value(ThemeColorId::VertexSize.id()), 3);
        assert_eq!(make_axis_color([100, 100, 100], 'x'), [100, 40, 40]);
        let mut c = [0, 0, 0];
        color_blend_3ubv_3ubv(&mut c, [255, 255, 255], 1.0);
        assert_eq!(c, [255, 255, 255]);
    }
    #[test]
    fn store_restore() {
        let mut t = theme();
        t.theme_set(5, 2);
        let state = t.theme_store();
        t.theme_set(1, 1);
        t.theme_restore(&state);
        assert_eq!((t.spacetype, t.regionid), (5, 2));
    }
}
