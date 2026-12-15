//! Copy/mirror Rigify type+parameters between pose bones: single-parameter, mirror, and copy-to-selected operators.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/operators/copy_mirror_parameters.py";
pub const ORIGINAL_LINES:u32=316;
pub const STATUS:&str="written-partial: bpy context/operator registration, RNA property assignment and collection-ref copying";
/// Registration table: (class, bl_idname, bl_label, bl_options).
pub const OPERATORS:&[(&str,&str,&str,&[&str])]=&[
    ("POSE_OT_rigify_copy_single_parameter","pose.rigify_copy_single_parameter","Copy Option To Selected Rigs",&["UNDO","INTERNAL"]),
    ("POSE_OT_rigify_mirror_parameters","pose.rigify_mirror_parameters","Mirror Rigify Parameters",&["REGISTER","UNDO"]),
    ("POSE_OT_rigify_copy_parameters","pose.rigify_copy_parameters","Copy Rigify Parameters to Selected",&["REGISTER","UNDO"]),
];
pub const COPY_SINGLE_DESCRIPTION:&str="Copy this property value to all selected rigs of the appropriate type";
/// Operator properties: (operator, property, kind, ui name, default).
pub const OPERATOR_PROPERTIES:&[(&str,&str,&str,&str,&str)]=&[
    ("pose.rigify_copy_single_parameter","property_name","StringProperty","Property Name",""),
    ("pose.rigify_copy_single_parameter","mirror_bone","BoolProperty","Mirror As Bone Name","False"),
    ("pose.rigify_copy_single_parameter","module_name","StringProperty","Module Name",""),
    ("pose.rigify_copy_single_parameter","class_name","StringProperty","Class Name",""),
    ("pose.rigify_copy_parameters","match_type","BoolProperty","Match Type","False"),
];
pub const MATCH_TYPE_DESCRIPTION:&str="Only mirror rigify parameters to selected bones which have the same rigify type as the active bone";
/// Collection-reference property suffixes (utils.layers): copying a
/// *_refs list also copies its toggle property.
pub const REFS_LIST_SUFFIX:&str="_coll_refs";
pub const REFS_TOGGLE_SUFFIX:&str="_layers_extra";
pub fn refs_toggle_property(property_name:&str)->Option<String>{
    property_name.strip_suffix(REFS_LIST_SUFFIX)
        .map(|stem|format!("{}{}",stem,REFS_TOGGLE_SUFFIX))
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Side{Left=-1,Middle=0,Right=1}
impl Side{
    pub fn neg(self)->Self{match self{Side::Left=>Side::Right,Side::Right=>Side::Left,Side::Middle=>Side::Middle}}
    /// Side from a bone name suffix (.L/.R, also _L/-L style endings).
    pub fn of_name(name:&str)->Self{
        let stem=name.trim_end_matches(|c:char|c.is_ascii_digit());
        let stem=stem.strip_suffix('.').unwrap_or(stem);
        if stem.ends_with(".L")||stem.ends_with("_L")||stem.ends_with("-L"){Side::Left}
        else if stem.ends_with(".R")||stem.ends_with("_R")||stem.ends_with("-R"){Side::Right}
        else{Side::Middle}
    }
}
/// mirror_name(): swap the L/R side marker, preserving separator style.
pub fn mirror_name(name:&str)->String{
    for (from,to) in [(".L",".R"),(".R",".L"),("_L","_R"),("_R","_L"),("-L","-R"),("-R","-L")]{
        // marker may be followed by .NNN numbering
        if let Some(pos)=name.rfind(from){
            let tail=&name[pos+from.len()..];
            if tail.is_empty()||(tail.starts_with('.')&&tail[1..].chars().all(|c|c.is_ascii_digit())){
                return format!("{}{}{}",&name[..pos],to,tail);
            }
        }
    }
    name.to_string()
}
/// recursive_mirror over a parameter value tree.
#[derive(Debug,Clone,PartialEq)]
pub enum ParamValue{Text(String),List(Vec<ParamValue>),Dict(Vec<(String,ParamValue)>),Other(String)}
pub fn recursive_mirror(value:&ParamValue)->ParamValue{
    match value{
        ParamValue::Dict(entries)=>ParamValue::Dict(entries.iter()
            .map(|(k,v)|(k.clone(),recursive_mirror(v))).collect()),
        ParamValue::List(items)=>ParamValue::List(items.iter().map(recursive_mirror).collect()),
        ParamValue::Text(s)=>ParamValue::Text(mirror_name(s)),
        ParamValue::Other(s)=>ParamValue::Other(s.clone()),
    }
}
/// copy_rigify_params() decision: match_type gate, empty source type
/// and missing params abort; x_mirror round-trips through a dict and
/// mirrors collection refs specially.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum CopyPlan{Abort,Direct,Mirrored}
pub fn copy_plan(from_type:&str,to_type:&str,match_type:bool,x_mirror:bool,has_params:bool)->CopyPlan{
    if match_type&&to_type!=from_type{return CopyPlan::Abort;}
    if from_type.is_empty()||!has_params{return CopyPlan::Abort;}
    if x_mirror{CopyPlan::Mirrored}else{CopyPlan::Direct}
}
/// Single-parameter copy: mirror only when requested, active bone has
/// a side, value is non-empty, and target is the opposite side.
pub fn should_mirror_value(mirror_bone:bool,active:&str,target:&str,value_nonempty:bool)->bool{
    mirror_bone&&Side::of_name(active)!=Side::Middle&&value_nonempty
        &&Side::of_name(target)==Side::of_name(active).neg()
}
/// Poll conditions.
pub fn poll_copy_single(is_armature:bool,has_active_bone:bool,has_rig_id:bool,active_has_type:bool,selected:usize)->bool{
    is_armature&&has_active_bone&&!has_rig_id&&active_has_type&&selected>1
}
pub fn poll_pose_armature(is_armature:bool,mode:&str)->bool{is_armature&&mode=="POSE"}
pub fn poll_mirror(is_armature:bool,mode:&str,selected:&[&str],all_bones:&[&str])->bool{
    if !poll_pose_armature(is_armature,mode)||selected.is_empty(){return false;}
    selected.iter().any(|pb|{let m=mirror_name(pb);m!=*pb&&all_bones.contains(&m.as_str())})
}
pub fn poll_copy(is_armature:bool,mode:&str,active:Option<&str>,active_has_type:bool,selected:&[&str])->bool{
    if !poll_pose_armature(is_armature,mode){return false;}
    match active{Some(a)=>active_has_type&&selected.len()>=2&&selected.contains(&a),None=>false}
}
/// Mirror execute() ambiguity check: a bone selected on both sides
/// aborts before any copying.
pub fn mirror_ambiguity(selected:&[&str],all_bones:&[&str])->Option<String>{
    for pb in selected{
        let flip=mirror_name(pb);
        if flip!=*pb&&all_bones.contains(&flip.as_str())&&selected.contains(&flip.as_str()){
            return Some(format!("Bone {} selected on both sides, mirroring would be ambiguous, aborting. Only select the left or right side, not both",pb));
        }
    }
    None
}
/// Mirror targets: (source, flipped) pairs skipping self-mirror and
/// missing opposites.
pub fn mirror_pairs<'a>(selected:&[&'a str],all_bones:&[&str])->Vec<(&'a str,String)>{
    selected.iter().filter_map(|pb|{
        let flip=mirror_name(pb);
        if flip!=*pb&&all_bones.contains(&flip.as_str()){Some((*pb,flip))}else{None}
    }).collect()
}
/// draw_copy_mirror_ops menu entries in POSE mode:
/// (operator, icon, text, match_type or None).
pub const MENU_ENTRIES:&[(&str,&str,&str,Option<bool>)]=&[
    ("pose.rigify_copy_parameters","DUPLICATE","Copy Only Parameters",Some(true)),
    ("pose.rigify_copy_parameters","DUPLICATE","Copy Type & Parameters",Some(false)),
    ("pose.rigify_mirror_parameters","MOD_MIRROR","Mirror Type & Parameters",None),
];
pub const MENU_HOOK:&str="VIEW3D_MT_rigify";
pub fn report_copied_single(count:usize)->(bool,String){
    if count>0{(true,format!("Copied the value to {} bones",count))}
    else{(false,"No suitable selected bones to copy to".to_string())}
}
pub fn report_mirrored(count:usize)->String{format!("Mirrored parameters of {} bones",count)}
pub fn report_copied(rig_type:&str,count:usize)->String{format!("Copied {} parameters to {} bones",rig_type,count)}
pub fn report_missing_class(class_name:&str,module_name:&str)->String{
    format!("Cannot find class {} in {}",class_name,module_name)
}
#[cfg(test)]
mod tests{use super::*;
#[test]fn mirror_and_copy(){
    assert_eq!(mirror_name("upper_arm.L"),"upper_arm.R");
    assert_eq!(mirror_name("finger.R.001"),"finger.L.001");
    assert_eq!(mirror_name("spine"),"spine");
    assert!(should_mirror_value(true,"arm.L","arm.R",true));
    assert!(!should_mirror_value(true,"arm.L","leg.R",false));
    assert_eq!(copy_plan("limbs.arm","limbs.leg",true,false,true),CopyPlan::Abort);
    assert_eq!(copy_plan("limbs.arm","limbs.leg",false,true,true),CopyPlan::Mirrored);
    assert!(mirror_ambiguity(&["arm.L","arm.R"],&["arm.L","arm.R"]).is_some());
}}
