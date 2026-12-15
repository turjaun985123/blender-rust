//! Rust equivalent of upstream `wm_operator_props.cc`: shared operator
//! property-definition tables over a stand-in property list, plus the
//! border / checker-interval / id-lookup accessors.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_operator_props.cc";
pub const ORIGINAL_LINES: u32 = 698;
pub const STATUS: &str = "written";

pub const FILE_MAX: i32 = 1024;
pub const MAX_ID_NAME: i32 = 258;
pub const FILE_SAVE: i32 = 1;
pub const FILE_LOADLIB: i32 = 1;
pub const FILE_SPECIAL: i32 = 9;
pub const FILE_DEFAULTDISPLAY: i32 = 0;
pub const FILE_VERTICALDISPLAY: i32 = 1;
pub const FILE_HORIZONTALDISPLAY: i32 = 2;
pub const FILE_IMGDISPLAY: i32 = 3;
pub const FILE_SORT_DEFAULT: i32 = 0;

pub const WM_FILESEL_RELPATH: i32 = 1 << 0;
pub const WM_FILESEL_DIRECTORY: i32 = 1 << 1;
pub const WM_FILESEL_FILENAME: i32 = 1 << 2;
pub const WM_FILESEL_FILEPATH: i32 = 1 << 3;
pub const WM_FILESEL_FILES: i32 = 1 << 4;
pub const WM_FILESEL_SHOW_PROPS: i32 = 1 << 5;

/// `eFileSel_File_Types` bits used by the filter booleans.
pub mod file_type {
    pub const BLENDER: i32 = 1 << 2;
    pub const BLENDER_BACKUP: i32 = 1 << 3;
    pub const IMAGE: i32 = 1 << 4;
    pub const MOVIE: i32 = 1 << 5;
    pub const PYSCRIPT: i32 = 1 << 6;
    pub const FTFONT: i32 = 1 << 7;
    pub const SOUND: i32 = 1 << 8;
    pub const TEXT: i32 = 1 << 9;
    pub const ARCHIVE: i32 = 1 << 10;
    pub const FOLDER: i32 = 1 << 11;
    pub const BTX: i32 = 1 << 12;
    pub const ALEMBIC: i32 = 1 << 16;
    pub const OBJECT_IO: i32 = 1 << 17;
    pub const USD: i32 = 1 << 18;
    pub const VOLUME: i32 = 1 << 19;
    pub const BLENDERLIB: i32 = i32::MIN; // 1u << 31
}

