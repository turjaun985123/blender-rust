//! Grease Pencil shader-effect stack operators.
//! Mirrors `object_shader_fx.cc`: add/remove/clear/move/copy/link of
//! `ShaderFxData` on a Grease Pencil object, the generic edit poll
//! (context pointer or active object, library-override gate), and the
//! six `OBJECT_OT_shaderfx_*` operator definitions. Depsgraph tagging
//! and notifiers are modelled as flags on the stand-in object.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_shader_fx.cc";
pub const ORIGINAL_LINES: u32 = 735;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ShaderFxType {
    None = 0, Blur = 1, Flip = 2, LightDeprecated = 3, Pixel = 4,
    Swirl = 5, Wave = 6, Rim = 7, Colorize = 8, Shadow = 9, Glow = 10,
}
impl ShaderFxType {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v {
            0 => Self::None, 1 => Self::Blur, 2 => Self::Flip, 3 => Self::LightDeprecated,
            4 => Self::Pixel, 5 => Self::Swirl, 6 => Self::Wave, 7 => Self::Rim,
            8 => Self::Colorize, 9 => Self::Shadow, 10 => Self::Glow, _ => return None,
        })
    }
    pub fn default_name(self) -> &'static str {
        match self {
            Self::None => "None", Self::Blur => "Blur", Self::Flip => "Flip",
            Self::LightDeprecated => "Light", Self::Pixel => "Pixelate", Self::Swirl => "Swirl",
            Self::Wave => "Wave", Self::Rim => "Rim", Self::Colorize => "Colorize",
            Self::Shadow => "Shadow", Self::Glow => "Glow",
        }
    }
    /// `eShaderFxTypeFlag_Single`: only one instance allowed per object.
    /// (Upstream marks no current type single; the check is kept generic.)
    pub fn is_single(self) -> bool { let _ = self; false }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShaderFxData {
    pub name: String,
    pub fx_type: ShaderFxType,
    pub show_viewport: bool,
    pub show_render: bool,
}
impl ShaderFxData {
    pub fn new(fx_type: ShaderFxType) -> Self {
        Self { name: fx_type.default_name().to_string(), fx_type, show_viewport: true, show_render: true }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { GreasePencil, Mesh, Empty, Curve }

#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub ob_type: ObjectType,
    pub shader_fx: Vec<ShaderFxData>,
    pub active_fx_index: Option<usize>,
    pub is_liboverride: bool,
    pub is_editable: bool,
    pub recalc_geometry: bool,
    pub relations_tagged: bool,
    pub notified_shaderfx: bool,
    pub derived_caches_freed: bool,
}
impl Object {
    pub fn new(name: &str, ob_type: ObjectType) -> Self {
        Self { name: name.into(), ob_type, shader_fx: Vec::new(), active_fx_index: None,
               is_liboverride: false, is_editable: true, recalc_geometry: false,
               relations_tagged: false, notified_shaderfx: false, derived_caches_freed: false }
    }
    fn tag(&mut self) { self.recalc_geometry = true; self.relations_tagged = true; }
}

#[derive(Clone, Debug, Default)]
pub struct Reports(pub Vec<String>);
impl Reports {
    pub fn warn(&mut self, msg: String) { self.0.push(msg); }
    pub fn error(&mut self, msg: String) { self.0.push(msg); }
}

/// Make `fx.name` unique within the stack (`BKE_shaderfx_unique_name`):
/// append `.001`, `.002`, ... on collision with a different entry.
pub fn shaderfx_unique_name(stack: &mut [ShaderFxData], index: usize) {
    let base = stack[index].name.clone();
    if !stack.iter().enumerate().any(|(i, f)| i != index && f.name == base) { return; }
    for n in 1..1000 {
        let candidate = format!("{base}.{n:03}");
        if !stack.iter().enumerate().any(|(i, f)| i != index && f.name == candidate) {
            stack[index].name = candidate;
            return;
        }
    }
}

pub fn object_has_shaderfx(ob: &Object, exclude: Option<usize>, fx_type: ShaderFxType) -> bool {
    ob.shader_fx.iter().enumerate().any(|(i, f)| Some(i) != exclude && f.fx_type == fx_type)
}

/// `shaderfx_add`: Grease Pencil only; single-type guard; unique name.
pub fn shaderfx_add(
    reports: &mut Reports, ob: &mut Object, name: Option<&str>, fx_type: ShaderFxType,
) -> Option<usize> {
    if ob.ob_type != ObjectType::GreasePencil {
        reports.warn(format!("Effect cannot be added to object '{}'", ob.name));
        return None;
    }
    if fx_type.is_single() && object_has_shaderfx(ob, None, fx_type) {
        reports.warn("Only one Effect of this type is allowed".into());
        return None;
    }
    let mut fx = ShaderFxData::new(fx_type);
    if let Some(n) = name { fx.name = n.to_string(); }
    ob.shader_fx.push(fx);
    let idx = ob.shader_fx.len() - 1;
    shaderfx_unique_name(&mut ob.shader_fx, idx);
    ob.active_fx_index = Some(idx);
    ob.tag();
    Some(idx)
}

fn object_shaderfx_remove(ob: &mut Object, index: usize) -> bool {
    // Rapid delete may call twice on the same effect: verify presence.
    if index >= ob.shader_fx.len() { return false; }
    ob.relations_tagged = true;
    ob.shader_fx.remove(index);
    ob.derived_caches_freed = true;
    if let Some(active) = ob.active_fx_index {
        ob.active_fx_index = if ob.shader_fx.is_empty() { None }
            else { Some(active.min(ob.shader_fx.len() - 1)) };
    }
    true
}

pub fn shaderfx_remove(reports: &mut Reports, ob: &mut Object, index: usize) -> bool {
    let fx_name = ob.shader_fx.get(index).map(|f| f.name.clone()).unwrap_or_default();
    if !object_shaderfx_remove(ob, index) {
        reports.error(format!("Effect '{fx_name}' not in object '{}'", ob.name));
        return false;
    }
    ob.tag();
    true
}

pub fn shaderfx_clear(ob: &mut Object) {
    if ob.shader_fx.is_empty() { return; }
    while !ob.shader_fx.is_empty() { object_shaderfx_remove(ob, 0); }
    ob.active_fx_index = None;
    ob.tag();
}

/// Upstream returns 1 unconditionally (even at the stack ends).
pub fn shaderfx_move_up(ob: &mut Object, index: usize) -> i32 {
    if index > 0 && index < ob.shader_fx.len() {
        ob.shader_fx.swap(index, index - 1);
        if ob.active_fx_index == Some(index) { ob.active_fx_index = Some(index - 1); }
    }
    1
}
pub fn shaderfx_move_down(ob: &mut Object, index: usize) -> i32 {
    if index + 1 < ob.shader_fx.len() {
        ob.shader_fx.swap(index, index + 1);
        if ob.active_fx_index == Some(index) { ob.active_fx_index = Some(index + 1); }
    }
    1
}

pub fn shaderfx_move_to_index(
    reports: &mut Reports, ob: &mut Object, mut index: usize, target: i32,
) -> bool {
    if target < 0 || target as usize >= ob.shader_fx.len() {
        reports.warn("Cannot move effect beyond the end of the stack".into());
        return false;
    }
    let target = target as usize;
    while index < target { shaderfx_move_down(ob, index); index += 1; }
    while index > target { shaderfx_move_up(ob, index); index -= 1; }
    ob.recalc_geometry = true;
    ob.notified_shaderfx = true;
    true
}

/// Replace dst's whole stack with a copy of src's.
pub fn shaderfx_link(dst: &mut Object, src: &Object) {
    dst.shader_fx = src.shader_fx.clone();
    dst.active_fx_index = src.active_fx_index;
    dst.recalc_geometry = true;
    dst.notified_shaderfx = true;
}

/// Append a copy of one effect (upstream `shaderfx_copy` appends at tail;
/// the copy operator repositions it next to the original).
pub fn shaderfx_copy(dst: &mut Object, fx: &ShaderFxData) -> usize {
    dst.shader_fx.push(fx.clone());
    let idx = dst.shader_fx.len() - 1;
    shaderfx_unique_name(&mut dst.shader_fx, idx);
    dst.recalc_geometry = true;
    dst.notified_shaderfx = true;
    idx
}

// --- Poll / property plumbing -------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct Context {
    pub active_object: Option<usize>,
    /// Index of the object owning the context `shaderfx` pointer, if set.
    pub pointer_owner: Option<usize>,
    pub pointer_fx_index: Option<usize>,
}

