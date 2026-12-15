//! Rust equivalent of Blender `graph_buttons.cc`: Graph Editor sidebar
//! panels — cursor, active F-Curve, active keyframe, driver (variables,
//! expression validation) and F-Modifier panels, as data + logic.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_graph/graph_buttons.cc";
pub const ORIGINAL_LINES: u32 = 1509;
pub const STATUS: &str = "written-partial: uiLayout widget construction and RNA property binding omitted; panel definitions, polls and driver/keyframe logic over stand-ins";

pub const GRAPH_FMODIFIER_PANEL_PREFIX: &str = "GRAPH";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelDef {
    pub idname: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub poll: &'static str,
    pub draw: &'static str,
    pub header: Option<&'static str>,
}

/// Panels registered for the Graph Editor UI region, in order.
pub const PANELS: &[PanelDef] = &[
    PanelDef {
        idname: "GRAPH_PT_view",
        label: "Show Cursor",
        category: "View",
        poll: "graph_panel_poll",
        draw: "graph_panel_cursor",
        header: Some("graph_panel_cursor_header"),
    },
    PanelDef {
        idname: "GRAPH_PT_properties",
        label: "Active F-Curve",
        category: "F-Curve",
        poll: "graph_panel_fcurve_poll",
        draw: "graph_panel_fcurve_properties",
        header: None,
    },
    PanelDef {
        idname: "GRAPH_PT_key_properties",
        label: "Active Keyframe",
        category: "F-Curve",
        poll: "graph_panel_fcurve_poll",
        draw: "graph_panel_key_properties",
        header: None,
    },
    PanelDef {
        idname: "GRAPH_PT_driven_property",
        label: "Driven Property",
        category: "Drivers",
        poll: "graph_panel_drivers_poll",
        draw: "graph_panel_driven_property",
        header: None,
    },
    PanelDef {
        idname: "GRAPH_PT_drivers",
        label: "Driver",
        category: "Drivers",
        poll: "graph_panel_drivers_poll",
        draw: "graph_panel_drivers",
        header: Some("graph_panel_drivers_header"),
    },
    PanelDef {
        idname: "GRAPH_PT_drivers_popover",
        label: "Add/Edit Driver",
        category: "Drivers",
        poll: "graph_panel_drivers_popover_poll",
        draw: "graph_panel_drivers_popover",
        header: None,
    },
    PanelDef {
        idname: "GRAPH_PT_modifiers",
        label: "Modifiers",
        category: "Modifiers",
        poll: "graph_panel_fcurve_poll",
        draw: "graph_panel_modifiers",
        header: None,
    },
];

/// Operators referenced by the panels.
pub const PANEL_OPERATORS: &[&str] = &[
    "anim.driver_variables_copy",
    "anim.driver_variables_paste",
    "anim.drivers_editor_show",
    "anim.eyedropper_driver",
    "graph.fmodifier_add",
    "graph.fmodifier_copy",
    "graph.fmodifier_paste",
    "graph.frame_jump",
    "graph.snap_cursor_value",
];

/// Editor context the polls inspect.
#[derive(Clone, Copy, Debug, Default)]
pub struct GraphContext {
    pub has_space_graph: bool,
    pub has_active_fcurve: bool,
    pub active_fcurve_has_driver: bool,
    pub show_drivers: bool,
}

pub fn graph_panel_poll(ctx: &GraphContext) -> bool {
    ctx.has_space_graph
}
pub fn graph_panel_fcurve_poll(ctx: &GraphContext) -> bool {
    ctx.has_space_graph && ctx.has_active_fcurve
}
pub fn graph_panel_drivers_poll(ctx: &GraphContext) -> bool {
    graph_panel_fcurve_poll(ctx) && ctx.active_fcurve_has_driver
}
pub fn graph_panel_drivers_popover_poll(ctx: &GraphContext) -> bool {
    graph_panel_fcurve_poll(ctx)
}

/// Interpolation modes of a keyframe (DNA eBezTriple_Interpolation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation {
    Constant,
    Linear,
    Bezier,
}

/// Handle types (DNA eBezTriple_Handle).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType {
    Free,
    Auto,
    Vector,
    Aligned,
    AutoClamped,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keyframe {
    pub frame: f32,
    pub value: f32,
    pub handle_left: [f32; 2],
    pub handle_right: [f32; 2],
    pub interpolation: Interpolation,
    pub handle_left_type: HandleType,
    pub handle_right_type: HandleType,
    pub selected: bool,
}

#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub name: String,
    pub keys: Vec<Keyframe>,
    pub active_key_index: Option<usize>,
    pub muted: bool,
    pub protected: bool,
    pub has_driver: bool,
    pub modifiers: Vec<String>,
    pub sampled: bool,
}