pub const SEL_TOGGLE: i32 = 0;
pub const SEL_SELECT: i32 = 1;
pub const SEL_DESELECT: i32 = 2;
pub const SEL_INVERT: i32 = 3;
pub const SEL_OP_ADD: i32 = 1;
pub const SEL_OP_SUB: i32 = 2;
pub const SEL_OP_SET: i32 = 3;
pub const SEL_OP_AND: i32 = 4;
pub const SEL_OP_XOR: i32 = 5;
pub const UI_SELECT_WALK_UP: i32 = 0;
pub const UI_SELECT_WALK_DOWN: i32 = 1;
pub const UI_SELECT_WALK_LEFT: i32 = 2;
pub const UI_SELECT_WALK_RIGHT: i32 = 3;
pub const OP_IS_INVOKE: u32 = 1 << 0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}
const fn item(value: i32, id: &'static str, name: &'static str, desc: &'static str) -> EnumItem {
    EnumItem { value, identifier: id, icon: "", name, description: desc }
}
const fn icon_item(
    value: i32,
    id: &'static str,
    icon: &'static str,
    name: &'static str,
    desc: &'static str,
) -> EnumItem {
    EnumItem { value, identifier: id, icon, name, description: desc }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropKind {
    Bool { default: bool },
    Int { default: i32, range: (i64, i64), soft_range: Option<(i64, i64)> },
    Float { default: f32, range: (f32, f32), step: Option<i32>, subtype: &'static str },
    String { subtype: &'static str, maxlength: i32 },
    Enum { items: Vec<EnumItem>, default: i32, dynamic_sort_items: bool },
    Collection { struct_type: &'static str },
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub kind: PropKind,
    pub hidden: bool,
    pub skip_save: bool,
    pub skip_preset: bool,
}

impl PropDef {
    fn new(identifier: &'static str, label: &'static str, kind: PropKind) -> Self {
        Self {
            identifier,
            label,
            description: "",
            kind,
            hidden: false,
            skip_save: false,
            skip_preset: false,
        }
    }
    fn desc(mut self, d: &'static str) -> Self {
        self.description = d;
        self
    }
    fn hidden_skip_save(mut self) -> Self {
        self.hidden = true;
        self.skip_save = true;
        self
    }
    fn skip_save(mut self) -> Self {
        self.skip_save = true;
        self
    }
    fn skip_preset(mut self) -> Self {
        self.skip_preset = true;
        self
    }
}

fn bool_prop(id: &'static str, label: &'static str, default: bool) -> PropDef {
    PropDef::new(id, label, PropKind::Bool { default })
}
fn int_prop(id: &'static str, label: &'static str, default: i32, lo: i64, hi: i64) -> PropDef {
    PropDef::new(id, label, PropKind::Int { default, range: (lo, hi), soft_range: None })
}

/// Operator-type stand-in: ordered property definitions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorProps {
    pub props: Vec<PropDef>,
}
impl OperatorProps {
    pub fn get(&self, id: &str) -> Option<&PropDef> {
        self.props.iter().find(|p| p.identifier == id)
    }
    pub fn ids(&self) -> Vec<&'static str> {
        self.props.iter().map(|p| p.identifier).collect()
    }
}

pub fn confirm_or_exec(ot: &mut OperatorProps) {
    ot.props.push(
        bool_prop("confirm", "Confirm", true)
            .desc("Prompt for confirmation")
            .hidden_skip_save(),
    );
}

/// Sort enum: default item prepended to the fileselect sort items
/// (alpha/extension/time/size/asset-catalog values 1..=5).
pub fn filesel_sort_items() -> Vec<EnumItem> {
    vec![
        item(FILE_SORT_DEFAULT, "DEFAULT", "Default", "Automatically determine sort method for files"),
        item(1, "FILE_SORT_ALPHA", "Name", "Sort the file list alphabetically"),
        item(2, "FILE_SORT_EXTENSION", "Extension", "Sort the file list by extension/type"),
        item(3, "FILE_SORT_TIME", "Modified Date", "Sort files by modification time"),
        item(4, "FILE_SORT_SIZE", "Size", "Sort files by size"),
        item(5, "ASSET_CATALOG", "Asset Catalog", "Sort the asset list so that assets in the same catalog are kept together. Within a single catalog, assets are ordered by name. The catalogs are in order of the flattened catalog hierarchy."),
    ]
}

pub fn filesel(
    ot: &mut OperatorProps,
    filter: i32,
    type_: i16,
    action: i32,
    flag: i32,
    display: i16,
    sort: i16,
) {
    let display_items = vec![
        item(FILE_DEFAULTDISPLAY, "DEFAULT", "Default", "Automatically determine display type for files"),
        icon_item(FILE_VERTICALDISPLAY, "LIST_VERTICAL", "ICON_SHORTDISPLAY", "Short List", "Display files as short list"),
        icon_item(FILE_HORIZONTALDISPLAY, "LIST_HORIZONTAL", "ICON_LONGDISPLAY", "Long List", "Display files as a detailed list"),
        icon_item(FILE_IMGDISPLAY, "THUMBNAIL", "ICON_IMGDISPLAY", "Thumbnails", "Display files as thumbnails"),
    ];
    if flag & WM_FILESEL_FILEPATH != 0 {
        ot.props.push(
            PropDef::new("filepath", "File Path", PropKind::String { subtype: "PROP_FILEPATH", maxlength: FILE_MAX })
                .desc("Path to file")
                .skip_preset(),
        );
    }
    if flag & WM_FILESEL_DIRECTORY != 0 {
        ot.props.push(
            PropDef::new("directory", "Directory", PropKind::String { subtype: "PROP_DIRPATH", maxlength: FILE_MAX })
                .desc("Directory of the file")
                .skip_preset(),
        );
    }
    if flag & WM_FILESEL_FILENAME != 0 {
        ot.props.push(
            PropDef::new("filename", "File Name", PropKind::String { subtype: "PROP_FILENAME", maxlength: FILE_MAX })
                .desc("Name of the file")
                .skip_preset(),
        );
    }
    if flag & WM_FILESEL_FILES != 0 {
        ot.props.push(
            PropDef::new("files", "Files", PropKind::Collection { struct_type: "RNA_OperatorFileListElement" })
                .hidden_skip_save()
                .skip_preset(),
        );
    }
    if flag & WM_FILESEL_SHOW_PROPS == 0 {
        ot.props.push(
            bool_prop("hide_props_region", "Hide Operator Properties", true)
                .desc("Collapse the region displaying the operator settings")
                .hidden_skip_save(),
        );
    }
    ot.props.push(
        bool_prop("check_existing", "Check Existing", action == FILE_SAVE)
            .desc("Check and warn on overwriting existing files")
            .hidden_skip_save(),
    );
    let filters: [(&str, &str, i32); 16] = [
        ("filter_blender", "Filter .blend files", file_type::BLENDER),
        ("filter_backup", "Filter backup .blend files", file_type::BLENDER_BACKUP),
        ("filter_image", "Filter image files", file_type::IMAGE),
        ("filter_movie", "Filter movie files", file_type::MOVIE),
        ("filter_python", "Filter Python files", file_type::PYSCRIPT),
        ("filter_font", "Filter font files", file_type::FTFONT),
        ("filter_sound", "Filter sound files", file_type::SOUND),
        ("filter_text", "Filter text files", file_type::TEXT),
        ("filter_archive", "Filter archive files", file_type::ARCHIVE),
        ("filter_btx", "Filter btx files", file_type::BTX),
        ("filter_alembic", "Filter Alembic files", file_type::ALEMBIC),
        ("filter_usd", "Filter USD files", file_type::USD),
        ("filter_obj", "Filter OBJ files", file_type::OBJECT_IO),
        ("filter_volume", "Filter OpenVDB volume files", file_type::VOLUME),
        ("filter_folder", "Filter folders", file_type::FOLDER),
        ("filter_blenlib", "Filter Blender IDs", file_type::BLENDERLIB),
    ];
    for (id, label, bit) in filters {
        ot.props.push(bool_prop(id, label, filter & bit != 0).hidden_skip_save());
    }
    ot.props.push(
        int_prop("filemode", "File Browser Mode", i32::from(type_), i64::from(FILE_LOADLIB), i64::from(FILE_SPECIAL))
            .desc("The setting for the file browser mode to load a .blend file, a library or a special file")
            .hidden_skip_save(),
    );
    if flag & WM_FILESEL_RELPATH != 0 {
        ot.props.push(
            bool_prop("relative_path", "Relative Path", true)
                .desc("Select the file relative to the blend file"),
        );
    }
    if filter & file_type::IMAGE != 0 || filter & file_type::MOVIE != 0 {
        ot.props.push(bool_prop("show_multiview", "Enable Multi-View", false).hidden_skip_save());
        ot.props.push(bool_prop("use_multiview", "Use Multi-View", false).hidden_skip_save());
    }
    ot.props.push(
        PropDef::new("display_type", "Display Type", PropKind::Enum {
            items: display_items,
            default: i32::from(display),
            dynamic_sort_items: false,
        })
        .hidden_skip_save(),
    );
    ot.props.push(
        PropDef::new("sort_method", "File sorting mode", PropKind::Enum {
            items: Vec::new(),
            default: i32::from(sort),
            dynamic_sort_items: true,
        })
        .hidden_skip_save(),
    );
}

/* ID lookup: property values stand-in. */
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdLookupProps {
    pub has_session_uid_prop: bool,
    pub has_name_prop: bool,
    pub session_uid: Option<i32>,
    pub name: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdRecord {
    pub name_with_prefix: String,
    pub session_uid: u32,
    pub id_type: i32,
}

pub fn id_lookup_set_from_id(props: &mut IdLookupProps, id: &IdRecord) {
    if props.has_session_uid_prop {
        props.session_uid = Some(id.session_uid as i32);
    } else if props.has_name_prop {
        // Skip the 2-char ID type prefix.
        props.name = Some(id.name_with_prefix.chars().skip(2).collect());
    } else {
        debug_assert!(false, "id lookup without session_uid or name property");
    }
}
pub fn id_lookup_from_name_or_session_uid<'a>(
    ids: &'a [IdRecord],
    props: &IdLookupProps,
    id_type: i32,
) -> Option<&'a IdRecord> {
    if props.has_session_uid_prop {
        if let Some(uid) = props.session_uid {
            return ids.iter().find(|id| id.id_type == id_type && id.session_uid == uid as u32);
        }
    }
    if props.has_name_prop {
        if let Some(name) = &props.name {
            return ids.iter().find(|id| {
                id.id_type == id_type
                    && id.name_with_prefix.chars().skip(2).collect::<String>() == *name
            });
        }
    }
    None
}
pub fn id_lookup_is_set(props: &IdLookupProps) -> bool {
    props.session_uid.is_some() || props.name.is_some()
}
pub fn id_lookup(ot: &mut OperatorProps, add_name_prop: bool) {
    if add_name_prop {
        ot.props.push(
            PropDef::new("name", "Name", PropKind::String { subtype: "", maxlength: MAX_ID_NAME - 2 })
                .desc("Name of the data-block to use by the operator")
                .hidden_skip_save(),
        );
    }
    ot.props.push(
        int_prop("session_uid", "Session UID", 0, i64::from(i32::MIN), i64::from(i32::MAX))
            .desc("Session UID of the data-block to use by the operator")
            .hidden_skip_save(),
    );
}

fn select_action_ex(ot: &mut OperatorProps, default: i32, items: Vec<EnumItem>, hide_gui: bool) {
    let mut p = PropDef::new("action", "Action", PropKind::Enum {
        items,
        default,
        dynamic_sort_items: false,
    })
    .desc("Selection action to execute");
    if hide_gui {
        p = p.hidden_skip_save();
    }
    ot.props.push(p);
}
pub fn select_action(ot: &mut OperatorProps, default: i32, hide_gui: bool) {
    select_action_ex(
        ot,
        default,
        vec![
            item(SEL_TOGGLE, "TOGGLE", "Toggle", "Toggle selection for all elements"),
            item(SEL_SELECT, "SELECT", "Select", "Select all elements"),
            item(SEL_DESELECT, "DESELECT", "Deselect", "Deselect all elements"),
            item(SEL_INVERT, "INVERT", "Invert", "Invert selection of all elements"),
        ],
        hide_gui,
    );
}
pub fn select_action_simple(ot: &mut OperatorProps, default: i32, hide_gui: bool) {
    select_action_ex(
        ot,
        default,
        vec![
            item(SEL_SELECT, "SELECT", "Select", "Select all elements"),
            item(SEL_DESELECT, "DESELECT", "Deselect", "Deselect all elements"),
        ],
        hide_gui,
    );
}
pub fn select_random(ot: &mut OperatorProps) {
    ot.props.push(
        PropDef::new("ratio", "Ratio", PropKind::Float {
            default: 0.5,
            range: (0.0, 1.0),
            step: Some(1),
            subtype: "PROP_FACTOR",
        })
        .desc("Portion of items to select randomly"),
    );
    let mut seed = int_prop("seed", "Random Seed", 0, 0, i64::from(i32::MAX))
        .desc("Seed for the random number generator");
    if let PropKind::Int { soft_range, .. } = &mut seed.kind {
        *soft_range = Some((0, 255));
    }
    ot.props.push(seed);
    select_action_simple(ot, SEL_SELECT, false);
}
/// On invoke with unset seed, increment and store it.
pub fn select_random_seed_increment_get(op_flag: u32, seed: &mut Option<i32>) -> i32 {
    let mut value = seed.unwrap_or(0);
    if op_flag & OP_IS_INVOKE != 0 && seed.is_none() {
        value += 1;
        *seed = Some(value);
    }
    value
}
pub fn select_all(ot: &mut OperatorProps) {
    select_action(ot, SEL_TOGGLE, true);
}

pub fn border(ot: &mut OperatorProps) {
    for (id, label) in
        [("xmin", "X Min"), ("xmax", "X Max"), ("ymin", "Y Min"), ("ymax", "Y Max")]
    {
        ot.props.push(
            int_prop(id, label, 0, i64::from(i32::MIN), i64::from(i32::MAX)).hidden_skip_save(),
        );
    }
    ot.props.push(bool_prop("wait_for_input", "Wait for Input", true).hidden_skip_save());
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub ymin: i32,
    pub xmax: i32,
    pub ymax: i32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub ymin: f32,
    pub xmax: f32,
    pub ymax: f32,
}
pub fn border_to_rcti(xmin: i32, xmax: i32, ymin: i32, ymax: i32) -> RectI {
    RectI { xmin, ymin, xmax, ymax }
}
pub fn border_to_rctf(xmin: i32, xmax: i32, ymin: i32, ymax: i32) -> RectF {
    let r = border_to_rcti(xmin, xmax, ymin, ymax);
    RectF {
        xmin: r.xmin as f32,
        ymin: r.ymin as f32,
        xmax: r.xmax as f32,
        ymax: r.ymax as f32,
    }
}
pub fn border_to_bounds(xmin: i32, xmax: i32, ymin: i32, ymax: i32) -> ([i32; 2], [i32; 2]) {
    ([xmin, ymin], [xmax, ymax])
}

pub fn gesture_box_ex(ot: &mut OperatorProps, deselect: bool, extend: bool) {
    border(ot);
    if deselect {
        ot.props.push(
            bool_prop("deselect", "Deselect", false)
                .desc("Deselect rather than select items")
                .skip_save(),
        );
    }
    if extend {
        ot.props.push(
            bool_prop("extend", "Extend", true)
                .desc("Extend selection instead of deselecting everything first")
                .skip_save(),
        );
    }
}
pub fn use_cursor_init(ot: &mut OperatorProps) {
    ot.props.push(
        bool_prop("use_cursor_init", "Use Mouse Position", true)
            .desc("Allow the initial mouse position to be used")
            .hidden_skip_save(),
    );
}
pub fn gesture_box_select(ot: &mut OperatorProps) {
    gesture_box_ex(ot, true, true);
}
pub fn gesture_box(ot: &mut OperatorProps) {
    gesture_box_ex(ot, false, false);
}
fn select_operation_items(simple: bool) -> Vec<EnumItem> {
    let mut v = vec![
        icon_item(SEL_OP_SET, "SET", "ICON_SELECT_SET", "Set", "Set a new selection"),
        icon_item(SEL_OP_ADD, "ADD", "ICON_SELECT_EXTEND", "Extend", "Extend existing selection"),
        icon_item(SEL_OP_SUB, "SUB", "ICON_SELECT_SUBTRACT", "Subtract", "Subtract existing selection"),
    ];
    if !simple {
        v.push(icon_item(SEL_OP_XOR, "XOR", "ICON_SELECT_DIFFERENCE", "Difference", "Invert existing selection"));
        v.push(icon_item(SEL_OP_AND, "AND", "ICON_SELECT_INTERSECT", "Intersect", "Intersect existing selection"));
    }
    v
}
pub fn select_operation(ot: &mut OperatorProps) {
    ot.props.push(
        PropDef::new("mode", "Mode", PropKind::Enum {
            items: select_operation_items(false),
            default: SEL_OP_SET,
            dynamic_sort_items: false,
        })
        .skip_save(),
    );
}
pub fn select_operation_simple(ot: &mut OperatorProps) {
    ot.props.push(
        PropDef::new("mode", "Mode", PropKind::Enum {
            items: select_operation_items(true),
            default: SEL_OP_SET,
            dynamic_sort_items: false,
        })
        .skip_save(),
    );
}
pub fn select_walk_direction(ot: &mut OperatorProps) {
    ot.props.push(
        PropDef::new("direction", "Walk Direction", PropKind::Enum {
            items: vec![
                item(UI_SELECT_WALK_UP, "UP", "Previous", ""),
                item(UI_SELECT_WALK_DOWN, "DOWN", "Next", ""),
                item(UI_SELECT_WALK_LEFT, "LEFT", "Left", ""),
                item(UI_SELECT_WALK_RIGHT, "RIGHT", "Right", ""),
            ],
            default: UI_SELECT_WALK_UP,
            dynamic_sort_items: false,
        })
        .desc("Select/Deselect element in this direction")
        .skip_save(),
    );
}
pub fn generic_select(ot: &mut OperatorProps) {
    ot.props.push(bool_prop("wait_to_deselect_others", "Wait to Deselect Others", false).hidden_skip_save());
    ot.props.push(
        bool_prop("use_select_on_click", "Act on Click", false)
            .desc("Instead of selecting on mouse press, wait to see if there's drag event. Otherwise select on mouse release")
            .hidden_skip_save(),
    );
    ot.props.push(int_prop("mouse_x", "Mouse X", 0, i64::from(i32::MIN), i64::from(i32::MAX)));
    ot.props.push(int_prop("mouse_y", "Mouse Y", 0, i64::from(i32::MIN), i64::from(i32::MAX)));
}
pub fn gesture_box_zoom(ot: &mut OperatorProps) {
    border(ot);
    ot.props.push(bool_prop("zoom_out", "Zoom Out", false).hidden_skip_save());
}
fn path_collection(ot: &mut OperatorProps) {
    ot.props.push(
        PropDef::new("path", "Path", PropKind::Collection { struct_type: "RNA_OperatorMousePath" })
            .hidden_skip_save(),
    );
}
pub fn gesture_lasso(ot: &mut OperatorProps) {
    path_collection(ot);
    ot.props.push(
        bool_prop("use_smooth_stroke", "Stabilize Stroke", false)
            .desc("Selection lags behind mouse and follows a smoother path"),
    );
    ot.props.push(
        PropDef::new("smooth_stroke_factor", "Smooth Stroke Factor", PropKind::Float {
            default: 0.75,
            range: (0.5, 0.99),
            step: Some(1),
            subtype: "",
        })
        .desc("Higher values give a smoother stroke"),
    );
    ot.props.push(
        int_prop("smooth_stroke_radius", "Smooth Stroke Radius", 35, 10, 200)
            .desc("Minimum distance from last point before selection continues"),
    );
}
pub fn gesture_polyline(ot: &mut OperatorProps) {
    path_collection(ot);
}
pub fn gesture_straightline(ot: &mut OperatorProps, cursor: i32) {
    for (id, label) in
        [("xstart", "X Start"), ("xend", "X End"), ("ystart", "Y Start"), ("yend", "Y End")]
    {
        ot.props.push(
            int_prop(id, label, 0, i64::from(i32::MIN), i64::from(i32::MAX)).hidden_skip_save(),
        );
    }
    ot.props.push(bool_prop("flip", "Flip", false).hidden_skip_save());
    if cursor != 0 {
        let mut p = int_prop("cursor", "Cursor", cursor, 0, i64::from(i32::MAX))
            .desc("Mouse cursor style to use during the modal operator");
        p.hidden = true;
        ot.props.push(p);
    }
}
pub fn gesture_circle(ot: &mut OperatorProps) {
    ot.props.push(int_prop("x", "X", 0, i64::from(i32::MIN), i64::from(i32::MAX)).hidden_skip_save());
    ot.props.push(int_prop("y", "Y", 0, i64::from(i32::MIN), i64::from(i32::MAX)).hidden_skip_save());
    ot.props.push(int_prop("radius", "Radius", 25, 1, i64::from(i32::MAX)));
    ot.props.push(bool_prop("wait_for_input", "Wait for Input", true).hidden_skip_save());
}
pub fn mouse_select(ot: &mut OperatorProps) {
    ot.props.push(bool_prop("extend", "Extend", false)
        .desc("Extend selection instead of deselecting everything first").skip_save());
    ot.props.push(bool_prop("deselect", "Deselect", false)
        .desc("Remove from selection").skip_save());
    ot.props.push(bool_prop("toggle", "Toggle Selection", false)
        .desc("Toggle the selection").skip_save());
    ot.props.push(bool_prop("deselect_all", "Deselect On Nothing", false)
        .desc("Deselect all when nothing under the cursor").skip_save());
    ot.props.push(bool_prop("select_passthrough", "Only Select Unselected", false)
        .desc("Ignore the select action when the element is already selected").skip_save());
}

pub fn checker_interval(ot: &mut OperatorProps, nth_can_disable: bool) {
    let nth_default = if nth_can_disable { 0 } else { 1 };
    let nth_min = nth_default.min(1);
    let mut skip = int_prop("skip", "Deselected", nth_default, i64::from(nth_min), i64::from(i32::MAX))
        .desc("Number of deselected elements in the repetitive sequence");
    if let PropKind::Int { soft_range, .. } = &mut skip.kind {
        *soft_range = Some((i64::from(nth_min), 100));
    }
    ot.props.push(skip);
    let mut nth = int_prop("nth", "Selected", 1, 1, i64::from(i32::MAX))
        .desc("Number of selected elements in the repetitive sequence");
    if let PropKind::Int { soft_range, .. } = &mut nth.kind {
        *soft_range = Some((1, 100));
    }
    ot.props.push(nth);
    let mut offset = int_prop("offset", "Offset", 0, i64::from(i32::MIN), i64::from(i32::MAX))
        .desc("Offset from the starting point");
    if let PropKind::Int { soft_range, .. } = &mut offset.kind {
        *soft_range = Some((-100, 100));
    }
    ot.props.push(offset);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckerIntervalParams {
    pub nth: i32,
    pub skip: i32,
    pub offset: i32,
}
fn mod_i(a: i32, b: i32) -> i32 {
    let r = a % b;
    if r < 0 { r + b.abs() } else { r }
}
pub fn checker_interval_from_op(nth: i32, skip: i32, offset: i32) -> CheckerIntervalParams {
    CheckerIntervalParams { nth, skip, offset: mod_i(offset, nth + skip) }
}
pub fn checker_interval_test(params: &CheckerIntervalParams, depth: i32) -> bool {
    params.skip == 0
        || (params.offset + depth) % (params.skip + params.nth) >= params.skip
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filesel_table() {
        let mut ot = OperatorProps::default();
        filesel(
            &mut ot,
            file_type::IMAGE,
            1,
            FILE_SAVE,
            WM_FILESEL_FILEPATH | WM_FILESEL_RELPATH,
            FILE_IMGDISPLAY as i16,
            0,
        );
        let ids = ot.ids();
        assert_eq!(ids.first(), Some(&"filepath"));
        assert!(ids.contains(&"relative_path"));
        assert!(ids.contains(&"show_multiview"));
        assert!(!ids.contains(&"directory"));
        assert_eq!(ids.last(), Some(&"sort_method"));
        match &ot.get("check_existing").unwrap().kind {
            PropKind::Bool { default } => assert!(*default),
            k => panic!("{k:?}"),
        }
        assert_eq!(filesel_sort_items()[0].identifier, "DEFAULT");
    }
    #[test]
    fn checker_and_seed() {
        let p = checker_interval_from_op(1, 1, 0);
        assert_eq!(p.offset, 0);
        assert!(!checker_interval_test(&p, 0));
        assert!(checker_interval_test(&p, 1));
        assert!(checker_interval_test(&CheckerIntervalParams { nth: 1, skip: 0, offset: 0 }, 0));
        let mut seed = None;
        assert_eq!(select_random_seed_increment_get(OP_IS_INVOKE, &mut seed), 1);
        assert_eq!(seed, Some(1));
        let mut seed = Some(5);
        assert_eq!(select_random_seed_increment_get(OP_IS_INVOKE, &mut seed), 5);
    }
    #[test]
    fn id_lookup_flow() {
        let ids = vec![IdRecord { name_with_prefix: "OBCube".into(), session_uid: 42, id_type: 1 }];
        let mut props = IdLookupProps { has_session_uid_prop: true, ..Default::default() };
        id_lookup_set_from_id(&mut props, &ids[0]);
        assert_eq!(props.session_uid, Some(42));
        assert!(id_lookup_is_set(&props));
        assert_eq!(id_lookup_from_name_or_session_uid(&ids, &props, 1), Some(&ids[0]));
        let mut by_name = IdLookupProps { has_name_prop: true, ..Default::default() };
        id_lookup_set_from_id(&mut by_name, &ids[0]);
        assert_eq!(by_name.name.as_deref(), Some("Cube"));
    }
}
