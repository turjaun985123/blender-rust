//! Shading operators: material slots, view layers, AOVs, lightgroups, render views, Freestyle lists, copy buffers.
//!
//! Original: `source/blender/editors/render/render_shading.cc` (3290 lines, upstream commit 7d892b4e).
//! Self-contained Rust re-implementation over stand-in types; no upstream
//! code copied. Host integration (DNA/RNA/window-manager/GPU) is modelled
//! by the plain data types below so the logic is testable in isolation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/render/render_shading.cc";
pub const ORIGINAL_LINES: u32 = 3290;
pub const STATUS: &str = "written-partial: DNA/RNA datablock mutation, depsgraph tagging, Freestyle data structures and lightprobe baking omitted; operator table plus slot/layer/list logic over stand-ins";

/// Static operator definition mirroring the upstream `wmOperatorType` setup:
/// identity, callbacks (by name, resolved by the host), flags and RNA props.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub exec: Option<&'static str>, pub poll: Option<&'static str>,
    pub invoke: Option<&'static str>, pub modal: Option<&'static str>,
    pub cancel: Option<&'static str>, pub ui: Option<&'static str>,
    pub flags: &'static [&'static str],
    pub properties: &'static [(&'static str, &'static str)],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "OBJECT_OT_material_slot_add", name: "Add Material Slot",
        description: "Add a new material slot", exec: Some("material_slot_add_exec"), poll: Some("object_materials_supported_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "OBJECT_OT_material_slot_remove", name: "Remove Material Slot",
        description: "Remove the selected material slot", exec: Some("material_slot_remove_exec"), poll: Some("material_slot_remove_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "OBJECT_OT_material_slot_assign", name: "Assign Material Slot",
        description: "Assign active material slot to selection", exec: Some("material_slot_assign_exec"), poll: Some("object_materials_supported_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "OBJECT_OT_material_slot_select", name: "Select Material Slot",
        description: "Select by active material slot", exec: Some("material_slot_select_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "OBJECT_OT_material_slot_deselect", name: "Deselect Material Slot",
        description: "Deselect by active material slot", exec: Some("material_slot_deselect_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "OBJECT_OT_material_slot_copy", name: "Copy Material to Selected",
        description: "Copy material to selected objects", exec: Some("material_slot_copy_exec"), poll: Some("material_slot_populated_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "OBJECT_OT_material_slot_move", name: "Move Material",
        description: "Move the active material up/down in the list", exec: Some("material_slot_move_exec"), poll: Some("object_materials_supported_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[("direction", "enum")] },
    OperatorDef { idname: "OBJECT_OT_material_slot_remove_unused", name: "Remove Unused Slots",
        description: "Remove unused material slots", exec: Some("material_slot_remove_unused_exec"), poll: Some("material_slot_remove_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[] },
    OperatorDef { idname: "OBJECT_OT_material_slot_remove_all", name: "Remove All Materials",
        description: "Remove all materials", exec: Some("material_slot_remove_all_exec"), poll: Some("material_slot_remove_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[] },
    OperatorDef { idname: "MATERIAL_OT_new", name: "New Material",
        description: "Add a new material", exec: Some("new_material_exec"), poll: Some("object_materials_supported_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "TEXTURE_OT_new", name: "New Texture",
        description: "Add a new texture", exec: Some("new_texture_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "WORLD_OT_new", name: "New World",
        description: "Create a new world Data-Block", exec: Some("new_world_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_view_layer_add", name: "Add View Layer",
        description: "Add a view layer", exec: Some("view_layer_add_exec"), poll: None,
        invoke: Some("WM_menu_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[("type", "enum")] },
    OperatorDef { idname: "SCENE_OT_view_layer_remove", name: "Remove View Layer",
        description: "Remove the selected view layer", exec: Some("view_layer_remove_exec"), poll: Some("view_layer_remove_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_view_layer_add_aov", name: "Add AOV",
        description: "Add a Shader AOV", exec: Some("view_layer_add_aov_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_view_layer_remove_aov", name: "Remove AOV",
        description: "Remove Active AOV", exec: Some("view_layer_remove_aov_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_view_layer_add_lightgroup", name: "Add Lightgroup",
        description: "Add a Light Group", exec: Some("view_layer_add_lightgroup_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[("name", "string")] },
    OperatorDef { idname: "SCENE_OT_view_layer_remove_lightgroup", name: "Remove Lightgroup",
        description: "Remove Active Lightgroup", exec: Some("view_layer_remove_lightgroup_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_view_layer_add_used_lightgroups", name: "Add Used Lightgroups",
        description: "Add all used Light Groups", exec: Some("view_layer_add_used_lightgroups_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_view_layer_remove_unused_lightgroups", name: "Remove Unused Lightgroups",
        description: "Remove all unused Light Groups", exec: Some("view_layer_remove_unused_lightgroups_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "OBJECT_OT_lightprobe_cache_bake", name: "Bake Light Cache",
        description: "Bake irradiance volume light cache", exec: Some("lightprobe_cache_bake_exec"), poll: None,
        invoke: Some("lightprobe_cache_bake_invoke"), modal: Some("lightprobe_cache_bake_modal"), cancel: Some("lightprobe_cache_bake_cancel"), ui: None,
        flags: &[], properties: &[("subset", "enum")] },
    OperatorDef { idname: "OBJECT_OT_lightprobe_cache_free", name: "Delete Light Cache",
        description: "Delete cached indirect lighting", exec: Some("lightprobe_cache_free_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[("subset", "enum")] },
    OperatorDef { idname: "SCENE_OT_render_view_add", name: "Add Render View",
        description: "Add a render view", exec: Some("render_view_add_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_render_view_remove", name: "Remove Render View",
        description: "Remove the selected render view", exec: Some("render_view_remove_exec"), poll: Some("render_view_remove_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_freestyle_module_add", name: "Add Freestyle Module",
        description: "Add a style module into the list of modules", exec: Some("freestyle_module_add_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_freestyle_module_remove", name: "Remove Freestyle Module",
        description: "Remove the style module from the stack", exec: Some("freestyle_module_remove_exec"), poll: Some("freestyle_active_module_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_freestyle_module_move", name: "Move Freestyle Module",
        description: "Change the position of the style module within in the list of style modules", exec: Some("freestyle_module_move_exec"), poll: Some("freestyle_active_module_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[("direction", "enum")] },
    OperatorDef { idname: "SCENE_OT_freestyle_lineset_add", name: "Add Line Set",
        description: "Add a line set into the list of line sets", exec: Some("freestyle_lineset_add_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_freestyle_lineset_copy", name: "Copy Line Set",
        description: "Copy the active line set to the internal clipboard", exec: Some("freestyle_lineset_copy_exec"), poll: Some("freestyle_active_lineset_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_freestyle_lineset_paste", name: "Paste Line Set",
        description: "Paste the internal clipboard content to the active line set", exec: Some("freestyle_lineset_paste_exec"), poll: Some("freestyle_active_lineset_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_freestyle_lineset_remove", name: "Remove Line Set",
        description: "Remove the active line set from the list of line sets", exec: Some("freestyle_lineset_remove_exec"), poll: Some("freestyle_active_lineset_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_freestyle_lineset_move", name: "Move Line Set",
        description: "Change the position of the active line set within the list of line sets", exec: Some("freestyle_lineset_move_exec"), poll: Some("freestyle_active_lineset_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[("direction", "enum")] },
    OperatorDef { idname: "SCENE_OT_freestyle_linestyle_new", name: "New Line Style",
        description: "Create a new line style, reusable by multiple line sets", exec: Some("freestyle_linestyle_new_exec"), poll: Some("freestyle_active_lineset_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_freestyle_color_modifier_add", name: "Add Line Color Modifier",
        description: "Add a line color modifier to the line style associated with the active lineset", exec: Some("freestyle_color_modifier_add_exec"), poll: Some("freestyle_active_lineset_poll"),
        invoke: Some("WM_menu_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[("type", "enum")] },
    OperatorDef { idname: "SCENE_OT_freestyle_alpha_modifier_add", name: "Add Alpha Transparency Modifier",
        description: "Add an alpha transparency modifier to the line style associated with the active lineset", exec: Some("freestyle_alpha_modifier_add_exec"), poll: Some("freestyle_active_lineset_poll"),
        invoke: Some("WM_menu_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[("type", "enum")] },
    OperatorDef { idname: "SCENE_OT_freestyle_thickness_modifier_add", name: "Add Line Thickness Modifier",
        description: "Add a line thickness modifier to the line style associated with the active lineset", exec: Some("freestyle_thickness_modifier_add_exec"), poll: Some("freestyle_active_lineset_poll"),
        invoke: Some("WM_menu_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[("type", "enum")] },
    OperatorDef { idname: "SCENE_OT_freestyle_geometry_modifier_add", name: "Add Stroke Geometry Modifier",
        description: "Add a stroke geometry modifier to the line style associated with the active lineset", exec: Some("freestyle_geometry_modifier_add_exec"), poll: Some("freestyle_active_lineset_poll"),
        invoke: Some("WM_menu_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[("type", "enum")] },
    OperatorDef { idname: "SCENE_OT_freestyle_modifier_remove", name: "Remove Modifier",
        description: "Remove the modifier from the list of modifiers", exec: Some("freestyle_modifier_remove_exec"), poll: Some("freestyle_active_lineset_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_freestyle_modifier_copy", name: "Copy Modifier",
        description: "Duplicate the modifier within the list of modifiers", exec: Some("freestyle_modifier_copy_exec"), poll: Some("freestyle_active_lineset_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_freestyle_modifier_move", name: "Move Modifier",
        description: "Move the modifier within the list of modifiers", exec: Some("freestyle_modifier_move_exec"), poll: Some("freestyle_active_lineset_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[("direction", "enum")] },
    OperatorDef { idname: "SCENE_OT_freestyle_stroke_material_create", name: "Create Freestyle Stroke Material",
        description: "Create Freestyle stroke material for testing", exec: Some("freestyle_stroke_material_create_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[] },
    OperatorDef { idname: "TEXTURE_OT_slot_move", name: "Move Texture Slot",
        description: "Move texture slots up and down", exec: Some("texture_slot_move_exec"), poll: Some("texture_slot_editable_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[("type", "enum")] },
    OperatorDef { idname: "MATERIAL_OT_copy", name: "Copy Material",
        description: "Copy the material settings and nodes", exec: Some("copy_material_exec"), poll: Some("material_slot_populated_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "MATERIAL_OT_paste", name: "Paste Material",
        description: "Paste the material settings and nodes", exec: Some("paste_material_exec"), poll: Some("paste_material_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "TEXTURE_OT_slot_copy", name: "Copy Texture Slot Settings",
        description: "Copy the material texture settings and nodes", exec: Some("copy_mtex_exec"), poll: Some("copy_mtex_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "TEXTURE_OT_slot_paste", name: "Paste Texture Slot Settings",
        description: "Paste the texture settings and nodes", exec: Some("paste_mtex_exec"), poll: Some("paste_mtex_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}
pub fn operator_ids() -> Vec<&'static str> { OPERATORS.iter().map(|op| op.idname).collect() }

pub fn materials_supported(object_type: &str) -> bool {
    matches!(object_type,"MESH"|"CURVE"|"SURFACE"|"META"|"FONT"|"VOLUME"|"GREASE_PENCIL"|"CURVES"|"POINTCLOUD")
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotLink { Data, Object }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterialSlot { pub material: Option<String>, pub link: SlotLink }
/// Slot list + active index; invariant `active < slots.len()` when non-empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaterialSlots { pub slots: Vec<MaterialSlot>, pub active: usize }
impl MaterialSlots {
    pub fn poll_remove(&self) -> bool { !self.slots.is_empty() }
    pub fn poll_populated(&self) -> bool {
        self.slots.get(self.active).map(|s| s.material.is_some()).unwrap_or(false)
    }
    pub fn add(&mut self, material: Option<String>) {
        self.slots.push(MaterialSlot{material,link:SlotLink::Data});
        self.active = self.slots.len() - 1;
    }
    pub fn remove(&mut self) -> bool {
        if self.slots.is_empty() { return false; }
        self.slots.remove(self.active);
        if self.active >= self.slots.len() && self.active > 0 { self.active -= 1; }
        true
    }
    pub fn assign(&self, face_slots: &mut [usize], selected: &[bool]) -> usize {
        let mut changed = 0;
        for (i, sel) in selected.iter().enumerate() {
            if *sel && i < face_slots.len() && face_slots[i] != self.active {
                face_slots[i] = self.active; changed += 1;
            }
        }
        changed
    }
    pub fn select_by_active(&self, face_slots: &[usize], selected: &mut [bool], select: bool) -> usize {
        let mut changed = 0;
        for (i, slot) in face_slots.iter().enumerate() {
            if *slot == self.active && i < selected.len() && selected[i] != select {
                selected[i] = select; changed += 1;
            }
        }
        changed
    }
    /// Move active slot; returns old->new permutation for face indices.
    pub fn move_active(&mut self, direction: i32) -> Option<Vec<usize>> {
        let target = self.active as i32 + direction.signum();
        if direction == 0 || target < 0 || target as usize >= self.slots.len() { return None; }
        let target = target as usize;
        self.slots.swap(self.active, target);
        let mut perm: Vec<usize> = (0..self.slots.len()).collect();
        perm.swap(self.active, target); self.active = target; Some(perm)
    }
    /// Remove unused/empty slots; returns old->new map (`None` = removed).
    pub fn remove_unused(&mut self, used: &[bool]) -> Vec<Option<usize>> {
        let mut map = Vec::new(); let mut kept = Vec::new();
        for (i, slot) in self.slots.iter().enumerate() {
            if used.get(i).copied().unwrap_or(false) && slot.material.is_some() {
                map.push(Some(kept.len())); kept.push(slot.clone());
            } else { map.push(None); }
        }
        self.slots = kept;
        if self.active >= self.slots.len() { self.active = self.slots.len().saturating_sub(1); }
        map
    }
    pub fn remove_all(&mut self) { self.slots.clear(); self.active = 0; }
    pub fn copy_active_to(&self, other: &mut MaterialSlots) -> bool {
        let Some(slot) = self.slots.get(self.active) else { return false; };
        if self.active < other.slots.len() { other.slots[self.active] = slot.clone(); }
        else { other.slots.push(slot.clone()); }
        true
    }
}
pub fn objects_for_shading<'a>(objects: &'a [(&'a str, bool)], edit_enabled: bool) -> Vec<&'a str> {
    objects.iter().filter(|(_, e)| *e == edit_enabled).map(|(n, _)| *n).collect()
}
pub fn unique_name(base: &str, existing: &[String]) -> String {
    if !existing.iter().any(|e| e == base) { return base.to_string(); }
    for i in 1..1000 { let c = format!("{base}.{i:03}");
        if !existing.iter().any(|e| e == &c) { return c; } }
    format!("{base}.999")
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewLayer { pub name: String, pub aovs: Vec<String>, pub lightgroups: Vec<String> }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SceneLayers { pub layers: Vec<ViewLayer>, pub active: usize }
impl SceneLayers {
    pub fn add_layer(&mut self, subset: &str) -> String {
        let names: Vec<String> = self.layers.iter().map(|l| l.name.clone()).collect();
        let base = if subset == "COPY" {
            self.layers.get(self.active).map(|l| l.name.clone()).unwrap_or_else(|| "ViewLayer".into())
        } else { "ViewLayer".into() };
        let name = unique_name(&base, &names);
        let mut layer = ViewLayer{name:name.clone(),..Default::default()};
        if subset == "COPY" { if let Some(src) = self.layers.get(self.active) {
            layer.aovs = src.aovs.clone(); layer.lightgroups = src.lightgroups.clone(); } }
        self.layers.push(layer); self.active = self.layers.len() - 1; name
    }
    pub fn poll_remove_layer(&self) -> bool { self.layers.len() > 1 }
    pub fn remove_layer(&mut self) -> bool {
        if !self.poll_remove_layer() { return false; }
        self.layers.remove(self.active);
        if self.active >= self.layers.len() { self.active -= 1; }
        true
    }
    fn active_layer(&mut self) -> Option<&mut ViewLayer> { self.layers.get_mut(self.active) }
    pub fn add_aov(&mut self) -> Option<String> {
        let layer = self.active_layer()?;
        let name = unique_name("AOV", &layer.aovs.clone());
        layer.aovs.push(name.clone()); Some(name)
    }
    pub fn remove_aov(&mut self, index: usize) -> bool {
        match self.active_layer() { Some(l) if index < l.aovs.len() => { l.aovs.remove(index); true } _ => false }
    }
    pub fn add_lightgroup(&mut self, name: Option<&str>) -> Option<String> {
        let layer = self.active_layer()?;
        let name = unique_name(name.unwrap_or("LightGroup"), &layer.lightgroups.clone());
        layer.lightgroups.push(name.clone()); Some(name)
    }
    pub fn remove_lightgroup(&mut self, index: usize) -> bool {
        match self.active_layer() {
            Some(l) if index < l.lightgroups.len() => { l.lightgroups.remove(index); true } _ => false }
    }
    pub fn add_used_lightgroups(&mut self, used: &[String]) -> usize {
        let Some(layer) = self.active_layer() else { return 0; };
        let mut added = 0;
        for name in used { if !layer.lightgroups.contains(name) {
            layer.lightgroups.push(name.clone()); added += 1; } }
        added
    }
    pub fn remove_unused_lightgroups(&mut self, used: &[String]) -> usize {
        let Some(layer) = self.active_layer() else { return 0; };
        let before = layer.lightgroups.len();
        layer.lightgroups.retain(|n| used.contains(n));
        before - layer.lightgroups.len()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderViews { pub views: Vec<String>, pub active: usize }
impl Default for RenderViews {
    fn default() -> Self { Self{views:vec!["left".into(),"right".into()],active:0} }
}
impl RenderViews {
    pub fn add(&mut self) -> String {
        let name = unique_name("RenderView", &self.views.clone());
        self.views.push(name.clone()); self.active = self.views.len() - 1; name
    }
    pub fn poll_remove(&self) -> bool { self.views.len() > 1 }
    pub fn remove(&mut self) -> bool {
        if !self.poll_remove() { return false; }
        self.views.remove(self.active);
        if self.active >= self.views.len() { self.active -= 1; }
        true
    }
}
/// Freestyle module/lineset/modifier list editing (shared logic).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedList { pub items: Vec<String>, pub active: usize }
impl NamedList {
    pub fn add(&mut self, base: &str) -> String {
        let name = unique_name(base, &self.items.clone());
        self.items.push(name.clone()); self.active = self.items.len() - 1; name
    }
    pub fn remove(&mut self) -> bool {
        if self.items.is_empty() { return false; }
        self.items.remove(self.active);
        if self.active >= self.items.len() && self.active > 0 { self.active -= 1; }
        true
    }
    pub fn move_active(&mut self, direction: i32) -> bool {
        let target = self.active as i32 + direction.signum();
        if direction == 0 || target < 0 || target as usize >= self.items.len() { return false; }
        self.items.swap(self.active, target as usize); self.active = target as usize; true
    }
    pub fn duplicate_active(&mut self) -> Option<String> {
        let src = self.items.get(self.active)?.clone();
        let name = unique_name(&src, &self.items.clone());
        self.items.insert(self.active + 1, name.clone()); self.active += 1; Some(name)
    }
}
pub const FREESTYLE_MODIFIER_KINDS: &[&str] = &["COLOR", "ALPHA", "THICKNESS", "GEOMETRY"];
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CopyBuffer { pub material: Option<String>, pub texture_slot: Option<String> }
impl CopyBuffer {
    pub fn copy_material(&mut self, name: &str) { self.material = Some(name.into()); }
    pub fn paste_material(&self) -> Option<&str> { self.material.as_deref() }
    pub fn copy_texture_slot(&mut self, name: &str) { self.texture_slot = Some(name.into()); }
    pub fn paste_texture_slot(&self) -> Option<&str> { self.texture_slot.as_deref() }
}
pub fn material_copybuffer_filepath(temp_dir: &str) -> String {
    format!("{}/copybuffer_material.blend", temp_dir.trim_end_matches('/'))
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LightprobeCache { pub baked: bool, pub baking: bool }
impl LightprobeCache {
    pub fn bake(&mut self) { self.baking = true; }
    pub fn bake_finish(&mut self) { self.baking = false; self.baked = true; }
    pub fn bake_cancel(&mut self) { self.baking = false; }
    pub fn free(&mut self) -> bool { let had = self.baked; self.baked = false; had }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn slots() {
        let mut s = MaterialSlots::default();
        s.add(Some("Red".into())); s.add(Some("Blue".into())); s.add(None);
        s.active = 1;
        let mut faces = vec![0usize, 1, 1, 0]; let mut sel = vec![false; 4];
        assert_eq!(s.select_by_active(&faces, &mut sel, true), 2);
        assert_eq!(s.assign(&mut faces, &[true, false, false, false]), 1);
        assert_eq!(s.move_active(-1).unwrap(), vec![1, 0, 2]);
        assert_eq!(s.remove_unused(&[true, false, false]), vec![Some(0), None, None]);
        s.remove_all(); assert!(!s.remove());
    }
    #[test] fn layers_and_table() {
        let mut scene = SceneLayers::default();
        scene.add_layer("NEW"); assert!(!scene.poll_remove_layer());
        scene.add_layer("COPY");
        assert_eq!(scene.add_aov().as_deref(), Some("AOV"));
        assert_eq!(scene.add_used_lightgroups(&["Key".into(), "Fill".into()]), 2);
        assert_eq!(scene.remove_unused_lightgroups(&["Key".into()]), 1);
        assert!(OPERATORS.len() >= 40);
        let mut ids = operator_ids(); ids.sort_unstable(); ids.dedup();
        assert_eq!(ids.len(), OPERATORS.len());
    }
}