/// Active keyframe for the key-properties panel, when editable.
pub fn get_active_fcurve_keyframe_edit(fcurve: &FCurve) -> Option<&Keyframe> {
    if fcurve.sampled {
        return None;
    }
    fcurve.active_key_index.and_then(|i| fcurve.keys.get(i))
}

/// Status line shown instead of key properties, when applicable.
pub fn active_key_status(fcurve: &FCurve) -> Option<&'static str> {
    if fcurve.keys.is_empty() {
        if fcurve.modifiers.is_empty() {
            Some("F-Curve only has F-Modifiers")
        } else {
            Some("See Modifiers panel below")
        }
    } else if fcurve.sampled {
        Some("F-Curve does not have any keyframes as it only contains sampled points")
    } else if get_active_fcurve_keyframe_edit(fcurve).is_none() {
        Some("No active keyframe on F-Curve")
    } else {
        None
    }
}

/// Moving a handle coordinate marks the handle Free (unless Vector) and
/// keeps aligned handles mirrored through the keyframe point.
pub fn activekey_handle_coord_update(key: &mut Keyframe, left: bool, coord: [f32; 2]) {
    if left {
        key.handle_left = coord;
        if key.handle_left_type != HandleType::Vector {
            key.handle_left_type = HandleType::Free;
        }
        if key.handle_right_type == HandleType::Aligned {
            key.handle_right = [
                2.0 * key.frame - coord[0],
                2.0 * key.value - coord[1],
            ];
        }
    } else {
        key.handle_right = coord;
        if key.handle_right_type != HandleType::Vector {
            key.handle_right_type = HandleType::Free;
        }
        if key.handle_left_type == HandleType::Aligned {
            key.handle_left = [
                2.0 * key.frame - coord[0],
                2.0 * key.value - coord[1],
            ];
        }
    }
}

// ---- Drivers ----

/// Driver variable types (DNA eDriverVar_Type).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DriverVarType {
    SingleProp = 0,
    TransformChan = 1,
    RotDiff = 2,
    LocDiff = 3,
    ContextProp = 4,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DriverVar {
    pub name: String,
    pub var_type: DriverVarType,
    pub target_id: Option<String>,
    pub data_path: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChannelDriver {
    pub expression: String,
    pub variables: Vec<DriverVar>,
    pub use_python: bool,
    pub value: f32,
}

/// Invalid-name flags (DNA DVAR_FLAG_INVALID_*).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DvarNameFlags(pub u32);
impl DvarNameFlags {
    pub const EMPTY: Self = Self(1 << 0);
    pub const START_NUM: Self = Self(1 << 1);
    pub const START_CHAR: Self = Self(1 << 2);
    pub const HAS_SPACE: Self = Self(1 << 3);
    pub const HAS_DOT: Self = Self(1 << 4);
    pub const HAS_SPECIAL: Self = Self(1 << 5);
    pub const PY_KEYWORD: Self = Self(1 << 6);
    pub fn is_valid(self) -> bool {
        self.0 == 0
    }
    pub fn message(self) -> Option<&'static str> {
        if self.0 & Self::EMPTY.0 != 0 {
            Some("It cannot be left blank")
        } else if self.0 & Self::START_NUM.0 != 0 {
            Some("It cannot start with a number")
        } else if self.0 & Self::START_CHAR.0 != 0 {
            Some("It cannot start with a special character")
        } else if self.0 & Self::HAS_SPACE.0 != 0 {
            Some("It cannot contain spaces (e.g. 'a space')")
        } else if self.0 & Self::HAS_DOT.0 != 0 {
            Some("It cannot contain dots (e.g. 'a.dot')")
        } else if self.0 & Self::HAS_SPECIAL.0 != 0 {
            Some("It cannot contain special (non-alphabetical/numeric) characters")
        } else if self.0 & Self::PY_KEYWORD.0 != 0 {
            Some("It cannot be a reserved keyword in Python")
        } else {
            None
        }
    }
}

const PYTHON_KEYWORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from",
    "global", "if", "import", "in", "is", "lambda", "nonlocal", "not",
    "or", "pass", "raise", "return", "try", "while", "with", "yield",
    "True", "False", "None",
];

pub fn driver_var_name_validate(name: &str) -> DvarNameFlags {
    let mut flags = 0u32;
    if name.is_empty() {
        return DvarNameFlags(DvarNameFlags::EMPTY.0);
    }
    let first = name.chars().next().unwrap();
    if first.is_ascii_digit() {
        flags |= DvarNameFlags::START_NUM.0;
    } else if !(first.is_alphabetic() || first == '_') {
        flags |= DvarNameFlags::START_CHAR.0;
    }
    if name.contains(' ') {
        flags |= DvarNameFlags::HAS_SPACE.0;
    }
    if name.contains('.') {
        flags |= DvarNameFlags::HAS_DOT.0;
    }
    if name.chars().any(|c| !(c.is_alphanumeric() || c == '_' || c == ' ' || c == '.')) {
        flags |= DvarNameFlags::HAS_SPECIAL.0;
    }
    if PYTHON_KEYWORDS.contains(&name) {
        flags |= DvarNameFlags::PY_KEYWORD.0;
    }
    DvarNameFlags(flags)
}

