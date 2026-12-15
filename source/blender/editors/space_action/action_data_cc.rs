//! Action data operators: new/push-down/stash/stash-and-create/unlink over
//! an AnimData + NLA-strip stand-in.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_action/action_data.cc";
pub const ORIGINAL_LINES: u32 = 652;
pub const STATUS: &str = "written-partial: DNA bAction/AnimData/NLA storage, slotted-action assignment, RNA properties, notifiers";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub register: bool, pub undo: bool }
const fn op(idname: &'static str, name: &'static str, description: &'static str) -> OperatorDef {
    OperatorDef { idname, name, description, register: true, undo: true }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("ACTION_OT_new", "New Action", "Create new action"),
    op("ACTION_OT_push_down", "Push Down Action",
       "Push action down on to the NLA stack as a new strip"),
    op("ACTION_OT_stash", "Stash Action",
       "Store this action in the NLA stack as a non-contributing strip for later use"),
    op("ACTION_OT_stash_and_create", "Stash Action",
       "Stash the active action and create a new one"),
    op("ACTION_OT_unlink", "Unlink Action",
       "Unlink this action from the active action slot (and/or exit Tweak Mode)"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Action { pub name: String, pub users: u32, pub fake_user: bool }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NlaStrip { pub name: String, pub action: Option<String>, pub mute: bool,
    pub contributing: bool }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnimData {
    pub action: Option<String>, pub tweak_mode: bool, pub strips: Vec<NlaStrip>,
    pub has_animdata: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActionEditorState {
    pub actions: Vec<Action>, pub animdata: Option<AnimData>,
    /// Layout-template context may supply an action without AnimData.
    pub template_action: Option<String>,
}
impl ActionEditorState {
    fn unique_name(&self, base: &str) -> String {
        if !self.actions.iter().any(|a| a.name == base) { return base.to_string(); }
        for i in 1..1000 {
            let name = format!("{base}.{i:03}");
            if !self.actions.iter().any(|a| a.name == name) { return name; }
        }
        base.to_string()
    }
    pub fn active_action(&self) -> Option<&str> {
        self.animdata.as_ref().and_then(|ad| ad.action.as_deref())
            .or(self.template_action.as_deref())
    }
}
pub fn action_create_new(state: &mut ActionEditorState, old: Option<&str>) -> String {
    let base = old.unwrap_or("Action");
    let name = state.unique_name(base);
    state.actions.push(Action { name: name.clone(), users: 1, fake_user: false });
    if let Some(ad) = &mut state.animdata { ad.action = Some(name.clone()); }
    name
}
pub fn action_new_poll(state: &ActionEditorState) -> bool {
    state.animdata.as_ref().map_or(false, |ad| ad.has_animdata)
        || state.template_action.is_some()
}
pub fn action_new_exec(state: &mut ActionEditorState) -> OpStatus {
    if !action_new_poll(state) { return OpStatus::Cancelled; }
    let old = state.active_action().map(|s| s.to_string());
    action_create_new(state, old.as_deref());
    OpStatus::Finished
}
pub fn action_pushdown_poll(state: &ActionEditorState) -> bool {
    state.animdata.as_ref().map_or(false, |ad| ad.has_animdata && ad.action.is_some())
}
fn push_strip(state: &mut ActionEditorState, contributing: bool) -> bool {
    let ad = match &mut state.animdata { Some(ad) => ad, None => return false };
    let action = match ad.action.take() { Some(a) => a, None => return false };
    ad.strips.push(NlaStrip { name: action.clone(), action: Some(action),
        mute: !contributing, contributing });
    true
}
pub fn action_pushdown_exec(state: &mut ActionEditorState) -> OpStatus {
    if !action_pushdown_poll(state) { return OpStatus::Cancelled; }
    if push_strip(state, true) { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn action_stash_exec(state: &mut ActionEditorState, create_new: bool) -> OpStatus {
    if !action_pushdown_poll(state) { return OpStatus::Cancelled; }
    if !push_strip(state, false) { return OpStatus::Cancelled; }
    if create_new { action_create_new(state, None); }
    OpStatus::Finished
}
pub fn action_stash_create_poll(state: &ActionEditorState) -> bool {
    // Stash-and-create also works with no active action (creates fresh).
    state.animdata.as_ref().map_or(false, |ad| ad.has_animdata)
}
pub fn action_stash_create_exec(state: &mut ActionEditorState) -> OpStatus {
    if !action_stash_create_poll(state) { return OpStatus::Cancelled; }
    if state.active_action().is_some() {
        action_stash_exec(state, true)
    } else {
        action_create_new(state, None); OpStatus::Finished
    }
}
/// Unlink active action; in tweak mode this exits tweak mode instead.
/// `force_delete` drops the action datablock when it has no other users.
pub fn ed_animedit_unlink_action(state: &mut ActionEditorState, force_delete: bool) -> bool {
    let (action, tweak) = match &state.animdata {
        Some(ad) => (ad.action.clone(), ad.tweak_mode), None => return false,
    };
    if tweak {
        if let Some(ad) = &mut state.animdata { ad.tweak_mode = false; }
        return true;
    }
    let action = match action { Some(a) => a, None => return false };
    if let Some(ad) = &mut state.animdata { ad.action = None; }
    if force_delete {
        if let Some(pos) = state.actions.iter().position(|a| a.name == action && a.users <= 1) {
            state.actions.remove(pos);
        }
    } else if let Some(a) = state.actions.iter_mut().find(|a| a.name == action) {
        a.users = a.users.saturating_sub(1);
    }
    true
}
pub fn action_unlink_poll(state: &ActionEditorState) -> bool {
    state.animdata.as_ref().map_or(false, |ad| {
        ad.has_animdata && (ad.action.is_some() || ad.tweak_mode)
    })
}
pub fn action_unlink_exec(state: &mut ActionEditorState, force_delete: bool) -> OpStatus {
    if !action_unlink_poll(state) { return OpStatus::Cancelled; }
    if ed_animedit_unlink_action(state, force_delete) { OpStatus::Finished }
    else { OpStatus::Cancelled }
}
pub fn action_unlink_invoke(state: &mut ActionEditorState, force_delete: bool) -> OpStatus {
    // Hardcoded to match the unlink button: no confirmation prompt.
    action_unlink_exec(state, force_delete)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> ActionEditorState {
        ActionEditorState {
            actions: vec![Action { name: "Walk".into(), users: 1, fake_user: false }],
            animdata: Some(AnimData { action: Some("Walk".into()), tweak_mode: false,
                strips: Vec::new(), has_animdata: true }),
            template_action: None,
        }
    }
    #[test] fn new_unique_name() {
        let mut s = state();
        assert_eq!(action_new_exec(&mut s), OpStatus::Finished);
        assert_eq!(s.active_action(), Some("Walk.001"));
    }
    #[test] fn pushdown_and_stash() {
        let mut s = state();
        assert_eq!(action_pushdown_exec(&mut s), OpStatus::Finished);
        assert!(s.active_action().is_none());
        assert!(s.animdata.as_ref().unwrap().strips[0].contributing);
        let mut s = state();
        assert_eq!(action_stash_create_exec(&mut s), OpStatus::Finished);
        let ad = s.animdata.as_ref().unwrap();
        assert!(!ad.strips[0].contributing && ad.strips[0].mute);
        assert_eq!(s.active_action(), Some("Action"));
    }
    #[test] fn unlink_tweak_and_force_delete() {
        let mut s = state();
        s.animdata.as_mut().unwrap().tweak_mode = true;
        assert_eq!(action_unlink_exec(&mut s, false), OpStatus::Finished);
        assert!(!s.animdata.as_ref().unwrap().tweak_mode);
        assert_eq!(s.active_action(), Some("Walk"));
        assert_eq!(action_unlink_invoke(&mut s, true), OpStatus::Finished);
        assert!(s.actions.is_empty());
        assert_eq!(OPERATORS.len(), 5);
    }
}
