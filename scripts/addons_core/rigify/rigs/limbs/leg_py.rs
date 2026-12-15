//! limbs.leg: human leg (4 org bones + heel marker) with foot pivot modes, heel roll MCH chain and snap-with-roll operators.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/limbs/leg.py";
pub const ORIGINAL_LINES:u32=746;
pub const STATUS:&str="written-partial: bpy limb generation, roll matrices/drivers and generated snap operator script execution";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("Rig",&["BaseLimbRig"])];
pub const PARAMETERS:&[Param]=&[
    Param{name:"foot_pivot_type",kind:"EnumProperty",ui_name:"Foot Pivot",default:"'ANKLE_TOE'",description:"",items:"ANKLE;TOE;ANKLE_TOE",min:"''",max:"''"},
    Param{name:"extra_ik_toe",kind:"BoolProperty",ui_name:"Separate IK Toe",default:"False",description:"Generate a separate IK toe control for better IK/FK snapping",items:"",min:"''",max:"''"},
    Param{name:"extra_toe_roll",kind:"BoolProperty",ui_name:"Toe Tip Roll",default:"False",description:"Generate a slider to pivot forward heel roll on the tip rather than the base of the toe",items:"",min:"''",max:"''"},
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[("foot_pivot_type","",""),("extra_ik_toe","",""),("extra_toe_roll","","")];
const DELEGATED_TABLE:&[(&str,&str)]=&[("add_parameters","super().add_parameters"),("parameters_ui","super().parameters_ui")];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("Rig","find_org_bones",""),("Rig","initialize",""),("Rig","prepare_bones",""),("Rig","add_global_buttons",""),("Rig","add_ik_only_buttons",""),("Rig","get_tail_ik_controls",""),("Rig","get_extra_ik_controls",""),("Rig","make_ik_control_bone",""),("Rig","build_ik_pivot",""),("Rig","register_switch_parents",""),("Rig","make_ik_ctrl_widget",""),("Rig","get_ik_pivot_output",""),("Rig","make_ik_pivot_controls","stage.generate_bones"),("Rig","make_ik_spin_bone",""),("Rig","parent_ik_pivot_controls","stage.parent_bones"),("Rig","make_ik_spin_control_widget","stage.generate_widgets"),("Rig","make_heel_control_bone","stage.generate_bones"),("Rig","parent_heel_control_bone","stage.parent_bones"),("Rig","configure_heel_control_bone","stage.configure_bones"),("Rig","generate_heel_control_widget","stage.generate_widgets"),("Rig","make_ik_toe_control","stage.generate_bones"),("Rig","make_ik_toe_control_bone",""),("Rig","make_ik_toe_parent_mch_bone",""),("Rig","parent_ik_toe_control","stage.parent_bones"),("Rig","configure_ik_toe_control","stage.configure_bones"),("Rig","rig_ik_toe_control","stage.rig_bones"),("Rig","make_ik_toe_control_widget","stage.generate_widgets"),("Rig","get_mch_heel_toe_output",""),("Rig","make_roll_mch_chain","stage.generate_bones"),("Rig","make_roll_mch_bones",""),("Rig","parent_roll_mch_chain","stage.parent_bones"),("Rig","rig_roll_mch_chain","stage.rig_bones"),("Rig","rig_roll_mch_bones",""),("Rig","parent_fk_parent_bone",""),("Rig","rig_fk_parent_bone",""),("Rig","get_ik_input_bone",""),("Rig","parent_ik_mch_chain","stage.parent_bones"),("Rig","add_parameters",""),("Rig","parameters_ui",""),("","add_leg_snap_ik_to_fk",""),("","create_sample","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
    SampleBone{name:"thigh.L",head:[0.098,0.0124,1.072],tail:[0.098,-0.0286,0.5372],roll:0.0,connect:false,parent:"",rigify_type:"limbs.leg",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"shin.L",head:[0.098,-0.0286,0.5372],tail:[0.098,0.0162,0.0852],roll:0.0,connect:true,parent:"thigh.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"foot.L",head:[0.098,0.0162,0.0852],tail:[0.098,-0.0934,0.0167],roll:0.0,connect:true,parent:"shin.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"toe.L",head:[0.098,-0.0934,0.0167],tail:[0.098,-0.1606,0.0167],roll:-0.0,connect:true,parent:"foot.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"heel.02.L",head:[0.06,0.0459,0.0],tail:[0.14,0.0459,0.0],roll:0.0,connect:false,parent:"foot.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
];
const SAMPLE_ASSIGNMENTS_TABLE:&[(&str,&str,&str)]=&[("thigh.L","rigify_parameters.separate_ik_layers","True"),("thigh.L","rigify_parameters.limb_type","'leg'"),("thigh.L","rigify_parameters.extra_ik_toe","True"),("thigh.L","rigify_parameters.ik_local_location","False")];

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


pub const MIN_VALID_ORGS:usize=4;
pub const MAX_VALID_ORGS:usize=4;
pub const DEG_360:f64=std::f64::consts::PI*2.0;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum FootPivot{Ankle,Toe,AnkleToe}
pub fn foot_pivot(param:&str)->Result<FootPivot,String>{
    match param{"ANKLE"=>Ok(FootPivot::Ankle),"TOE"=>Ok(FootPivot::Toe),
        "ANKLE_TOE"=>Ok(FootPivot::AnkleToe),other=>Err(format!("bad foot pivot {}",other))}
}
/// Heel euler order depends on main axis; IK toe shifts FK cutoffs.
pub fn heel_euler_order(main_axis:&str)->&'static str{if main_axis=="x"{"ZXY"}else{"XZY"}}
pub fn fk_cutoffs(use_ik_toe:bool)->Option<(usize,usize)>{if use_ik_toe{Some((3,4))}else{None}}
/// Heel marker: first child of foot org that is unconnected, childless
/// and not a rig base bone; error when absent.
pub fn find_heel(children:&[(&str,bool,bool,bool)])->Result<&str,String>{
    children.iter().find(|(_,connect,has_children,is_base)|!connect&&!has_children&&!is_base)
        .map(|c|c.0).ok_or_else(||"Heel bone not found.".to_string())
}
pub fn derived(org:&str,kind:&str,suffix:&str)->String{
    let base=org.strip_prefix("ORG-").unwrap_or(org);
    match kind{"ctrl"=>format!("{}{}",base,suffix),"mch"=>format!("MCH-{}{}",base,suffix),_=>base.to_string()}
}
/// Roll MCH chain order (parenting order): rock2, rock1, roll2,
/// [roll3], roll1, result. IK input is the last, heel/toe output is
/// chain[-3] (roll2 without toe roll, roll3 with it).
pub fn roll_chain(foot:&str,toe:&str,heel:&str,use_toe_roll:bool)->Vec<String>{
    let mut out=vec![derived(heel,"mch","_rock2"),derived(heel,"mch","_rock1"),derived(heel,"mch","_roll2")];
    if use_toe_roll{out.push(derived(heel,"mch","_roll3"));}
    out.push(derived(heel,"mch","_roll1"));
    out.push(derived(foot,"mch","_roll"));
    let _=toe;out
}
pub fn heel_toe_output(chain:&[String])->Option<&String>{chain.get(chain.len().saturating_sub(3))}
/// Roll constraint plan: roll1 copies heel rotation (POSE); roll2
/// copies main-axis rotation (LOCAL) limited to -360deg on that axis;
/// rock bones copy Y rotation limited +360/-360 (swapped when the heel
/// direction dot main axis is negative).
pub fn roll_constraint_plan(main_axis:&str,direction:f64)->Vec<(&'static str,&'static str,&'static str)>{
    let axis=if main_axis=="x"{"x"}else{"z"};
    let (rock_a,rock_b)=if direction<0.0{("rock2","rock1")}else{("rock1","rock2")};
    vec![("roll1","COPY_ROTATION","POSE"),("roll2","COPY_ROTATION",axis),
         ("roll2","LIMIT_ROTATION",axis),(rock_a,"COPY_ROTATION","y"),
         (rock_b,"COPY_ROTATION","y"),(rock_a,"LIMIT_ROTATION","max_y"),
         (rock_b,"LIMIT_ROTATION","min_y")]
}
/// Toe-roll drivers on roll3 euler X/Z: max(0,v*i) on the main axis,
/// plain v*i on the other, i = Toe_Roll property.
pub fn toe_roll_expression(main_axis:&str,index:usize)->&'static str{
    match (main_axis,index){("x",0)=>"max(0,x*i)",(_,0)=>"x*i",("z",2)=>"max(0,z*i)",_=>"z*i"}
}
pub const TOE_ROLL_PROPERTY:&str="Toe_Roll";
/// Extra IK controls: heel always, ik_spin only for ANKLE_TOE;
/// tail IK control is ik_toe only when enabled.
pub fn extra_ik_controls(pivot:FootPivot,heel:&str,ik_spin:&str)->Vec<String>{
    let mut out=vec![heel.to_string()];
    if pivot==FootPivot::AnkleToe{out.push(ik_spin.to_string());}
    out
}
/// Generated snap-with-roll operators (script classes) and idname
/// prefixes; rig_id is appended at generation time.
pub const SNAP_REGISTER:&[&str]=&["POSE_OT_rigify_leg_roll_ik2fk","POSE_OT_rigify_leg_roll_ik2fk_bake"];
pub const SNAP_IDNAMES:&[&str]=&["pose.rigify_leg_roll_ik2fk_","pose.rigify_leg_roll_ik2fk_bake_"];
pub const SNAP_LABEL:&str="IK->FK With Roll";
/// Snap base properties: heel_control name, use_roll vector default
/// (true,true,false); euler MODES table for roll decoding.
pub const USE_ROLL_DEFAULT:[bool;3]=[true,true,false];
pub const SNAP_MODES:&[(&str,[usize;2],[usize;3])]=&[("ZXY",[0,2],[1,0,2]),("XZY",[2,0],[2,0,1])];
/// Toe_Roll recovery ratio clamp: min(1,max(0,ratio)), values <1e-5
/// snap to 0.
pub fn toe_roll_ratio(ratios:&[f64])->f64{
    let best=ratios.iter().cloned().fold(0.0f64,f64::max);
    let val=best.clamp(0.0,1.0);
    if val<1e-5{0.0}else{val}
}

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
