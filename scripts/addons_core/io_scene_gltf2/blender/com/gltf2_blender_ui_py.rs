//! Rust port of `blender/com/gltf2_blender_ui.py`: glTF material-variant
//! and animation UI — class/property/registration tables extracted
//! fully, plus the variant bookkeeping logic of the operators modelled
//! on plain data (materials and meshes by name).

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/com/gltf2_blender_ui.py";
pub const ORIGINAL_LINES: u32 = 861;
pub const STATUS: &str = "written-partial: bpy panel/operator UI execution (tables extracted fully; variant/animation state logic implemented)";

use std::collections::HashSet;

#[derive(Clone, Copy, Debug)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_description: &'static str,
    pub bl_space_type: &'static str,
    pub bl_region_type: &'static str,
    pub bl_category: &'static str,
    pub bl_context: &'static str,
    pub bl_options: &'static str,
}

pub const CLASSES: &[ClassDef] = &[
    ClassDef { name: "NODE_OT_GLTF_SETTINGS", bases: &["bpy.types.Operator"], bl_idname: "node.gltf_settings_node_operator", bl_label: "glTF Material Output", bl_description: "Add a node to the active tree for glTF export", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "" },
    ClassDef { name: "gltf2_KHR_materials_variants_variant", bases: &["bpy.types.PropertyGroup"], bl_idname: "", bl_label: "", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "" },
    ClassDef { name: "SCENE_UL_gltf2_variants", bases: &["bpy.types.UIList"], bl_idname: "", bl_label: "", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "" },
    ClassDef { name: "SCENE_PT_gltf2_variants", bases: &["bpy.types.Panel"], bl_idname: "", bl_label: "glTF Material Variants", bl_description: "", bl_space_type: "VIEW_3D", bl_region_type: "UI", bl_category: "glTF Variants", bl_context: "", bl_options: "" },
    ClassDef { name: "SCENE_OT_gltf2_variant_add", bases: &["bpy.types.Operator"], bl_idname: "scene.gltf2_variant_add", bl_label: "Add Material Variant", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "{'REGISTER'}" },
    ClassDef { name: "SCENE_OT_gltf2_variant_remove", bases: &["bpy.types.Operator"], bl_idname: "scene.gltf2_variant_remove", bl_label: "Remove Variant", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "{'REGISTER'}" },
    ClassDef { name: "SCENE_OT_gltf2_display_variant", bases: &["bpy.types.Operator"], bl_idname: "scene.gltf2_display_variant", bl_label: "Display Variant", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "{'REGISTER'}" },
    ClassDef { name: "SCENE_OT_gltf2_assign_to_variant", bases: &["bpy.types.Operator"], bl_idname: "scene.gltf2_assign_to_variant", bl_label: "Assign To Variant", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "{'REGISTER'}" },
    ClassDef { name: "SCENE_OT_gltf2_reset_to_original", bases: &["bpy.types.Operator"], bl_idname: "scene.gltf2_reset_to_original", bl_label: "Reset to Original", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "{'REGISTER'}" },
    ClassDef { name: "SCENE_OT_gltf2_assign_as_original", bases: &["bpy.types.Operator"], bl_idname: "scene.gltf2_assign_as_original", bl_label: "Assign as Original", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "{'REGISTER'}" },
    ClassDef { name: "gltf2_KHR_materials_variant_pointer", bases: &["bpy.types.PropertyGroup"], bl_idname: "", bl_label: "", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "" },
    ClassDef { name: "gltf2_KHR_materials_variants_default_material", bases: &["bpy.types.PropertyGroup"], bl_idname: "", bl_label: "", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "" },
    ClassDef { name: "gltf2_KHR_materials_variants_primitive", bases: &["bpy.types.PropertyGroup"], bl_idname: "", bl_label: "", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "" },
    ClassDef { name: "MESH_UL_gltf2_mesh_variants", bases: &["bpy.types.UIList"], bl_idname: "", bl_label: "", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "" },
    ClassDef { name: "MESH_PT_gltf2_mesh_variants", bases: &["bpy.types.Panel"], bl_idname: "", bl_label: "glTF Material Variants", bl_description: "", bl_space_type: "PROPERTIES", bl_region_type: "WINDOW", bl_category: "", bl_context: "material", bl_options: "" },
    ClassDef { name: "SCENE_OT_gltf2_variant_slot_add", bases: &["bpy.types.Operator"], bl_idname: "scene.gltf2_variants_slot_add", bl_label: "Add new Slot", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "{'REGISTER'}" },
    ClassDef { name: "SCENE_OT_gltf2_material_to_variant", bases: &["bpy.types.Operator"], bl_idname: "scene.gltf2_material_to_variant", bl_label: "Assign Material To Variant", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "{'REGISTER'}" },
    ClassDef { name: "SCENE_OT_gltf2_remove_material_variant", bases: &["bpy.types.Operator"], bl_idname: "scene.gltf2_remove_material_variant", bl_label: "Remove a variant Slot", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "{'REGISTER'}" },
    ClassDef { name: "gltf2_animation_NLATrackNames", bases: &["bpy.types.PropertyGroup"], bl_idname: "", bl_label: "", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "" },
    ClassDef { name: "SCENE_UL_gltf2_animation_track", bases: &["bpy.types.UIList"], bl_idname: "", bl_label: "", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "" },
    ClassDef { name: "SCENE_OT_gltf2_animation_apply", bases: &["bpy.types.Operator"], bl_idname: "scene.gltf2_animation_apply", bl_label: "Apply glTF animation", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "{'REGISTER'}" },
    ClassDef { name: "SCENE_PT_gltf2_animation", bases: &["bpy.types.Panel"], bl_idname: "", bl_label: "glTF Animations", bl_description: "", bl_space_type: "DOPESHEET_EDITOR", bl_region_type: "UI", bl_category: "glTF", bl_context: "", bl_options: "" },
    ClassDef { name: "GLTF2_weight", bases: &["bpy.types.PropertyGroup"], bl_idname: "", bl_label: "", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "" },
    ClassDef { name: "SCENE_OT_gltf2_action_filter_refresh", bases: &["bpy.types.Operator"], bl_idname: "scene.gltf2_action_filter_refresh", bl_label: "Refresh action list", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "{'REGISTER'}" },
    ClassDef { name: "SCENE_UL_gltf2_filter_action", bases: &["bpy.types.UIList"], bl_idname: "", bl_label: "", bl_description: "", bl_space_type: "", bl_region_type: "", bl_category: "", bl_context: "", bl_options: "" },
];

