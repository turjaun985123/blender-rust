//! Rust equivalent of upstream `wm_operator_type.cc`: operator-type
//! registry, advanced-property tagging, and macro operator execution over
//! stand-in records. RNA/Python/keyconfig effects are recorded actions.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_operator_type.cc";
pub const ORIGINAL_LINES: u32 = 660;
pub const STATUS: &str =
    "written-partial: RNA struct/Python type/keyconfig-update/cursor-grab effects recorded, not executed";

pub const OPERATORS_RESERVE: usize = 2048;
pub const OP_MAX_TYPENAME: usize = 64;
pub const UNDOCUMENTED_OPERATOR_TIP: &str = "(undocumented operator)";
pub const I18NCONTEXT_OPERATOR_DEFAULT: &str = "Operator";
/// Counted from `wmCursorType` (WM_CURSOR_DEFAULT = 1).
pub const WM_CURSOR_PICK_AREA: i32 = 40;

pub const OPERATOR_RUNNING_MODAL: u32 = 1 << 0;
pub const OPERATOR_CANCELLED: u32 = 1 << 1;
pub const OPERATOR_FINISHED: u32 = 1 << 2;
pub const OPERATOR_PASS_THROUGH: u32 = 1 << 3;
pub const OPERATOR_HANDLED: u32 = 1 << 4;
pub const OPERATOR_INTERFACE: u32 = 1 << 5;
pub const OP_IS_REPEAT: u32 = 1 << 1;
pub const OP_IS_REPEAT_LAST: u32 = 1 << 2;
pub const OP_IS_MODAL_GRAB_CURSOR: u32 = 1 << 3;

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_BLOCKING: u32 = 1 << 2;
pub const OPTYPE_MACRO: u32 = 1 << 3;
pub const OPTYPE_GRAB_CURSOR_XY: u32 = 1 << 4;
pub const OPTYPE_GRAB_CURSOR_X: u32 = 1 << 5;
pub const OPTYPE_GRAB_CURSOR_Y: u32 = 1 << 6;
pub const OPTYPE_PRESET: u32 = 1 << 7;
pub const OPTYPE_INTERNAL: u32 = 1 << 8;
pub const OPTYPE_LOCK_BYPASS: u32 = 1 << 9;
pub const OPTYPE_UNDO_GROUPED: u32 = 1 << 10;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 11;
pub const OPTYPE_MODAL_PRIORITY: u32 = 1 << 12;
pub const OPTYPE_NODE_TOOL: u32 = 1 << 13;
pub const OP_PROP_TAG_ADVANCED: u32 = 1 << 0;
pub const WM_CURSOR_WRAP_NONE: i32 = 0;
pub const WM_CURSOR_WRAP_X: i32 = 1;
pub const WM_CURSOR_WRAP_Y: i32 = 2;
pub const WM_CURSOR_WRAP_XY: i32 = 3;

