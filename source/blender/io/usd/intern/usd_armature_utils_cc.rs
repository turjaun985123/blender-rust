//! Armature USD utilities: fcurve creation/sampling, recursive bone visiting, deform-bone map with parents, joint path building, pose joints, armature modifier queries.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_armature_utils.cc";
pub const ORIGINAL_LINES: u32 = 216;
pub const STATUS: &str = "written-partial: animrig/pose/depsgraph modeled as stand-in records; traversal and naming logic preserved";

use std::collections::HashMap;

pub const BLENDER_BONE_LENGTHS: &str = "blender:bone_lengths";
pub const BONE_NO_DEFORM: u32 = 1 << 0;

#[derive(Debug, Clone, Default)]
pub struct Bone {
    pub name: String,
    pub flag: u32,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub length: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Armature {
    pub bones: Vec<Bone>,
    pub roots: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectType { Armature, Mesh, Other }

#[derive(Debug, Clone, Default)]
pub struct Modifier {
    pub is_armature: bool,
    pub enabled_viewport: bool,
    pub enabled_render: bool,
    pub armature_object: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct SceneObject {
    pub id: usize,
    pub object_type: ObjectType,
    pub armature: Option<Armature>,
    pub pose_bone_names: Vec<String>,
    pub modifiers: Vec<Modifier>,
}
impl Default for ObjectType { fn default() -> Self { Self::Other } }

pub fn make_safe_name(name: &str, allow_unicode: bool) -> String {
    name.chars().map(|c| {
        if c.is_ascii_alphanumeric() || c == '_' || (allow_unicode && !c.is_ascii()) {
            c
        } else {
            '_'
        }
    }).collect()
}

#[derive(Debug, Clone, Default)]
pub struct BezTriple {
    pub frame: f32,
    pub value: f32,
    pub interpolation_linear: bool,
    pub selected: bool,
    pub handle_auto: bool,
}

#[derive(Debug, Clone, Default)]
pub struct FCurve {
    pub descriptor: String,
    pub samples: Vec<BezTriple>,
}

#[derive(Debug, Default)]
pub struct Channelbag {
    pub fcurves: Vec<FCurve>,
}
impl Channelbag {
    pub fn fcurve_create_unique(&mut self, descriptor: &str) -> Option<usize> {
        if self.fcurves.iter().any(|f| f.descriptor == descriptor) {
            return None;
        }
        self.fcurves.push(FCurve {
            descriptor: descriptor.to_string(), samples: Vec::new() });
        Some(self.fcurves.len() - 1)
    }
}

pub fn create_fcurve(
    channelbag: &mut Channelbag, descriptor: &str, sample_count: usize,
) -> Option<usize> {
    let index = channelbag.fcurve_create_unique(descriptor)?;
    channelbag.fcurves[index].samples.resize(sample_count, BezTriple::default());
    Some(index)
}

pub fn set_fcurve_sample(fcurve: &mut FCurve, sample_index: usize,
                         frame: f32, value: f32) {
    debug_assert!(sample_index < fcurve.samples.len());
    let bez = &mut fcurve.samples[sample_index];
    bez.frame = frame;
    bez.value = value;
    bez.interpolation_linear = true;
    bez.selected = true;
    bez.handle_auto = true;
}

fn visit_bone(armature: &Armature, bone: usize, visitor: &mut dyn FnMut(&Bone)) {
    visitor(&armature.bones[bone]);
    for &child in &armature.bones[bone].children {
        visit_bone(armature, child, visitor);
    }
}

pub fn visit_bones(object: &SceneObject, visitor: &mut dyn FnMut(&Bone)) {
    if object.object_type != ObjectType::Armature { return; }
    let Some(armature) = &object.armature else { return; };
    for &root in &armature.roots {
        visit_bone(armature, root, visitor);
    }
}

pub fn init_deform_bones_map(
    object: &SceneObject, deform_map: &mut HashMap<String, usize>,
) {
    deform_map.clear();
    let Some(armature) = &object.armature else { return; };
    // First: deform bones. Second: their parents, recursively.
    let mut deform: Vec<usize> = Vec::new();
    visit_bones(object, &mut |bone| {
        if bone.flag & BONE_NO_DEFORM == 0 {
            deform.push(armature.bones.iter()
                .position(|b| b.name == bone.name).unwrap());
        }
    });
    for &index in &deform {
        deform_map.insert(armature.bones[index].name.clone(), index);
    }
    for &index in &deform {
        let mut parent = armature.bones[index].parent;
        while let Some(parent_index) = parent {
            deform_map.insert(armature.bones[parent_index].name.clone(),
                              parent_index);
            parent = armature.bones[parent_index].parent;
        }
    }
}

pub fn get_armature_bone_names(object: &SceneObject, use_deform: bool) -> Vec<String> {
    let mut deform_map = HashMap::new();
    if use_deform {
        init_deform_bones_map(object, &mut deform_map);
    }
    let mut names = Vec::new();
    visit_bones(object, &mut |bone| {
        if use_deform && !deform_map.contains_key(&bone.name) { return; }
        names.push(bone.name.clone());
    });
    names
}

pub fn build_usd_joint_path(
    armature: &Armature, bone: usize, allow_unicode: bool,
) -> String {
    let mut path = make_safe_name(&armature.bones[bone].name, allow_unicode);
    let mut parent = armature.bones[bone].parent;
    while let Some(parent_index) = parent {
        path = format!("{}/{path}",
                       make_safe_name(&armature.bones[parent_index].name,
                                      allow_unicode));
        parent = armature.bones[parent_index].parent;
    }
    path
}

pub fn create_pose_joints(
    object: &SceneObject,
    deform_map: Option<&HashMap<String, usize>>,
    allow_unicode: bool,
) -> Vec<String> {
    let Some(armature) = &object.armature else { return Vec::new(); };
    let mut joints = Vec::new();
    for name in &object.pose_bone_names {
        let Some(index) = armature.bones.iter().position(|b| &b.name == name)
        else { continue; };
        if let Some(map) = deform_map {
            if !map.contains_key(name) { continue; }
        }
        joints.push(build_usd_joint_path(armature, index, allow_unicode));
    }
    joints
}

pub fn get_armature_modifier(
    object: &SceneObject, render_mode: bool,
) -> Option<&Modifier> {
    object.modifiers.iter().find(|modifier| {
        modifier.is_armature
            && if render_mode { modifier.enabled_render }
               else { modifier.enabled_viewport }
    })
}

pub fn get_armature_modifier_obj(
    object: &SceneObject, render_mode: bool,
) -> Option<usize> {
    get_armature_modifier(object, render_mode)
        .and_then(|modifier| modifier.armature_object)
}

pub fn is_armature_modifier_bone_name(
    object: &SceneObject,
    name: &str,
    render_mode: bool,
    armature_objects: &HashMap<usize, SceneObject>,
) -> bool {
    let Some(arm_id) = get_armature_modifier_obj(object, render_mode)
    else { return false; };
    let Some(arm_object) = armature_objects.get(&arm_id) else { return false; };
    match &arm_object.armature {
        Some(armature) => armature.bones.iter().any(|b| b.name == name),
        None => false,
    }
}

pub fn can_export_skinned_mesh(object: &SceneObject, render_mode: bool) -> bool {
    get_armature_modifier(object, render_mode).is_some()
}
