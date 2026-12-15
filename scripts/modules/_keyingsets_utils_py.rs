//! Rust conversion of upstream Blender file `scripts/modules/_keyingsets_utils.py`.
//! Relative Keying Set poll/iterator/generate callbacks over stand-ins.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/_keyingsets_utils.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 352;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy types/context, anim_utils channelbag lookup and escape_identifier omitted (stand-in data/context); poll, iterator and generate logic implemented";

pub const ALL: &[&str] = &[
    "path_add_property", "RKS_POLL_selected_objects", "RKS_POLL_selected_bones",
    "RKS_POLL_selected_items", "RKS_ITER_selected_objects", "RKS_ITER_selected_bones",
    "RKS_ITER_selected_item", "RKS_GEN_available", "RKS_GEN_custom_props",
    "RKS_GEN_location", "RKS_GEN_rotation", "RKS_GEN_scaling", "RKS_GEN_bendy_bones",
];

pub fn path_add_property(path: &str, prop: &str) -> String {
    if path.is_empty() { prop.to_string() } else { format!("{path}.{prop}") }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CustomProp {
    pub name: String,
    pub in_rna: bool,
    pub is_animatable: bool,
    pub rna_type: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationData {
    pub has_action: bool,
    pub fcurves: Option<Vec<(String, i32)>>,
}

/// Stand-in for a keyable datum (object, pose bone, strip, ...).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyData {
    pub id_block: String,
    pub is_id: bool,
    pub is_strip: bool,
    pub name: Option<String>,
    pub path_from_id: String,
    pub mode: String,
    pub rotation_mode: String,
    pub custom_props: Vec<CustomProp>,
    pub animation: Option<AnimationData>,
}

#[derive(Debug, Clone, Default)]
pub struct Context {
    pub area_type: String,
    pub active_object: Option<KeyData>,
    pub selected_objects: Vec<KeyData>,
    pub active_pose_bone: Option<KeyData>,
    pub selected_pose_bones: Vec<KeyData>,
    pub active_strip: Option<KeyData>,
    pub selected_strips: Vec<KeyData>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyingPath {
    pub id_block: String,
    pub data_path: String,
    pub index: Option<i32>,
    pub group_name: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct KeyingSet { pub paths: Vec<KeyingPath> }

impl KeyingSet {
    pub fn add(&mut self, id_block: &str, data_path: String, group_name: Option<&str>) {
        self.paths.push(KeyingPath { id_block: id_block.into(), data_path, index: None,
            group_name: group_name.map(str::to_string) });
    }
    fn add_grouped(&mut self, id_block: &str, path: String, grouping: &Option<String>) {
        self.add(id_block, path, grouping.as_deref().filter(|g| !g.is_empty()));
    }
}

pub fn rks_poll_selected_objects(ctx: &Context) -> bool {
    if ctx.area_type == "SEQUENCE_EDITOR" { return false; }
    match &ctx.active_object {
        Some(ob) => ob.mode == "OBJECT",
        None => !ctx.selected_objects.is_empty(),
    }
}

pub fn rks_poll_selected_bones(ctx: &Context) -> bool {
    if ctx.area_type == "SEQUENCE_EDITOR" { return false; }
    matches!(&ctx.active_object, Some(ob) if ob.mode == "POSE")
        && (ctx.active_pose_bone.is_some() || !ctx.selected_pose_bones.is_empty())
}

pub fn rks_poll_selected_strip(ctx: &Context) -> bool {
    ctx.active_strip.is_some() || !ctx.selected_strips.is_empty()
}

pub fn rks_poll_selected_items(ctx: &Context) -> bool {
    rks_poll_selected_bones(ctx) || rks_poll_selected_objects(ctx) || rks_poll_selected_strip(ctx)
}

pub fn rks_poll_selected_bones_or_objects(ctx: &Context) -> bool {
    rks_poll_selected_bones(ctx) || rks_poll_selected_objects(ctx)
}

pub fn rks_iter_selected_item<F: FnMut(&KeyData)>(ctx: &Context, generate: &mut F) {
    if ctx.area_type == "SEQUENCE_EDITOR" {
        for strip in &ctx.selected_strips { generate(strip); }
        return;
    }
    if matches!(&ctx.active_object, Some(ob) if ob.mode == "POSE") {
        for bone in &ctx.selected_pose_bones { generate(bone); }
    } else {
        for ob in &ctx.selected_objects { generate(ob); }
    }
}

pub fn rks_iter_selected_objects<F: FnMut(&KeyData)>(ctx: &Context, generate: &mut F) {
    for ob in &ctx.selected_objects { generate(ob); }
}

pub fn rks_iter_selected_bones<F: FnMut(&KeyData)>(ctx: &Context, generate: &mut F) {
    for bone in &ctx.selected_pose_bones { generate(bone); }
}

pub fn rks_gen_available(ks: &mut KeyingSet, data: &KeyData) {
    let Some(adt) = &data.animation else { return };
    if !adt.has_action { return; }
    let Some(fcurves) = &adt.fcurves else { return };
    for (data_path, array_index) in fcurves {
        if !data.is_id && !data_path.contains(&data.path_from_id) { continue; }
        ks.paths.push(KeyingPath { id_block: data.id_block.clone(),
            data_path: data_path.clone(), index: Some(*array_index), group_name: None });
    }
}

pub fn get_transform_generators_base_info(data: &KeyData) -> (String, String, Option<String>) {
    if data.is_id {
        (data.id_block.clone(), String::new(), Some("Object Transforms".into()))
    } else {
        (data.id_block.clone(), data.path_from_id.clone(), data.name.clone())
    }
}

fn gen_props(ks: &mut KeyingSet, data: &KeyData, strip_props: &[&str], prop: &str) {
    let (id_block, base, grouping) = get_transform_generators_base_info(data);
    if data.is_strip {
        for p in strip_props {
            ks.add_grouped(&id_block, path_add_property(&base, p), &grouping);
        }
    } else if !prop.is_empty() {
        ks.add_grouped(&id_block, path_add_property(&base, prop), &grouping);
    }
}

pub fn rks_gen_location(ks: &mut KeyingSet, data: &KeyData) {
    gen_props(ks, data, &["transform.offset_x", "transform.offset_y"], "location");
}

pub fn rks_gen_rotation(ks: &mut KeyingSet, data: &KeyData) {
    let prop = match data.rotation_mode.as_str() {
        "QUATERNION" => "rotation_quaternion",
        "AXIS_ANGLE" => "rotation_axis_angle",
        _ => "rotation_euler",
    };
    gen_props(ks, data, &["transform.rotation"], prop);
}

pub fn rks_gen_scaling(ks: &mut KeyingSet, data: &KeyData) {
    gen_props(ks, data, &["transform.scale_x", "transform.scale_y"], "scale");
}

pub const PROP_TYPE_COMPAT: &[&str] =
    &["BoolProperty", "IntProperty", "FloatProperty", "EnumProperty"];

pub fn escape_identifier(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn rks_gen_custom_props(ks: &mut KeyingSet, data: &KeyData) {
    let (id_block, base, grouping) = get_transform_generators_base_info(data);
    for prop in &data.custom_props {
        if prop.name == "_RNA_UI" { continue; }
        if prop.in_rna && !prop.is_animatable { continue; }
        let prop_path = if prop.in_rna { prop.name.clone() }
            else { format!("[\"{}\"]", escape_identifier(&prop.name)) };
        let Some(rna_type) = &prop.rna_type else { continue };
        if !PROP_TYPE_COMPAT.contains(&rna_type.as_str()) { continue; }
        ks.add_grouped(&id_block, format!("{base}{prop_path}"), &grouping);
    }
}

pub const BBONE_PROPERTY_IDS: &[&str] = &[
    "bbone_curveinx", "bbone_curveinz", "bbone_curveoutx", "bbone_curveoutz",
    "bbone_rollin", "bbone_rollout", "bbone_scalein", "bbone_scaleout",
    "bbone_easein", "bbone_easeout",
];

pub fn rks_gen_bendy_bones(ks: &mut KeyingSet, data: &KeyData) {
    let (id_block, base, grouping) = get_transform_generators_base_info(data);
    for propname in BBONE_PROPERTY_IDS {
        ks.add_grouped(&id_block, path_add_property(&base, propname), &grouping);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn obj(mode: &str) -> KeyData {
        KeyData { id_block: "Cube".into(), is_id: true, mode: mode.into(), ..Default::default() }
    }
    #[test]
    fn paths_and_polls() {
        assert_eq!(path_add_property("", "location"), "location");
        assert_eq!(path_add_property("a.b", "location"), "a.b.location");
        let mut ctx = Context { area_type: "VIEW_3D".into(),
            active_object: Some(obj("OBJECT")), ..Default::default() };
        assert!(rks_poll_selected_objects(&ctx));
        ctx.area_type = "SEQUENCE_EDITOR".into();
        assert!(!rks_poll_selected_items(&ctx));
        ctx.selected_strips.push(obj("OBJECT"));
        assert!(rks_poll_selected_items(&ctx));
    }
    #[test]
    fn generators() {
        let mut ks = KeyingSet::default();
        let mut data = obj("OBJECT");
        data.rotation_mode = "QUATERNION".into();
        rks_gen_location(&mut ks, &data);
        rks_gen_rotation(&mut ks, &data);
        rks_gen_scaling(&mut ks, &data);
        let paths: Vec<_> = ks.paths.iter().map(|p| p.data_path.as_str()).collect();
        assert_eq!(paths, ["location", "rotation_quaternion", "scale"]);
        assert!(ks.paths.iter().all(|p| p.group_name.as_deref() == Some("Object Transforms")));
        let bone = KeyData { id_block: "Arm".into(), name: Some("Bone".into()),
            path_from_id: "pose.bones[\"Bone\"]".into(), ..Default::default() };
        let mut ks = KeyingSet::default();
        rks_gen_bendy_bones(&mut ks, &bone);
        assert_eq!(ks.paths.len(), BBONE_PROPERTY_IDS.len());
        assert_eq!(ks.paths[0].data_path, "pose.bones[\"Bone\"].bbone_curveinx");
    }
    #[test]
    fn available_and_custom() {
        let mut data = obj("OBJECT");
        data.animation = Some(AnimationData { has_action: true,
            fcurves: Some(vec![("location".into(), 0), ("scale".into(), 1)]) });
        data.custom_props = vec![
            CustomProp { name: "_RNA_UI".into(), rna_type: Some("FloatProperty".into()), ..Default::default() },
            CustomProp { name: "my prop".into(), rna_type: Some("FloatProperty".into()), ..Default::default() },
            CustomProp { name: "txt".into(), rna_type: Some("StringProperty".into()), ..Default::default() },
        ];
        let mut ks = KeyingSet::default();
        rks_gen_available(&mut ks, &data);
        rks_gen_custom_props(&mut ks, &data);
        assert_eq!(ks.paths.len(), 3);
        assert_eq!(ks.paths[2].data_path, "[\"my prop\"]");
    }
}
