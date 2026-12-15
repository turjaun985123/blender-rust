// Rust equivalent of upstream `wm_operators.cc`: operator API helpers
// (idnames, pystrings, context paths, properties, last-properties),
// generic invoke/modal helpers, popups/dialogs, the WM operator
// definitions and registration/keymap tables, radial control, redraw
// timer, previews, and RNA ID enum item functions — over stand-in
// records. UI/GPU/GHOST/RNA/Python effects are recorded actions.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_operators.cc";
pub const ORIGINAL_LINES: u32 = 4835;
pub const STATUS: &str = "written-partial: UI popup/block drawing, GPU radial-control painting, GHOST console, RNA/Python property rendering, undo and preview rendering recorded or table-driven";

pub const OP_MAX_TYPENAME: usize = 64;
pub const OP_BL_SEP: &str = "_OT_";
pub const OP_BL_SEP_LEN: usize = 4;
pub const OP_PY_SEP_LEN: usize = 1;
pub const OP_MAX_PY_IDNAME: usize = OP_MAX_TYPENAME - OP_BL_SEP_LEN + OP_PY_SEP_LEN - 1;
pub const UNDOCUMENTED_OPERATOR_TIP: &str = "(undocumented operator)";
pub const BKE_ST_MAXNAME: usize = 64;
pub const FILE_MAX: usize = 1024;
pub const MAX_ID_NAME: usize = 258;
pub const NC_WINDOW: u32 = 2 << 24;

pub const OPERATOR_RUNNING_MODAL: u32 = 1 << 0;
pub const OPERATOR_CANCELLED: u32 = 1 << 1;
pub const OPERATOR_FINISHED: u32 = 1 << 2;
pub const OPERATOR_PASS_THROUGH: u32 = 1 << 3;
pub const OPERATOR_HANDLED: u32 = 1 << 4;
pub const OPERATOR_INTERFACE: u32 = 1 << 5;
pub const OP_IS_INVOKE: u32 = 1 << 0;
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_BLOCKING: u32 = 1 << 2;
pub const OPTYPE_MACRO: u32 = 1 << 3;
pub const OPTYPE_INTERNAL: u32 = 1 << 8;
pub const KM_PRESS: i16 = 1;
pub const KM_RELEASE: i16 = 2;
pub const LEFTMOUSE: i32 = 0x0001;
pub const RIGHTMOUSE: i32 = 0x0003;
pub const MOUSEMOVE: i32 = 0x0004;
pub const INBETWEEN_MOUSEMOVE: i32 = 0x0011;
pub const WM_IME_COMPOSITE_START: i32 = 0x0016;
pub const WM_IME_COMPOSITE_EVENT: i32 = 0x0018;
pub const WM_IME_COMPOSITE_END: i32 = 0x0019;
pub const EVT_PADENTER: i32 = 0x00a3;
pub const EVT_LEFTCTRLKEY: i32 = 0x00d4;
pub const EVT_RIGHTCTRLKEY: i32 = 0x00d7;
pub const EVT_RIGHTSHIFTKEY: i32 = 0x00d8;
pub const EVT_LEFTSHIFTKEY: i32 = 0x00d9;
pub const EVT_ESCKEY: i32 = 0x00da;
pub const EVT_RETKEY: i32 = 0x00dc;
pub const EVT_SPACEKEY: i32 = 0x00dd;
pub const SPACE_EMPTY: i16 = 0;
pub const SPACE_VIEW3D: i16 = 1;
pub const SPACE_GRAPH: i16 = 2;
pub const SPACE_IMAGE: i16 = 6;
pub const SPACE_SEQ: i16 = 8;
pub const SPACE_TEXT: i16 = 9;
pub const SPACE_ACTION: i16 = 12;
pub const SPACE_NLA: i16 = 13;
pub const SPACE_NODE: i16 = 16;
pub const SPACE_CONSOLE: i16 = 18;
pub const SPACE_CLIP: i16 = 20;
pub const SPACE_FILE: i16 = 5;
pub const RGN_TYPE_WINDOW: i16 = 0;
pub const SPACE_TYPE_ANY: i16 = -1;
pub const RGN_TYPE_ANY: i16 = -1;
pub const USER_REDUCE_MOTION: u32 = 1 << 1;
pub const USER_GLOBALUNDO: u32 = 1 << 13;
pub const USER_SAVE_PROMPT: u32 = 1 << 30;
pub const SCREENNORMAL: i32 = 0;
pub const SCREENFULL: i32 = 2;
pub const PROP_SKIP_SAVE: u32 = 1 << 28;
pub const PROP_SKIP_PRESET: u32 = 1 << 11;
pub const IDP_FLAG_GHOST: u32 = 1 << 7;

#[derive(Clone, Debug, PartialEq)]
pub enum PropValue {
    Bool(bool),
    Int(i32),
    Float(f32),
    Str(String),
    Enum(i32),
    Pointer(Option<Box<Properties>>),
    Collection(Vec<Properties>),
}
pub type Properties = Vec<(String, PropValue)>;

