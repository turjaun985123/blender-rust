//! Workspace add/duplicate/delete/change/reorder/scene-pinning operators.
pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/workspace_edit.cc";
pub const ORIGINAL_LINES: u32 = 821;
pub const STATUS: &str = "written-partial: blendfile append/config reading, add-menu UI drawing and live window/scene switching omitted";

pub const OPTYPE_INTERNAL: u32 = 1 << 3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled, Interface }

#[derive(Clone, Debug)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub poll: Option<&'static str>, pub exec: Option<&'static str>,
    pub invoke: Option<&'static str>, pub flag: u32, pub props: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "New Workspace", idname: "WORKSPACE_OT_duplicate",
        description: "Add a new workspace", poll: Some("workspace_context_poll"),
        exec: Some("workspace_new_exec"), invoke: None, flag: 0, props: &[] },
    OperatorDef { name: "Delete Workspace", idname: "WORKSPACE_OT_delete",
        description: "Delete the active workspace", poll: Some("workspace_context_poll"),
        exec: Some("workspace_delete_exec"), invoke: None, flag: 0, props: &[] },
    OperatorDef { name: "Delete Other Workspaces", idname: "WORKSPACE_OT_delete_all_others",
        description: "Delete all workspaces except this one", poll: Some("workspace_context_poll"),
        exec: Some("workspace_delete_all_others_exec"), invoke: None, flag: 0, props: &[] },
    OperatorDef { name: "Append and Activate Workspace", idname: "WORKSPACE_OT_append_activate",
        description: "Append a workspace and make it the active one in the current window",
        poll: None, exec: Some("workspace_append_activate_exec"), invoke: None, flag: 0,
        props: &["idname", "filepath"] },
    OperatorDef { name: "Add Workspace", idname: "WORKSPACE_OT_add",
        description: "Add a new workspace by duplicating the current one or appending one from the user configuration",
        poll: None, exec: None, invoke: Some("workspace_add_invoke"), flag: 0, props: &[] },
    OperatorDef { name: "Workspace Reorder to Back", idname: "WORKSPACE_OT_reorder_to_back",
        description: "Reorder workspace to be last in the list", poll: Some("workspace_context_poll"),
        exec: Some("workspace_reorder_to_back_exec"), invoke: None, flag: 0, props: &[] },
    OperatorDef { name: "Workspace Reorder to Front", idname: "WORKSPACE_OT_reorder_to_front",
        description: "Reorder workspace to be first in the list", poll: Some("workspace_context_poll"),
        exec: Some("workspace_reorder_to_front_exec"), invoke: None, flag: 0, props: &[] },
    OperatorDef { name: "Workspace Reorder", idname: "WORKSPACE_OT_reorder_to_left_right",
        description: "Reorder workspace to be left or right in the list",
        poll: Some("workspace_context_poll"), exec: Some("workspace_reorder_to_left_right_exec"),
        invoke: None, flag: 0, props: &["direction"] },
    OperatorDef { name: "Pin Scene to Workspace", idname: "WORKSPACE_OT_scene_pin_toggle",
        description: "Remember the last used scene for the current workspace and switch to it whenever this workspace is activated again",
        poll: Some("workspace_context_poll"), exec: Some("workspace_scene_pin_toggle_exec"),
        invoke: None, flag: OPTYPE_INTERNAL, props: &[] },
];
/// Registration order in ED_operatortypes_workspace.
pub const REGISTRATION_ORDER: [&str; 9] = [
    "WORKSPACE_OT_duplicate", "WORKSPACE_OT_delete", "WORKSPACE_OT_delete_all_others",
    "WORKSPACE_OT_append_activate", "WORKSPACE_OT_add", "WORKSPACE_OT_reorder_to_back",
    "WORKSPACE_OT_reorder_to_front", "WORKSPACE_OT_reorder_to_left_right",
    "WORKSPACE_OT_scene_pin_toggle",
];

