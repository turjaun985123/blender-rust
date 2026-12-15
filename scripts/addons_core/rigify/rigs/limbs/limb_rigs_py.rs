//! Base limb rig: segment tables, elbow/pole geometry, FK/IK/tweak/deform naming and blend logic.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/limbs/limb_rigs.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/limbs/limb_rigs.py";
pub const ORIGINAL_LINES: u32 = 1289;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("SegmentEntry", &["NamedTuple"]),
    ("BaseLimbRig", &["BaseRig"]),
    ("OrgBones", &["TypedBoneDict"]),
    ("CtrlBones", &["BaseRig.CtrlBones"]),
    ("MchBones", &["BaseRig.MchBones"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "add_limb_snap_ik_to_fk", "add_limb_toggle_pole", "find_org_bones", "initialize",
    "generate_bones", "compute_elbow_vector", "get_main_axis", "get_aux_axis",
    "compute_pole_angle", "get_segment_pos", "vector_without_z", "make_master_control",
    "parent_master_control", "configure_master_control", "rig_master_control", "make_master_control_widget",
    "make_mch_follow_bone", "parent_mch_follow_bone", "configure_mch_follow_bone", "rig_mch_follow_bone",
    "make_fk_control_chain", "get_fk_name", "make_fk_control_bone", "parent_fk_control_chain",
    "parent_fk_control_bone", "configure_fk_control_chain", "configure_fk_control_bone", "make_fk_control_widgets",
    "make_fk_control_widget", "make_fk_parent_chain", "make_fk_parent_bone", "parent_fk_parent_chain",
    "parent_fk_parent_bone", "rig_fk_parent_chain", "rig_fk_parent_bone", "get_extra_ik_controls",
    "get_middle_ik_controls", "get_tail_ik_controls", "get_ik_fk_position_chains", "get_ik_control_chain",
    "get_all_ik_controls", "make_ik_controls", "make_ik_base_bone", "make_ik_pole_bone",
    "make_ik_control_bone", "make_ik_scale_bone", "build_ik_pivot", "get_ik_control_output",
    "get_ik_pole_parents", "register_switch_parents", "build_ik_parent_switch", "parent_ik_controls",
    "set_ik_local_location", "configure_ik_controls", "rig_ik_controls", "rig_ik_control_scale",
    "make_ik_control_widgets", "make_ik_base_widget", "make_ik_pole_widget", "make_ik_ctrl_widget",
    "make_ik_vispole_bone", "rig_ik_vispole_bone", "make_ik_vispole_widget", "get_ik_input_bone",
    "get_ik_chain_base", "get_ik_output_chain", "make_ik_mch_chain", "make_ik_mch_base_bone",
    "make_ik_mch_swing_bone", "make_ik_mch_target_bone", "parent_ik_mch_chain", "configure_ik_mch_chain",
    "configure_ik_mch_panel", "add_global_buttons", "add_ik_only_buttons", "rig_ik_mch_chain",
    "rig_ik_mch_stretch_limit", "rig_ik_mch_end_bone", "rig_hide_pole_control", "parent_org_chain",
    "rig_org_chain", "rig_org_bone", "make_tweak_chain", "make_tweak_bone",
    "parent_tweak_chain", "configure_tweak_chain", "configure_tweak_bone", "make_rubber_tweak_property",
    "make_tweak_widgets", "make_tweak_widget", "make_tweak_mch_chain", "make_tweak_mch_bone",
    "parent_tweak_mch_chain", "parent_tweak_mch_bone", "apply_tweak_mch_chain", "apply_tweak_mch_bone",
    "rig_tweak_mch_chain", "get_tweak_blend", "rig_tweak_mch_bone", "make_deform_chain",
    "make_deform_bone", "parent_deform_chain", "rig_deform_chain", "rig_deform_bone",
    "rig_deform_easing", "add_parameters", "parameters_ui", "master",
    "controls",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "rotation_axis", kind: "EnumProperty", detail: "items=[('x', 'X manual', ''), ('z', 'Z manual', ''), ('automatic', 'Automatic', '')], name='Rotation Axis', default='automatic'" },
    ParamSpec { name: "auto_align_extremity", kind: "BoolProperty", detail: "name='auto_align_extremity', default=False, description='Auto Align Extremity Bone'" },
    ParamSpec { name: "segments", kind: "IntProperty", detail: "name='Limb Segments', default=2, min=1, description='Number of limb segments'" },
    ParamSpec { name: "bbones", kind: "IntProperty", detail: "name='B-Bone Segments', default=10, min=1, max=32, description='Number of B-Bone segments'" },
    ParamSpec { name: "make_custom_pivot", kind: "BoolProperty", detail: "name='Custom Pivot Control', default=False, description='Create a rotation pivot control that can be repositioned arbitrarily'" },
    ParamSpec { name: "ik_local_location", kind: "BoolProperty", detail: "name='IK Local Location', default=True, description='Specifies the value of the Local Location option for IK controls, which decides if the location channels are aligned to the local control orientation or world'" },
    ParamSpec { name: "limb_uniform_scale", kind: "BoolProperty", detail: "name='Support Uniform Scaling', default=False, description='Support uniformly scaling the limb via the gear control at the base'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }


#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub f64, pub f64, pub f64);
impl Vec3 {
    pub fn add(self,o:Self)->Self{Self(self.0+o.0,self.1+o.1,self.2+o.2)}
    pub fn sub(self,o:Self)->Self{Self(self.0-o.0,self.1-o.1,self.2-o.2)}
    pub fn scale(self,s:f64)->Self{Self(self.0*s,self.1*s,self.2*s)}
    pub fn dot(self,o:Self)->f64{self.0*o.0+self.1*o.1+self.2*o.2}
    pub fn length(self)->f64{self.dot(self).sqrt()}
    pub fn normalized(self)->Self{let l=self.length(); if l==0.0{Self::default()}else{self.scale(1.0/l)}}
    pub fn project(self,onto:Self)->Self{let d=onto.dot(onto); if d==0.0{Self::default()}else{onto.scale(self.dot(onto)/d)}}
    pub fn angle(self,o:Self)->f64{let d=self.length()*o.length(); if d==0.0{0.0}else{(self.dot(o)/d).clamp(-1.0,1.0).acos()}}
    pub fn without_z(self)->Self{Self(self.0,self.1,0.0)}
}
#[derive(Clone, Debug, PartialEq)]
pub struct SegmentEntry { pub org: String, pub org_idx: usize, pub seg_idx: Option<usize>, pub pos: Vec3 }
#[derive(Clone, Copy, Debug)]
pub struct LimbParams { pub segments: usize, pub bbones: usize, pub custom_pivot: bool,
    pub ik_local_location: bool, pub uniform_scale: bool, pub auto_align_extremity: bool }
impl Default for LimbParams { fn default()->Self{Self{segments:2,bbones:10,custom_pivot:false,ik_local_location:true,uniform_scale:false,auto_align_extremity:false}} }
pub const SEGMENTED_ORGS: usize = 2;
pub const FK_NAME_SUFFIX_CUTOFF: usize = 2;
pub const FK_IK_LAYER_CUTOFF: usize = 3;
pub const SNAP_IK_FK_OPERATORS: &[&str] = &["POSE_OT_rigify_limb_ik2fk","POSE_OT_rigify_limb_ik2fk_bake"];
pub const TOGGLE_POLE_OPERATORS: &[&str] = &["POSE_OT_rigify_limb_toggle_pole","POSE_OT_rigify_limb_toggle_pole_bake"];
/// (main, aux) axes for a rotation_axis parameter value.
pub fn axes(rotation_axis:&str)->Result<(&'static str,&'static str),String>{
    match rotation_axis { "x"|"automatic"=>Ok(("x","z")), "z"=>Ok(("z","x")),
        other=>Err(format!("Unexpected axis value: {other}")) } }
pub fn validate_org_count(n:usize,segmented:usize,min:Option<usize>,max:Option<usize>)->Result<(),String>{
    let lo=(segmented+1).max(min.unwrap_or(0));
    if n<lo { return Err(format!("Input to rig type must be a chain of at least {lo} bones.")); }
    if let Some(hi)=max { if n>hi { return Err(format!("Input to rig type must be a chain of at most {hi} bones.")); } }
    Ok(()) }
pub fn segment_pos(head:Vec3,vector:Vec3,seg:usize,segments:usize)->Vec3{
    head.add(vector.scale(seg as f64/segments.max(1) as f64)) }
/// Build (segment, end, full, tweak) tables exactly as initialize() does.
pub fn segment_tables(orgs:&[(String,Vec3,Vec3)],segmented:usize,segments:usize)
    ->(Vec<SegmentEntry>,Vec<SegmentEntry>,Vec<SegmentEntry>,Vec<SegmentEntry>){
    let seg:Vec<_>=orgs.iter().take(segmented).enumerate().flat_map(|(i,(name,head,vec))|
        (0..segments).map(move|j|SegmentEntry{org:name.clone(),org_idx:i,seg_idx:Some(j),
            pos:segment_pos(*head,*vec,j,segments)})).collect();
    let end:Vec<_>=orgs.iter().skip(segmented).enumerate().map(|(i,(name,head,_))|
        SegmentEntry{org:name.clone(),org_idx:i+segmented,seg_idx:None,pos:*head}).collect();
    let full=[seg.clone(),end.clone()].concat();
    let tweak=[seg.clone(),end.iter().take(1).cloned().collect()].concat();
    (seg,end,full,tweak) }
pub fn elbow_vector(first_head:Vec3,second_vector:Vec3,second_tail:Vec3)->Vec3{
    let total=second_tail.sub(first_head);
    second_vector.project(total).sub(second_vector).normalized().scale(total.length()) }
pub fn pole_angle(rotation_axis:&str,aux0:Vec3,aux1:Vec3,elbow:Vec3)->f64{
    if rotation_axis=="z" {0.0}
    else if elbow.angle(aux0.add(aux1))>std::f64::consts::FRAC_PI_2 {-std::f64::consts::FRAC_PI_2}
    else {std::f64::consts::FRAC_PI_2} }
/// Strip ORG-/MCH-/DEF- style prefix and insert a derived suffix before .L/.R.
pub fn derived_name(org:&str,kind:&str,suffix:&str)->String{
    let base=org.strip_prefix("ORG-").unwrap_or(org);
    let (stem,side)=match base.rfind('.') {
        Some(i) if matches!(&base[i..],".L"|".R")=>(&base[..i],&base[i..]), _=>(base,"") };
    let prefix=match kind {"mch"=>"MCH-","def"=>"DEF-","org"=>"ORG-",_=>""};
    format!("{prefix}{stem}{suffix}{side}") }
pub fn fk_name(org:&str)->String{derived_name(org,"ctrl","_fk")}
pub fn tweak_name(org:&str,seg:Option<usize>)->String{
    match seg { Some(0)|None=>derived_name(org,"ctrl","_tweak"),
        Some(j)=>format!("{}.{:03}",derived_name(org,"ctrl","_tweak"),j) } }
/// Blend (prev index, next index, factor) for an interior tweak entry.
pub fn tweak_blend(i:usize,seg_idx:usize,segments:usize)->Option<(usize,usize,f64)>{
    if seg_idx==0||seg_idx>=segments {None}
    else {Some((i-seg_idx,i+segments-seg_idx,seg_idx as f64/segments as f64))} }
/// Constraint plan for a deform bone (kind, target role, influence).
pub fn deform_constraints(has_tweak:bool,has_next_tweak:bool,has_next_entry:bool)->Vec<(&'static str,&'static str)>{
    if !has_tweak {return vec![("COPY_TRANSFORMS","org")];}
    let mut v=vec![("COPY_TRANSFORMS","tweak")];
    if has_next_tweak {v.push(("STRETCH_TO","next_tweak"));}
    else if has_next_entry {v.push(("STRETCH_TO","next_org"));}
    v }
pub fn ik_controls(orgs:&[String],custom_pivot:bool)->Vec<String>{
    let mut v=vec![derived_name(&orgs[0],"ctrl","_ik")];
    if custom_pivot {v.push(derived_name(&orgs[0],"ctrl","_ik_pivot"));}
    v.push(derived_name(orgs.last().map(|s|s.as_str()).unwrap_or(""),"ctrl","_ik"));
    v }
/// Generation stage of a method by its Rigify naming convention.
pub fn stage_of(method:&str)->&'static str{
    if method.starts_with("make_")||method.starts_with("build_")||method.starts_with("generate") {"generate_bones"}
    else if method.starts_with("parent_") {"parent_bones"}
    else if method.starts_with("configure_") {"configure_bones"}
    else if method.starts_with("rig_")||method.starts_with("apply_") {"rig_bones"}
    else if method.starts_with("add_")||method=="parameters_ui" {"ui"}
    else {"initialize"} }
pub fn methods_in_stage(stage:&str)->Vec<&'static str>{METHODS.iter().copied().filter(|m|stage_of(m)==stage).collect()}
#[cfg(test)] mod tests { use super::*;
    #[test] fn tables(){let orgs=vec![("a.L".into(),Vec3(0.,0.,0.),Vec3(0.,1.,0.)),
        ("b.L".into(),Vec3(0.,1.,0.),Vec3(0.,1.,0.)),("c.L".into(),Vec3(0.,2.,0.),Vec3(0.,1.,0.))];
        let (s,e,f,t)=segment_tables(&orgs,2,2); assert_eq!((s.len(),e.len(),f.len(),t.len()),(4,1,5,5));
        assert_eq!(fk_name("ORG-upper_arm.L"),"upper_arm_fk.L"); assert_eq!(tweak_blend(3,1,2),Some((2,4,0.5)));}
    #[test] fn axes_err(){assert!(axes("y").is_err()); assert_eq!(pole_angle("z",Vec3(1.,0.,0.),Vec3(1.,0.,0.),Vec3(0.,1.,0.)),0.0);} }

