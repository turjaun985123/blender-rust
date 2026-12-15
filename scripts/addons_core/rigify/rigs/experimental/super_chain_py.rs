//! experimental.super_chain: legacy pivot chain rig with tweak/ctrl/MCH-auto, convergence bone and follow drivers.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/experimental/super_chain.py";
pub const ORIGINAL_LINES:u32=854;
pub const STATUS:&str="written-partial: bpy edit-bone creation, axis alignment, constraints/drivers/widgets execution";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("Rig",&[])];
pub const PARAMETERS:&[Param]=&[
    Param{name:"tweak_axis",kind:"EnumProperty",ui_name:"Orient y-axis to",default:"'auto'",description:"Targets all ctrls y-axis to defined axis (global space)",items:"auto;x;y;z",min:"''",max:"''"},
    Param{name:"wgt_align_axis",kind:"EnumProperty",ui_name:"Custom Widget orient",default:"'y'",description:"Targets custom WGTs to defined axis (global space)",items:"auto;x;y;z",min:"''",max:"''"},
    Param{name:"conv_bone",kind:"StringProperty",ui_name:"Convergence bone",default:"''",description:"",items:"",min:"''",max:"''"},
    Param{name:"conv_def",kind:"BoolProperty",ui_name:"Add DEF on convergence",default:"False",description:"",items:"",min:"''",max:"''"},
    Param{name:"def_parenting",kind:"BoolProperty",ui_name:"Prefer DEF parenting",default:"False",description:"",items:"",min:"''",max:"''"},
    Param{name:"cluster_ctrls",kind:"BoolProperty",ui_name:"Cluster controls",default:"False",description:"Clusterize controls in the same position",items:"",min:"''",max:"''"},
    Param{name:"bbones",kind:"IntProperty",ui_name:"B-Bone Segments",default:"10",description:"Number of B-Bone segments",items:"",min:"1",max:"32"},
    Param{name:"wgt_offset",kind:"FloatProperty",ui_name:"Widget Offset",default:"0.0",description:"",items:"",min:"-10.0",max:"10.0"},
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[("tweak_axis","",""),("wgt_align_axis","",""),("wgt_offset","",""),("bbones","",""),("conv_def","",""),("def_parenting","","")];
const DELEGATED_TABLE:&[(&str,&str)]=&[("add_parameters","ControlLayersOption.TWEAK.add_parameters"),("parameters_ui","ControlLayersOption.TWEAK.parameters_ui")];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("Rig","__init__",""),("Rig","orient_bone",""),("Rig","create_pivot",""),("Rig","create_deform",""),("Rig","create_chain",""),("Rig","parent_bones",""),("Rig","make_constraint",""),("Rig","constrain_bones",""),("Rig","stick_to_bendy_bones",""),("Rig","create_drivers",""),("Rig","locks_and_widgets",""),("Rig","aggregate_ctrls",""),("Rig","generate",""),("","add_parameters",""),("","parameters_ui",""),("","create_sample","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
    SampleBone{name:"spine",head:[0.0,0.0,0.0],tail:[0.0,0.0625,0.125],roll:0.0,connect:false,parent:"",rigify_type:"experimental.super_chain",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"spine.001",head:[0.0,0.0625,0.125],tail:[0.0,0.09375,0.25],roll:0.0,connect:true,parent:"spine",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"spine.002",head:[0.0,0.09375,0.25],tail:[0.0,0.0625,0.375],roll:0.0,connect:true,parent:"spine.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"spine.003",head:[0.0,0.0625,0.375],tail:[0.0,0.0,0.5],roll:0.0,connect:true,parent:"spine.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
];
const SAMPLE_ASSIGNMENTS_TABLE:&[(&str,&str,&str)]=&[];

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Param{pub name:&'static str,pub kind:&'static str,pub ui_name:&'static str,pub default:&'static str,pub description:&'static str,pub items:&'static str,pub min:&'static str,pub max:&'static str}
pub fn parameter(name:&str)->Option<&'static Param>{PARAMETERS.iter().find(|p|p.name==name)}
/// (property, label override, index) rows in parameters_ui order.
pub const UI_ROWS:&[(&str,&str,&str)]=UI_ROWS_TABLE;
/// Delegated parameter/UI registration: (enclosing fn, callee).
pub const DELEGATED:&[(&str,&str)]=DELEGATED_TABLE;
/// (class, method, stage decorator or "") in source order.
pub const PLAN:&[(&str,&str,&str)]=PLAN_TABLE;
pub fn methods_in_stage(stage:&str)->Vec<&'static str>{PLAN.iter().filter(|p|p.2==stage).map(|p|p.1).collect()}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct SampleBone{pub name:&'static str,pub head:[f64;3],pub tail:[f64;3],pub roll:f64,pub connect:bool,pub parent:&'static str,pub rigify_type:&'static str,pub rotation_mode:&'static str,pub lock_location:[bool;3],pub lock_rotation:[bool;3],pub lock_scale:[bool;3],pub lock_rotation_w:bool}
impl SampleBone{pub fn length(&self)->f64{let d=[self.tail[0]-self.head[0],self.tail[1]-self.head[1],self.tail[2]-self.head[2]];(d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt()}}
pub fn sample_bone(name:&str)->Option<&'static SampleBone>{SAMPLE_BONES.iter().find(|b|b.name==name)}
pub fn sample_roots()->Vec<&'static SampleBone>{SAMPLE_BONES.iter().filter(|b|b.parent.is_empty()).collect()}
pub fn sample_children(name:&str)->Vec<&'static SampleBone>{SAMPLE_BONES.iter().filter(|b|b.parent==name).collect()}
pub fn typed_sample_bones()->Vec<&'static SampleBone>{SAMPLE_BONES.iter().filter(|b|!b.rigify_type.is_empty()).collect()}
pub fn chain_to_root(name:&str)->Vec<&'static str>{let mut out=vec![];let mut cur=sample_bone(name);while let Some(b)=cur{out.push(b.name);if b.parent.is_empty(){break;}cur=sample_bone(b.parent);}out}
/// Structural checks mirroring create_sample invariants.
pub fn validate_sample()->Result<(),String>{
    for (i,b) in SAMPLE_BONES.iter().enumerate(){
        if SAMPLE_BONES[..i].iter().any(|o|o.name==b.name){return Err(format!("duplicate sample bone {}",b.name));}
        if b.length()<=0.0{return Err(format!("zero-length sample bone {}",b.name));}
        if !b.parent.is_empty()&&sample_bone(b.parent).is_none(){return Err(format!("{} parent {} missing",b.name,b.parent));}
        if b.connect&&b.parent.is_empty(){return Err(format!("{} connected without parent",b.name));}
    }
    Ok(())
}
/// Extra pose/edit-bone assignments in create_sample: (bone, attribute, value repr).
pub const SAMPLE_ASSIGNMENTS:&[(&str,&str,&str)]=SAMPLE_ASSIGNMENTS_TABLE;


/// Pivot index defaults to the middle org bone (integer division).
pub fn pivot_index(org_count:usize,requested:Option<usize>)->usize{requested.unwrap_or(org_count/2)}
/// Pivot prefix keeps the .L/.R side of the pivot bone, else bare base.
pub fn pivot_prefix(pivot_name:&str)->String{
    let base=pivot_name.strip_prefix("ORG-").unwrap_or(pivot_name);
    let stem=base.split('.').next().unwrap_or(base);
    if base.contains(".L"){format!("{}.L",stem)}
    else if base.contains(".R"){format!("{}.R",stem)}
    else{stem.to_string()}
}
pub fn side_suffix(name:&str)->&'static str{
    if name.contains(".L"){".L"}else if name.contains(".R"){".R"}else{""}
}
/// Bone counts by org count n (single-bone chain is special-cased):
/// mch = n+1 intermediary, tweak = n-1, ctrl = 2 ends, mch_ctrl = n+1.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct ChainCounts{pub mch:usize,pub tweak:usize,pub ctrl:usize,pub mch_ctrl:usize,pub mch_auto:bool}
pub fn chain_counts(n:usize)->ChainCounts{
    if n<=1{ChainCounts{mch:2,tweak:0,ctrl:2,mch_ctrl:0,mch_auto:false}}
    else{ChainCounts{mch:n+1,tweak:n-1,ctrl:2,mch_ctrl:n+1,mch_auto:true}}
}
/// Deform b-bone ease: multi-bone chain eases in/out 0 at the ends,
/// single bone uses 1.0 both ends.
pub fn bbone_ease(single_bone:bool)->(f64,f64){if single_bone{(1.0,1.0)}else{(0.0,0.0)}}
/// Pivot COPY_TRANSFORMS influence is parabolic in normalized position
/// x along the chain: 2x - x^2.
pub fn pivot_influence(x:f64)->f64{2.0*x-x*x}
/// MCH-auto / pivot secondary constraints: COPY_LOCATION from first mch,
/// STRETCH_TO last tweak, COPY_ROTATION 0.33 from first and last tweak.
pub const PIVOT_ROTATION_INFLUENCE:f64=0.33;
/// Follow driver properties on the torso control and polynomial
/// [1,-1] influence driver (1 - prop).
pub const FOLLOW_PROPERTIES:&[&str]=&["head_follow","neck_follow"];
pub fn follow_driver_value(prop:f64)->f64{1.0-prop}
/// Tweak axis alignment choices from the tweak_axis enum.
pub fn tweak_axis_vectors(axis:&str)->Option<([f64;3],[f64;3])>{
    match axis{
        "x"=>Some(([1.0,0.0,0.0],[0.0,0.0,1.0])),
        "y"=>Some(([0.0,1.0,0.0],[1.0,0.0,0.0])),
        "z"=>Some(([0.0,0.0,1.0],[1.0,0.0,0.0])),
        _=>None, // "auto": chain direction + perpendicular, needs geometry
    }
}
/// Locks: ctrl/tweak/pivot lock X/Z rotation only; org/def unlocked.
pub fn control_lock_rotation()->[bool;3]{[true,false,true]}
/// Convergence deform exists only when both conv_bone and conv_def set;
/// convergence tweak whenever conv_bone is set and not already present.
pub fn convergence(conv_bone:&str,conv_def:bool,tweak_exists:bool)->(bool,bool){
    (!conv_bone.is_empty()&&conv_def,!conv_bone.is_empty()&&!tweak_exists)
}

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
