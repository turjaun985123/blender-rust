//! limbs.arm: human arm (BaseLimbRig, 3 org bones) with optional IK wrist pivot.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/limbs/arm.py";
pub const ORIGINAL_LINES:u32=209;
pub const STATUS:&str="written-partial: bpy limb generation in BaseLimbRig, axis alignment and widgets";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("Rig",&["BaseLimbRig"])];
pub const PARAMETERS:&[Param]=&[
    Param{name:"make_ik_wrist_pivot",kind:"BoolProperty",ui_name:"IK Wrist Pivot",default:"False",description:"Make an extra IK hand control pivoting around the tip of the hand",items:"",min:"''",max:"''"},
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[("make_ik_wrist_pivot","","")];
const DELEGATED_TABLE:&[(&str,&str)]=&[("add_parameters","super().add_parameters"),("parameters_ui","super().parameters_ui")];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("Rig","initialize",""),("Rig","prepare_bones",""),("Rig","register_switch_parents",""),("Rig","make_ik_ctrl_widget",""),("Rig","get_ik_input_bone",""),("Rig","get_extra_ik_controls",""),("Rig","make_wrist_pivot_control","stage.generate_bones"),("Rig","make_wrist_pivot_bone",""),("Rig","parent_wrist_pivot_control","stage.parent_bones"),("Rig","make_wrist_pivot_widget","stage.generate_widgets"),("Rig","add_parameters",""),("Rig","parameters_ui",""),("","create_sample","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
    SampleBone{name:"upper_arm.L",head:[-0.0016,0.006,-0.0012],tail:[0.2455,0.0678,-0.1367],roll:2.0724,connect:false,parent:"",rigify_type:"'limbs.super_limb' if limb else 'limbs.arm'",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"forearm.L",head:[0.2455,0.0678,-0.1367],tail:[0.4625,0.0285,-0.2797],roll:2.1535,connect:true,parent:"upper_arm.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"hand.L",head:[0.4625,0.0285,-0.2797],tail:[0.5265,0.0205,-0.3273],roll:2.2103,connect:true,parent:"forearm.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
];
const SAMPLE_ASSIGNMENTS_TABLE:&[(&str,&str,&str)]=&[("upper_arm.L","rigify_parameters.ik_local_location","False")];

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


pub const MIN_VALID_ORGS:usize=3;
pub const MAX_VALID_ORGS:usize=3;
pub fn validate_orgs(count:usize)->Result<(),String>{
    if count!=3{return Err(format!("expected 3 org bones, got {}",count));}Ok(())
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum PrepareAxis{AutomaticChainX,AlignExtremityZ,None}
/// prepare_bones(): automatic rotation axis aligns all org X axes to
/// chain X; else auto_align_extremity aligns hand Z to its Z without Z.
pub fn prepare_axis(rotation_axis:&str,auto_align_extremity:bool)->PrepareAxis{
    if rotation_axis=="automatic"{PrepareAxis::AutomaticChainX}
    else if auto_align_extremity{PrepareAxis::AlignExtremityZ}
    else{PrepareAxis::None}
}
pub fn wrist_ctrl_name(hand_org:&str)->String{
    format!("{}_ik_wrist",hand_org.strip_prefix("ORG-").unwrap_or(hand_org))
}
pub fn wrist_mch_name(hand_org:&str)->String{
    format!("MCH-{}_ik_wrist",hand_org.strip_prefix("ORG-").unwrap_or(hand_org))
}
/// Wrist pivot scales: ctrl 0.5 placed at hand tail, mch 0.25.
pub const WRIST_CTRL_SCALE:f64=0.5;
pub const WRIST_MCH_SCALE:f64=0.25;
/// IK input bone is the wrist MCH when the pivot exists, else the
/// standard IK control output; extra IK controls gain the wrist ctrl.
pub fn ik_input<'a>(make_wrist_pivot:bool,wrist_mch:&'a str,ik_output:&'a str)->&'a str{
    if make_wrist_pivot{wrist_mch}else{ik_output}
}
/// Circle widget head/tail offsets swap with the main axis.
pub fn wrist_widget_offsets(main_axis:&str)->(f64,f64){
    if main_axis=="x"{(-0.3,0.5)}else{(0.5,-0.3)}
}
/// Switch-parent registration: hand org as limb_end, excluding self.
pub const SWITCH_PARENT_TAG:&str="limb_end";

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