pub fn prop_get<'a>(props: &'a Properties, id: &str) -> Option<&'a PropValue> {
    props.iter().find(|(k, _)| k == id).map(|(_, v)| v)
}
pub fn prop_set(props: &mut Properties, id: &str, value: PropValue) {
    match props.iter_mut().find(|(k, _)| k == id) {
        Some(e) => e.1 = value,
        None => props.push((id.to_string(), value)),
    }
}
pub fn prop_bool(props: &Properties, id: &str) -> bool {
    matches!(prop_get(props, id), Some(PropValue::Bool(true)))
}
pub fn prop_int(props: &Properties, id: &str) -> i32 {
    match prop_get(props, id) {
        Some(PropValue::Int(v)) | Some(PropValue::Enum(v)) => *v,
        _ => 0,
    }
}
pub fn prop_str<'a>(props: &'a Properties, id: &str) -> &'a str {
    match prop_get(props, id) {
        Some(PropValue::Str(s)) => s,
        _ => "",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub kind: &'static str,
    pub default: Option<PropValue>,
    pub range: Option<(f64, f64)>,
    pub soft_range: Option<(f64, f64)>,
    pub items: &'static [EnumItem],
    pub hidden: bool,
    pub skip_save: bool,
    pub skip_preset: bool,
    pub maxlength: Option<usize>,
    pub search: bool,
}
impl PropDef {
    pub const fn new(identifier: &'static str, label: &'static str, kind: &'static str) -> Self {
        Self {
            identifier,
            label,
            description: "",
            kind,
            default: None,
            range: None,
            soft_range: None,
            items: &[],
            hidden: false,
            skip_save: false,
            skip_preset: false,
            maxlength: None,
            search: false,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}
pub const fn enum_item(
    value: i32,
    identifier: &'static str,
    name: &'static str,
    description: &'static str,
) -> EnumItem {
    EnumItem { value, identifier, name, description }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub exec: Option<&'static str>,
    pub invoke: Option<&'static str>,
    pub modal: Option<&'static str>,
    pub cancel: Option<&'static str>,
    pub poll: Option<&'static str>,
    pub ui: Option<&'static str>,
    pub check: Option<&'static str>,
    pub get_name: Option<&'static str>,
    pub get_description: Option<&'static str>,
    pub prop: Option<&'static str>,
    pub props: Vec<PropDef>,
    pub last_properties: Option<Properties>,
    pub macro_subs: Vec<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Operator {
    pub idname: String,
    pub type_flag: u32,
    pub flag: u32,
    pub properties: Properties,
    pub macro_ops: Vec<Operator>,
    pub reports: Vec<(bool, String)>,
    pub customdata_int: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum OpAction {
    Report { error: bool, message: String },
    LogError(String),
    Exec { idname: String },
    CallNotest { idname: String },
    CallEx { idname: String },
    AddModalHandler,
    AddFileselect,
    PopupMenu { title: String, op: String, prop: String },
    EnumSearchPopup { op: String },
    SearchPopup { kind: &'static str, size: [i32; 2], single_menu: String },
    PopupBlock { kind: &'static str, width: i32 },
    ConfirmDialog(Box<OpPopUp>),
    RedoPopup,
    Notifier { note: u32 },
    ScreenRefresh,
    ExitScheduleDelayed,
    QuitPrompt,
    ConsoleToggle,
    CursorWait { on: bool },
    ProgressSet { progress: f32 },
    ProgressClear,
    WorkspaceStatus { text: Option<String> },
    AreaStatusText { text: Option<String> },
    TagRedrawRegion,
    UndoPush { name: String },
    UndoRepeat,
    UndoPushOp,
    RegisterOperator,
    RepeatOperator,
    FreeOperator,
    MakeDrawable,
    DrawRegionTest,
    DrawUpdate,
    SceneGraphUpdate,
    UndoPop,
    UndoRedo,
    RefreshWmDepsgraph,
    IconRenderId { id: String, size: &'static str },
    PreviewClear { id: String },
    MemStatsPrint,
    DocViewManual { doc_id: String },
    PropertyUpdate { path: String },
    CursorOverlayActivate { space: i16, region: i16 },
    CursorOverlayEnd,
}

fn trunc(s: &str, max: usize) -> String {
    s.chars().take(max.saturating_sub(1)).collect()
}

/* Idnames. */
pub fn operator_py_idname(src: &str) -> String {
    if let Some(sep) = src.find(OP_BL_SEP) {
        let mut out = src[..sep].to_ascii_lowercase();
        out.push('.');
        out.push_str(&src[sep + OP_BL_SEP_LEN..]);
        return trunc(&out, OP_MAX_TYPENAME);
    }
    trunc(src, OP_MAX_TYPENAME)
}
pub fn operator_bl_idname(src: &str) -> String {
    if let Some(sep) = src.find('.') {
        if src.len() <= OP_MAX_PY_IDNAME {
            let mut out = src[..sep].to_ascii_uppercase();
            out.push_str(OP_BL_SEP);
            out.push_str(&src[sep + 1..]);
            return out;
        }
    }
    trunc(src, OP_MAX_TYPENAME)
}
pub fn operator_bl_idname_is_valid(idname: &str) -> bool {
    let Some(sep) = idname.find(OP_BL_SEP) else { return false };
    if sep == 0 || sep + OP_BL_SEP_LEN >= idname.len() {
        return false;
    }
    idname[..sep].chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && idname[sep + OP_BL_SEP_LEN..]
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}
fn idname_ok_or_report(
    reports: &mut Vec<(bool, String)>,
    idname: &str,
    error_prefix: &str,
) -> bool {
    let mut dot = 0;
    for (i, ch) in idname.chars().enumerate() {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' {
        } else if ch == '.' {
            if i == 0 || i + 1 == idname.len() {
                reports.push((true, format!("{error_prefix}Invalid character at position {i}")));
                return false;
            }
            dot += 1;
        } else {
            reports.push((true, format!("{error_prefix}Invalid character at position {i}")));
            return false;
        }
    }
    if idname.len() > OP_MAX_PY_IDNAME {
        reports.push((
            true,
            format!("{error_prefix}Identifier too long, maximum length is {OP_MAX_PY_IDNAME}"),
        ));
        return false;
    }
    if dot != 1 {
        reports.push((true, format!("{error_prefix}Must contain 1 '.' character")));
        return false;
    }
    true
}
pub fn operator_py_idname_ok_or_report(
    reports: &mut Vec<(bool, String)>,
    classname: &str,
    idname: &str,
) -> bool {
    let prefix = format!("Registering operator class '{classname}', invalid bl_idname '{idname}', ");
    idname_ok_or_report(reports, idname, &prefix)
}
pub fn operator_idname_ok_or_report(reports: &mut Vec<(bool, String)>, idname: &str) -> bool {
    idname_ok_or_report(reports, idname, "")
}

/* Pystring. */
pub fn operator_pystring_ex(
    ot_idname: &str,
    macro_args: Option<&[(String, String)]>,
    keywords: &str,
) -> String {
    let mut out = format!("bpy.ops.{}(", operator_py_idname(ot_idname));
    match macro_args {
        Some(subs) => {
            for (i, (idname, args)) in subs.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(idname);
                out.push('=');
                out.push_str(args);
            }
        }
        None => out.push_str(keywords),
    }
    out.push(')');
    out
}
/// Upstream note: the two `std::string::find` calls pass `(pos, char)`,
/// which selects `find(char, pos)` — the searched character is the position
/// value and the position is `')'`/`','`. That literal behaviour is kept.
pub fn operator_pystring_abbreviate(s: &str, str_len_max: i32) -> String {
    let bytes = s.as_bytes();
    let Some(parens_start) = s.find('(') else { return s.to_string() };
    let find_char_from = |ch: u8, from: usize| -> Option<usize> {
        bytes.iter().skip(from).position(|&b| b == ch).map(|p| p + from)
    };
    let Some(parens_end) = find_char_from((parens_start + 1) as u8, b')' as usize) else {
        return s.to_string();
    };
    let parens_len = parens_end as i32 - parens_start as i32;
    if parens_len <= str_len_max {
        return s.to_string();
    }
    let Some(comma_first) = find_char_from(parens_start as u8, b',' as usize) else {
        return s.to_string();
    };
    let end_str = " ... )";
    let new_str_len = (comma_first - parens_start) + 1;
    if s.len() < new_str_len + parens_start + end_str.len() + 1 {
        return s.to_string();
    }
    format!("{}{}", &s[..comma_first], end_str)
}

/* Context path resolution. */
#[derive(Clone, Debug, Default)]
pub struct ContextPtr {
    pub owner_id_type: Option<&'static str>,
    pub owner_matches: Vec<&'static str>,
    /// Direct data-pointer matches: member -> matches.
    pub data_matches: Vec<(&'static str, bool)>,
    pub space_type: Option<i16>,
    pub mode: i32,
    pub can_have_animdata: bool,
    pub armature_has_edit_bones: bool,
    pub is_id_struct: bool,
    pub data_path_from_id: Option<String>,
}
impl ContextPtr {
    fn data_match(&self, member: &str) -> bool {
        self.data_matches.iter().any(|(m, ok)| *m == member && *ok)
    }
    fn owner_match(&self, member: &str) -> bool {
        self.owner_matches.contains(&member)
    }
}
pub const CTX_MODE_SCULPT: i32 = 11;
pub const CTX_MODE_PAINT_WEIGHT: i32 = 12;
pub const CTX_MODE_PAINT_VERTEX: i32 = 13;
pub const CTX_MODE_PAINT_TEXTURE: i32 = 14;
pub const CTX_MODE_SCULPT_CURVES: i32 = 22;
pub const CTX_MODE_PAINT_GREASE_PENCIL: i32 = 23;
pub const CTX_MODE_SCULPT_GREASE_PENCIL: i32 = 24;
pub const CTX_MODE_WEIGHT_GREASE_PENCIL: i32 = 25;
pub const CTX_MODE_VERTEX_GREASE_PENCIL: i32 = 26;

pub fn context_member_from_ptr(ptr: &ContextPtr) -> Option<(&'static str, bool)> {
    if ptr.owner_id_type.is_none() {
        return None;
    }
    if ptr.can_have_animdata {
        for member in ["active_nla_track", "active_nla_strip"] {
            if ptr.data_match(member) {
                return Some((member, false));
            }
        }
    }
    match ptr.owner_id_type.unwrap() {
        "ID_SCE" => {
            if ptr.data_match("active_strip") {
                return Some(("active_strip", false));
            }
            if ptr.owner_match("scene") {
                return Some(("scene", true));
            }
        }
        "ID_OB" => {
            if ptr.data_match("active_pose_bone") {
                return Some(("active_pose_bone", false));
            }
            if ptr.owner_match("object") {
                return Some(("object", true));
            }
        }
        // Object-data ID types (OB_DATA_SUPPORT_ID_CASE).
        "ID_ME" | "ID_CU_LEGACY" | "ID_MB" | "ID_AR" | "ID_LT" | "ID_LA" | "ID_CA"
        | "ID_SPK" | "ID_LP" | "ID_CV" | "ID_PT" | "ID_VO" | "ID_GP" => {
            if ptr.owner_id_type == Some("ID_AR") && ptr.data_match("active_bone") {
                return Some(("active_bone", false));
            }
            if ptr.owner_match("object.data") {
                return Some(("object.data", true));
            }
        }
        "ID_MA" => {
            if ptr.owner_match("object.active_material") {
                return Some(("object.active_material", true));
            }
        }
        "ID_WO" => {
            if ptr.owner_match("scene.world") {
                return Some(("scene.world", true));
            }
        }
        "ID_SCR" => {
            if ptr.owner_match("screen") {
                return Some(("screen", true));
            }
            for member in ["area", "region", "space_data"] {
                if ptr.data_match(member) {
                    return Some((member, false));
                }
            }
            let members: &[&str] = match ptr.space_type {
                Some(SPACE_VIEW3D) => {
                    &["space_data.overlay", "space_data.shading", "space_data.region_3d"]
                }
                Some(SPACE_GRAPH) | Some(SPACE_NLA) | Some(SPACE_ACTION) => {
                    &["space_data.dopesheet"]
                }
                Some(SPACE_FILE) => &["space_data.params"],
                Some(SPACE_IMAGE) => &["space_data.overlay", "space_data.uv_editor"],
                Some(SPACE_NODE) | Some(SPACE_CLIP) => &["space_data.overlay"],
                Some(SPACE_SEQ) => &[
                    "space_data.preview_overlay",
                    "space_data.timeline_overlay",
                    "space_data.cache_overlay",
                ],
                _ => &[],
            };
            for member in members {
                if ptr.data_match(member) {
                    return Some((member, false));
                }
            }
        }
        "ID_BR" => {
            if ptr.space_type == Some(SPACE_IMAGE) {
                return Some(("tool_settings.image_paint.brush", true));
            }
            let member = match ptr.mode {
                CTX_MODE_PAINT_GREASE_PENCIL => "tool_settings.gpencil_paint.brush",
                CTX_MODE_SCULPT_GREASE_PENCIL => "tool_settings.gpencil_sculpt_paint.brush",
                CTX_MODE_WEIGHT_GREASE_PENCIL => "tool_settings.gpencil_weight_paint.brush",
                CTX_MODE_VERTEX_GREASE_PENCIL => "tool_settings.gpencil_vertex_paint.brush",
                CTX_MODE_SCULPT => "tool_settings.sculpt.brush",
                CTX_MODE_PAINT_WEIGHT => "tool_settings.weight_paint.brush",
                CTX_MODE_PAINT_VERTEX => "tool_settings.vertex_paint.brush",
                CTX_MODE_PAINT_TEXTURE => "tool_settings.image_paint.brush",
                CTX_MODE_SCULPT_CURVES => "tool_settings.curves_sculpt.brush",
                _ => return None,
            };
            return Some((member, true));
        }
        _ => {}
    }
    None
}
pub fn context_path_resolve_property_full(
    ptr: &ContextPtr,
    prop_str: Option<&str>,
) -> Option<String> {
    let (member, is_id) = context_member_from_ptr(ptr)?;
    if is_id && !ptr.is_id_struct {
        let data_path = ptr.data_path_from_id.as_ref()?;
        return Some(match prop_str {
            Some(p) if p.starts_with('[') => format!("{member}.{data_path}{p}"),
            Some(p) => format!("{member}.{data_path}.{p}"),
            None => format!("{member}.{data_path}"),
        });
    }
    Some(match prop_str {
        Some(p) if p.starts_with('[') => format!("{member}{p}"),
        Some(p) => format!("{member}.{p}"),
        None => member.to_string(),
    })
}
pub fn context_path_resolve_full(ptr: &ContextPtr) -> Option<String> {
    context_path_resolve_property_full(ptr, None)
}
pub fn prop_pystring_assign(
    has_context: bool,
    ptr: &ContextPtr,
    prop_str: Option<&str>,
    fallback_full_path: Option<&str>,
    rhs: &str,
) -> Option<String> {
    let lhs = if has_context {
        context_path_resolve_property_full(ptr, prop_str)
            .map(|p| format!("bpy.context.{p}"))
    } else {
        None
    }
    .or_else(|| fallback_full_path.map(str::to_string))?;
    Some(format!("{lhs} = {rhs}"))
}

/* Operator properties lifecycle. */
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorPropertiesPtr {
    pub owner_is_window_manager: bool,
    pub ot_idname: Option<String>,
    pub data: Option<Properties>,
}
pub fn properties_create_ptr(ot: &OperatorType, has_wm: bool) -> OperatorPropertiesPtr {
    OperatorPropertiesPtr {
        owner_is_window_manager: has_wm,
        ot_idname: Some(ot.idname.to_string()),
        data: None,
    }
}
pub fn properties_create(
    opstring: &str,
    known: &[OperatorType],
    has_wm: bool,
) -> OperatorPropertiesPtr {
    match known.iter().find(|ot| ot.idname == operator_bl_idname(opstring)) {
        Some(ot) => properties_create_ptr(ot, has_wm),
        None => OperatorPropertiesPtr {
            owner_is_window_manager: has_wm,
            ot_idname: None,
            data: None,
        },
    }
}
pub fn properties_alloc(
    ptr: &mut Option<OperatorPropertiesPtr>,
    properties: &mut Option<Properties>,
    opstring: &str,
    known: &[OperatorType],
    has_wm: bool,
) {
    if properties.is_none() {
        *properties = Some(Vec::new()); // group "wmOpItemProp"
    }
    if ptr.is_none() {
        *ptr = Some(properties_create(opstring, known, has_wm));
    }
    ptr.as_mut().unwrap().data = properties.clone();
}
/// Enum props get no-context flag; nested operator-property pointers recurse.
pub fn properties_sanitize(props: &mut Properties, defs: &[PropDef], no_context: bool) -> Vec<String> {
    let mut touched = Vec::new();
    for def in defs {
        match def.kind {
            "enum" => touched.push(format!("{}:enum_no_context={no_context}", def.identifier)),
            "pointer" => {
                if let Some(PropValue::Pointer(Some(inner))) =
                    props.iter_mut().find(|(k, _)| k == def.identifier).map(|(_, v)| v)
                {
                    touched.extend(properties_sanitize(inner, defs, no_context));
                }
            }
            _ => {}
        }
    }
    touched
}
pub fn properties_default(
    props: &mut Properties,
    defs: &[PropDef],
    do_update: bool,
) -> bool {
    let mut changed = false;
    for def in defs {
        if def.kind == "pointer" {
            if let Some(PropValue::Pointer(Some(inner))) =
                props.iter_mut().find(|(k, _)| k == def.identifier).map(|(_, v)| v)
            {
                changed |= properties_default(inner, defs, do_update);
            }
            continue;
        }
        let is_set = prop_get(props, def.identifier).is_some();
        if !do_update || !is_set {
            if let Some(default) = &def.default {
                if prop_get(props, def.identifier) != Some(default) {
                    prop_set(props, def.identifier, default.clone());
                    changed = true;
                }
            } else if is_set {
                props.retain(|(k, _)| k != def.identifier);
                changed = true;
            }
        }
    }
    changed
}
pub fn properties_reset(op: &mut Operator, defs: &[PropDef]) {
    let keep: Vec<&str> = defs
        .iter()
        .filter(|d| d.skip_save || d.skip_preset)
        .map(|d| d.identifier)
        .collect();
    op.properties.retain(|(k, _)| keep.contains(&k.as_str()));
}
pub fn properties_clear(ptr: &mut OperatorPropertiesPtr) {
    if let Some(data) = &mut ptr.data {
        data.clear();
    }
}
pub fn properties_free(ptr: &mut OperatorPropertiesPtr) {
    ptr.data = None;
}

/* Last properties. */
fn last_properties_init_impl(
    op_props: &mut Properties,
    defs: &[PropDef],
    last: &Properties,
) -> bool {
    let mut changed = false;
    let mut replace: Properties = Vec::new();
    for def in defs {
        if def.skip_save {
            continue;
        }
        if prop_get(op_props, def.identifier).is_none() {
            if let Some(v) = prop_get(last, def.identifier) {
                replace.push((def.identifier.to_string(), v.clone()));
                changed = true;
            }
        }
    }
    for (k, v) in replace {
        prop_set(op_props, &k, v);
    }
    changed
}
pub fn last_properties_init(op: &mut Operator, ot: &OperatorType) -> bool {
    let mut changed = false;
    if let Some(last) = &ot.last_properties {
        changed |= last_properties_init_impl(&mut op.properties, &ot.props, last);
        for opm in &mut op.macro_ops {
            if let Some(PropValue::Pointer(Some(sub_last))) = prop_get(last, &opm.idname) {
                let sub_last = (**sub_last).clone();
                changed |= last_properties_init_impl(&mut opm.properties, &ot.props, &sub_last);
            }
        }
    }
    changed
}
pub fn last_properties_store(op: &Operator, ot: &mut OperatorType) -> bool {
    ot.last_properties = None;
    if !op.properties.is_empty() || ot.last_properties.is_some() {
        ot.last_properties = Some(op.properties.clone());
    } else if op.macro_ops.is_empty() {
        // Upstream stores a copy whenever properties exist (even empty group
        // is only logged when non-empty); empty properties still stored.
        ot.last_properties = Some(op.properties.clone());
    }
    for opm in &op.macro_ops {
        let last = ot.last_properties.get_or_insert_with(Vec::new);
        prop_set(
            last,
            &opm.idname,
            PropValue::Pointer(Some(Box::new(opm.properties.clone()))),
        );
    }
    ot.last_properties.is_some()
}
pub fn last_properties_ensure_idprops(ot: &mut OperatorType) -> &mut Properties {
    ot.last_properties.get_or_insert_with(Vec::new)
}
pub fn last_properties_ensure(ot: &mut OperatorType, ptr: &OperatorPropertiesPtr) {
    let _ = last_properties_ensure_idprops(ot);
    let _ = ptr;
}

/* Generic select / invoke helpers. */
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Event {
    pub type_: i32,
    pub val: i16,
    pub mval: [i32; 2],
    pub xy: [i32; 2],
    pub modifier: i32,
}
pub fn is_mouse_motion(type_: i32) -> bool {
    matches!(type_, MOUSEMOVE | INBETWEEN_MOUSEMOVE)
}

pub fn generic_select_modal(
    op: &mut Operator,
    event: &Event,
    drag_test: impl Fn(&Event, [i32; 2]) -> bool,
    mut exec: impl FnMut(&mut Operator) -> u32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    let use_select_on_click = prop_get(&op.properties, "use_select_on_click").is_some();
    let init_event_type = op.customdata_int as i16;
    let mval = [prop_int(&op.properties, "mouse_x"), prop_int(&op.properties, "mouse_y")];
    if init_event_type == 0 {
        op.customdata_int = event.type_;
        if use_select_on_click {
            actions.push(OpAction::AddModalHandler);
            return OPERATOR_RUNNING_MODAL | OPERATOR_PASS_THROUGH;
        }
        if event.val == KM_PRESS {
            prop_set(&mut op.properties, "wait_to_deselect_others", PropValue::Bool(true));
            let retval = exec(op);
            if retval & OPERATOR_RUNNING_MODAL != 0 {
                actions.push(OpAction::AddModalHandler);
            }
            return retval | OPERATOR_PASS_THROUGH;
        }
        prop_set(&mut op.properties, "wait_to_deselect_others", PropValue::Bool(false));
        return exec(op) | OPERATOR_PASS_THROUGH;
    }
    if event.type_ == i32::from(init_event_type) && event.val == KM_RELEASE {
        prop_set(&mut op.properties, "wait_to_deselect_others", PropValue::Bool(false));
        return exec(op) | OPERATOR_PASS_THROUGH;
    }
    if is_mouse_motion(event.type_) {
        let drag_delta = [mval[0] - event.mval[0], mval[1] - event.mval[1]];
        if drag_test(event, drag_delta) {
            return OPERATOR_FINISHED | OPERATOR_PASS_THROUGH;
        }
        return OPERATOR_PASS_THROUGH;
    }
    OPERATOR_RUNNING_MODAL | OPERATOR_PASS_THROUGH
}
pub fn generic_select_invoke(
    op: &mut Operator,
    event: &Event,
    drag_start_mval: [i32; 2],
    drag_test: impl Fn(&Event, [i32; 2]) -> bool,
    exec: impl FnMut(&mut Operator) -> u32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    prop_set(&mut op.properties, "mouse_x", PropValue::Int(drag_start_mval[0]));
    prop_set(&mut op.properties, "mouse_y", PropValue::Int(drag_start_mval[1]));
    op.customdata_int = 0;
    generic_select_modal(op, event, drag_test, exec, actions)
}

pub fn operator_view3d_unit_defaults(
    op: &mut Operator,
    defs: &[PropDef],
    grid_scale: f32,
) {
    if op.flag & OP_IS_INVOKE == 0 {
        return;
    }
    for def in defs {
        if def.kind == "float_distance" && prop_get(&op.properties, def.identifier).is_none() {
            if let Some(PropValue::Float(default)) = def.default {
                prop_set(&mut op.properties, def.identifier, PropValue::Float(default * grid_scale));
            }
        }
    }
}
pub fn operator_smooth_viewtx_get(op: &Operator, uiflag: u32, smooth_viewtx: i32) -> i32 {
    if op.flag & OP_IS_INVOKE != 0 && uiflag & USER_REDUCE_MOTION == 0 {
        smooth_viewtx
    } else {
        0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpCallContext {
    InvokeRegionWin,
    ExecDefault,
    Other,
}
pub fn menu_invoke_ex(
    op: &mut Operator,
    ot: &OperatorType,
    _opcontext: OpCallContext,
    mut exec: impl FnMut(&mut Operator) -> u32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    let Some(prop_id) = ot.prop else {
        actions.push(OpAction::LogError(format!("'{}' has no enum property set", ot.idname)));
        return OPERATOR_CANCELLED;
    };
    let def = ot.props.iter().find(|d| d.identifier == prop_id);
    if def.is_none_or(|d| d.kind != "enum") {
        actions.push(OpAction::LogError(format!(
            "'{}', '{}' is not an enum property",
            ot.idname, prop_id
        )));
        return OPERATOR_CANCELLED;
    }
    if prop_get(&op.properties, prop_id).is_some() {
        return exec(op);
    }
    actions.push(OpAction::PopupMenu {
        title: ot.name.to_string(),
        op: ot.idname.to_string(),
        prop: prop_id.to_string(),
    });
    OPERATOR_INTERFACE
}
pub fn menu_invoke(
    op: &mut Operator,
    ot: &OperatorType,
    exec: impl FnMut(&mut Operator) -> u32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    menu_invoke_ex(op, ot, OpCallContext::InvokeRegionWin, exec, actions)
}

pub struct EnumSearchMenu {
    pub op_idname: String,
}
pub fn enum_search_invoke(op: &Operator, actions: &mut Vec<OpAction>) -> u32 {
    let _search_menu = EnumSearchMenu { op_idname: op.idname.clone() };
    actions.push(OpAction::EnumSearchPopup { op: op.idname.clone() });
    OPERATOR_INTERFACE
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertIcon {
    None,
    Question,
    Warning,
    Error,
    Info,
    Max,
}
pub const ICON_NONE: i32 = 0;
pub fn alert_icon_from_icon(icon: i32, warning: i32, question: i32, error: i32, info: i32) -> AlertIcon {
    if icon == ICON_NONE {
        AlertIcon::None
    } else if icon == warning {
        AlertIcon::Warning
    } else if icon == question {
        AlertIcon::Question
    } else if icon == error {
        AlertIcon::Error
    } else if icon == info {
        AlertIcon::Info
    } else {
        AlertIcon::Question
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupSize {
    Small,
    Large,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupPosition {
    Mouse,
    Center,
}
#[derive(Clone, Debug, PartialEq)]
pub struct OpPopUp {
    pub op_idname: String,
    pub width: i32,
    pub free_op: bool,
    pub title: String,
    pub message: String,
    pub confirm_text: String,
    pub icon: AlertIcon,
    pub size: PopupSize,
    pub position: PopupPosition,
    pub cancel_default: bool,
    pub mouse_move_quit: bool,
    pub use_numselect: bool,
    pub include_properties: bool,
}
impl Default for OpPopUp {
    fn default() -> Self {
        Self {
            op_idname: String::new(),
            width: 0,
            free_op: false,
            title: String::new(),
            message: String::new(),
            confirm_text: String::new(),
            icon: AlertIcon::None,
            size: PopupSize::Small,
            position: PopupPosition::Mouse,
            cancel_default: false,
            mouse_move_quit: false,
            use_numselect: false,
            include_properties: false,
        }
    }
}

pub const UI_DEFAULT_TEXT_POINTS: f32 = 11.0;
#[allow(clippy::too_many_arguments)]
pub fn operator_confirm_ex(
    op: &Operator,
    ot_name: &str,
    title: Option<&str>,
    message: Option<&str>,
    confirm_text: Option<&str>,
    icon: AlertIcon,
    cancel_default: bool,
    ui_scale: f32,
    widget_points: f32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    let min_width = if message.is_none() { 180.0 } else { 230.0 };
    let data = OpPopUp {
        op_idname: op.idname.clone(),
        width: (min_width * ui_scale * widget_points / UI_DEFAULT_TEXT_POINTS) as i32,
        free_op: true,
        title: title.unwrap_or(ot_name).to_string(),
        message: message.unwrap_or_default().to_string(),
        confirm_text: confirm_text.unwrap_or("OK").to_string(),
        icon,
        size: if message.is_none() { PopupSize::Small } else { PopupSize::Large },
        position: if message.is_none() { PopupPosition::Mouse } else { PopupPosition::Center },
        cancel_default,
        mouse_move_quit: message.is_none(),
        use_numselect: false,
        include_properties: false,
    };
    actions.push(OpAction::ConfirmDialog(Box::new(data)));
    OPERATOR_RUNNING_MODAL
}
pub fn operator_confirm_message_ex(
    op: &Operator,
    ot_name: &str,
    title: &str,
    icon: AlertIcon,
    message: &str,
    ui_scale: f32,
    widget_points: f32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    operator_confirm_ex(
        op, ot_name, Some(title), None, Some(message), icon, false, ui_scale, widget_points,
        actions,
    )
}
pub fn operator_confirm_message(
    op: &Operator,
    ot_name: &str,
    message: &str,
    ui_scale: f32,
    widget_points: f32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    operator_confirm_ex(
        op, ot_name, Some(message), None, Some("OK"), AlertIcon::None, false, ui_scale,
        widget_points, actions,
    )
}
pub fn operator_confirm(
    op: &Operator,
    ot_name: &str,
    ui_scale: f32,
    widget_points: f32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    operator_confirm_ex(
        op, ot_name, Some(ot_name), None, Some("OK"), AlertIcon::None, false, ui_scale,
        widget_points, actions,
    )
}
pub fn operator_confirm_or_exec(
    op: &mut Operator,
    ot_name: &str,
    ui_scale: f32,
    widget_points: f32,
    mut exec: impl FnMut(&mut Operator) -> u32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    if prop_bool(&op.properties, "confirm") {
        let snapshot = op.clone();
        return operator_confirm(&snapshot, ot_name, ui_scale, widget_points, actions);
    }
    exec(op)
}
pub fn operator_filesel(
    op: &mut Operator,
    mut call_notest: impl FnMut(&mut Operator) -> u32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    if prop_get(&op.properties, "filepath").is_some() {
        actions.push(OpAction::CallNotest { idname: op.idname.clone() });
        return call_notest(op);
    }
    actions.push(OpAction::AddFileselect);
    OPERATOR_RUNNING_MODAL
}
pub fn operator_filesel_ensure_ext_imtype(
    op: &mut Operator,
    ensure: impl Fn(&str) -> Option<String>,
) -> bool {
    let filepath = prop_str(&op.properties, "filepath").to_string();
    match ensure(&filepath) {
        Some(new) => {
            prop_set(&mut op.properties, "filepath", PropValue::Str(new));
            true
        }
        None => false,
    }
}
pub fn operator_winactive(has_window: bool) -> bool {
    has_window
}
pub fn operator_check_ui_enabled(undo_valid: bool, jobs_running_excluding_background: bool) -> bool {
    !(!undo_valid || jobs_running_excluding_background)
}
pub fn operator_last_redo(operators: &[Operator]) -> Option<usize> {
    operators.iter().rposition(|op| {
        op.type_flag & OPTYPE_REGISTER != 0 && op.type_flag & OPTYPE_UNDO != 0
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropLoadResult {
    pub id_name: Option<String>,
    pub make_relative: bool,
    pub user_count_plus: bool,
}
pub fn operator_drop_load_path(
    op: &mut Operator,
    idcode_is_image: bool,
    id_type_name: &str,
    load_image: impl Fn(&str) -> (Option<String>, bool, Option<String>),
    lookup: impl Fn(&Properties) -> Option<String>,
    actions: &mut Vec<OpAction>,
) -> DropLoadResult {
    if prop_get(&op.properties, "filepath").is_some() {
        let is_relative = prop_bool(&op.properties, "relative_path");
        let filepath = prop_str(&op.properties, "filepath").to_string();
        debug_assert!(idcode_is_image);
        let (id, exists, errno_msg) = load_image(&filepath);
        match id {
            None => {
                actions.push(OpAction::Report {
                    error: true,
                    message: format!(
                        "Cannot read {} '{}': {}",
                        id_type_name,
                        filepath,
                        errno_msg.as_deref().unwrap_or("unsupported format")
                    ),
                });
                return DropLoadResult { id_name: None, make_relative: false, user_count_plus: false };
            }
            Some(id) => {
                return DropLoadResult {
                    id_name: Some(id),
                    make_relative: is_relative && !exists,
                    user_count_plus: false,
                };
            }
        }
    }
    let lookup_set = prop_get(&op.properties, "session_uid").is_some()
        || prop_get(&op.properties, "name").is_some();
    if !lookup_set {
        return DropLoadResult { id_name: None, make_relative: false, user_count_plus: false };
    }
    match lookup(&op.properties) {
        Some(id) => DropLoadResult { id_name: Some(id), make_relative: false, user_count_plus: true },
        None => {
            if prop_get(&op.properties, "name").is_some() {
                actions.push(OpAction::Report {
                    error: true,
                    message: format!("{} '{}' not found", id_type_name, prop_str(&op.properties, "name")),
                });
            } else {
                actions.push(OpAction::Report {
                    error: true,
                    message: format!("{id_type_name} not found"),
                });
            }
            DropLoadResult { id_name: None, make_relative: false, user_count_plus: false }
        }
    }
}

/* Popup block geometry / callbacks. */
pub fn block_redo_cb(is_last_redo: bool, actions: &mut Vec<OpAction>) {
    if is_last_redo {
        actions.push(OpAction::UndoRepeat);
    } else {
        actions.push(OpAction::UndoPushOp);
        actions.push(OpAction::RegisterOperator);
        actions.push(OpAction::RepeatOperator);
    }
}
pub fn block_redo_cancel_cb(is_last_redo: bool, actions: &mut Vec<OpAction>) {
    if !is_last_redo {
        actions.push(OpAction::FreeOperator);
    }
}
pub fn block_create_redo_width(ui_unit_x: i32) -> i32 {
    15 * ui_unit_x
}
pub fn dialog_exec_cb(data: &OpPopUp, actions: &mut Vec<OpAction>) {
    actions.push(OpAction::CallEx { idname: data.op_idname.clone() });
}
pub fn dialog_cancel_cb(data: &OpPopUp, op_has_cancel: bool, actions: &mut Vec<OpAction>) {
    operator_ui_popup_cancel(data, op_has_cancel, actions);
}
pub fn operator_ui_popup_cancel(data: &OpPopUp, op_has_cancel: bool, actions: &mut Vec<OpAction>) {
    if op_has_cancel {
        actions.push(OpAction::LogError(format!("cancel:{}", data.op_idname)));
    }
    if data.free_op {
        actions.push(OpAction::FreeOperator);
    }
}
pub fn operator_ui_popup_ok(data: &OpPopUp, retval: i32, actions: &mut Vec<OpAction>) {
    if retval > 0 {
        actions.push(OpAction::CallEx { idname: data.op_idname.clone() });
    }
}

/// Dialog width computation from `wm_block_dialog_create` with text widths
/// supplied by the caller (BLF measurements upstream).
#[allow(clippy::too_many_arguments)]
pub fn dialog_width(
    data: &OpPopUp,
    title_width: i32,
    message_line_widths: &[i32],
    confirm_width: i32,
    cancel_width: i32,
    ui_scale: f32,
    ui_unit_x: i32,
    columnspace: f32,
) -> i32 {
    let mut text_width = (120.0 * ui_scale) as i32;
    text_width = text_width.max(title_width);
    let message_width_max = data.width.max(30 * ui_unit_x);
    for line_width in message_line_widths {
        text_width = text_width.max((*line_width).min(message_width_max));
    }
    let mut width = (text_width + (columnspace * 2.5) as i32).max(data.width);
    let longest_button = confirm_width.max(cancel_width);
    width = width.max(3 * longest_button);
    width
}
pub fn dialog_icon_size(small: bool, ui_scale: f32) -> i16 {
    ((if small { 32 } else { 40 }) as f32 * ui_scale) as i16
}
pub fn dialog_padding(small: bool, ui_scale: f32) -> i32 {
    ((if small { 7 } else { 14 }) as f32 * ui_scale) as i32
}
pub fn dialog_mouse_offset(
    small: bool,
    windows_layout: bool,
    layout_width: i32,
    ui_unit_x: i32,
) -> [i32; 2] {
    let center_x = if windows_layout { -0.4 } else { -0.90 };
    let center_y = if small { 2.0 } else { 3.1 };
    [(center_x * layout_width as f32) as i32, (center_y * ui_unit_x as f32) as i32]
}

pub fn operator_ui_popup(
    op: &Operator,
    width: i32,
    use_numselect: bool,
    ui_scale: f32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    let data = OpPopUp {
        op_idname: op.idname.clone(),
        width: (width as f32 * ui_scale) as i32,
        free_op: true,
        use_numselect,
        ..Default::default()
    };
    actions.push(OpAction::ConfirmDialog(Box::new(data)));
    OPERATOR_RUNNING_MODAL
}

#[allow(clippy::too_many_arguments)]
pub fn operator_props_dialog_popup(
    op: &Operator,
    ot_name: &str,
    width: i32,
    title: Option<String>,
    confirm_text: Option<String>,
    cancel_default: bool,
    message: Option<String>,
    show_icon: bool,
    ui_scale: f32,
    widget_points: f32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    let data = OpPopUp {
        op_idname: op.idname.clone(),
        width: (width as f32 * ui_scale * widget_points / UI_DEFAULT_TEXT_POINTS) as i32,
        free_op: true,
        title: title.unwrap_or_else(|| ot_name.to_string()),
        message: message.clone().unwrap_or_default(),
        confirm_text: confirm_text.unwrap_or_else(|| "OK".into()),
        icon: if show_icon { AlertIcon::Info } else { AlertIcon::None },
        size: if show_icon || message.is_some() { PopupSize::Large } else { PopupSize::Small },
        position: if message.is_some() { PopupPosition::Center } else { PopupPosition::Mouse },
        cancel_default,
        mouse_move_quit: false,
        use_numselect: false,
        include_properties: true,
    };
    actions.push(OpAction::ConfirmDialog(Box::new(data)));
    OPERATOR_RUNNING_MODAL
}

#[allow(clippy::too_many_arguments)]
fn operator_props_popup_ex(
    op: &Operator,
    ot: &OperatorType,
    do_call: bool,
    do_redo: bool,
    title: Option<String>,
    confirm_text: Option<String>,
    cancel_default: bool,
    message: Option<String>,
    uiflag: u32,
    ui_scale: f32,
    widget_points: f32,
    is_last_redo: bool,
    actions: &mut Vec<OpAction>,
) -> u32 {
    if ot.flag & OPTYPE_REGISTER == 0 {
        actions.push(OpAction::Report {
            error: true,
            message: format!(
                "Operator '{}' does not have register enabled, incorrect invoke function",
                ot.idname
            ),
        });
        return OPERATOR_CANCELLED;
    }
    if do_redo && ot.flag & OPTYPE_UNDO == 0 {
        actions.push(OpAction::Report {
            error: true,
            message: format!(
                "Operator '{}' does not have undo enabled, incorrect invoke function",
                ot.idname
            ),
        });
        return OPERATOR_CANCELLED;
    }
    if !do_redo || uiflag & USER_GLOBALUNDO == 0 {
        return operator_props_dialog_popup(
            op, ot.name, 300, title, confirm_text, cancel_default, message, false, ui_scale,
            widget_points, actions,
        );
    }
    actions.push(OpAction::RedoPopup);
    if do_call {
        block_redo_cb(is_last_redo, actions);
    }
    OPERATOR_RUNNING_MODAL
}
#[allow(clippy::too_many_arguments)]
pub fn operator_props_popup_confirm_ex(
    op: &Operator,
    ot: &OperatorType,
    title: Option<String>,
    confirm_text: Option<String>,
    cancel_default: bool,
    message: Option<String>,
    uiflag: u32,
    ui_scale: f32,
    widget_points: f32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    operator_props_popup_ex(
        op, ot, false, false, title, confirm_text, cancel_default, message, uiflag, ui_scale,
        widget_points, false, actions,
    )
}
pub fn operator_props_popup_confirm(
    op: &Operator,
    ot: &OperatorType,
    uiflag: u32,
    ui_scale: f32,
    widget_points: f32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    operator_props_popup_ex(
        op, ot, false, false, None, None, false, None, uiflag, ui_scale, widget_points, false,
        actions,
    )
}
pub fn operator_props_popup_call(
    op: &Operator,
    ot: &OperatorType,
    uiflag: u32,
    ui_scale: f32,
    widget_points: f32,
    is_last_redo: bool,
    actions: &mut Vec<OpAction>,
) -> u32 {
    operator_props_popup_ex(
        op, ot, true, true, None, None, false, None, uiflag, ui_scale, widget_points,
        is_last_redo, actions,
    )
}
pub fn operator_props_popup(
    op: &Operator,
    ot: &OperatorType,
    uiflag: u32,
    ui_scale: f32,
    widget_points: f32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    operator_props_popup_ex(
        op, ot, false, true, None, None, false, None, uiflag, ui_scale, widget_points, false,
        actions,
    )
}
pub fn operator_redo_popup(
    ot: &OperatorType,
    poll_result: Option<bool>,
    actions: &mut Vec<OpAction>,
) -> u32 {
    if ot.flag & OPTYPE_REGISTER == 0 {
        actions.push(OpAction::Report {
            error: true,
            message: format!(
                "Operator redo '{}' does not have register enabled, incorrect invoke function",
                ot.idname
            ),
        });
        return OPERATOR_CANCELLED;
    }
    if poll_result == Some(false) {
        actions.push(OpAction::Report {
            error: true,
            message: format!("Operator redo '{}': wrong context", ot.idname),
        });
        return OPERATOR_CANCELLED;
    }
    actions.push(OpAction::RedoPopup);
    OPERATOR_CANCELLED
}

/* IME helpers (WITH_INPUT_IME). */
pub fn operator_ime_insert_maybe(
    op: &mut Operator,
    event: &Event,
    prop_id: &str,
    has_window: bool,
    ime_result: Option<&str>,
    ime_composing: bool,
    mut exec: impl FnMut(&mut Operator) -> u32,
    actions: &mut Vec<OpAction>,
) -> Option<u32> {
    if !has_window {
        return None;
    }
    if (WM_IME_COMPOSITE_START..=WM_IME_COMPOSITE_END).contains(&event.type_) {
        actions.push(OpAction::TagRedrawRegion);
        if event.type_ == WM_IME_COMPOSITE_EVENT {
            if let Some(result) = ime_result.filter(|r| !r.is_empty()) {
                prop_set(&mut op.properties, prop_id, PropValue::Str(result.to_string()));
                return Some(exec(op));
            }
        }
    }
    if ime_composing {
        return Some(OPERATOR_CANCELLED);
    }
    None
}
pub fn operator_ime_edit_maybe(has_window: bool, ime_composing: bool) -> Option<u32> {
    if has_window && ime_composing {
        Some(OPERATOR_CANCELLED)
    } else {
        None
    }
}

/* Operator definitions defined in this file. */
fn ot(
    name: &'static str,
    idname: &'static str,
    description: &'static str,
) -> OperatorType {
    OperatorType { name, idname, description, ..Default::default() }
}
fn str_prop(id: &'static str, label: &'static str, desc: &'static str) -> PropDef {
    let mut p = PropDef::new(id, label, "string");
    p.description = desc;
    p
}
fn bool_prop(id: &'static str, label: &'static str, default: bool) -> PropDef {
    let mut p = PropDef::new(id, label, "bool");
    p.default = Some(PropValue::Bool(default));
    p
}

pub fn debug_menu_exec(op: &Operator, actions: &mut Vec<OpAction>) -> (i32, u32) {
    actions.push(OpAction::ScreenRefresh);
    actions.push(OpAction::Notifier { note: NC_WINDOW });
    (prop_int(&op.properties, "debug_value") as i16 as i32, OPERATOR_FINISHED)
}
pub fn operator_defaults_exec(
    active_operator: Option<&mut Operator>,
    active_defs: &[PropDef],
    actions: &mut Vec<OpAction>,
) -> u32 {
    match active_operator {
        None => {
            actions.push(OpAction::Report { error: true, message: "No operator in context".into() });
            OPERATOR_CANCELLED
        }
        Some(op) => {
            properties_reset(op, active_defs);
            OPERATOR_FINISHED
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchType {
    Operator = 0,
    Menu = 1,
    SingleMenu = 2,
}
pub struct SearchPopupInitData {
    pub search_type: SearchType,
    pub size: [i32; 2],
    pub single_menu_idname: String,
}
pub fn search_menu_exec() -> u32 {
    OPERATOR_FINISHED
}
#[allow(clippy::too_many_arguments)]
pub fn search_menu_invoke(
    op: &Operator,
    event: &Event,
    area_spacetype: Option<i16>,
    edit_object_is_font: bool,
    searchbox_size: [i32; 2],
    actions: &mut Vec<OpAction>,
) -> (u32, String) {
    if event.type_ == EVT_SPACEKEY {
        let ok = match area_spacetype {
            Some(SPACE_CONSOLE) | Some(SPACE_TEXT) => false,
            Some(_) => true,
            None => !edit_object_is_font,
        };
        if !ok {
            return (OPERATOR_PASS_THROUGH, String::new());
        }
    }
    let search_type = match op.idname.as_str() {
        "WM_OT_search_menu" => SearchType::Menu,
        "WM_OT_search_single_menu" => SearchType::SingleMenu,
        _ => SearchType::Operator,
    };
    let (single_menu, search_text) = if search_type == SearchType::SingleMenu {
        (
            prop_str(&op.properties, "menu_idname").to_string(),
            trunc(prop_str(&op.properties, "initial_query"), 256),
        )
    } else {
        (String::new(), String::new())
    };
    let data = SearchPopupInitData {
        search_type,
        size: [searchbox_size[0] * 2, searchbox_size[1]],
        single_menu_idname: single_menu,
    };
    actions.push(OpAction::SearchPopup {
        kind: match data.search_type {
            SearchType::Operator => "operator",
            SearchType::Menu => "menu",
            SearchType::SingleMenu => "single_menu",
        },
        size: data.size,
        single_menu: data.single_menu_idname,
    });
    (OPERATOR_INTERFACE, search_text)
}

pub fn call_menu_get_name(
    ot_name: &str,
    menu_label: Option<&str>,
) -> String {
    menu_label.unwrap_or(ot_name).to_string()
}
pub fn call_menu_get_description(menu_description: Option<&str>) -> String {
    menu_description.unwrap_or_default().to_string()
}
pub fn call_panel_get_name(ot_name: &str, panel_label: Option<&str>) -> String {
    panel_label.unwrap_or(ot_name).to_string()
}
pub fn asset_shelf_popover_invoke(
    op: &Operator,
    invoke_ok: bool,
    actions: &mut Vec<OpAction>,
) -> u32 {
    let _ = prop_str(&op.properties, "name");
    if !invoke_ok {
        return OPERATOR_CANCELLED | OPERATOR_PASS_THROUGH;
    }
    actions.push(OpAction::PopupBlock { kind: "asset_shelf", width: 0 });
    OPERATOR_INTERFACE
}

pub fn winactive_normal(has_window: bool, screen_state: Option<i32>, background: bool) -> bool {
    has_window && screen_state == Some(SCREENNORMAL) && !background
}
pub fn winactive_not_full(has_window: bool, screen_state: Option<i32>, background: bool) -> bool {
    has_window && screen_state.is_some_and(|s| s != SCREENFULL) && !background
}
pub fn exit_blender_exec(actions: &mut Vec<OpAction>) -> u32 {
    actions.push(OpAction::ExitScheduleDelayed);
    OPERATOR_FINISHED
}
pub fn exit_blender_invoke(uiflag: u32, actions: &mut Vec<OpAction>) -> u32 {
    if uiflag & USER_SAVE_PROMPT != 0 {
        actions.push(OpAction::QuitPrompt);
    } else {
        actions.push(OpAction::ExitScheduleDelayed);
    }
    OPERATOR_FINISHED
}
pub fn console_toggle_exec(actions: &mut Vec<OpAction>) -> u32 {
    actions.push(OpAction::ConsoleToggle);
    OPERATOR_FINISHED
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CursorOverlay {
    pub id: u64,
    pub space_type: i16,
    pub region_type: i16,
    pub draw_fn: &'static str,
    pub customdata: u64,
}
#[derive(Clone, Debug, Default)]
pub struct CursorOverlays {
    pub overlays: Vec<CursorOverlay>,
    next_id: u64,
}
impl CursorOverlays {
    pub fn activate(
        &mut self,
        space_type: i16,
        region_type: i16,
        draw_fn: &'static str,
        customdata: u64,
        actions: &mut Vec<OpAction>,
    ) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.overlays.push(CursorOverlay { id, space_type, region_type, draw_fn, customdata });
        actions.push(OpAction::CursorOverlayActivate { space: space_type, region: region_type });
        id
    }
    pub fn end(&mut self, handle: u64, actions: &mut Vec<OpAction>) -> bool {
        match self.overlays.iter().position(|o| o.id == handle) {
            Some(i) => {
                self.overlays.remove(i);
                actions.push(OpAction::CursorOverlayEnd);
                true
            }
            None => false,
        }
    }
    pub fn remove_by_type(
        &mut self,
        draw_fn: &str,
        mut free: impl FnMut(u64),
    ) {
        let mut i = 0;
        while i < self.overlays.len() {
            if self.overlays[i].draw_fn == draw_fn {
                let o = self.overlays.remove(i);
                free(o.customdata);
            } else {
                i += 1;
            }
        }
    }
}

/// All operator types defined in this file, in definition order.
pub fn operator_definitions(windows_platform: bool) -> Vec<OperatorType> {
    let mut v: Vec<OperatorType> = Vec::new();
    let mut debug = ot("Debug Menu", "WM_OT_debug_menu", "Open a popup to set the debug level");
    debug.invoke = Some("wm_debug_menu_invoke");
    debug.exec = Some("wm_debug_menu_exec");
    debug.poll = Some("WM_operator_winactive");
    let mut p = PropDef::new("debug_value", "Debug Value", "int");
    p.range = Some((f64::from(i16::MIN), f64::from(i16::MAX)));
    p.soft_range = Some((-10000.0, 10000.0));
    debug.props.push(p);
    debug.prop = Some("debug_value");
    v.push(debug);

    let mut defaults = ot(
        "Restore Operator Defaults",
        "WM_OT_operator_defaults",
        "Set the active operator to its default values",
    );
    defaults.exec = Some("wm_operator_defaults_exec");
    defaults.flag = OPTYPE_INTERNAL;
    v.push(defaults);

    for (name, idname, desc) in [
        ("Search Menu", "WM_OT_search_menu", "Pop-up a search over all menus in the current context"),
        (
            "Search Operator",
            "WM_OT_search_operator",
            "Pop-up a search over all available operators in current context",
        ),
        (
            "Search Single Menu",
            "WM_OT_search_single_menu",
            "Pop-up a search for a menu in current context",
        ),
    ] {
        let mut o = ot(name, idname, desc);
        o.invoke = Some("wm_search_menu_invoke");
        o.exec = Some("wm_search_menu_exec");
        o.poll = Some("WM_operator_winactive");
        if idname == "WM_OT_search_single_menu" {
            o.props.push(str_prop("menu_idname", "Menu Name", "Menu to search in"));
            o.props.push(str_prop(
                "initial_query",
                "Initial Query",
                "Query to insert into the search box",
            ));
        }
        v.push(o);
    }

    let mut call_menu = ot("Call Menu", "WM_OT_call_menu", "Open a predefined menu");
    call_menu.exec = Some("wm_call_menu_exec");
    call_menu.poll = Some("WM_operator_winactive");
    call_menu.get_name = Some("wm_call_menu_get_name");
    call_menu.get_description = Some("wm_call_menu_get_description");
    call_menu.flag = OPTYPE_INTERNAL;
    let mut p = str_prop("name", "Name", "Name of the menu");
    p.maxlength = Some(BKE_ST_MAXNAME);
    p.search = true;
    call_menu.props.push(p);
    v.push(call_menu);

    let mut pie = ot("Call Pie Menu", "WM_OT_call_menu_pie", "Open a predefined pie menu");
    pie.invoke = Some("wm_call_pie_menu_invoke");
    pie.exec = Some("wm_call_pie_menu_exec");
    pie.poll = Some("WM_operator_winactive");
    pie.get_name = Some("wm_call_menu_get_name");
    pie.flag = OPTYPE_INTERNAL;
    let mut p = str_prop("name", "Name", "Name of the pie menu");
    p.maxlength = Some(BKE_ST_MAXNAME);
    p.search = true;
    pie.props.push(p);
    v.push(pie);

    let mut panel = ot("Call Panel", "WM_OT_call_panel", "Open a predefined panel");
    panel.exec = Some("wm_call_panel_exec");
    panel.poll = Some("WM_operator_winactive");
    panel.get_name = Some("wm_call_panel_get_name");
    panel.flag = OPTYPE_INTERNAL;
    let mut p = str_prop("name", "Name", "Name of the menu");
    p.maxlength = Some(BKE_ST_MAXNAME);
    p.search = true;
    p.skip_save = true;
    panel.props.push(p);
    let mut keep = bool_prop("keep_open", "Keep Open", true);
    keep.skip_save = true;
    panel.props.push(keep);
    let mut auto = bool_prop("auto_keymap", "Auto Keymap", false);
    auto.description = "Assign accelerator keys to buttons, shown as underlined characters";
    auto.skip_save = true;
    panel.props.push(auto);
    v.push(panel);

    let mut shelf = ot(
        "Call Asset Shelf Popover",
        "WM_OT_call_asset_shelf_popover",
        "Open a predefined asset shelf in a popup",
    );
    shelf.invoke = Some("asset_shelf_popover_invoke");
    shelf.flag = OPTYPE_INTERNAL;
    shelf.props.push(str_prop(
        "name",
        "Asset Shelf Name",
        "Identifier of the asset shelf to display",
    ));
    v.push(shelf);

    for (name, idname, desc, exec, poll) in [
        ("Close Window", "WM_OT_window_close", "Close the current window", "wm_window_close_exec", "WM_operator_winactive"),
        ("New Window", "WM_OT_window_new", "Create a new window", "wm_window_new_exec", "wm_operator_winactive_not_full"),
        (
            "New Main Window",
            "WM_OT_window_new_main",
            "Create a new main window with its own workspace and scene selection",
            "wm_window_new_main_exec",
            "wm_operator_winactive_normal",
        ),
        (
            "Toggle Window Fullscreen",
            "WM_OT_window_fullscreen_toggle",
            "Toggle the current window full-screen",
            "wm_window_fullscreen_toggle_exec",
            "WM_operator_winactive",
        ),
    ] {
        let mut o = ot(name, idname, desc);
        o.exec = Some(exec);
        o.poll = Some(poll);
        v.push(o);
    }

    let mut quit = ot("Quit Blender", "WM_OT_quit_blender", "Quit Blender");
    quit.invoke = Some("wm_exit_blender_invoke");
    quit.exec = Some("wm_exit_blender_exec");
    v.push(quit);

    if windows_platform {
        let mut console = ot("Toggle System Console", "WM_OT_console_toggle", "Toggle System Console");
        console.exec = Some("wm_console_toggle_exec");
        console.poll = Some("WM_operator_winactive");
        v.push(console);
    }

    v.push(radial_control_definition());
    v.push(redraw_timer_definition());

    let mut mem = ot(
        "Memory Statistics",
        "WM_OT_memory_statistics",
        "Print memory statistics to the console",
    );
    mem.exec = Some("memory_statistics_exec");
    v.push(mem);

    let mut previews = ot(
        "Refresh Data-Block Previews",
        "WM_OT_previews_ensure",
        "Ensure data-block previews are available and up-to-date (to be saved in .blend file, only for some types like materials, textures, etc.)",
    );
    previews.exec = Some("previews_ensure_exec");
    v.push(previews);

    let mut clear = ot(
        "Clear Data-Block Previews",
        "WM_OT_previews_clear",
        "Clear data-block previews (only for some types like objects, materials, textures, etc.)",
    );
    clear.exec = Some("previews_clear_exec");
    clear.invoke = Some("WM_menu_invoke");
    let mut p = PropDef::new("id_type", "Data-Block Type", "enum_flag");
    p.description = "Which data-block previews to clear";
    p.items = PREVIEW_ID_TYPE_ITEMS;
    p.default = Some(PropValue::Enum(PREVIEW_FILTER_ALL));
    clear.props.push(p);
    clear.prop = Some("id_type");
    v.push(clear);

    let mut doc = ot(
        "View Online Manual",
        "WM_OT_doc_view_manual_ui_context",
        "View a context based online manual in a web browser",
    );
    doc.poll = Some("ED_operator_regionactive");
    doc.exec = Some("doc_view_manual_ui_context_exec");
    v.push(doc);

    let mut stereo = ot(
        "Set Stereo 3D",
        "WM_OT_set_stereo_3d",
        "Toggle 3D stereo support for current window (or change the display mode)",
    );
    stereo.exec = Some("wm_stereo3d_set_exec");
    stereo.invoke = Some("wm_stereo3d_set_invoke");
    stereo.poll = Some("WM_operator_winactive");
    stereo.ui = Some("wm_stereo3d_set_draw");
    stereo.check = Some("wm_stereo3d_set_check");
    stereo.cancel = Some("wm_stereo3d_set_cancel");
    for (id, label, default) in [
        ("display_mode", "Display Mode", S3D_DISPLAY_ANAGLYPH),
        ("anaglyph_type", "Anaglyph Type", S3D_ANAGLYPH_REDCYAN),
        ("interlace_type", "Interlace Type", S3D_INTERLACE_ROW),
    ] {
        let mut p = PropDef::new(id, label, "enum");
        p.default = Some(PropValue::Enum(default));
        p.skip_save = true;
        stereo.props.push(p);
    }
    let mut swap = bool_prop("use_interlace_swap", "Swap Left/Right", false);
    swap.description = "Swap left and right stereo channels";
    swap.skip_save = true;
    stereo.props.push(swap);
    let mut cross = bool_prop("use_sidebyside_crosseyed", "Cross-Eyed", false);
    cross.description = "Right eye should see left image and vice versa";
    cross.skip_save = true;
    stereo.props.push(cross);
    v.push(stereo);
    v
}
pub const S3D_DISPLAY_ANAGLYPH: i32 = 0;
pub const S3D_ANAGLYPH_REDCYAN: i32 = 0;
pub const S3D_INTERLACE_ROW: i32 = 0;

/// Registration order in `wm_operatortypes_register` (external definitions
/// included by name; XR registration is conditional).
pub fn operatortypes_register_order(windows_platform: bool, with_xr: bool) -> Vec<&'static str> {
    let mut v = vec![
        "WM_OT_window_close",
        "WM_OT_window_new",
        "WM_OT_window_new_main",
        "WM_OT_read_history",
        "WM_OT_read_homefile",
        "WM_OT_read_factory_settings",
        "WM_OT_save_auto_save",
        "WM_OT_save_homefile",
        "WM_OT_save_userpref",
        "WM_OT_read_userpref",
        "WM_OT_read_factory_userpref",
        "WM_OT_window_fullscreen_toggle",
        "WM_OT_quit_blender",
        "WM_OT_open_mainfile",
        "WM_OT_revert_mainfile",
        "WM_OT_link",
        "WM_OT_append",
        "WM_OT_id_linked_relocate",
        "WM_OT_lib_relocate",
        "WM_OT_lib_reload",
        "WM_OT_recover_last_session",
        "WM_OT_recover_auto_save",
        "WM_OT_save_as_mainfile",
        "WM_OT_save_mainfile",
        "WM_OT_clear_recent_files",
        "WM_OT_clear_recent_projects",
        "WM_OT_redraw_timer",
        "WM_OT_memory_statistics",
        "WM_OT_debug_menu",
        "WM_OT_operator_defaults",
        "WM_OT_splash",
        "WM_OT_splash_about",
        "WM_OT_search_menu",
        "WM_OT_search_operator",
        "WM_OT_search_single_menu",
        "WM_OT_call_menu",
        "WM_OT_call_menu_pie",
        "WM_OT_call_panel",
        "WM_OT_call_asset_shelf_popover",
        "WM_OT_radial_control",
        "WM_OT_set_stereo_3d",
    ];
    if windows_platform {
        v.push("WM_OT_console_toggle");
    }
    v.extend([
        "WM_OT_previews_ensure",
        "WM_OT_previews_clear",
        "WM_OT_doc_view_manual_ui_context",
        "WM_OT_set_working_color_space",
    ]);
    if with_xr {
        v.push("wm_xr_operatortypes_register");
    }
    v.extend(["GIZMOGROUP_OT_gizmo_select", "GIZMOGROUP_OT_gizmo_tweak"]);
    v
}

/* Radial control. */
pub fn radial_display_size(ui_scale: f32) -> f32 {
    200.0 * ui_scale
}
pub fn radial_display_min_size(ui_scale: f32) -> f32 {
    35.0 * ui_scale
}
pub fn radial_display_width(ui_scale: f32) -> f32 {
    radial_display_size(ui_scale) - radial_display_min_size(ui_scale)
}
pub const WM_RADIAL_MAX_STR: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropSubtype {
    None,
    Distance,
    DistanceDiameter,
    Percentage,
    Factor,
    Angle,
    Pixel,
    PixelDiameter,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropType {
    Int,
    Float,
    Bool,
    Other,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RadialControl {
    pub type_: PropType,
    pub subtype: PropSubtype,
    pub prop_name: String,
    pub prop_path: String,
    pub initial_value: f32,
    pub current_value: f32,
    pub min_value: f32,
    pub max_value: f32,
    pub initial_co: [i32; 2],
    pub initial_radial_center: [i32; 2],
    pub slow_mouse: [i32; 2],
    pub slow_mode: bool,
    pub snap: bool,
    pub has_dial: bool,
    pub dial_angle: f32,
    pub has_texture: bool,
    pub use_secondary_tex: bool,
    pub zoom: Option<[f32; 2]>,
    pub num_input_active: bool,
    pub init_event: i32,
    pub orig_overlay_count: usize,
}
impl Default for PropType {
    fn default() -> Self {
        PropType::Other
    }
}
impl Default for PropSubtype {
    fn default() -> Self {
        PropSubtype::None
    }
}

pub fn radial_control_update_header(
    rc: &RadialControl,
    ui_name: &str,
    num_input_str: Option<&str>,
) -> String {
    if let Some(num) = num_input_str {
        return format!("{ui_name}: {num}");
    }
    match rc.subtype {
        PropSubtype::None | PropSubtype::Distance | PropSubtype::DistanceDiameter => {
            format!("{ui_name}: {:.4}", rc.current_value)
        }
        PropSubtype::Pixel | PropSubtype::PixelDiameter => {
            format!("{ui_name}: {}", rc.current_value as i32)
        }
        PropSubtype::Percentage => format!("{ui_name}: {:3.1}%", rc.current_value),
        PropSubtype::Factor => format!("{ui_name}: {:1.3}", rc.current_value),
        PropSubtype::Angle => format!("{ui_name}: {:3.2}", rc.current_value.to_degrees()),
        PropSubtype::Other => ui_name.to_string(),
    }
}
pub fn radial_control_set_initial_mouse(rc: &mut RadialControl, event: &Event, ui_scale: f32) {
    let mut d = [0.0f32, 0.0];
    rc.initial_radial_center = event.xy;
    rc.initial_co = event.xy;
    match rc.subtype {
        PropSubtype::None | PropSubtype::Distance | PropSubtype::Pixel => {
            d[0] = rc.initial_value;
        }
        PropSubtype::DistanceDiameter | PropSubtype::PixelDiameter => {
            d[0] = rc.initial_value / 2.0;
        }
        PropSubtype::Percentage => {
            d[0] = rc.initial_value / 100.0 * radial_display_width(ui_scale)
                + radial_display_min_size(ui_scale);
        }
        PropSubtype::Factor => {
            d[0] = rc.initial_value * radial_display_width(ui_scale)
                + radial_display_min_size(ui_scale);
        }
        PropSubtype::Angle => {
            d[0] = radial_display_size(ui_scale) * rc.initial_value.cos();
            d[1] = radial_display_size(ui_scale) * rc.initial_value.sin();
        }
        PropSubtype::Other => return,
    }
    if let Some(zoom) = rc.zoom {
        d[0] *= zoom[0];
        d[1] *= zoom[1];
    }
    rc.initial_radial_center[0] -= d[0] as i32;
    rc.initial_radial_center[1] -= d[1] as i32;
}
/// Texture creation decision (`radial_control_set_tex`): brush IDs only.
pub fn radial_control_set_tex(rc: &mut RadialControl, image_id_is_brush: bool, imbuf_ok: bool) {
    if image_id_is_brush && imbuf_ok {
        rc.has_texture = true;
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RadialPaintGeometry {
    pub r1: f32,
    pub r2: f32,
    pub rmin: f32,
    pub tex_radius: f32,
    pub alpha: f32,
    pub center: [i32; 2],
    pub text: String,
}
pub fn radial_control_paint_geometry(rc: &RadialControl, ui_scale: f32) -> RadialPaintGeometry {
    let size = radial_display_size(ui_scale);
    let min = radial_display_min_size(ui_scale);
    let width = radial_display_width(ui_scale);
    let (mut r1, mut r2, mut rmin, mut tex_radius, mut alpha, mut text) =
        (0.0, 0.0, 0.0, size, 0.75, String::new());
    match rc.subtype {
        PropSubtype::None | PropSubtype::Distance | PropSubtype::Pixel => {
            r1 = rc.current_value;
            r2 = rc.initial_value;
            tex_radius = r1;
        }
        PropSubtype::DistanceDiameter | PropSubtype::PixelDiameter => {
            r1 = rc.current_value / 2.0;
            r2 = rc.initial_value / 2.0;
            tex_radius = r1;
        }
        PropSubtype::Percentage => {
            r1 = rc.current_value / 100.0 * width + min;
            r2 = size;
            rmin = min;
            text = format!("{:3.1}%", rc.current_value);
            tex_radius = r1;
        }
        PropSubtype::Factor => {
            r1 = rc.current_value * width + min;
            r2 = size;
            rmin = min;
            alpha = rc.current_value / 2.0 + 0.5;
            text = format!("{:1.3}", rc.current_value);
            tex_radius = r1;
        }
        PropSubtype::Angle => {
            r1 = size;
            r2 = size;
            tex_radius = size;
            rmin = min;
            text = format!("{:3.2}", rc.current_value.to_degrees());
        }
        PropSubtype::Other => {}
    }
    let center = if rc.subtype == PropSubtype::Angle {
        rc.initial_radial_center
    } else {
        rc.initial_co
    };
    RadialPaintGeometry { r1, r2, rmin, tex_radius, alpha, center, text }
}
/// Curve falloff polyline points (`radial_control_paint_curve`).
pub fn radial_control_paint_curve(
    radius: f32,
    line_segments: i32,
    strength: impl Fn(f32, f32) -> f32,
) -> Vec<[f32; 2]> {
    let step = radius * 2.0 / line_segments as f32;
    let mut pts = Vec::new();
    for i in 0..line_segments {
        let h1 = strength(((i as f32 * step) - radius).abs(), radius);
        pts.push([-radius + i as f32 * step, h1 * radius]);
        let h2 = strength((((i + 1) as f32 * step) - radius).abs(), radius);
        pts.push([-radius + (i + 1) as f32 * step, h2 * radius]);
    }
    pts
}

pub const RC_PROP_ALLOW_MISSING: u32 = 1;
pub const RC_PROP_REQUIRE_FLOAT: u32 = 2;
pub const RC_PROP_REQUIRE_BOOL: u32 = 4;
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedPath {
    pub prop_type: PropType,
    pub array_length: i32,
    pub bool_value: bool,
    pub is_id: bool,
}
pub fn radial_control_get_path(
    op: &Operator,
    name: &str,
    req_length: i32,
    flags: u32,
    resolve: impl Fn(&str) -> Option<ResolvedPath>,
    actions: &mut Vec<OpAction>,
) -> Option<Option<ResolvedPath>> {
    if flags & RC_PROP_REQUIRE_BOOL != 0 && flags & RC_PROP_REQUIRE_FLOAT != 0 {
        actions.push(OpAction::Report {
            error: true,
            message: "Property cannot be both boolean and float".into(),
        });
        return None;
    }
    let path = prop_str(&op.properties, name);
    if path.is_empty() {
        return Some(None);
    }
    let Some(resolved) = resolve(path) else {
        if flags & RC_PROP_ALLOW_MISSING != 0 {
            return Some(None);
        }
        actions.push(OpAction::Report {
            error: true,
            message: format!("Could not resolve path '{name}'"),
        });
        return None;
    };
    if flags & (RC_PROP_REQUIRE_BOOL | RC_PROP_REQUIRE_FLOAT) != 0 {
        let bad = (flags & RC_PROP_REQUIRE_BOOL != 0 && resolved.prop_type != PropType::Bool)
            || (flags & RC_PROP_REQUIRE_FLOAT != 0 && resolved.prop_type != PropType::Float);
        if bad {
            actions.push(OpAction::Report {
                error: true,
                message: format!("Property from path '{name}' is not a float"),
            });
            return None;
        }
    }
    if resolved.array_length != req_length {
        actions.push(OpAction::Report {
            error: true,
            message: format!(
                "Property from path '{name}' has length {} instead of {}",
                resolved.array_length, req_length
            ),
        });
        return None;
    }
    Some(Some(resolved))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RadialPaths {
    pub data_path: String,
    pub use_secondary: bool,
}
pub fn radial_control_get_properties(
    op: &Operator,
    resolve: impl Fn(&str) -> Option<ResolvedPath>,
    actions: &mut Vec<OpAction>,
) -> Option<RadialPaths> {
    let use_secondary = radial_control_get_path(
        op,
        "use_secondary",
        0,
        RC_PROP_ALLOW_MISSING | RC_PROP_REQUIRE_BOOL,
        &resolve,
        actions,
    )?;
    let use_secondary = use_secondary.is_some_and(|r| r.bool_value);
    let data_path_name = if use_secondary { "data_path_secondary" } else { "data_path_primary" };
    let main = radial_control_get_path(op, data_path_name, 0, 0, &resolve, actions)?;
    if main.is_none() {
        return None;
    }
    for (name, len, flags) in [
        ("rotation_path", 0, RC_PROP_REQUIRE_FLOAT),
        ("color_path", 4, RC_PROP_REQUIRE_FLOAT),
        ("fill_color_path", 3, RC_PROP_REQUIRE_FLOAT),
        ("fill_color_override_path", 3, RC_PROP_REQUIRE_FLOAT),
        ("fill_color_override_test_path", 0, RC_PROP_REQUIRE_BOOL),
        ("zoom_path", 2, RC_PROP_REQUIRE_FLOAT | RC_PROP_ALLOW_MISSING),
    ] {
        radial_control_get_path(op, name, len, flags, &resolve, actions)?;
    }
    let image = radial_control_get_path(op, "image_id", 0, 0, &resolve, actions)?;
    if let Some(image) = image {
        if !image.is_id {
            actions.push(OpAction::Report {
                error: true,
                message: "Pointer from path image_id is not an ID".into(),
            });
            return None;
        }
    }
    Some(RadialPaths {
        data_path: prop_str(&op.properties, data_path_name).to_string(),
        use_secondary,
    })
}
pub fn radial_control_status(rc: &RadialControl, ui_name: &str) -> Vec<String> {
    vec![
        "Confirm".into(),
        "Cancel".into(),
        ui_name.to_string(),
        format!("Snap={}", rc.snap),
        format!("Precision Mode={}", rc.slow_mode),
    ]
}

#[allow(clippy::too_many_arguments)]
pub fn radial_control_invoke(
    op: &Operator,
    event: &Event,
    paths: Option<RadialPaths>,
    prop_type: PropType,
    subtype: PropSubtype,
    value: f32,
    ui_range: (f32, f32),
    zoom: Option<[f32; 2]>,
    image_id_is_brush: bool,
    imbuf_ok: bool,
    init_event: i32,
    orig_overlay_count: usize,
    ui_scale: f32,
    actions: &mut Vec<OpAction>,
) -> (u32, Option<RadialControl>) {
    if paths.is_none() {
        return (OPERATOR_CANCELLED, None);
    }
    let mut rc = RadialControl {
        type_: prop_type,
        subtype,
        zoom,
        init_event,
        orig_overlay_count,
        ..Default::default()
    };
    match prop_type {
        PropType::Int | PropType::Float => {
            rc.initial_value = value;
            rc.min_value = value.min(ui_range.0);
            rc.max_value = value.max(ui_range.1);
        }
        _ => {
            actions.push(OpAction::Report {
                error: true,
                message: "Property must be an integer or a float".into(),
            });
            return (OPERATOR_CANCELLED, None);
        }
    }
    if subtype == PropSubtype::Other {
        actions.push(OpAction::Report {
            error: true,
            message: "Property must be a none, distance, factor, percentage, angle, or pixel"
                .into(),
        });
        return (OPERATOR_CANCELLED, None);
    }
    rc.current_value = rc.initial_value;
    rc.use_secondary_tex = prop_bool(&op.properties, "secondary_tex");
    radial_control_set_initial_mouse(&mut rc, event, ui_scale);
    radial_control_set_tex(&mut rc, image_id_is_brush, imbuf_ok);
    actions.push(OpAction::CursorOverlayActivate { space: SPACE_TYPE_ANY, region: RGN_TYPE_ANY });
    actions.push(OpAction::AddModalHandler);
    (OPERATOR_RUNNING_MODAL, Some(rc))
}
pub fn radial_control_set_value(rc: &RadialControl, val: f32) -> Option<PropValue> {
    match rc.type_ {
        PropType::Int => Some(PropValue::Int(val as i32)),
        PropType::Float => Some(PropValue::Float(val)),
        _ => None,
    }
}
pub fn radial_control_cancel(rc: &RadialControl, actions: &mut Vec<OpAction>) {
    actions.push(OpAction::AreaStatusText { text: None });
    actions.push(OpAction::WorkspaceStatus { text: None });
    actions.push(OpAction::CursorOverlayEnd);
    actions.push(OpAction::Notifier { note: NC_WINDOW });
    let _ = rc;
}

fn wrap_angle(mut v: f32) -> f32 {
    v %= 2.0 * std::f32::consts::PI;
    if v < 0.0 {
        v += 2.0 * std::f32::consts::PI;
    }
    v
}
#[allow(clippy::too_many_arguments)]
pub fn radial_control_modal(
    rc: &mut RadialControl,
    op: &Operator,
    event: &Event,
    ui_scale: f32,
    num_input: Option<f32>,
    dial_angle: f32,
    op_undo_depth: i32,
    undo_compatible: bool,
    ot_name: &str,
    actions: &mut Vec<OpAction>,
) -> u32 {
    let mut ret = OPERATOR_RUNNING_MODAL;
    let mut handled = false;
    let apply_num = |rc: &mut RadialControl, mut v: f32| {
        if rc.subtype == PropSubtype::Angle {
            v = wrap_angle(v);
        }
        v = v.clamp(rc.min_value, rc.max_value);
        rc.current_value = v;
    };
    if event.val == KM_PRESS && rc.num_input_active {
        if let Some(v) = num_input {
            apply_num(rc, v);
            return OPERATOR_RUNNING_MODAL;
        }
    }
    match event.type_ {
        EVT_ESCKEY | RIGHTMOUSE => {
            if rc.init_event != RIGHTMOUSE {
                rc.current_value = rc.initial_value;
                ret = OPERATOR_CANCELLED;
            }
        }
        LEFTMOUSE | EVT_PADENTER | EVT_RETKEY => {
            actions.push(OpAction::PropertyUpdate { path: rc.prop_path.clone() });
            ret = OPERATOR_FINISHED;
        }
        MOUSEMOVE => {
            if !rc.num_input_active {
                let mut delta = [0.0f32, 0.0];
                let mut dist = 0.0f32;
                let mut angle_precision = 0.0f32;
                if rc.slow_mode {
                    if rc.subtype == PropSubtype::Angle {
                        delta[0] = (rc.initial_radial_center[0] - rc.slow_mouse[0]) as f32;
                        delta[1] = (rc.initial_radial_center[1] - rc.slow_mouse[1]) as f32;
                        angle_precision = -0.1 * dial_angle;
                        rc.dial_angle = dial_angle;
                    } else {
                        delta[0] = (rc.initial_radial_center[0] - rc.slow_mouse[0]) as f32;
                        if let Some(zoom) = rc.zoom {
                            delta[0] /= zoom[0];
                        }
                        dist = delta[0].abs();
                        let mut dx = (event.xy[0] - rc.slow_mouse[0]) as f32;
                        if let Some(zoom) = rc.zoom {
                            dx /= zoom[0];
                        }
                        dist += 0.1 * dx;
                    }
                } else {
                    delta[0] = (rc.initial_radial_center[0] - event.xy[0]) as f32;
                    delta[1] = (rc.initial_radial_center[1] - event.xy[1]) as f32;
                    if let Some(zoom) = rc.zoom {
                        delta[0] /= zoom[0];
                        delta[1] /= zoom[1];
                    }
                    dist = if rc.subtype == PropSubtype::Angle {
                        (delta[0] * delta[0] + delta[1] * delta[1]).sqrt()
                    } else {
                        (-delta[0]).clamp(0.0, f32::MAX)
                    };
                }
                if matches!(
                    rc.subtype,
                    PropSubtype::DistanceDiameter | PropSubtype::PixelDiameter
                ) {
                    dist *= 2.0;
                }
                let mut new_value = match rc.subtype {
                    PropSubtype::None
                    | PropSubtype::Distance
                    | PropSubtype::DistanceDiameter
                    | PropSubtype::Pixel
                    | PropSubtype::PixelDiameter => {
                        let mut v = dist;
                        if rc.snap {
                            v = ((v as i32 + 5) / 10 * 10) as f32;
                        }
                        v
                    }
                    PropSubtype::Percentage => {
                        let mut v = (dist - radial_display_min_size(ui_scale))
                            / radial_display_width(ui_scale)
                            * 100.0;
                        if rc.snap {
                            v = (((v + 2.5) as i32) / 5 * 5) as f32;
                        }
                        v
                    }
                    PropSubtype::Factor => {
                        let mut v = (radial_display_size(ui_scale) - dist)
                            / radial_display_width(ui_scale);
                        if rc.snap {
                            v = ((v * 10.0).ceil() as i32 as f32 * 10.0) / 100.0;
                        }
                        1.0 - v
                    }
                    PropSubtype::Angle => {
                        let mut v = wrap_angle(
                            delta[1].atan2(delta[0]) + std::f32::consts::PI + angle_precision,
                        );
                        if rc.snap {
                            v = (((v.to_degrees() as i32 + 5) / 10 * 10) as f32).to_radians();
                        }
                        v
                    }
                    PropSubtype::Other => dist,
                };
                new_value = new_value.clamp(rc.min_value, rc.max_value);
                rc.current_value = new_value;
                handled = true;
            }
        }
        EVT_LEFTSHIFTKEY | EVT_RIGHTSHIFTKEY => {
            if event.val == KM_PRESS {
                rc.slow_mouse = event.xy;
                rc.slow_mode = true;
                if rc.subtype == PropSubtype::Angle {
                    rc.has_dial = true;
                }
                handled = true;
            }
            if event.val == KM_RELEASE {
                rc.slow_mode = false;
                rc.has_dial = false;
                handled = true;
            }
        }
        EVT_LEFTCTRLKEY | EVT_RIGHTCTRLKEY => {
            if event.val == KM_PRESS {
                rc.snap = true;
                handled = true;
            }
            if event.val == KM_RELEASE {
                rc.snap = false;
                handled = true;
            }
        }
        _ => {}
    }
    if !handled && event.val == KM_PRESS {
        if let Some(v) = num_input {
            rc.num_input_active = true;
            apply_num(rc, v);
            return OPERATOR_RUNNING_MODAL;
        }
    }
    if !handled
        && event.val == KM_RELEASE
        && rc.init_event == event.type_
        && prop_bool(&op.properties, "release_confirm")
    {
        actions.push(OpAction::PropertyUpdate { path: rc.prop_path.clone() });
        ret = OPERATOR_FINISHED;
    }
    actions.push(OpAction::TagRedrawRegion);
    if ret & OPERATOR_FINISHED != 0 && op_undo_depth == 0 && undo_compatible {
        actions.push(OpAction::UndoPush { name: ot_name.to_string() });
    }
    if ret != OPERATOR_RUNNING_MODAL {
        radial_control_cancel(rc, actions);
    }
    ret
}
pub fn radial_control_definition() -> OperatorType {
    let mut o = ot(
        "Radial Control",
        "WM_OT_radial_control",
        "Set some size property (e.g. brush size) with mouse wheel",
    );
    o.invoke = Some("radial_control_invoke");
    o.modal = Some("radial_control_modal");
    o.cancel = Some("radial_control_cancel");
    o.flag = OPTYPE_REGISTER | OPTYPE_BLOCKING;
    for (id, label, desc) in [
        ("data_path_primary", "Primary Data Path", "Primary path of property to be set by the radial control"),
        ("data_path_secondary", "Secondary Data Path", "Secondary path of property to be set by the radial control"),
        ("use_secondary", "Use Secondary", "Path of property to select between the primary and secondary data paths"),
        ("rotation_path", "Rotation Path", "Path of property used to rotate the texture display"),
        ("color_path", "Color Path", "Path of property used to set the color of the control"),
        ("fill_color_path", "Fill Color Path", "Path of property used to set the fill color of the control"),
        ("fill_color_override_path", "Fill Color Override Path", ""),
        ("fill_color_override_test_path", "Fill Color Override Test", ""),
        ("zoom_path", "Zoom Path", "Path of property used to set the zoom level for the control"),
        ("image_id", "Image ID", "Path of ID that is used to generate an image for the control"),
    ] {
        let mut p = str_prop(id, label, desc);
        p.skip_save = true;
        o.props.push(p);
    }
    let mut secondary = bool_prop("secondary_tex", "Secondary Texture", false);
    secondary.description = "Tweak brush secondary/mask texture";
    secondary.skip_save = true;
    o.props.push(secondary);
    let mut release = bool_prop("release_confirm", "Confirm On Release", false);
    release.description = "Finish operation on key release";
    release.skip_save = true;
    o.props.push(release);
    o
}

/* Redraw timer. */
pub const RT_DRAW_REGION: i32 = 0;
pub const RT_DRAW_REGION_SWAP: i32 = 1;
pub const RT_DRAW_WINDOW: i32 = 2;
pub const RT_DRAW_WINDOW_SWAP: i32 = 3;
pub const RT_ANIMATION_STEP: i32 = 4;
pub const RT_ANIMATION_PLAY: i32 = 5;
pub const RT_UNDO: i32 = 6;
pub const REDRAW_TIMER_TYPE_ITEMS: &[EnumItem] = &[
    enum_item(RT_DRAW_REGION, "DRAW", "Draw Region", "Draw region"),
    enum_item(RT_DRAW_REGION_SWAP, "DRAW_SWAP", "Draw Region & Swap", "Draw region and swap"),
    enum_item(RT_DRAW_WINDOW, "DRAW_WIN", "Draw Window", "Draw window"),
    enum_item(RT_DRAW_WINDOW_SWAP, "DRAW_WIN_SWAP", "Draw Window & Swap", "Draw window and swap"),
    enum_item(RT_ANIMATION_STEP, "ANIM_STEP", "Animation Step", "Animation steps"),
    enum_item(RT_ANIMATION_PLAY, "ANIM_PLAY", "Animation Play", "Animation playback"),
    enum_item(RT_UNDO, "UNDO", "Undo/Redo", "Undo and redo"),
];
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneFrames {
    pub cfra: i32,
    pub sfra: i32,
    pub efra: i32,
}
pub fn redraw_timer_window_swap(area_count: usize, actions: &mut Vec<OpAction>) {
    for _ in 0..area_count {
        actions.push(OpAction::TagRedrawRegion);
    }
    actions.push(OpAction::DrawUpdate);
}
#[allow(clippy::too_many_arguments)]
pub fn redraw_timer_step(
    type_: i32,
    scene: &mut SceneFrames,
    cfra: i32,
    steps_done: i32,
    steps_total: i32,
    has_region: bool,
    visible_regions: usize,
    area_count: usize,
    actions: &mut Vec<OpAction>,
) {
    match type_ {
        RT_DRAW_REGION => {
            if has_region {
                actions.push(OpAction::DrawRegionTest);
            }
        }
        RT_DRAW_REGION_SWAP => {
            actions.push(OpAction::TagRedrawRegion);
            actions.push(OpAction::DrawUpdate);
        }
        RT_DRAW_WINDOW => {
            for _ in 0..visible_regions {
                actions.push(OpAction::DrawRegionTest);
            }
        }
        RT_DRAW_WINDOW_SWAP => redraw_timer_window_swap(area_count, actions),
        RT_ANIMATION_STEP => {
            scene.cfra += if cfra == scene.cfra { 1 } else { -1 };
            actions.push(OpAction::SceneGraphUpdate);
        }
        RT_ANIMATION_PLAY => {
            let mut tot = scene.efra - scene.sfra + 1;
            let frames_total = tot * steps_total;
            let mut frames_done = tot * steps_done;
            while tot > 0 {
                tot -= 1;
                actions.push(OpAction::ProgressSet {
                    progress: frames_done as f32 / frames_total as f32,
                });
                frames_done += 1;
                scene.cfra += 1;
                if scene.cfra > scene.efra {
                    scene.cfra = scene.sfra;
                }
                actions.push(OpAction::SceneGraphUpdate);
                redraw_timer_window_swap(area_count, actions);
            }
        }
        _ => {
            actions.push(OpAction::UndoPop);
            actions.push(OpAction::RefreshWmDepsgraph);
            actions.push(OpAction::UndoRedo);
            actions.push(OpAction::RefreshWmDepsgraph);
        }
    }
}
pub fn redraw_timer_poll(background: bool, has_window: bool) -> bool {
    !background && has_window
}
#[allow(clippy::too_many_arguments)]
pub fn redraw_timer_exec(
    op: &Operator,
    scene: &mut SceneFrames,
    has_region: bool,
    visible_regions: usize,
    area_count: usize,
    mut now_seconds: impl FnMut() -> f64,
    actions: &mut Vec<OpAction>,
) -> u32 {
    let type_ = prop_int(&op.properties, "type");
    let iter = prop_int(&op.properties, "iterations");
    let time_limit = match prop_get(&op.properties, "time_limit") {
        Some(PropValue::Float(v)) => f64::from(*v),
        _ => 0.0,
    };
    let cfra = scene.cfra;
    let infostr = REDRAW_TIMER_TYPE_ITEMS
        .iter()
        .find(|i| i.value == type_)
        .map(|i| i.description)
        .unwrap_or_default();
    actions.push(OpAction::CursorWait { on: true });
    let time_start = now_seconds();
    actions.push(OpAction::MakeDrawable);
    let mut iter_steps = 0;
    let mut a = 0;
    while a < iter {
        if type_ == RT_ANIMATION_PLAY {
            actions.push(OpAction::WorkspaceStatus {
                text: Some(format!("{} / {} {}", a + 1, iter, infostr)),
            });
        }
        redraw_timer_step(
            type_, scene, cfra, a, iter, has_region, visible_regions, area_count, actions,
        );
        iter_steps += 1;
        if time_limit != 0.0 {
            if now_seconds() - time_start > time_limit {
                break;
            }
            a = 0;
        } else {
            a += 1;
        }
    }
    let time_delta = (now_seconds() - time_start) * 1000.0;
    if type_ == RT_ANIMATION_PLAY {
        actions.push(OpAction::WorkspaceStatus { text: None });
        actions.push(OpAction::ProgressClear);
    }
    actions.push(OpAction::CursorWait { on: false });
    actions.push(OpAction::Report {
        error: false,
        message: format!(
            "{} \u{00d7} {}: {:.4} ms, average: {:.8} ms",
            iter_steps,
            infostr,
            time_delta,
            time_delta / iter_steps as f64
        ),
    });
    OPERATOR_FINISHED
}
pub fn redraw_timer_definition() -> OperatorType {
    let mut o = ot(
        "Redraw Timer",
        "WM_OT_redraw_timer",
        "Simple redraw timer to test the speed of updating the interface",
    );
    o.invoke = Some("WM_menu_invoke");
    o.exec = Some("redraw_timer_exec");
    o.poll = Some("redraw_timer_poll");
    let mut p = PropDef::new("type", "Type", "enum");
    p.items = REDRAW_TIMER_TYPE_ITEMS;
    p.default = Some(PropValue::Enum(RT_DRAW_REGION));
    o.props.push(p);
    o.prop = Some("type");
    let mut p = PropDef::new("iterations", "Iterations", "int");
    p.description = "Number of times to redraw";
    p.default = Some(PropValue::Int(10));
    p.range = Some((1.0, f64::from(i32::MAX)));
    p.soft_range = Some((1.0, 1000.0));
    o.props.push(p);
    let mut p = PropDef::new("time_limit", "Time Limit", "float");
    p.description = "Seconds to run the test for (override iterations)";
    p.range = Some((0.0, f64::from(f32::MAX)));
    p.soft_range = Some((0.0, 60.0));
    o.props.push(p);
    o
}
pub fn memory_statistics_exec(actions: &mut Vec<OpAction>) -> u32 {
    actions.push(OpAction::MemStatsPrint);
    OPERATOR_FINISHED
}

/* Previews. */
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewId {
    pub name: String,
    pub id_type: &'static str,
    pub editable: bool,
    pub users: i32,
    pub tagged: bool,
}
pub fn previews_id_ensure(id: &PreviewId, actions: &mut Vec<OpAction>) {
    debug_assert!(matches!(id.id_type, "ID_MA" | "ID_TE" | "ID_IM" | "ID_WO" | "ID_LA"));
    if id.editable && id.users != 0 {
        actions.push(OpAction::IconRenderId { id: id.name.clone(), size: "ICON_SIZE_ICON" });
        actions.push(OpAction::IconRenderId { id: id.name.clone(), size: "ICON_SIZE_PREVIEW" });
    }
}
pub fn previews_ensure_exec(
    scene_linked: &mut [PreviewId],
    library: &mut [PreviewId],
    actions: &mut Vec<OpAction>,
) -> u32 {
    // Tag library lists, render through scenes first, then leftovers.
    for id in library.iter_mut() {
        if matches!(id.id_type, "ID_MA" | "ID_TE" | "ID_IM" | "ID_WO" | "ID_LA") {
            id.tagged = true;
        }
    }
    for id in scene_linked.iter_mut() {
        if id.tagged {
            previews_id_ensure(id, actions);
            id.tagged = false;
            if let Some(lib) = library.iter_mut().find(|l| l.name == id.name) {
                lib.tagged = false;
            }
        }
    }
    for id in library.iter_mut() {
        if id.tagged {
            previews_id_ensure(id, actions);
            id.tagged = false;
        }
    }
    OPERATOR_FINISHED
}
pub const PREVIEW_FILTER_ALL: i32 = 0;
pub const PREVIEW_FILTER_GEOMETRY: i32 = 1;
pub const PREVIEW_FILTER_SHADING: i32 = 2;
pub const PREVIEW_FILTER_SCENE: i32 = 3;
pub const PREVIEW_FILTER_COLLECTION: i32 = 4;
pub const PREVIEW_FILTER_OBJECT: i32 = 5;
pub const PREVIEW_FILTER_MATERIAL: i32 = 6;
pub const PREVIEW_FILTER_LIGHT: i32 = 7;
pub const PREVIEW_FILTER_WORLD: i32 = 8;
pub const PREVIEW_FILTER_TEXTURE: i32 = 9;
pub const PREVIEW_FILTER_IMAGE: i32 = 10;
pub const PREVIEW_ID_TYPE_ITEMS: &[EnumItem] = &[
    enum_item(PREVIEW_FILTER_ALL, "ALL", "All Types", ""),
    enum_item(PREVIEW_FILTER_GEOMETRY, "GEOMETRY", "All Geometry Types", "Clear previews for scenes, collections and objects"),
    enum_item(PREVIEW_FILTER_SHADING, "SHADING", "All Shading Types", "Clear previews for materials, lights, worlds, textures and images"),
    enum_item(PREVIEW_FILTER_SCENE, "SCENE", "Scenes", ""),
    enum_item(PREVIEW_FILTER_COLLECTION, "COLLECTION", "Collections", ""),
    enum_item(PREVIEW_FILTER_OBJECT, "OBJECT", "Objects", ""),
    enum_item(PREVIEW_FILTER_MATERIAL, "MATERIAL", "Materials", ""),
    enum_item(PREVIEW_FILTER_LIGHT, "LIGHT", "Lights", ""),
    enum_item(PREVIEW_FILTER_WORLD, "WORLD", "Worlds", ""),
    enum_item(PREVIEW_FILTER_TEXTURE, "TEXTURE", "Textures", ""),
    enum_item(PREVIEW_FILTER_IMAGE, "IMAGE", "Images", ""),
];
pub const FILTER_ID_GR: u64 = 1 << 6;
pub const FILTER_ID_IM: u64 = 1 << 7;
pub const FILTER_ID_LA: u64 = 1 << 8;
pub const FILTER_ID_MA: u64 = 1 << 11;
pub const FILTER_ID_OB: u64 = 1 << 17;
pub const FILTER_ID_SCE: u64 = 1 << 20;
pub const FILTER_ID_TE: u64 = 1 << 23;
pub const FILTER_ID_WO: u64 = 1 << 26;
pub fn preview_filter_to_idfilter(filter: i32) -> u64 {
    match filter {
        PREVIEW_FILTER_ALL => {
            FILTER_ID_SCE | FILTER_ID_GR | FILTER_ID_OB | FILTER_ID_MA | FILTER_ID_LA
                | FILTER_ID_WO | FILTER_ID_TE | FILTER_ID_IM
        }
        PREVIEW_FILTER_GEOMETRY => FILTER_ID_SCE | FILTER_ID_GR | FILTER_ID_OB,
        PREVIEW_FILTER_SHADING => FILTER_ID_MA | FILTER_ID_LA | FILTER_ID_WO | FILTER_ID_TE | FILTER_ID_IM,
        PREVIEW_FILTER_SCENE => FILTER_ID_SCE,
        PREVIEW_FILTER_COLLECTION => FILTER_ID_GR,
        PREVIEW_FILTER_OBJECT => FILTER_ID_OB,
        PREVIEW_FILTER_MATERIAL => FILTER_ID_MA,
        PREVIEW_FILTER_LIGHT => FILTER_ID_LA,
        PREVIEW_FILTER_WORLD => FILTER_ID_WO,
        PREVIEW_FILTER_TEXTURE => FILTER_ID_TE,
        PREVIEW_FILTER_IMAGE => FILTER_ID_IM,
        _ => 0,
    }
}
pub fn id_type_filter(id_type: &str) -> u64 {
    match id_type {
        "ID_SCE" => FILTER_ID_SCE,
        "ID_GR" => FILTER_ID_GR,
        "ID_OB" => FILTER_ID_OB,
        "ID_MA" => FILTER_ID_MA,
        "ID_LA" => FILTER_ID_LA,
        "ID_WO" => FILTER_ID_WO,
        "ID_TE" => FILTER_ID_TE,
        "ID_IM" => FILTER_ID_IM,
        _ => 0,
    }
}
pub fn previews_clear_exec(
    op: &Operator,
    lists: &[Vec<PreviewId>],
    actions: &mut Vec<OpAction>,
) -> u32 {
    let id_filters = preview_filter_to_idfilter(prop_int(&op.properties, "id_type") as u64 as i32);
    for list in lists {
        let Some(first) = list.first() else { continue };
        if id_type_filter(first.id_type) & id_filters == 0 {
            continue;
        }
        for id in list {
            actions.push(OpAction::PreviewClear { id: id.name.clone() });
        }
    }
    OPERATOR_FINISHED
}
pub fn doc_view_manual_ui_context_exec(
    manual_id: Option<&str>,
    call_result: u32,
    actions: &mut Vec<OpAction>,
) -> u32 {
    match manual_id {
        Some(id) => {
            actions.push(OpAction::DocViewManual { doc_id: id.to_string() });
            call_result
        }
        None => OPERATOR_CANCELLED,
    }
}

/* Gesture modal keymaps. */
pub const GESTURE_MODAL_CANCEL: i32 = 1;
pub const GESTURE_MODAL_CONFIRM: i32 = 2;
pub const GESTURE_MODAL_SELECT: i32 = 3;
pub const GESTURE_MODAL_DESELECT: i32 = 4;
pub const GESTURE_MODAL_NOP: i32 = 5;
pub const GESTURE_MODAL_CIRCLE_ADD: i32 = 6;
pub const GESTURE_MODAL_CIRCLE_SUB: i32 = 7;
pub const GESTURE_MODAL_BEGIN: i32 = 8;
pub const GESTURE_MODAL_IN: i32 = 9;
pub const GESTURE_MODAL_OUT: i32 = 10;
pub const GESTURE_MODAL_CIRCLE_SIZE: i32 = 11;
pub const GESTURE_MODAL_MOVE: i32 = 12;
pub const GESTURE_MODAL_SNAP: i32 = 13;
pub const GESTURE_MODAL_FLIP: i32 = 14;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GestureKeymap {
    pub idname: &'static str,
    pub modal_items: Vec<EnumItem>,
    pub assign: Vec<&'static str>,
}
fn gesture(idname: &'static str, items: &[(i32, &'static str, &'static str)], assign: &[&'static str]) -> GestureKeymap {
    GestureKeymap {
        idname,
        modal_items: items.iter().map(|(v, id, name)| enum_item(*v, id, name, "")).collect(),
        assign: assign.to_vec(),
    }
}
pub fn gesture_circle_modal_keymap() -> GestureKeymap {
    gesture(
        "View3D Gesture Circle",
        &[
            (GESTURE_MODAL_CANCEL, "CANCEL", "Cancel"),
            (GESTURE_MODAL_CONFIRM, "CONFIRM", "Confirm"),
            (GESTURE_MODAL_CIRCLE_ADD, "ADD", "Add"),
            (GESTURE_MODAL_CIRCLE_SUB, "SUBTRACT", "Subtract"),
            (GESTURE_MODAL_CIRCLE_SIZE, "SIZE", "Size"),
            (GESTURE_MODAL_SELECT, "SELECT", "Select"),
            (GESTURE_MODAL_DESELECT, "DESELECT", "Deselect"),
            (GESTURE_MODAL_NOP, "NOP", "No Operation"),
        ],
        &[
            "VIEW3D_OT_select_circle",
            "UV_OT_select_circle",
            "SEQUENCER_OT_select_circle",
            "CLIP_OT_select_circle",
            "MASK_OT_select_circle",
            "NODE_OT_select_circle",
            "GRAPH_OT_select_circle",
            "ACTION_OT_select_circle",
        ],
    )
}
pub fn gesture_straightline_modal_keymap() -> GestureKeymap {
    gesture(
        "Gesture Straight Line",
        &[
            (GESTURE_MODAL_CANCEL, "CANCEL", "Cancel"),
            (GESTURE_MODAL_SELECT, "SELECT", "Select"),
            (GESTURE_MODAL_BEGIN, "BEGIN", "Begin"),
            (GESTURE_MODAL_MOVE, "MOVE", "Move"),
            (GESTURE_MODAL_SNAP, "SNAP", "Snap"),
            (GESTURE_MODAL_FLIP, "FLIP", "Flip"),
        ],
        &[
            "IMAGE_OT_sample_line",
            "PAINT_OT_weight_gradient",
            "MESH_OT_bisect",
            "PAINT_OT_mask_line_gesture",
            "SCULPT_OT_face_set_line_gesture",
            "SCULPT_OT_trim_line_gesture",
            "SCULPT_OT_project_line_gesture",
            "PAINT_OT_hide_show_line_gesture",
        ],
    )
}
pub fn gesture_box_modal_keymap() -> GestureKeymap {
    gesture(
        "Gesture Box",
        &[
            (GESTURE_MODAL_CANCEL, "CANCEL", "Cancel"),
            (GESTURE_MODAL_SELECT, "SELECT", "Select"),
            (GESTURE_MODAL_DESELECT, "DESELECT", "Deselect"),
            (GESTURE_MODAL_BEGIN, "BEGIN", "Begin"),
            (GESTURE_MODAL_MOVE, "MOVE", "Move"),
        ],
        &[
            "ACTION_OT_select_box",
            "ANIM_OT_channels_select_box",
            "ANIM_OT_previewrange_set",
            "INFO_OT_select_box",
            "FILE_OT_select_box",
            "GRAPH_OT_select_box",
            "MARKER_OT_select_box",
            "NLA_OT_select_box",
            "NODE_OT_select_box",
            "NODE_OT_viewer_border",
            "PAINT_OT_hide_show",
            "OUTLINER_OT_select_box",
            "SEQUENCER_OT_select_box",
            "SEQUENCER_OT_box_blade",
            "SEQUENCER_OT_view_ghost_border",
            "UV_OT_select_box",
            "UV_OT_custom_region_set",
            "CLIP_OT_select_box",
            "CLIP_OT_graph_select_box",
            "MASK_OT_select_box",
            "PAINT_OT_mask_box_gesture",
            "SCULPT_OT_face_set_box_gesture",
            "SCULPT_OT_trim_box_gesture",
            "VIEW2D_OT_zoom_border",
            "VIEW3D_OT_clip_border",
            "VIEW3D_OT_render_border",
            "VIEW3D_OT_select_box",
            "VIEW3D_OT_zoom_border",
            "IMAGE_OT_render_border",
            "IMAGE_OT_view_zoom_border",
            "GREASE_PENCIL_OT_erase_box",
        ],
    )
}
pub fn gesture_lasso_modal_keymap() -> GestureKeymap {
    gesture(
        "Gesture Lasso",
        &[(GESTURE_MODAL_MOVE, "MOVE", "Move")],
        &[
            "VIEW3D_OT_select_lasso",
            "MASK_OT_select_lasso",
            "PAINT_OT_mask_lasso_gesture",
            "SCULPT_OT_face_set_lasso_gesture",
            "SCULPT_OT_trim_lasso_gesture",
            "ACTION_OT_select_lasso",
            "CLIP_OT_select_lasso",
            "GRAPH_OT_select_lasso",
            "NODE_OT_select_lasso",
            "UV_OT_select_lasso",
            "SEQUENCER_OT_select_lasso",
            "PAINT_OT_hide_show_lasso_gesture",
            "GREASE_PENCIL_OT_erase_lasso",
        ],
    )
}
pub fn gesture_polyline_modal_keymap() -> GestureKeymap {
    gesture(
        "Gesture Polyline",
        &[
            (GESTURE_MODAL_CONFIRM, "CONFIRM", "Confirm"),
            (GESTURE_MODAL_CANCEL, "CANCEL", "Cancel"),
            (GESTURE_MODAL_SELECT, "SELECT", "Select"),
            (GESTURE_MODAL_MOVE, "MOVE", "Move"),
        ],
        &[
            "PAINT_OT_hide_show_polyline_gesture",
            "PAINT_OT_mask_polyline_gesture",
            "SCULPT_OT_face_set_polyline_gesture",
            "SCULPT_OT_trim_polyline_gesture",
        ],
    )
}
pub fn gesture_zoom_border_modal_keymap() -> GestureKeymap {
    gesture(
        "Gesture Zoom Border",
        &[
            (GESTURE_MODAL_CANCEL, "CANCEL", "Cancel"),
            (GESTURE_MODAL_IN, "IN", "In"),
            (GESTURE_MODAL_OUT, "OUT", "Out"),
            (GESTURE_MODAL_BEGIN, "BEGIN", "Begin"),
        ],
        &["VIEW2D_OT_zoom_border", "VIEW3D_OT_zoom_border", "IMAGE_OT_view_zoom_border"],
    )
}
/// `wm_window_keymap`: Window keymap, gizmos, gesture modal keymaps
/// (circle, box, zoom-border, straight-line, lasso, polyline), fix linking.
/// Already-initialised modal keymaps are left alone upstream.
pub fn window_keymap(existing_modal: &[&str]) -> Vec<GestureKeymap> {
    [
        gesture_circle_modal_keymap(),
        gesture_box_modal_keymap(),
        gesture_zoom_border_modal_keymap(),
        gesture_straightline_modal_keymap(),
        gesture_lasso_modal_keymap(),
        gesture_polyline_modal_keymap(),
    ]
    .into_iter()
    .filter(|g| !existing_modal.contains(&g.idname))
    .collect()
}

/* RNA ID enum item functions. */
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdEnumSource {
    pub name_with_prefix: String,
    pub id_type: &'static str,
    pub linked: bool,
    pub has_asset_data: bool,
    pub library_icon: Option<&'static str>,
    pub collection_color_icon: Option<&'static str>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdEnumItem {
    pub identifier: String,
    pub name: String,
    pub value: i32,
    pub icon: Option<&'static str>,
}
pub fn id_enum_filter_single(id: &IdEnumSource, user_data_name: Option<&str>) -> bool {
    Some(id.name_with_prefix.as_str()) != user_data_name
}
pub fn id_enum_filter_single_and_assets(id: &IdEnumSource, user_data_name: Option<&str>) -> bool {
    id_enum_filter_single(id, user_data_name) && !id.has_asset_data
}
pub fn rna_id_itemf(
    ids: Option<&[IdEnumSource]>,
    local: bool,
    filter: Option<(&dyn Fn(&IdEnumSource) -> bool,)>,
) -> Vec<IdEnumItem> {
    let mut items = Vec::new();
    let mut i = 0;
    if let Some(ids) = ids {
        for id in ids {
            if let Some((f,)) = filter {
                if !f(id) {
                    i += 1;
                    continue;
                }
            }
            if !local || !id.linked {
                let name: String = id.name_with_prefix.chars().skip(2).collect();
                let icon = id.library_icon.or_else(|| {
                    if id.id_type == "ID_GR" { id.collection_color_icon } else { None }
                });
                items.push(IdEnumItem { identifier: name.clone(), name, value: i, icon });
                i += 1;
            }
        }
    }
    items
}
macro_rules! id_itemf {
    ($name:ident, $local:expr) => {
        pub fn $name(ids: Option<&[IdEnumSource]>) -> Vec<IdEnumItem> {
            rna_id_itemf(ids, $local, None)
        }
    };
}
id_itemf!(rna_action_itemf, false);
id_itemf!(rna_collection_itemf, false);
id_itemf!(rna_collection_local_itemf, true);
id_itemf!(rna_image_itemf, false);
id_itemf!(rna_image_local_itemf, true);
id_itemf!(rna_scene_itemf, false);
id_itemf!(rna_scene_local_itemf, true);
id_itemf!(rna_movieclip_itemf, false);
id_itemf!(rna_movieclip_local_itemf, true);
id_itemf!(rna_mask_itemf, false);
id_itemf!(rna_mask_local_itemf, true);
pub fn rna_scene_without_sequencer_scene_itemf(
    ids: Option<&[IdEnumSource]>,
    sequencer_scene_name: Option<&str>,
) -> Vec<IdEnumItem> {
    let filter = |id: &IdEnumSource| id_enum_filter_single_and_assets(id, sequencer_scene_name);
    rna_id_itemf(ids, false, Some((&filter,)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idnames_and_pystring() {
        assert_eq!(operator_py_idname("MESH_OT_primitive_cube_add"), "mesh.primitive_cube_add");
        assert_eq!(operator_bl_idname("mesh.primitive_cube_add"), "MESH_OT_primitive_cube_add");
        assert!(operator_bl_idname_is_valid("MESH_OT_cube_add"));
        assert!(!operator_bl_idname_is_valid("mesh_OT_cube_add"));
        assert!(!operator_bl_idname_is_valid("_OT_cube"));
        let mut reports = Vec::new();
        assert!(operator_idname_ok_or_report(&mut reports, "mesh.cube_add"));
        assert!(!operator_idname_ok_or_report(&mut reports, "Mesh.cube"));
        assert_eq!(
            operator_pystring_ex("MESH_OT_cube_add", None, "size=2"),
            "bpy.ops.mesh.cube_add(size=2)"
        );
        // Literal upstream find() semantics: no abbreviation for normal input.
        assert_eq!(
            operator_pystring_abbreviate("bpy.ops.mesh.cube_add(size=2, location=(0, 0, 0))", 5),
            "bpy.ops.mesh.cube_add(size=2, location=(0, 0, 0))"
        );
    }
    #[test]
    fn definitions_and_registration() {
        let defs = operator_definitions(true);
        assert!(defs.iter().any(|d| d.idname == "WM_OT_radial_control"));
        assert!(defs.iter().any(|d| d.idname == "WM_OT_console_toggle"));
        assert!(!operator_definitions(false).iter().any(|d| d.idname == "WM_OT_console_toggle"));
        let order = operatortypes_register_order(false, false);
        assert_eq!(order.first(), Some(&"WM_OT_window_close"));
        assert_eq!(order.last(), Some(&"GIZMOGROUP_OT_gizmo_tweak"));
        assert_eq!(gesture_box_modal_keymap().assign.len(), 31);
        assert_eq!(window_keymap(&["Gesture Box"]).len(), 5);
    }
    #[test]
    fn radial_modal_factor_and_cancel() {
        let mut rc = RadialControl {
            type_: PropType::Float,
            subtype: PropSubtype::Factor,
            initial_value: 0.5,
            current_value: 0.5,
            min_value: 0.0,
            max_value: 1.0,
            initial_co: [200, 100],
            initial_radial_center: [200, 100],
            ..Default::default()
        };
        let op = Operator::default();
        let ev = Event { type_: MOUSEMOVE, xy: [400, 100], ..Default::default() };
        let mut actions = Vec::new();
        let ret = radial_control_modal(&mut rc, &op, &ev, 1.0, None, 0.0, 1, false, "Radial", &mut actions);
        assert_eq!(ret, OPERATOR_RUNNING_MODAL);
        // dist = 200 = display size, factor = 1 - (200-200)/165 = 1.
        assert_eq!(rc.current_value, 1.0);
        let esc = Event { type_: EVT_ESCKEY, val: KM_PRESS, ..Default::default() };
        assert_eq!(
            radial_control_modal(&mut rc, &op, &esc, 1.0, None, 0.0, 1, false, "Radial", &mut actions),
            OPERATOR_CANCELLED
        );
        assert_eq!(rc.current_value, 0.5);
    }
    #[test]
    fn generic_select_and_last_props() {
        let mut op = Operator { idname: "MESH_OT_x".into(), ..Default::default() };
        let ev = Event { type_: LEFTMOUSE, val: KM_PRESS, mval: [5, 5], ..Default::default() };
        let mut actions = Vec::new();
        let ret = generic_select_invoke(&mut op, &ev, [5, 5], |_, _| false, |_| OPERATOR_FINISHED, &mut actions);
        assert_eq!(ret, OPERATOR_FINISHED | OPERATOR_PASS_THROUGH);
        assert!(prop_bool(&op.properties, "wait_to_deselect_others"));
        let mut ot = OperatorType::default();
        ot.props.push(PropDef::new("size", "Size", "float"));
        prop_set(&mut op.properties, "size", PropValue::Float(2.0));
        assert!(last_properties_store(&op, &mut ot));
        let mut op2 = Operator::default();
        assert!(last_properties_init(&mut op2, &ot));
        assert_eq!(prop_get(&op2.properties, "size"), Some(&PropValue::Float(2.0)));
    }
    #[test]
    fn previews_and_itemf() {
        assert_eq!(
            preview_filter_to_idfilter(PREVIEW_FILTER_GEOMETRY),
            FILTER_ID_SCE | FILTER_ID_GR | FILTER_ID_OB
        );
        let ids = vec![
            IdEnumSource {
                name_with_prefix: "SCEHome".into(),
                id_type: "ID_SCE",
                linked: false,
                has_asset_data: false,
                library_icon: None,
                collection_color_icon: None,
            },
            IdEnumSource {
                name_with_prefix: "SCELinked".into(),
                id_type: "ID_SCE",
                linked: true,
                has_asset_data: false,
                library_icon: Some("ICON_LIBRARY_DATA_DIRECT"),
                collection_color_icon: None,
            },
        ];
        assert_eq!(rna_scene_itemf(Some(&ids)).len(), 2);
        assert_eq!(rna_scene_local_itemf(Some(&ids)).len(), 1);
        assert_eq!(rna_scene_itemf(Some(&ids))[1].value, 1);
    }
}