/// Warnings shown under the driver expression field.
pub fn driver_expression_warnings(
    driver: &ChannelDriver,
    python_restricted: bool,
    slow: bool,
) -> Vec<&'static str> {
    let mut warnings = Vec::new();
    if driver.use_python && python_restricted {
        warnings.push("Python restricted for security");
    }
    if slow {
        warnings.push("Slow Python expression");
    }
    if driver.variables.iter().any(|v| v.target_id.is_none()) {
        warnings.push("ERROR: Invalid target channel(s)");
    }
    if driver.variables.is_empty() && !driver.expression.is_empty() {
        warnings.push("ERROR: Driver is useless without any inputs");
    }
    warnings
}

pub fn driver_add_var(driver: &mut ChannelDriver) -> String {
    // First unused var, var_001, var_002, ... name.
    let mut n = 0;
    loop {
        let name = if n == 0 { "var".to_string() } else { format!("var_{n:03}") };
        if !driver.variables.iter().any(|v| v.name == name) {
            driver.variables.push(DriverVar {
                name: name.clone(),
                var_type: DriverVarType::SingleProp,
                target_id: None,
                data_path: String::new(),
            });
            return name;
        }
        n += 1;
    }
}

pub fn driver_delete_var(driver: &mut ChannelDriver, name: &str) -> bool {
    let before = driver.variables.len();
    driver.variables.retain(|v| v.name != name);
    driver.variables.len() != before
}

/// Sub-panel id for one F-Modifier in the modifiers stack.
pub fn fmodifier_panel_id(index: usize) -> String {
    format!("{GRAPH_FMODIFIER_PANEL_PREFIX}_PT_fmodifier_{index}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panels_and_polls() {
        assert_eq!(PANELS.len(), 7);
        assert_eq!(PANELS[1].idname, "GRAPH_PT_properties");
        let ctx = GraphContext {
            has_space_graph: true,
            has_active_fcurve: true,
            active_fcurve_has_driver: false,
            show_drivers: false,
        };
        assert!(graph_panel_fcurve_poll(&ctx));
        assert!(!graph_panel_drivers_poll(&ctx));
    }
    #[test]
    fn var_name_validation() {
        assert!(driver_var_name_validate("speed").is_valid());
        assert_eq!(driver_var_name_validate("").message(), Some("It cannot be left blank"));
        assert!(driver_var_name_validate("1x").0 & DvarNameFlags::START_NUM.0 != 0);
        assert!(driver_var_name_validate("a b").0 & DvarNameFlags::HAS_SPACE.0 != 0);
        assert!(driver_var_name_validate("a.b").0 & DvarNameFlags::HAS_DOT.0 != 0);
        assert!(driver_var_name_validate("class").0 & DvarNameFlags::PY_KEYWORD.0 != 0);
    }
    #[test]
    fn driver_var_add_delete_and_warnings() {
        let mut d = ChannelDriver { expression: "var".into(), ..Default::default() };
        assert_eq!(driver_add_var(&mut d), "var");
        assert_eq!(driver_add_var(&mut d), "var_001");
        assert!(driver_delete_var(&mut d, "var"));
        let warnings = driver_expression_warnings(&d, true, false);
        assert!(warnings.iter().any(|w| w.contains("Invalid target")));
    }
    #[test]
    fn handle_update_mirrors_aligned() {
        let mut key = Keyframe {
            frame: 10.0,
            value: 5.0,
            handle_left: [8.0, 5.0],
            handle_right: [12.0, 5.0],
            interpolation: Interpolation::Bezier,
            handle_left_type: HandleType::Free,
            handle_right_type: HandleType::Aligned,
            selected: true,
        };
        activekey_handle_coord_update(&mut key, true, [8.0, 7.0]);
        assert_eq!(key.handle_right, [12.0, 3.0]);
    }
    #[test]
    fn active_key_status_messages() {
        let mut f = FCurve::default();
        assert_eq!(active_key_status(&f), Some("F-Curve only has F-Modifiers"));
        f.modifiers.push("Noise".into());
        assert_eq!(active_key_status(&f), Some("See Modifiers panel below"));
        assert_eq!(fmodifier_panel_id(2), "GRAPH_PT_fmodifier_2");
    }
}