/// `edit_shaderfx_poll_generic`: resolve owner (pointer or active),
/// require matching type flag, editable, and liboverride permission.
pub fn edit_shaderfx_poll_generic(
    objects: &[Object], ctx: &Context, allowed: &[ObjectType], liboverride_allowed: bool,
) -> bool {
    let Some(owner) = ctx.pointer_owner.or(ctx.active_object) else { return false };
    let Some(ob) = objects.get(owner) else { return false };
    if !allowed.contains(&ob.ob_type) { return false; }
    if ob.is_liboverride && !liboverride_allowed { return false; }
    ob.is_editable
}
pub fn edit_shaderfx_poll(objects: &[Object], ctx: &Context) -> bool {
    edit_shaderfx_poll_generic(objects, ctx, &[ObjectType::GreasePencil], false)
}

/// Resolve the effect an operator acts on: explicit `shaderfx` property
/// name wins, else the active effect. `report` mirrors the hidden
/// `report` boolean property used to surface errors only when set.
pub fn edit_shaderfx_property_get(
    ob: &Object, prop_name: Option<&str>,
) -> Option<usize> {
    match prop_name {
        Some(name) => ob.shader_fx.iter().position(|f| f.name == name),
        None => ob.active_fx_index.filter(|&i| i < ob.shader_fx.len()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

pub fn shaderfx_add_exec(reports: &mut Reports, ob: &mut Object, fx_type: ShaderFxType) -> OperatorStatus {
    match shaderfx_add(reports, ob, None, fx_type) {
        Some(_) => { ob.notified_shaderfx = true; OperatorStatus::Finished }
        None => OperatorStatus::Cancelled,
    }
}
pub fn shaderfx_remove_exec(reports: &mut Reports, ob: &mut Object, prop: Option<&str>) -> OperatorStatus {
    let Some(idx) = edit_shaderfx_property_get(ob, prop) else { return OperatorStatus::Cancelled };
    if shaderfx_remove(reports, ob, idx) {
        ob.notified_shaderfx = true;
        OperatorStatus::Finished
    } else { OperatorStatus::Cancelled }
}
pub fn shaderfx_move_exec(ob: &mut Object, prop: Option<&str>, up: bool) -> OperatorStatus {
    let Some(idx) = edit_shaderfx_property_get(ob, prop) else { return OperatorStatus::Cancelled };
    if up { shaderfx_move_up(ob, idx); } else { shaderfx_move_down(ob, idx); }
    ob.notified_shaderfx = true;
    OperatorStatus::Finished
}
pub fn shaderfx_move_to_index_exec(
    reports: &mut Reports, ob: &mut Object, prop: Option<&str>, index: i32,
) -> OperatorStatus {
    let Some(idx) = edit_shaderfx_property_get(ob, prop) else { return OperatorStatus::Cancelled };
    if shaderfx_move_to_index(reports, ob, idx, index) { OperatorStatus::Finished }
    else { OperatorStatus::Cancelled }
}
/// Copy duplicates the effect at the same position in the stack.
pub fn shaderfx_copy_exec(ob: &mut Object, prop: Option<&str>) -> OperatorStatus {
    let Some(idx) = edit_shaderfx_property_get(ob, prop) else { return OperatorStatus::Cancelled };
    let fx = ob.shader_fx[idx].clone();
    let new_idx = shaderfx_copy(ob, &fx);
    // Move the appended copy back to just after the original.
    let mut reports = Reports::default();
    shaderfx_move_to_index(&mut reports, ob, new_idx, (idx + 1) as i32);
    ob.active_fx_index = Some(idx + 1);
    OperatorStatus::Finished
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub props: &'static [&'static str],
}
const INTERNAL: &[&str] = &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"];
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "OBJECT_OT_shaderfx_add", name: "Add Effect",
        description: "Add a visual effect to the active object",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &["type"] },
    OperatorDef { idname: "OBJECT_OT_shaderfx_remove", name: "Remove Grease Pencil Effect",
        description: "Remove a effect from the active Grease Pencil object",
        flags: INTERNAL, props: &["shaderfx", "report"] },
    OperatorDef { idname: "OBJECT_OT_shaderfx_move_up", name: "Move Up Effect",
        description: "Move effect up in the stack", flags: INTERNAL, props: &["shaderfx", "report"] },
    OperatorDef { idname: "OBJECT_OT_shaderfx_move_down", name: "Move Down Effect",
        description: "Move effect down in the stack", flags: INTERNAL, props: &["shaderfx", "report"] },
    OperatorDef { idname: "OBJECT_OT_shaderfx_move_to_index", name: "Move Effect to Index",
        description: "Move effect to the given index in the stack",
        flags: INTERNAL, props: &["shaderfx", "report", "index"] },
    OperatorDef { idname: "OBJECT_OT_shaderfx_copy", name: "Copy Effect",
        description: "Duplicate effect at the same position in the stack",
        flags: INTERNAL, props: &["shaderfx", "report"] },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn gp() -> Object { Object::new("GP", ObjectType::GreasePencil) }
    #[test]
    fn add_requires_grease_pencil_and_uniquifies() {
        let mut r = Reports::default();
        let mut mesh = Object::new("Cube", ObjectType::Mesh);
        assert!(shaderfx_add(&mut r, &mut mesh, None, ShaderFxType::Blur).is_none());
        let mut ob = gp();
        shaderfx_add(&mut r, &mut ob, None, ShaderFxType::Blur);
        shaderfx_add(&mut r, &mut ob, None, ShaderFxType::Blur);
        assert_eq!(ob.shader_fx[1].name, "Blur.001");
        assert!(ob.recalc_geometry && ob.relations_tagged);
    }
    #[test]
    fn move_and_copy_positions() {
        let mut r = Reports::default();
        let mut ob = gp();
        for t in [ShaderFxType::Blur, ShaderFxType::Glow, ShaderFxType::Wave] {
            shaderfx_add(&mut r, &mut ob, None, t);
        }
        assert!(shaderfx_move_to_index(&mut r, &mut ob, 0, 2));
        assert_eq!(ob.shader_fx[2].fx_type, ShaderFxType::Blur);
        assert!(!shaderfx_move_to_index(&mut r, &mut ob, 0, 3));
        assert_eq!(shaderfx_copy_exec(&mut ob, Some("Glow")), OperatorStatus::Finished);
        assert_eq!(ob.shader_fx[1].name, "Glow.001");
        shaderfx_clear(&mut ob);
        assert!(ob.shader_fx.is_empty() && ob.active_fx_index.is_none());
    }
    #[test]
    fn poll_and_remove_missing() {
        let mut r = Reports::default();
        let mut ob = gp();
        assert!(!shaderfx_remove(&mut r, &mut ob, 0));
        let ctx = Context { active_object: Some(0), pointer_owner: None, pointer_fx_index: None };
        assert!(edit_shaderfx_poll(&[ob], &ctx));
    }
}