#[derive(Clone, Copy, Debug)]
pub struct PropDef {
    pub owner: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub label: &'static str,
    pub pointer_type: &'static str,
    pub update: &'static str,
}

pub const PROPERTIES: &[PropDef] = &[
    PropDef { owner: "gltf2_KHR_materials_variants_variant", name: "variant_idx", kind: "IntProperty", label: "", pointer_type: "", update: "" },
    PropDef { owner: "gltf2_KHR_materials_variants_variant", name: "name", kind: "StringProperty", label: "Variant Name", pointer_type: "", update: "on_variant_name_update" },
    PropDef { owner: "gltf2_KHR_materials_variant_pointer", name: "variant", kind: "PointerProperty", label: "", pointer_type: "gltf2_KHR_materials_variants_variant", update: "" },
    PropDef { owner: "gltf2_KHR_materials_variants_default_material", name: "material_slot_index", kind: "IntProperty", label: "Material Slot Index", pointer_type: "", update: "" },
    PropDef { owner: "gltf2_KHR_materials_variants_default_material", name: "default_material", kind: "PointerProperty", label: "", pointer_type: "bpy.types.Material", update: "" },
    PropDef { owner: "gltf2_KHR_materials_variants_primitive", name: "material_slot_index", kind: "IntProperty", label: "Material Slot Index", pointer_type: "", update: "" },
    PropDef { owner: "gltf2_KHR_materials_variants_primitive", name: "material", kind: "PointerProperty", label: "", pointer_type: "bpy.types.Material", update: "" },
    PropDef { owner: "gltf2_KHR_materials_variants_primitive", name: "variants", kind: "CollectionProperty", label: "", pointer_type: "gltf2_KHR_materials_variant_pointer", update: "" },
    PropDef { owner: "gltf2_KHR_materials_variants_primitive", name: "active_variant_idx", kind: "IntProperty", label: "", pointer_type: "", update: "" },
    PropDef { owner: "gltf2_animation_NLATrackNames", name: "name", kind: "StringProperty", label: "NLA Track Name", pointer_type: "", update: "" },
    PropDef { owner: "SCENE_OT_gltf2_animation_apply", name: "index", kind: "IntProperty", label: "", pointer_type: "", update: "" },
    PropDef { owner: "GLTF2_weight", name: "val", kind: "FloatProperty", label: "weight", pointer_type: "", update: "" },
];