/// Python-style `mesh.primitive_cube_add` -> `MESH_OT_primitive_cube_add`;
/// already-BL names (or overlong) pass through truncated to the buffer.
pub fn operator_bl_idname(src: &str) -> String {
    const OP_MAX_PY_IDNAME: usize = OP_MAX_TYPENAME - 4 + 1 - 1;
    if let Some(sep) = src.find('.') {
        if src.len() <= OP_MAX_PY_IDNAME {
            let mut out = src[..sep].to_ascii_uppercase();
            out.push_str("_OT_");
            out.push_str(&src[sep + 1..]);
            return out;
        }
    }
    src.chars().take(OP_MAX_TYPENAME - 1).collect()
}
pub fn operator_py_idname(src: &str) -> String {
    if let Some(sep) = src.find("_OT_") {
        let mut out = src[..sep].to_ascii_lowercase();
        out.push('.');
        out.push_str(&src[sep + 4..]);
        return out.chars().take(OP_MAX_TYPENAME - 1).collect();
    }
    src.chars().take(OP_MAX_TYPENAME - 1).collect()
}
pub fn operator_bl_idname_is_valid(idname: &str) -> bool {
    let Some(sep) = idname.find("_OT_") else { return false };
    if sep == 0 || sep + 4 >= idname.len() {
        return false;
    }
    idname[..sep]
        .chars()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && idname[sep + 4..]
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MacroDef {
    pub idname: String,
    pub has_properties: bool,
    /// Sub-operator property pointer was added to the macro's RNA struct.
    pub pointer_prop_added: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub idname: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub flag: u32,
    pub translation_context: String,
    pub cursor_pending: i32,
    pub prop_ids: Vec<String>,
    pub prop_tags: Vec<u32>,
    pub last_properties: Option<Vec<String>>,
    pub macro_defs: Vec<MacroDef>,
    pub has_exec: bool,
    pub has_invoke: bool,
    pub has_modal: bool,
    pub has_cancel: bool,
    pub has_poll: bool,
    /// Python operator: idname owned by rna_ext (freed separately).
    pub py_owned_idname: bool,
    pub rna_ext_translation_context: Option<String>,
    /// Dynamic name/description stand-ins (get_name/get_description results).
    pub dynamic_name: Option<String>,
    pub dynamic_description: Option<String>,
    pub depends_on_cursor_result: Option<bool>,
}
impl Default for OperatorType {
    fn default() -> Self {
        Self {
            idname: String::new(),
            name: None,
            description: None,
            flag: 0,
            translation_context: I18NCONTEXT_OPERATOR_DEFAULT.into(),
            cursor_pending: WM_CURSOR_PICK_AREA,
            prop_ids: Vec::new(),
            prop_tags: Vec::new(),
            last_properties: None,
            macro_defs: Vec::new(),
            has_exec: false,
            has_invoke: false,
            has_modal: false,
            has_cancel: false,
            has_poll: false,
            py_owned_idname: false,
            rna_ext_translation_context: None,
            dynamic_name: None,
            dynamic_description: None,
            depends_on_cursor_result: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpTypeAction {
    KeyconfigUpdateTag,
    FreeSrna { idname: String },
    FreeSrnaPyType { idname: String },
    FreeLastProperties { idname: String },
    FreeMacroProps { idname: String },
    FreeOwnedIdname { idname: String },
    Delete { idname: String },
    LogError(String),
    LogInfo(String),
    LogWarn(String),
    ClearOperatorProperties { idname: String },
    RemoveModalHandler,
    CursorGrabEnable { wrap: i32, has_wrap_region: bool },
}

#[derive(Clone, Debug)]
pub struct OperatorRegistry {
    types: Vec<OperatorType>,
    pub reserved: usize,
    /// -1 = advanced tagging not in progress.
    ot_prop_basic_count: i32,
    pub actions: Vec<OpTypeAction>,
}
impl Default for OperatorRegistry {
    fn default() -> Self {
        Self {
            types: Vec::new(),
            reserved: OPERATORS_RESERVE,
            ot_prop_basic_count: -1,
            actions: Vec::new(),
        }
    }
}

impl OperatorRegistry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn registered(&self) -> &[OperatorType] {
        &self.types
    }
    pub fn find(&mut self, idname: &str, quiet: bool) -> Option<&OperatorType> {
        if !idname.is_empty() {
            let bl = operator_bl_idname(idname);
            if let Some(ot) = self.types.iter().find(|t| t.idname == bl) {
                return Some(ot);
            }
            if !quiet {
                self.actions
                    .push(OpTypeAction::LogInfo(format!("Search for unknown operator '{bl}', '{idname}'")));
            }
        } else if !quiet {
            self.actions.push(OpTypeAction::LogInfo("Search for empty operator".into()));
        }
        None
    }
    fn append_begin(&self) -> OperatorType {
        debug_assert_eq!(self.ot_prop_basic_count, -1);
        OperatorType::default()
    }
    fn append_end(&mut self, mut ot: OperatorType) {
        if ot.name.is_none() {
            self.actions
                .push(OpTypeAction::LogError(format!("Operator '{}' has no name property", ot.idname)));
        }
        debug_assert!(ot.description.as_deref().is_none_or(|d| !d.is_empty()));
        self.props_advanced_end(&mut ot);
        if ot.description.is_none() {
            ot.description = Some(UNDOCUMENTED_OPERATOR_TIP.into());
        }
        debug_assert!(operator_bl_idname_is_valid(&ot.idname));
        self.types.push(ot);
        self.actions.push(OpTypeAction::KeyconfigUpdateTag);
    }
    pub fn append(&mut self, opfunc: impl FnOnce(&mut OperatorType)) {
        let mut ot = self.append_begin();
        opfunc(&mut ot);
        self.append_end(ot);
    }
    pub fn append_ptr<T>(&mut self, userdata: T, opfunc: impl FnOnce(&mut OperatorType, T)) {
        let mut ot = self.append_begin();
        opfunc(&mut ot, userdata);
        self.append_end(ot);
    }

    fn free_macro(&mut self, ot: &mut OperatorType) {
        for m in ot.macro_defs.drain(..) {
            if m.has_properties {
                self.actions.push(OpTypeAction::FreeMacroProps { idname: m.idname });
            }
        }
    }
    pub fn remove_ptr(&mut self, idname: &str) -> bool {
        let Some(i) = self.types.iter().position(|t| t.idname == idname) else {
            return false;
        };
        let mut ot = self.types.remove(i);
        self.actions.push(OpTypeAction::FreeSrnaPyType { idname: ot.idname.clone() });
        self.actions.push(OpTypeAction::FreeSrna { idname: ot.idname.clone() });
        if ot.last_properties.take().is_some() {
            self.actions.push(OpTypeAction::FreeLastProperties { idname: ot.idname.clone() });
        }
        if !ot.macro_defs.is_empty() {
            self.free_macro(&mut ot);
        }
        self.actions.push(OpTypeAction::KeyconfigUpdateTag);
        self.actions.push(OpTypeAction::Delete { idname: ot.idname });
        true
    }
    pub fn remove(&mut self, idname: &str) -> bool {
        let bl = operator_bl_idname(idname);
        if self.types.iter().any(|t| t.idname == bl) {
            self.remove_ptr(&bl)
        } else {
            // find() with quiet=false logs.
            let _ = self.find(idname, false);
            false
        }
    }
    /// Shutdown free: no RNA struct free, no keyconfig tag.
    pub fn free_all(&mut self) {
        for mut ot in std::mem::take(&mut self.types) {
            if ot.last_properties.take().is_some() {
                self.actions.push(OpTypeAction::FreeLastProperties { idname: ot.idname.clone() });
            }
            if !ot.macro_defs.is_empty() {
                self.free_macro(&mut ot);
            }
            if ot.py_owned_idname {
                self.actions.push(OpTypeAction::FreeOwnedIdname { idname: ot.idname.clone() });
            }
            self.actions.push(OpTypeAction::Delete { idname: ot.idname });
        }
    }

    pub fn props_advanced_begin(&mut self, ot: &OperatorType) {
        if self.ot_prop_basic_count == -1 {
            self.ot_prop_basic_count = ot.prop_ids.len() as i32;
        }
    }
    pub fn props_advanced_end(&mut self, ot: &mut OperatorType) {
        if self.ot_prop_basic_count == -1 {
            return;
        }
        let basic = self.ot_prop_basic_count as usize;
        ot.prop_tags.resize(ot.prop_ids.len(), 0);
        for (idx, tag) in ot.prop_tags.iter_mut().enumerate() {
            if idx + 1 > basic {
                *tag |= OP_PROP_TAG_ADVANCED;
            }
        }
        self.ot_prop_basic_count = -1;
    }
    pub fn last_properties_clear_all(&mut self) {
        for ot in &mut self.types {
            if ot.last_properties.take().is_some() {
                self.actions.push(OpTypeAction::FreeLastProperties { idname: ot.idname.clone() });
            }
        }
    }
    pub fn idname_visit_for_search(&self, mut visit: impl FnMut(String, String)) {
        for ot in &self.types {
            visit(operator_py_idname(&ot.idname), ot.name.clone().unwrap_or_default());
        }
    }

    pub fn append_macro(
        &mut self,
        idname: &str,
        name: &str,
        description: Option<&str>,
        flag: u32,
    ) -> Option<usize> {
        if self.types.iter().any(|t| t.idname == idname) {
            self.actions.push(OpTypeAction::LogError(format!(
                "operator {idname} exists, cannot create macro"
            )));
            return None;
        }
        let mut ot = OperatorType {
            idname: idname.into(),
            name: Some(name.into()),
            description: description.map(str::to_string),
            flag: OPTYPE_MACRO | flag,
            has_exec: true,
            has_invoke: true,
            has_modal: true,
            has_cancel: true,
            has_poll: false,
            ..Default::default()
        };
        if let Some(ctx) = ot.rna_ext_translation_context.clone() {
            ot.translation_context = ctx;
        }
        if ot.description.is_none() {
            ot.description = Some(UNDOCUMENTED_OPERATOR_TIP.into());
        }
        debug_assert!(operator_bl_idname_is_valid(&ot.idname));
        self.types.push(ot);
        Some(self.types.len() - 1)
    }
    pub fn append_macro_ptr<T>(&mut self, userdata: T, opfunc: impl FnOnce(&mut OperatorType, T)) {
        let mut ot = OperatorType {
            flag: OPTYPE_MACRO,
            has_exec: true,
            has_invoke: true,
            has_modal: true,
            has_cancel: true,
            ..Default::default()
        };
        opfunc(&mut ot, userdata);
        if ot.description.is_none() {
            ot.description = Some(UNDOCUMENTED_OPERATOR_TIP.into());
        }
        debug_assert!(operator_bl_idname_is_valid(&ot.idname));
        self.types.push(ot);
    }
    /// Define a macro step; adds a pointer prop when the sub-operator exists.
    pub fn macro_define(&mut self, macro_idname: &str, sub_idname: &str) -> Option<MacroDef> {
        let sub = self
            .types
            .iter()
            .find(|t| t.idname == sub_idname)
            .map(|t| t.idname.clone());
        if sub.is_none() {
            let _ = self.find(sub_idname, false);
        }
        let ot = self.types.iter_mut().find(|t| t.idname == macro_idname)?;
        let def = MacroDef {
            idname: sub_idname.chars().take(OP_MAX_TYPENAME - 1).collect(),
            has_properties: true,
            pointer_prop_added: sub.is_some(),
        };
        if sub.is_some() {
            ot.prop_ids.push(sub_idname.to_string());
        }
        ot.macro_defs.push(def.clone());
        Some(def)
    }
}

pub fn operatortype_name(ot: &OperatorType, has_properties: bool) -> String {
    if has_properties {
        if let Some(n) = &ot.dynamic_name {
            if !n.is_empty() {
                return n.clone();
            }
        }
    }
    ot.name.clone().unwrap_or_default()
}
pub fn operatortype_description(ot: &OperatorType, has_properties: bool) -> String {
    if has_properties {
        if let Some(d) = &ot.dynamic_description {
            if !d.is_empty() {
                return d.clone();
            }
        }
    }
    ot.description.clone().unwrap_or_default()
}
pub fn operatortype_description_or_name(ot: &OperatorType, has_properties: bool) -> String {
    let text = operatortype_description(ot, has_properties);
    if text.is_empty() {
        operatortype_name(ot, has_properties)
    } else {
        text
    }
}
pub fn operator_depends_on_cursor(ot: &OperatorType) -> bool {
    if ot.flag & OPTYPE_DEPENDS_ON_CURSOR != 0 {
        return true;
    }
    ot.depends_on_cursor_result.unwrap_or(false)
}

/* Macro execution over stand-in sub-operators. */
#[derive(Clone, Debug, Default)]
pub struct MacroOp {
    pub idname: String,
    pub flag: u32,
    pub has_exec: bool,
    pub has_invoke: bool,
    pub has_modal: bool,
    pub has_cancel: bool,
    pub type_flag: u32,
    pub reports: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct MacroState {
    pub retval: u32,
    pub started: bool,
}
pub fn macro_start(state: &mut MacroState) {
    state.started = true;
}
pub fn macro_end(state: &mut MacroState, mut retval: u32) -> u32 {
    if retval & (OPERATOR_CANCELLED | OPERATOR_INTERFACE) != 0
        && state.started
        && state.retval & OPERATOR_FINISHED != 0
    {
        retval |= OPERATOR_FINISHED;
        retval &= !(OPERATOR_CANCELLED | OPERATOR_INTERFACE);
    }
    if retval & (OPERATOR_FINISHED | OPERATOR_CANCELLED) != 0 {
        state.started = false;
        state.retval = 0;
    }
    retval
}

/// Exec-only macro: missing exec warns and continues; first non-finished stops.
pub fn macro_exec(
    state: &mut MacroState,
    op_flag: u32,
    subs: &mut [MacroOp],
    mut exec: impl FnMut(&mut MacroOp) -> u32,
    actions: &mut Vec<OpTypeAction>,
) -> u32 {
    let mut retval = OPERATOR_FINISHED;
    let inherited = op_flag & (OP_IS_REPEAT | OP_IS_REPEAT_LAST);
    macro_start(state);
    for opm in subs.iter_mut() {
        if !opm.has_exec {
            actions.push(OpTypeAction::LogWarn(format!("'{}' can't exec macro", opm.idname)));
            continue;
        }
        opm.flag |= inherited;
        retval = exec(opm);
        opm.flag &= !inherited;
        if retval & OPERATOR_FINISHED != 0 {
            state.retval = OPERATOR_FINISHED;
        } else {
            break;
        }
    }
    macro_end(state, retval)
}

/// Invoke from `start` index: invoke preferred, else exec; reports move up.
pub fn macro_invoke_internal(
    state: &mut MacroState,
    op_flag: u32,
    subs: &mut [MacroOp],
    start: usize,
    parent_reports: &mut Vec<String>,
    mut call: impl FnMut(&mut MacroOp, bool) -> u32,
) -> u32 {
    let mut retval = OPERATOR_FINISHED;
    let inherited = op_flag & (OP_IS_REPEAT | OP_IS_REPEAT_LAST);
    for opm in subs.iter_mut().skip(start) {
        opm.flag |= inherited;
        retval = call(opm, opm.has_invoke);
        opm.flag &= !inherited;
        parent_reports.append(&mut opm.reports);
        if retval & OPERATOR_FINISHED != 0 {
            state.retval = OPERATOR_FINISHED;
        } else {
            break;
        }
    }
    macro_end(state, retval)
}
pub fn macro_invoke(
    state: &mut MacroState,
    op_flag: u32,
    subs: &mut [MacroOp],
    parent_reports: &mut Vec<String>,
    call: impl FnMut(&mut MacroOp, bool) -> u32,
) -> u32 {
    macro_start(state);
    macro_invoke_internal(state, op_flag, subs, 0, parent_reports, call)
}

/// Modal step for sub-operator `current`; on finish, invoke the rest. When the
/// next step goes modal under a new handler, the old handler is removed and
/// cursor grab is re-applied for blocking operators.
#[allow(clippy::too_many_arguments)]
pub fn macro_modal(
    state: &mut MacroState,
    op_flag: u32,
    subs: &mut [MacroOp],
    current: Option<usize>,
    parent_reports: &mut Vec<String>,
    new_modal_handler: bool,
    has_region: bool,
    mut modal: impl FnMut(&mut MacroOp) -> u32,
    call: impl FnMut(&mut MacroOp, bool) -> u32,
    actions: &mut Vec<OpTypeAction>,
) -> u32 {
    let Some(cur) = current else {
        actions.push(OpTypeAction::LogError("macro error, calling nullptr modal()".into()));
        return macro_end(state, OPERATOR_FINISHED);
    };
    let mut retval = modal(&mut subs[cur]);
    if retval & OPERATOR_CANCELLED != 0 {
        actions.push(OpTypeAction::ClearOperatorProperties { idname: subs[cur].idname.clone() });
    }
    if retval & OPERATOR_FINISHED != 0 && cur + 1 < subs.len() {
        state.retval = OPERATOR_FINISHED;
        retval = macro_invoke_internal(state, op_flag, subs, cur + 1, parent_reports, call);
        if retval & OPERATOR_RUNNING_MODAL != 0 && new_modal_handler {
            actions.push(OpTypeAction::RemoveModalHandler);
            // The now-current modal sub-operator is the first unfinished one;
            // upstream reads op->opm. Caller marks it via type_flag on subs.
            if let Some(next) = subs.iter().skip(cur + 1).find(|s| s.has_modal) {
                if next.type_flag & OPTYPE_BLOCKING != 0 {
                    let wrap = if next.flag & OP_IS_MODAL_GRAB_CURSOR != 0
                        || next.type_flag & OPTYPE_GRAB_CURSOR_XY != 0
                    {
                        WM_CURSOR_WRAP_XY
                    } else if next.type_flag & OPTYPE_GRAB_CURSOR_X != 0 {
                        WM_CURSOR_WRAP_X
                    } else if next.type_flag & OPTYPE_GRAB_CURSOR_Y != 0 {
                        WM_CURSOR_WRAP_Y
                    } else {
                        WM_CURSOR_WRAP_NONE
                    };
                    if wrap != WM_CURSOR_WRAP_NONE {
                        actions.push(OpTypeAction::CursorGrabEnable {
                            wrap,
                            has_wrap_region: has_region,
                        });
                    }
                }
            }
        }
        // macro_invoke_internal already applied macro_end.
        return retval;
    }
    macro_end(state, retval)
}
pub fn macro_cancel(
    state: &mut MacroState,
    subs: &mut [MacroOp],
    current: Option<usize>,
    mut cancel: impl FnMut(&mut MacroOp),
) {
    if let Some(cur) = current {
        if subs[cur].has_cancel {
            cancel(&mut subs[cur]);
        }
    }
    macro_end(state, OPERATOR_CANCELLED);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_append_find_remove() {
        let mut r = OperatorRegistry::new();
        assert_eq!(r.reserved, 2048);
        r.append(|ot| {
            ot.idname = "MESH_OT_cube_add".into();
            ot.name = Some("Add Cube".into());
            ot.prop_ids = vec!["size".into()];
        });
        assert!(r.find("mesh.cube_add", false).is_some());
        assert_eq!(
            r.registered()[0].description.as_deref(),
            Some(UNDOCUMENTED_OPERATOR_TIP)
        );
        assert_eq!(r.registered()[0].cursor_pending, WM_CURSOR_PICK_AREA);
        let mut seen = Vec::new();
        r.idname_visit_for_search(|t, i| seen.push((t, i)));
        assert_eq!(seen, [("mesh.cube_add".into(), "Add Cube".into())]);
        assert!(r.remove("mesh.cube_add"));
        assert!(!r.remove("mesh.cube_add"));
    }
    #[test]
    fn advanced_tagging() {
        let mut r = OperatorRegistry::new();
        let mut ot = OperatorType::default();
        ot.prop_ids = vec!["a".into()];
        r.props_advanced_begin(&ot);
        ot.prop_ids.push("b".into());
        ot.prop_ids.push("c".into());
        r.props_advanced_end(&mut ot);
        assert_eq!(ot.prop_tags, [0, OP_PROP_TAG_ADVANCED, OP_PROP_TAG_ADVANCED]);
    }
    #[test]
    fn macro_exec_and_end() {
        let mut state = MacroState::default();
        let mut subs = vec![
            MacroOp { idname: "A_OT_x".into(), has_exec: true, ..Default::default() },
            MacroOp { idname: "B_OT_y".into(), has_exec: false, ..Default::default() },
            MacroOp { idname: "C_OT_z".into(), has_exec: true, ..Default::default() },
        ];
        let mut actions = Vec::new();
        let mut n = 0;
        let ret = macro_exec(&mut state, OP_IS_REPEAT, &mut subs, |_| {
            n += 1;
            if n == 1 { OPERATOR_FINISHED } else { OPERATOR_CANCELLED }
        }, &mut actions);
        // One finished, then cancelled: end converts to finished.
        assert_eq!(ret, OPERATOR_FINISHED);
        assert_eq!(actions.len(), 1);
    }
    #[test]
    fn macro_define_and_duplicate() {
        let mut r = OperatorRegistry::new();
        r.append(|ot| {
            ot.idname = "MESH_OT_cube_add".into();
            ot.name = Some("Add Cube".into());
        });
        assert!(r.append_macro("OBJECT_OT_macro", "Macro", None, OPTYPE_REGISTER).is_some());
        assert!(r.append_macro("OBJECT_OT_macro", "Macro", None, 0).is_none());
        let def = r.macro_define("OBJECT_OT_macro", "MESH_OT_cube_add").unwrap();
        assert!(def.pointer_prop_added);
    }
}
