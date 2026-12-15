//! Rust port of upstream Blender file `source/blender/windowmanager/gizmo/intern/wm_gizmo_target_props.cc` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/gizmo/intern/wm_gizmo_target_props.cc";
pub const ORIGINAL_LINES: u32 = 342;
pub const STATUS: &str = "written-partial: RNA property access, msg-bus subscription, animation autokeyframing";

//! Gizmo target properties: RNA-bound or custom-function float/array values.
#[derive(Clone, Debug, PartialEq)]
pub struct WmGizmoPropertyType { pub idname: String, pub data_type: i32, pub array_length: i32, pub index_in_type: usize }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomFunc { pub get: Option<String>, pub set: Option<String>, pub range: Option<String>,
    pub free: Option<String>, pub foreach_rna: Option<String>, pub user_data: Option<u64>,
    pub stored: Vec<f32>, pub stored_range: Option<[f32; 2]> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmGizmoProperty {
    pub type_idname: Option<String>, pub array_length: i32,
    pub rna_ptr: Option<String>, pub rna_prop: Option<String>, pub index: i32,
    pub rna_values: Vec<f32>, pub rna_ui_range: [f32; 2], pub custom: CustomFunc,
}
impl WmGizmoProperty {
    pub fn is_valid(&self) -> bool { self.rna_prop.is_some() || (self.custom.get.is_some() && self.custom.set.is_some()) }
    pub fn float_get(&self) -> f32 {
        if self.custom.get.is_some() { debug_assert_eq!(self.array_length, 1); return self.custom.stored.first().copied().unwrap_or(0.0); }
        if self.index == -1 { self.rna_values.first().copied().unwrap_or(0.0) }
        else { self.rna_values.get(self.index as usize).copied().unwrap_or(0.0) }
    }
    pub fn float_set(&mut self, v: f32) {
        if self.custom.set.is_some() { debug_assert_eq!(self.array_length, 1); self.custom.stored = vec![v]; return; }
        let i = if self.index == -1 { 0 } else { self.index as usize };
        if self.rna_values.len() <= i { self.rna_values.resize(i + 1, 0.0); } self.rna_values[i] = v;
    }
    pub fn float_get_array(&self) -> Vec<f32> {
        if self.custom.get.is_some() { self.custom.stored.clone() } else { self.rna_values.clone() }
    }
    pub fn float_set_array(&mut self, v: &[f32]) {
        if self.custom.set.is_some() { self.custom.stored = v.to_vec(); } else { self.rna_values = v.to_vec(); }
    }
    pub fn float_range_get(&self) -> Option<[f32; 2]> {
        if self.custom.get.is_some() { return if self.custom.range.is_some() { self.custom.stored_range } else { None }; }
        Some(self.rna_ui_range)
    }
    pub fn array_length(&self) -> i32 {
        if self.custom.get.is_some() { self.array_length } else { self.rna_values.len() as i32 }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum TargetPropAction { PropertyUpdate(String), RnaWarning { struct_id: String, prop: String },
    CustomFree(String), SubscribeRedraw { prop: String }, SubscribeRefresh { prop: String },
    TagRegionRedraw, TagMapRefresh, Autokey { prop: String, index: i32, frame: f32 }, DeselectKeys }
#[derive(Clone, Debug, Default)]
pub struct GizmoTargetProps {
    pub defs: Vec<WmGizmoPropertyType>, pub props: Vec<WmGizmoProperty>,
    pub has_operator_data: bool, pub has_property_update: bool, pub actions: Vec<TargetPropAction>,
}
impl GizmoTargetProps {
    pub fn type_def(&mut self, idname: &str, data_type: i32, array_length: i32) {
        debug_assert!(self.type_find(idname).is_none());
        let idx = self.defs.len();
        self.defs.push(WmGizmoPropertyType { idname: idname.into(), data_type, array_length, index_in_type: idx });
        self.props.push(WmGizmoProperty { array_length, index: -1, ..Default::default() });
    }
    pub fn type_find(&self, idname: &str) -> Option<&WmGizmoPropertyType> { self.defs.iter().find(|d| d.idname == idname) }
    pub fn find(&mut self, idname: &str) -> Option<&mut WmGizmoProperty> {
        let i = self.defs.iter().position(|d| d.idname == idname)?; self.props.get_mut(i)
    }
    pub fn def_rna_ptr(&mut self, idname: &str, ptr: &str, prop: Option<&str>, index: i32, values: Vec<f32>) {
        debug_assert!(!self.has_operator_data);
        if let Some(p) = self.find(idname) {
            p.type_idname = Some(idname.into()); p.rna_ptr = Some(ptr.into());
            p.rna_prop = prop.map(|s| s.into()); p.index = index; p.rna_values = values;
        }
        if self.has_property_update { self.actions.push(TargetPropAction::PropertyUpdate(idname.into())); }
    }
    pub fn def_rna(&mut self, idname: &str, struct_id: &str, ptr: &str, propname: &str, found: bool, index: i32, values: Vec<f32>) {
        if !found { self.actions.push(TargetPropAction::RnaWarning { struct_id: struct_id.into(), prop: propname.into() }); }
        self.def_rna_ptr(idname, ptr, if found { Some(propname) } else { None }, index, values);
    }
    pub fn def_func(&mut self, idname: &str, func: CustomFunc) {
        debug_assert!(!self.has_operator_data);
        let mut freed = None;
        if let Some(p) = self.find(idname) { freed = p.custom.free.clone(); p.type_idname = Some(idname.into()); p.custom = func; }
        if let Some(f) = freed { self.actions.push(TargetPropAction::CustomFree(f)); }
        if self.has_property_update { self.actions.push(TargetPropAction::PropertyUpdate(idname.into())); }
    }
    pub fn clear_rna(&mut self, idname: &str) {
        let mut freed = None;
        if let Some(p) = self.find(idname) { freed = p.custom.free.clone(); let al = p.array_length; *p = WmGizmoProperty { array_length: al, index: -1, ..Default::default() }; }
        if let Some(f) = freed { self.actions.push(TargetPropAction::CustomFree(f)); }
    }
    pub fn is_valid_any(&self) -> bool { self.props.iter().any(|p| p.is_valid()) }
    pub fn subscribe_all(&mut self) {
        for p in &self.props { if p.is_valid() { if let Some(prop) = &p.rna_prop {
            self.actions.push(TargetPropAction::SubscribeRedraw { prop: prop.clone() });
            self.actions.push(TargetPropAction::SubscribeRefresh { prop: prop.clone() });
        } } }
    }
    pub fn do_msg_notify_tag_refresh(&mut self) {
        self.actions.push(TargetPropAction::TagRegionRedraw); self.actions.push(TargetPropAction::TagMapRefresh);
    }
    pub fn anim_autokey(&mut self, idname: &str, frame: f32, foreach: &[(String, i32)]) {
        let (prop, index, has_foreach) = match self.props.iter().find(|p| p.type_idname.as_deref() == Some(idname)) {
            Some(p) => (p.rna_prop.clone(), p.index, p.custom.foreach_rna.is_some()), None => return };
        if let Some(prop) = prop { self.actions.push(TargetPropAction::DeselectKeys);
            self.actions.push(TargetPropAction::Autokey { prop, index, frame }); }
        else if has_foreach { self.actions.push(TargetPropAction::DeselectKeys);
            for (prop, idx) in foreach { self.actions.push(TargetPropAction::Autokey { prop: prop.clone(), index: *idx, frame }); } }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rna_and_func() { let mut g = GizmoTargetProps { has_property_update: true, ..Default::default() };
        g.type_def("offset", 1, 1); g.type_def("axis", 1, 3);
        g.def_rna("offset", "Object", "ptr", "location", true, 2, vec![1.0, 2.0, 3.0]);
        assert_eq!(g.find("offset").unwrap().float_get(), 3.0);
        g.def_func("axis", CustomFunc { get: Some("g".into()), set: Some("s".into()), stored: vec![0.0, 0.0, 1.0], ..Default::default() });
        assert!(g.is_valid_any()); assert_eq!(g.find("axis").unwrap().array_length(), 3);
        g.subscribe_all(); assert_eq!(g.actions.iter().filter(|a| matches!(a, TargetPropAction::SubscribeRefresh { .. })).count(), 1);
        g.clear_rna("offset"); assert!(!g.props[0].is_valid()); }
    #[test] fn range_rules() { let mut p = WmGizmoProperty { rna_ui_range: [0.0, 10.0], ..Default::default() };
        assert_eq!(p.float_range_get(), Some([0.0, 10.0]));
        p.custom.get = Some("g".into()); assert_eq!(p.float_range_get(), None); }
}