/// Registration sequences in source order: `register:<class>`,
/// `unregister:<class>`, `set:<bpy.types path>=<property>`, `del:<path>`.
pub const REGISTRATION_SEQUENCES: &[(&str, &[&str])] = &[
    ("register", &["register:NODE_OT_GLTF_SETTINGS"]),
    ("variant_register", &["set:bpy.types.Mesh.gltf2_variant_mesh_data=bpy.props.CollectionProperty(type=gltf2_KHR_materials_variants_primitive)", "set:bpy.types.Mesh.gltf2_variant_default_materials=bpy.props.CollectionProperty(type=gltf2_KHR_materials_variants_default_material)", "set:bpy.types.Mesh.gltf2_variant_pointer=bpy.props.StringProperty()", "set:bpy.types.Scene.gltf2_KHR_materials_variants_variants=bpy.props.CollectionProperty(type=gltf2_KHR_materials_variants_variant)", "set:bpy.types.Scene.gltf2_active_variant=bpy.props.IntProperty()", "register:SCENE_OT_gltf2_display_variant", "register:SCENE_OT_gltf2_assign_to_variant", "register:SCENE_OT_gltf2_reset_to_original", "register:SCENE_OT_gltf2_assign_as_original", "register:SCENE_OT_gltf2_remove_material_variant", "register:gltf2_KHR_materials_variants_variant", "register:gltf2_KHR_materials_variant_pointer", "register:gltf2_KHR_materials_variants_primitive", "register:gltf2_KHR_materials_variants_default_material", "register:SCENE_UL_gltf2_variants", "register:SCENE_PT_gltf2_variants", "register:MESH_UL_gltf2_mesh_variants", "register:MESH_PT_gltf2_mesh_variants", "register:SCENE_OT_gltf2_variant_add", "register:SCENE_OT_gltf2_variant_remove", "register:SCENE_OT_gltf2_material_to_variant", "register:SCENE_OT_gltf2_variant_slot_add"]),
    ("unregister", &["unregister:NODE_OT_GLTF_SETTINGS"]),
    ("action_filter_register", &["register:SCENE_OT_gltf2_action_filter_refresh", "register:SCENE_UL_gltf2_filter_action"]),
    ("action_filter_unregister", &["del:bpy.types.Scene.gltf_action_filter", "del:bpy.types.Scene.gltf_action_filter_active", "unregister:SCENE_UL_gltf2_filter_action", "unregister:SCENE_OT_gltf2_action_filter_refresh"]),
    ("variant_unregister", &["unregister:SCENE_OT_gltf2_variant_add", "unregister:SCENE_OT_gltf2_variant_remove", "unregister:SCENE_OT_gltf2_material_to_variant", "unregister:SCENE_OT_gltf2_variant_slot_add", "unregister:SCENE_OT_gltf2_display_variant", "unregister:SCENE_OT_gltf2_assign_to_variant", "unregister:SCENE_OT_gltf2_reset_to_original", "unregister:SCENE_OT_gltf2_assign_as_original", "unregister:SCENE_OT_gltf2_remove_material_variant", "unregister:SCENE_PT_gltf2_variants", "unregister:SCENE_UL_gltf2_variants", "unregister:MESH_PT_gltf2_mesh_variants", "unregister:MESH_UL_gltf2_mesh_variants", "unregister:gltf2_KHR_materials_variants_default_material", "unregister:gltf2_KHR_materials_variants_primitive", "unregister:gltf2_KHR_materials_variants_variant", "unregister:gltf2_KHR_materials_variant_pointer"]),
    ("anim_ui_register", &["set:bpy.types.Scene.gltf2_animation_tracks=bpy.props.CollectionProperty(type=gltf2_animation_NLATrackNames)", "set:bpy.types.Scene.gltf2_animation_active=bpy.props.IntProperty()", "set:bpy.types.Scene.gltf2_animation_applied=bpy.props.IntProperty()", "set:bpy.types.Object.gltf2_animation_rest=bpy.props.FloatVectorProperty(name='Rest', size=[4, 4], subtype='MATRIX')", "set:bpy.types.Object.gltf2_animation_weight_rest=bpy.props.CollectionProperty(type=GLTF2_weight)", "register:GLTF2_weight", "register:SCENE_OT_gltf2_animation_apply", "register:gltf2_animation_NLATrackNames", "register:SCENE_UL_gltf2_animation_track", "register:SCENE_PT_gltf2_animation"]),
    ("anim_ui_unregister", &["del:bpy.types.Scene.gltf2_animation_active", "del:bpy.types.Scene.gltf2_animation_tracks", "del:bpy.types.Scene.gltf2_animation_applied", "del:bpy.types.Object.gltf2_animation_rest", "del:bpy.types.Object.gltf2_animation_weight_rest", "unregister:SCENE_PT_gltf2_animation", "unregister:SCENE_UL_gltf2_animation_track", "unregister:gltf2_animation_NLATrackNames", "unregister:SCENE_OT_gltf2_animation_apply", "unregister:GLTF2_weight"]),
];