pub const WORKSPACE_USE_PIN_SCENE: u32 = 1 << 0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkSpace {
    pub name: String,
    pub layouts: Vec<String>,       // layout names; screens modelled by name
    pub object_mode: i32,
    pub flags: u32,
    pub pin_scene: Option<String>,
}
impl WorkSpace {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), layouts: vec!["Layout".into()], object_mode: 0,
               flags: 0, pin_scene: None }
    }
    pub fn use_pin_scene(&self) -> bool { self.flags & WORKSPACE_USE_PIN_SCENE != 0 }
}

#[derive(Clone, Debug, Default)]
pub struct WindowState {
    pub active_workspace: Option<usize>,
    pub active_scene: Option<String>,
    pub unpinned_scene: Option<String>,
    pub temp_layout_store: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Main { pub workspaces: Vec<WorkSpace> }
impl Main {
    pub fn add(&mut self, name: &str) -> usize {
        // Unique-name uniquification like BKE_workspace_add / ID naming.
        let mut candidate = name.to_string(); let mut n = 1;
        while self.workspaces.iter().any(|w| w.name == candidate) {
            n += 1; candidate = format!("{name}.{n:03}");
        }
        self.workspaces.push(WorkSpace::new(&candidate));
        self.workspaces.len() - 1
    }
    /// ED_workspace_duplicate: copy inserted, active layout remembered in
    /// temp_layout_store so change activates the corresponding layout.
    pub fn duplicate(&mut self, idx: usize, active_layout: &str, win: &mut WindowState) -> Option<usize> {
        let mut copy = self.workspaces.get(idx)?.clone();
        let base = copy.name.clone(); let mut n = 1;
        while self.workspaces.iter().any(|w| w.name == copy.name) {
            n += 1; copy.name = format!("{base}.{n:03}");
        }
        if copy.layouts.iter().any(|l| l == active_layout) {
            win.temp_layout_store = Some(active_layout.to_string());
        }
        self.workspaces.push(copy);
        Some(self.workspaces.len() - 1)
    }
}

/// workspace_exit: pinned workspace remembers active scene; unpinned
/// updates the window's unpinned scene.
pub fn workspace_exit(ws: &mut WorkSpace, win: &mut WindowState) {
    if ws.use_pin_scene() { ws.pin_scene = win.active_scene.clone(); }
    else { win.unpinned_scene = win.active_scene.clone(); }
}

/// Scene-pinning state machine (4 transitions documented upstream).
/// Returns scene to activate, if a switch is needed. Mutates pin/unpinned
/// bookkeeping the way workspace_scene_pinning_update does, including the
/// just-enabled / just-disabled edge cases.
pub fn scene_pinning_update(new: &mut WorkSpace, old_pinned: bool, win: &mut WindowState) -> Option<String> {
    let active = win.active_scene.clone();
    if new.use_pin_scene() {
        if let Some(pin) = &new.pin_scene {
            if Some(pin) != active.as_ref() {
                let target = pin.clone();
                new.pin_scene = None; // cleared after applying upstream
                return Some(target);
            }
        }
        None
    } else if old_pinned {
        match &win.unpinned_scene {
            Some(s) => Some(s.clone()),
            None => { win.unpinned_scene = active; None }
        }
    } else {
        // unpinned -> unpinned: restore unpinned if it drifted.
        match (&win.unpinned_scene, &active) {
            (Some(u), a) if Some(u) != a.as_ref() => Some(u.clone()),
            _ => None,
        }
    }
}

/// ED_workspace_change (stand-in): same-workspace is a no-op success path
/// still consuming temp_layout_store; otherwise exit old, switch, pinning,
/// and report whether object mode must change.
pub struct ChangeResult { pub changed: bool, pub scene_to_activate: Option<String>,
                          pub mode_change: Option<i32>, pub layout: Option<String> }
pub fn ed_workspace_change(main: &mut Main, new_idx: usize, win: &mut WindowState) -> Option<ChangeResult> {
    if new_idx >= main.workspaces.len() { return None; }
    let old_idx = win.active_workspace;
    let layout = win.temp_layout_store.take()
        .or_else(|| main.workspaces[new_idx].layouts.first().cloned());
    if old_idx == Some(new_idx) {
        return Some(ChangeResult { changed: false, scene_to_activate: None,
                                   mode_change: None, layout });
    }
    let (old_pinned, old_mode) = match old_idx {
        Some(i) => {
            let (p, m) = (main.workspaces[i].use_pin_scene(), main.workspaces[i].object_mode);
            // split borrow: exit needs &mut ws and &mut win only
            let mut ws = main.workspaces[i].clone();
            workspace_exit(&mut ws, win);
            main.workspaces[i] = ws;
            (p, m)
        }
        None => (false, main.workspaces[new_idx].object_mode),
    };
    win.active_workspace = Some(new_idx);
    let scene = scene_pinning_update(&mut main.workspaces[new_idx], old_pinned, win);
    if let Some(s) = &scene { win.active_scene = Some(s.clone()); }
    let new_mode = main.workspaces[new_idx].object_mode;
    Some(ChangeResult { changed: true, scene_to_activate: scene,
        mode_change: if new_mode != old_mode { Some(new_mode) } else { None }, layout })
}

/// ED_workspace_delete: refuses deleting the only workspace; windows using
/// it switch to a neighbour first. Returns removed workspace.
pub fn ed_workspace_delete(main: &mut Main, idx: usize, win: &mut WindowState) -> Option<WorkSpace> {
    if main.workspaces.len() <= 1 || idx >= main.workspaces.len() { return None; }
    if win.active_workspace == Some(idx) {
        let replacement = if idx + 1 < main.workspaces.len() { idx + 1 } else { idx - 1 };
        ed_workspace_change(main, replacement, win);
    }
    let removed = main.workspaces.remove(idx);
    if let Some(a) = win.active_workspace { if a > idx { win.active_workspace = Some(a - 1); } }
    Some(removed)
}
pub fn delete_all_others(main: &mut Main, keep: usize, win: &mut WindowState) -> usize {
    if keep >= main.workspaces.len() { return 0; }
    let kept = main.workspaces[keep].clone();
    let removed = main.workspaces.len() - 1;
    main.workspaces = vec![kept];
    win.active_workspace = Some(0);
    removed
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReorderDirection { Left, Right }
impl ReorderDirection {
    pub fn identifier(&self) -> &'static str { match self { Self::Left => "LEFT", Self::Right => "RIGHT" } }
    pub fn description(&self) -> &'static str {
        match self { Self::Left => "Reorder workspace to the left in the list",
                     Self::Right => "Reorder workspace to the right in the list" }
    }
}
pub fn reorder_to_back(main: &mut Main, idx: usize) -> OperatorStatus {
    if idx >= main.workspaces.len() { return OperatorStatus::Cancelled; }
    let ws = main.workspaces.remove(idx); main.workspaces.push(ws);
    OperatorStatus::Interface
}
pub fn reorder_to_front(main: &mut Main, idx: usize) -> OperatorStatus {
    if idx >= main.workspaces.len() { return OperatorStatus::Cancelled; }
    let ws = main.workspaces.remove(idx); main.workspaces.insert(0, ws);
    OperatorStatus::Interface
}
pub fn reorder_left_right(main: &mut Main, idx: usize, dir: ReorderDirection) -> OperatorStatus {
    let target = idx as isize + if dir == ReorderDirection::Left { -1 } else { 1 };
    if idx >= main.workspaces.len() || target < 0 || target as usize >= main.workspaces.len() {
        return OperatorStatus::Cancelled;
    }
    main.workspaces.swap(idx, target as usize);
    OperatorStatus::Interface
}

/// Scene pin toggle exec: flips flag; enabling pins current scene.
pub fn scene_pin_toggle(ws: &mut WorkSpace, win: &WindowState) -> OperatorStatus {
    ws.flags ^= WORKSPACE_USE_PIN_SCENE;
    if ws.use_pin_scene() { ws.pin_scene = win.active_scene.clone(); }
    OperatorStatus::Finished
}

/// Append-activate decision: needs idname+filepath, appended workspace is
/// duplicated if already present locally, then reordered to back+activated.
pub fn append_activate_validate(idname: &str, filepath: &str) -> bool {
    !idname.is_empty() && !filepath.is_empty()
}
/// Add-menu sources: General (duplicate), app-template startup, builtin.
pub const ADD_MENU_SECTIONS: [&str; 3] = ["General", "App Templates", "Builtin"];

#[cfg(test)]
mod tests {
    use super::*;
    fn main3() -> (Main, WindowState) {
        let mut m = Main::default();
        for n in ["Layout", "Modeling", "Sculpting"] { m.add(n); }
        (m, WindowState { active_workspace: Some(0),
            active_scene: Some("Scene".into()), ..Default::default() })
    }
    #[test] fn operator_table_and_registration() {
        assert_eq!(OPERATORS.len(), 9);
        assert_eq!(REGISTRATION_ORDER.len(), OPERATORS.len());
        for id in REGISTRATION_ORDER { assert!(OPERATORS.iter().any(|o| o.idname == id)); }
    }
    #[test] fn duplicate_uniquifies_and_stores_layout() {
        let (mut m, mut win) = main3();
        let i = m.duplicate(0, "Layout", &mut win).unwrap();
        assert_eq!(m.workspaces[i].name, "Layout.002");
        assert_eq!(win.temp_layout_store.as_deref(), Some("Layout"));
    }
    #[test] fn pinning_transitions() {
        let (mut m, mut win) = main3();
        // Pin Sculpting to another scene, switch there.
        m.workspaces[2].flags |= WORKSPACE_USE_PIN_SCENE;
        m.workspaces[2].pin_scene = Some("SculptScene".into());
        let r = ed_workspace_change(&mut m, 2, &mut win).unwrap();
        assert_eq!(r.scene_to_activate.as_deref(), Some("SculptScene"));
        assert_eq!(win.unpinned_scene.as_deref(), Some("Scene"));
        // Back to unpinned restores Scene.
        let r = ed_workspace_change(&mut m, 0, &mut win).unwrap();
        assert_eq!(r.scene_to_activate.as_deref(), Some("Scene"));
    }
    #[test] fn delete_and_delete_others() {
        let (mut m, mut win) = main3();
        assert!(ed_workspace_delete(&mut m, 0, &mut win).is_some());
        assert_eq!(m.workspaces[win.active_workspace.unwrap()].name, "Modeling");
        assert_eq!(delete_all_others(&mut m, 0, &mut win), 1);
        assert!(ed_workspace_delete(&mut m, 0, &mut win).is_none());
    }
    #[test] fn reorders() {
        let (mut m, _win) = main3();
        assert_eq!(reorder_left_right(&mut m, 0, ReorderDirection::Left), OperatorStatus::Cancelled);
        assert_eq!(reorder_left_right(&mut m, 0, ReorderDirection::Right), OperatorStatus::Interface);
        assert_eq!(m.workspaces[0].name, "Modeling");
        reorder_to_back(&mut m, 0); assert_eq!(m.workspaces[2].name, "Modeling");
        reorder_to_front(&mut m, 2); assert_eq!(m.workspaces[0].name, "Modeling");
    }
    #[test] fn pin_toggle() {
        let (mut m, win) = main3();
        scene_pin_toggle(&mut m.workspaces[0], &win);
        assert!(m.workspaces[0].use_pin_scene());
        assert_eq!(m.workspaces[0].pin_scene.as_deref(), Some("Scene"));
    }
}
