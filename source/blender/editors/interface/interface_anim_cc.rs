//! Button animation state: animated/driven/keyframed flagging from
//! F-Curves (with NLA tweak remapping and changed-value detection),
//! decorator button icon/pushed state, driver expression
//! get/set/create, autokeyframing and copy/paste driver operators.
//!
//! F-Curve/RNA/depsgraph access via stand-in inputs and recorded
//! actions; flag/decorator/expression logic is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_anim.cc";
pub const ORIGINAL_LINES: u32 = 386;
pub const STATUS: &str = "written-partial: F-Curve/RNA/depsgraph access stand-in/recorded";

pub mod but_flag {
    pub const ANIMATED: i64 = 1 << 0;
    pub const ANIMATED_KEY: i64 = 1 << 1;
    pub const DRIVEN: i64 = 1 << 2;
    pub const DYNAMIC_OVERRIDDEN: i64 = 1 << 3;
    pub const OVERRIDDEN: i64 = 1 << 4;
    pub const DISABLED: i64 = 1 << 5;
    pub const INACTIVE: i64 = 1 << 6;
}
pub const BUT_ANIMATED_CHANGED: i64 = 1 << 0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FCurve {
    pub keyframes: Vec<f32>,
    pub is_empty: bool,
    pub driven: bool,
    pub special: bool,
    pub driver: Option<ChannelDriver>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelDriver {
    pub is_python: bool,
    pub expression: String,
    pub invalid: bool,
}
impl FCurve {
    pub fn has_keyframe_at(&self, frame: f32) -> bool {
        self.keyframes.iter().any(|k| (k - frame).abs() < 0.001)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Button {
    pub owner: String,
    pub prop: String,
    pub rna_index: i32,
    pub flag: i64,
    pub drawflag: i64,
    pub icon: String,
    pub is_decorator: bool,
    pub decorated_owner: Option<String>,
    pub decorated_prop: Option<String>,
    pub decorated_index: i32,
    pub toggle_keyframe_on_click: bool,
}
impl Button {
    pub fn new(owner: &str, prop: &str, index: i32) -> Self {
        Self { owner: owner.into(), prop: prop.into(), rna_index: index,
               ..Default::default() }
    }
    /// Entire-array buttons check the first component.
    pub fn fcurve_index(&self) -> i32 {
        if self.rna_index == -1 { 0 } else { self.rna_index }
    }
    pub fn rna_equals(&self, owner: &str, prop: &str, index: i32) -> bool {
        self.owner == owner && self.prop == prop && self.rna_index == index
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AnimAction {
    Autokeyframe { owner: String, prop: String, index: i32, frame: f32 },
    CopyDriver,
    PasteDriver,
    InvalidateDriverExpression,
    CreateDriver { path: String, index: i32, expression: String },
    ToggleKeyframe { owner: String, prop: String },
    PrintError { message: String },
}

/// Inputs for `button_anim_flag` (stand-in F-Curve lookup result).
#[derive(Clone, Debug, Default)]
pub struct AnimFlagInputs {
    pub fcurve: Option<FCurve>,
    pub eval_time: f32,
    /// NLA tweak-edit remap of eval time, if tweaking a strip.
    pub nla_remapped_time: Option<f32>,
    /// All NLA tracks muted (or no NLA) -> changed check applies.
    pub nla_all_muted: bool,
    pub value_changed: bool,
}

/// Set animated/driven/key flags on a button.
pub fn button_anim_flag(but: &mut Button, inputs: &AnimFlagInputs) {
    but.flag &= !(but_flag::ANIMATED | but_flag::ANIMATED_KEY | but_flag::DRIVEN);
    but.drawflag &= !BUT_ANIMATED_CHANGED;
    let Some(fcu) = &inputs.fcurve else { return };
    if fcu.driven {
        but.flag |= but_flag::DRIVEN;
        return;
    }
    // Empty curves are ignored by animation evaluation.
    if fcu.is_empty { return; }
    but.flag |= but_flag::ANIMATED;
    let cfra = inputs.nla_remapped_time.unwrap_or(inputs.eval_time);
    if fcu.has_keyframe_at(cfra) {
        but.flag |= but_flag::ANIMATED_KEY;
    }
    // Changed-value feature is not implemented for the NLA.
    if !inputs.nla_all_muted { return; }
    if inputs.value_changed {
        but.drawflag |= BUT_ANIMATED_CHANGED;
    }
}

/// Find the button a decorator decorates: search backwards from the
/// decorator, wrapping around.
pub fn but_anim_decorate_find_attached_button<'a>(
    buttons: &'a [Button], decorator_index: usize) -> Option<&'a Button>
{
    let decorator = buttons.get(decorator_index)?;
    let (owner, prop) = (decorator.decorated_owner.as_ref()?,
                         decorator.decorated_prop.as_ref()?);
    if buttons.is_empty() { return None; }
    let n = buttons.len();
    let mut i = if decorator_index > 0 { decorator_index - 1 } else { n - 1 };
    let start = i;
    loop {
        let but = &buttons[i];
        if i != decorator_index && but.rna_equals(owner, prop, decorator.decorated_index) {
            return Some(but);
        }
        i = if i > 0 { i - 1 } else { n - 1 };
        if i == start { break; }
    }
    None
}

/// Decorator icon + toggle behavior from the attached button's flag.
pub fn decorator_state_from_flag(flag: i64) -> (&'static str, bool) {
    if flag & but_flag::DRIVEN != 0 {
        ("ICON_DECORATE_DRIVER", false)
    } else if flag & but_flag::ANIMATED_KEY != 0 {
        ("ICON_DECORATE_KEYFRAME", true)
    } else if flag & but_flag::ANIMATED != 0 {
        ("ICON_DECORATE_ANIMATE", true)
    } else if flag & but_flag::DYNAMIC_OVERRIDDEN != 0 {
        ("ICON_DECORATE_OVERRIDE", false)
    } else if flag & but_flag::OVERRIDDEN != 0 {
        ("ICON_DECORATE_OVERRIDE", false)
    } else {
        ("ICON_DECORATE", true)
    }
}

pub fn button_anim_decorate_update_from_flag(buttons: &mut [Button], decorator_index: usize)
    -> Vec<AnimAction>
{
    let mut actions = Vec::new();
    let Some(decorator) = buttons.get(decorator_index) else { return actions };
    let (Some(owner), Some(prop)) =
        (decorator.decorated_owner.clone(), decorator.decorated_prop.clone())
    else { return actions };
    let attached_flag = but_anim_decorate_find_attached_button(buttons, decorator_index)
        .map(|b| b.flag);
    let Some(flag) = attached_flag else {
        actions.push(AnimAction::PrintError {
            message: format!("Could not find button with matching property to decorate ({owner}.{prop})") });
        return actions;
    };
    let (icon, toggle) = decorator_state_from_flag(flag);
    let decorator = &mut buttons[decorator_index];
    decorator.icon = icon.to_string();
    decorator.toggle_keyframe_on_click = toggle;
    let flag_copy = but_flag::DISABLED | but_flag::INACTIVE;
    decorator.flag = (decorator.flag & !flag_copy) | (flag & flag_copy);
    actions
}

pub fn button_anim_decorate_pushed_state(buttons: &[Button], decorator_index: usize) -> bool {
    but_anim_decorate_find_attached_button(buttons, decorator_index)
        .map_or(false, |b| b.flag & but_flag::ANIMATED_KEY != 0)
}

/// Get Python driver expression, if any.
pub fn button_anim_expression_get(fcurve: Option<&FCurve>) -> Option<String> {
    let driver = fcurve?.driver.as_ref()?;
    if driver.is_python { Some(driver.expression.clone()) } else { None }
}
/// Set expression on an existing Python driver; invalidates it and
/// clears the invalid flag.
pub fn button_anim_expression_set(fcurve: Option<&mut FCurve>, expr: &str)
    -> (bool, Vec<AnimAction>)
{
    let Some(driver) = fcurve.and_then(|f| f.driver.as_mut()) else {
        return (false, Vec::new());
    };
    if !driver.is_python { return (false, Vec::new()); }
    driver.expression = expr.to_string();
    driver.invalid = false;
    (true, vec![AnimAction::InvalidateDriverExpression])
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExpressionCreateInputs {
    pub has_rna: bool,
    pub rna_index: i32,
    pub owner_id_valid: bool,
    pub path: Option<String>,
}
/// Create a driver with a Python expression on the button property.
pub fn button_anim_expression_create(inputs: &ExpressionCreateInputs, expr: &str)
    -> (bool, Vec<AnimAction>)
{
    if !inputs.has_rna {
        return (false, vec![AnimAction::PrintError {
            message: "ERROR: create expression failed - button has no RNA info attached".into() }]);
    }
    if inputs.rna_index == -1 {
        return (false, vec![AnimAction::PrintError {
            message: "ERROR: create expression failed - cannot create expression for entire array".into() }]);
    }
    if !inputs.owner_id_valid {
        return (false, vec![AnimAction::PrintError {
            message: "ERROR: create expression failed - invalid data-block for adding drivers".into() }]);
    }
    let Some(path) = &inputs.path else { return (false, Vec::new()) };
    (true, vec![
        AnimAction::CreateDriver { path: path.clone(), index: inputs.rna_index,
                                   expression: expr.to_string() },
        AnimAction::InvalidateDriverExpression,
    ])
}

pub fn button_anim_autokey(but: &Button, frame: f32) -> AnimAction {
    AnimAction::Autokeyframe { owner: but.owner.clone(), prop: but.prop.clone(),
                               index: but.rna_index, frame }
}
pub fn button_anim_copy_driver() -> AnimAction { AnimAction::CopyDriver }
pub fn button_anim_paste_driver() -> AnimAction { AnimAction::PasteDriver }
pub const COPY_DRIVER_OPERATOR: &str = "ANIM_OT_copy_driver_button";
pub const PASTE_DRIVER_OPERATOR: &str = "ANIM_OT_paste_driver_button";

/// Decorator click: toggle keyframe on the attached button.
pub fn button_anim_decorate_cb(buttons: &[Button], decorator_index: usize)
    -> Option<AnimAction>
{
    let decorator = buttons.get(decorator_index)?;
    if !decorator.toggle_keyframe_on_click { return None; }
    let attached = but_anim_decorate_find_attached_button(buttons, decorator_index)?;
    Some(AnimAction::ToggleKeyframe { owner: attached.owner.clone(),
                                      prop: attached.prop.clone() })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fcurve() -> FCurve {
        FCurve { keyframes: vec![1.0, 10.0], ..Default::default() }
    }
    #[test]
    fn anim_flags() {
        let mut but = Button::new("Cube", "location", 0);
        button_anim_flag(&mut but, &AnimFlagInputs {
            fcurve: Some(fcurve()), eval_time: 10.0, nla_all_muted: true,
            value_changed: true, ..Default::default() });
        assert!(but.flag & but_flag::ANIMATED != 0);
        assert!(but.flag & but_flag::ANIMATED_KEY != 0);
        assert!(but.drawflag & BUT_ANIMATED_CHANGED != 0);
        // Driven wins and clears animated.
        let mut driven = fcurve(); driven.driven = true;
        button_anim_flag(&mut but, &AnimFlagInputs {
            fcurve: Some(driven), eval_time: 10.0, ..Default::default() });
        assert_eq!(but.flag & (but_flag::ANIMATED | but_flag::DRIVEN), but_flag::DRIVEN);
        // Empty curve ignored; NLA active suppresses changed flag.
        let mut empty = fcurve(); empty.is_empty = true;
        button_anim_flag(&mut but, &AnimFlagInputs {
            fcurve: Some(empty), eval_time: 1.0, ..Default::default() });
        assert_eq!(but.flag & but_flag::ANIMATED, 0);
        button_anim_flag(&mut but, &AnimFlagInputs {
            fcurve: Some(fcurve()), eval_time: 5.0, nla_all_muted: false,
            value_changed: true, ..Default::default() });
        assert_eq!(but.drawflag & BUT_ANIMATED_CHANGED, 0);
    }
    #[test]
    fn decorator_lookup_and_state() {
        let mut attached = Button::new("Cube", "location", 0);
        attached.flag = but_flag::ANIMATED_KEY | but_flag::DISABLED;
        let mut decorator = Button::new("", "", -1);
        decorator.is_decorator = true;
        decorator.decorated_owner = Some("Cube".into());
        decorator.decorated_prop = Some("location".into());
        decorator.decorated_index = 0;
        let mut buttons = vec![attached, decorator];
        assert!(button_anim_decorate_pushed_state(&buttons, 1));
        button_anim_decorate_update_from_flag(&mut buttons, 1);
        assert_eq!(buttons[1].icon, "ICON_DECORATE_KEYFRAME");
        assert!(buttons[1].toggle_keyframe_on_click);
        assert!(buttons[1].flag & but_flag::DISABLED != 0);
        assert!(button_anim_decorate_cb(&buttons, 1).is_some());
        assert_eq!(decorator_state_from_flag(but_flag::DRIVEN).0, "ICON_DECORATE_DRIVER");
    }
    #[test]
    fn expressions() {
        let mut fcu = fcurve();
        fcu.driver = Some(ChannelDriver { is_python: true, expression: "x".into(),
                                          invalid: true });
        assert_eq!(button_anim_expression_get(Some(&fcu)).as_deref(), Some("x"));
        let (ok, _) = button_anim_expression_set(Some(&mut fcu), "y + 1");
        assert!(ok && !fcu.driver.as_ref().unwrap().invalid);
        let bad = ExpressionCreateInputs { has_rna: true, rna_index: -1,
            owner_id_valid: true, path: Some("location".into()) };
        assert!(!button_anim_expression_create(&bad, "1").0);
        let good = ExpressionCreateInputs { rna_index: 0, ..bad };
        assert!(button_anim_expression_create(&good, "1").0);
    }
}