pub fn registration_sequence(name: &str) -> Option<&'static [&'static str]> {
    REGISTRATION_SEQUENCES.iter().find(|(n, _)| *n == name).map(|(_, s)| *s)
}

/// `create_gltf_ao_group` / settings-node operator poll conditions.
pub fn settings_node_poll(
    space_type: Option<&str>,
    has_active_material: bool,
    settings_node_ui: bool,
) -> bool {
    space_type == Some("NODE_EDITOR") && has_active_material && settings_node_ui
}

fn find_unused_name(taken: &HashSet<String>, desired: &str) -> String {
    let mut stem: String = desired.chars().take(63).collect();
    let mut suffix = String::new();
    let mut counter = 1u32;
    loop {
        let name = format!("{stem}{suffix}");
        if name.len() > 63 {
            stem.pop();
            continue;
        }
        if !taken.contains(&name) {
            return name;
        }
        suffix = format!(".{counter:03}");
        counter += 1;
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    pub variant_idx: usize,
    pub name: String,
}

/// One mesh primitive's variant assignment: material slot, the material
/// shown for the listed variants.
#[derive(Clone, Debug, PartialEq)]
pub struct VariantPrimitive {
    pub material_slot_index: usize,
    pub material: Option<String>,
    pub variant_indices: Vec<usize>,
    pub active_variant_idx: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshVariantData {
    pub primitives: Vec<VariantPrimitive>,
    /// (slot index, default material) pairs.
    pub default_materials: Vec<(usize, Option<String>)>,
    pub variant_pointer: String,
}

#[derive(Clone, Debug, Default)]
pub struct VariantScene {
    pub variants: Vec<Variant>,
    pub active_variant: usize,
    /// mesh name -> variant data
    pub meshes: Vec<(String, MeshVariantData)>,
}

impl VariantScene {
    /// `on_variant_name_update`: rename to an unused name on collision.
    pub fn on_variant_name_update(&mut self, variant_idx: usize) {
        let taken: HashSet<String> = self
            .variants
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != variant_idx)
            .map(|(_, v)| v.name.clone())
            .collect();
        let proposed = find_unused_name(&taken, &self.variants[variant_idx].name.clone());
        self.variants[variant_idx].name = proposed;
    }

    /// `scene.gltf2_variant_add`.
    pub fn variant_add(&mut self) {
        let idx = self.variants.len();
        self.variants.push(Variant { variant_idx: idx, name: "Variant Name".into() });
        self.active_variant = idx;
        self.on_variant_name_update(idx);
    }

    /// `scene.gltf2_variant_remove`: remove the active variant, drop its
    /// assignments from every mesh, and renumber higher variant indices.
    pub fn variant_remove(&mut self) {
        if self.variants.is_empty() {
            return;
        }
        let removed = self.active_variant;
        self.variants.remove(removed);
        for (_, mesh) in self.meshes.iter_mut() {
            mesh.primitives.retain_mut(|prim| {
                prim.variant_indices.retain(|idx| *idx != removed);
                for idx in prim.variant_indices.iter_mut() {
                    if *idx > removed {
                        *idx -= 1;
                    }
                }
                !prim.variant_indices.is_empty()
            });
        }
        for (i, variant) in self.variants.iter_mut().enumerate() {
            variant.variant_idx = i;
        }
        if self.active_variant >= self.variants.len() && !self.variants.is_empty() {
            self.active_variant = self.variants.len() - 1;
        }
    }

    /// `scene.gltf2_display_variant`: (mesh, slot, material) assignments
    /// to apply for the active variant.
    pub fn display_variant(&self, material_slot_counts: &dyn Fn(&str) -> usize) -> Vec<(String, usize, Option<String>)> {
        let mut out = Vec::new();
        for (mesh_name, mesh) in &self.meshes {
            for prim in &mesh.primitives {
                if prim.variant_indices.contains(&self.active_variant)
                    && prim.material_slot_index < material_slot_counts(mesh_name)
                {
                    out.push((mesh_name.clone(), prim.material_slot_index, prim.material.clone()));
                }
            }
        }
        out
    }

    /// `scene.gltf2_assign_to_variant`: record the object's current slot
    /// materials as the active variant's materials.
    pub fn assign_to_variant(&mut self, mesh_name: &str, slot_materials: &[Option<String>]) {
        let active = self.active_variant;
        let mesh = match self.meshes.iter_mut().find(|(n, _)| n == mesh_name) {
            Some((_, mesh)) => mesh,
            None => {
                self.meshes.push((mesh_name.to_string(), MeshVariantData::default()));
                &mut self.meshes.last_mut().unwrap().1
            }
        };
        for (slot_idx, material) in slot_materials.iter().enumerate() {
            let mut found: Option<usize> = None;
            let mut variant_found = false;
            for (i, prim) in mesh.primitives.iter_mut().enumerate() {
                if prim.material_slot_index == slot_idx && &prim.material == material {
                    found = Some(i);
                } else if prim.material_slot_index == slot_idx
                    && prim.variant_indices.contains(&active)
                {
                    found = Some(i);
                    variant_found = true;
                    prim.material = material.clone();
                }
            }
            let prim_idx = match found {
                Some(i) => i,
                None => {
                    mesh.primitives.push(VariantPrimitive {
                        material_slot_index: slot_idx,
                        material: material.clone(),
                        variant_indices: Vec::new(),
                        active_variant_idx: 0,
                    });
                    mesh.primitives.len() - 1
                }
            };
            if !variant_found {
                mesh.primitives[prim_idx].variant_indices.push(active);
            }
        }
    }

    /// `scene.gltf2_assign_as_original` / `scene.gltf2_reset_to_original`.
    pub fn assign_as_original(&mut self, mesh_name: &str, slot_materials: &[Option<String>]) {
        if let Some((_, mesh)) = self.meshes.iter_mut().find(|(n, _)| n == mesh_name) {
            for (slot_idx, material) in slot_materials.iter().enumerate() {
                match mesh.default_materials.iter_mut().find(|(s, _)| *s == slot_idx) {
                    Some(entry) => entry.1 = material.clone(),
                    None => mesh.default_materials.push((slot_idx, material.clone())),
                }
            }
        }
    }

    pub fn reset_to_original(&self, mesh_name: &str, slot_count: usize) -> Vec<Option<String>> {
        let mut out = vec![None; slot_count];
        if let Some((_, mesh)) = self.meshes.iter().find(|(n, _)| n == mesh_name) {
            for (slot, material) in &mesh.default_materials {
                if *slot < slot_count {
                    out[*slot] = material.clone();
                }
            }
        }
        out
    }

    /// `scene.gltf2_variants_slot_add`: add the active variant to the
    /// primitive matching the active slot/material (creating it).
    pub fn variant_slot_add(&mut self, mesh_name: &str, slot: usize, material: Option<String>) {
        let active = self.active_variant;
        if let Some((_, mesh)) = self.meshes.iter_mut().find(|(n, _)| n == mesh_name) {
            let prim_idx = match mesh
                .primitives
                .iter()
                .position(|p| p.material_slot_index == slot && p.material == material)
            {
                Some(i) => i,
                None => {
                    mesh.primitives.push(VariantPrimitive {
                        material_slot_index: slot,
                        material,
                        variant_indices: Vec::new(),
                        active_variant_idx: 0,
                    });
                    mesh.primitives.len() - 1
                }
            };
            mesh.primitives[prim_idx].variant_indices.push(active);
        }
    }

    /// `scene.gltf2_material_to_variant`: point the primitive's active
    /// variant entry at the variant named by the mesh's pointer string.
    /// Returns false when cancelled (no primitive / unknown variant).
    pub fn material_to_variant(&mut self, mesh_name: &str, slot: usize, material: &Option<String>) -> bool {
        let pointer = match self.meshes.iter().find(|(n, _)| n == mesh_name) {
            Some((_, mesh)) => {
                if !mesh.primitives.iter().any(|p| p.material_slot_index == slot && &p.material == material) {
                    return false;
                }
                mesh.variant_pointer.clone()
            }
            None => return false,
        };
        let Some(variant_idx) = self.variants.iter().find(|v| v.name == pointer).map(|v| v.variant_idx) else {
            return false;
        };
        let Some((_, mesh)) = self.meshes.iter_mut().find(|(n, _)| n == mesh_name) else {
            return false;
        };
        let Some(prim) = mesh
            .primitives
            .iter_mut()
            .find(|p| p.material_slot_index == slot && &p.material == material)
        else {
            return false;
        };
        if let Some(entry) = prim.variant_indices.get_mut(prim.active_variant_idx) {
            *entry = variant_idx;
            true
        } else {
            false
        }
    }

    /// `scene.gltf2_remove_material_variant`.
    pub fn remove_material_variant(&mut self, mesh_name: &str, slot: usize, material: &Option<String>) -> bool {
        let Some((_, mesh)) = self.meshes.iter_mut().find(|(n, _)| n == mesh_name) else {
            return false;
        };
        let Some(prim_idx) = mesh
            .primitives
            .iter()
            .position(|p| p.material_slot_index == slot && &p.material == material)
        else {
            return false;
        };
        let active = mesh.primitives[prim_idx].active_variant_idx;
        if active < mesh.primitives[prim_idx].variant_indices.len() {
            mesh.primitives[prim_idx].variant_indices.remove(active);
        }
        if mesh.primitives[prim_idx].variant_indices.is_empty() {
            mesh.primitives.remove(prim_idx);
        }
        true
    }
}

/// UIList filtering shared by the variant/animation lists: name filter
/// flags plus optional alphabetical ordering. Returns (flags, indices);
/// flag 1 = shown (the bitflag_filter_item role).
pub fn filter_items_by_name(
    names: &[String],
    filter_name: &str,
    use_filter_invert: bool,
    use_filter_sort_alpha: bool,
) -> (Vec<i64>, Vec<usize>) {
    let mut flags: Vec<i64> = Vec::new();
    if !filter_name.is_empty() {
        let needle = filter_name.to_ascii_lowercase();
        for name in names {
            let matches = name.to_ascii_lowercase().contains(&needle);
            flags.push(if matches != use_filter_invert { 1 } else { 0 });
        }
    }
    if flags.is_empty() {
        flags = vec![1; names.len()];
    }
    let mut indices: Vec<usize> = (0..names.len()).collect();
    if use_filter_sort_alpha {
        indices.sort_by(|a, b| names[*a].cmp(&names[*b]));
    }
    (flags, indices)
}

/// `scene.gltf2_action_filter_refresh`: drop entries whose action was
/// deleted, append new actions with keep=true.
pub fn action_filter_refresh(
    filter: &mut Vec<(Option<String>, bool)>,
    action_names: &[String],
) {
    filter.retain(|(action, _)| action.is_some());
    for action in action_names {
        if filter.iter().any(|(a, _)| a.as_deref() == Some(action.as_str())) {
            continue;
        }
        filter.push((Some(action.clone()), true));
    }
}

/// Animation-apply plan: which NLA track action to assign per animated
/// element kind, after clearing current actions and restoring rest pose.
/// Modelled as the track-name matching rule of the operator.
pub fn animation_apply_track<'a>(
    tracks: &'a [(String, Option<String>)],
    track_name: &str,
) -> Option<&'a str> {
    tracks
        .iter()
        .find(|(name, action)| name == track_name && action.is_some())
        .and_then(|(_, action)| action.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn variant_lifecycle() {
        let mut scene = VariantScene::default();
        scene.variant_add();
        scene.variant_add();
        assert_eq!(scene.variants[1].name, "Variant Name.001");
        scene.meshes.push(("Cube".into(), MeshVariantData::default()));
        scene.active_variant = 0;
        scene.assign_to_variant("Cube", &[Some("Red".into())]);
        scene.active_variant = 1;
        scene.assign_to_variant("Cube", &[Some("Blue".into())]);
        let shown = scene.display_variant(&|_| 1);
        assert_eq!(shown, vec![("Cube".to_string(), 0, Some("Blue".to_string()))]);
        scene.variant_remove();
        assert_eq!(scene.variants.len(), 1);
        let shown = scene.display_variant(&|_| 1);
        assert!(shown.is_empty() || shown[0].2.as_deref() == Some("Red"));
    }
    #[test]
    fn tables_and_filter() {
        assert_eq!(CLASSES.len(), 25);
        assert!(registration_sequence("variant_register").unwrap().len() > 15);
        let names = vec!["Walk".to_string(), "Run".to_string()];
        let (flags, indices) = filter_items_by_name(&names, "wa", false, true);
        assert_eq!(flags, [1, 0]);
        assert_eq!(indices, [1, 0]);
    }
}
