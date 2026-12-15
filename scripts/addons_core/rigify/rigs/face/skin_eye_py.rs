//! face.skin_eye: eyeball rig with eyelid child chains, corner space, lid-follow and eye cluster control.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/face/skin_eye.py";
pub const ORIGINAL_LINES:u32=843;
pub const STATUS:&str="written-partial: bpy/skin-node graph, matrix geometry, constraints/drivers and widget meshes";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("Rig",&["BaseSkinRig"]),("EyelidChainPatch",&["RigComponent"]),("EyeClusterControl",&["RigComponent"])];
pub const PARAMETERS:&[Param]=&[
    Param{name:"make_deform",kind:"BoolProperty",ui_name:"Deform",default:"True",description:"Create a deform bone for the copy",items:"",min:"''",max:"''"},
    Param{name:"eyelid_detach_option",kind:"BoolProperty",ui_name:"Eyelid Detach Option",default:"False",description:"Create an option to detach eyelids from the eye surface",items:"",min:"''",max:"''"},
    Param{name:"eyelid_follow_split",kind:"BoolProperty",ui_name:"Split Eyelid Follow Slider",default:"False",description:"Create separate eyelid follow influence sliders for X and Z",items:"",min:"''",max:"''"},
    Param{name:"eyelid_follow_default",kind:"FloatVectorProperty",ui_name:"Eyelids Follow Default",default:"(0.2, 0.7)",description:"Default setting for the Eyelids Follow sliders (X and Z)",items:"",min:"0",max:"1"},
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[("make_deform","Eyeball And Iris Deforms",""),("eyelid_detach_option","",""),("eyelid_follow_split","",""),("eyelid_follow_default","Follow X","0"),("eyelid_follow_default","Follow Z","1")];
const DELEGATED_TABLE:&[(&str,&str)]=&[];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("Rig","find_org_bones",""),("Rig","initialize",""),("Rig","create_cluster_control",""),("Rig","is_eye_control_node",""),("Rig","is_eye_corner_node",""),("Rig","init_eye_corner_space",""),("Rig","get_eye_corner_angle",""),("Rig","get_master_control_position",""),("Rig","get_lid_follow_influence",""),("Rig","init_child_chains",""),("Rig","patch_chain",""),("Rig","extend_control_node_parent",""),("Rig","extend_mid_node_parent",""),("Rig","extend_control_node_rig",""),("Rig","configure_script_panels","stage.configure_bones"),("Rig","add_custom_properties",""),("Rig","add_ui_sliders",""),("Rig","make_master_control","stage.generate_bones"),("Rig","configure_master_control","stage.configure_bones"),("Rig","make_master_control_widget","stage.generate_widgets"),("Rig","make_mch_track_bones","stage.generate_bones"),("Rig","parent_mch_track_bones","stage.parent_bones"),("Rig","rig_mch_track_bones","stage.rig_bones"),("Rig","parent_org_chain","stage.parent_bones"),("Rig","make_deform_bone","stage.generate_bones"),("Rig","parent_deform_chain","stage.parent_bones"),("Rig","rig_deform_chain","stage.rig_bones"),("Rig","add_parameters",""),("Rig","parameters_ui",""),("EyelidChainPatch","__init__",""),("EyelidChainPatch","align_bone",""),("EyelidChainPatch","prepare_bones",""),("EyelidChainPatch","generate_bones",""),("EyelidChainPatch","rig_bones",""),("EyeClusterControl","__init__",""),("EyeClusterControl","find_cluster_rigs",""),("EyeClusterControl","find_cluster_position",""),("EyeClusterControl","project_rig_control",""),("EyeClusterControl","get_common_rig_name",""),("EyeClusterControl","get_rig_control_matrix",""),("EyeClusterControl","get_master_control_layers",""),("EyeClusterControl","get_all_rig_control_bones",""),("EyeClusterControl","initialize",""),("EyeClusterControl","generate_bones",""),("EyeClusterControl","make_master_control",""),("EyeClusterControl","make_child_control",""),("EyeClusterControl","build_parent_switch",""),("EyeClusterControl","parent_bones",""),("EyeClusterControl","configure_bones",""),("EyeClusterControl","generate_widgets",""),("","create_eye_widget",""),("","create_eye_cluster_widget",""),("","create_sample","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
    SampleBone{name:"eye.L",head:[0.0,0.0,0.0],tail:[0.0,-0.0125,0.0],roll:0.0,connect:false,parent:"",rigify_type:"face.skin_eye",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid1.T.L",head:[0.0155,-0.0006,-0.0003],tail:[0.0114,-0.0099,0.0029],roll:2.9453,connect:false,parent:"eye.L",rigify_type:"skin.stretchy_chain",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid1.B.L",head:[0.0155,-0.0006,-0.0003],tail:[0.0112,-0.0095,-0.0039],roll:-0.0621,connect:false,parent:"eye.L",rigify_type:"skin.stretchy_chain",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid2.T.L",head:[0.0114,-0.0099,0.0029],tail:[0.0034,-0.0149,0.004],roll:2.107,connect:true,parent:"lid1.T.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid2.B.L",head:[0.0112,-0.0095,-0.0039],tail:[0.0029,-0.014,-0.0057],roll:0.8337,connect:true,parent:"lid1.B.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid3.T.L",head:[0.0034,-0.0149,0.004],tail:[-0.0046,-0.0157,0.0026],roll:1.7002,connect:true,parent:"lid2.T.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid3.B.L",head:[0.0029,-0.014,-0.0057],tail:[-0.0041,-0.0145,-0.0057],roll:1.0671,connect:true,parent:"lid2.B.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid4.T.L",head:[-0.0046,-0.0157,0.0026],tail:[-0.0123,-0.014,-0.0049],roll:1.085,connect:true,parent:"lid3.T.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid4.B.L",head:[-0.0041,-0.0145,-0.0057],tail:[-0.0123,-0.014,-0.0049],roll:1.1667,connect:true,parent:"lid3.B.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
];
const SAMPLE_ASSIGNMENTS_TABLE:&[(&str,&str,&str)]=&[("lid1.T.L","rigify_parameters.skin_chain_pivot_pos","2"),("lid1.T.L","rigify_parameters.bbones","5"),("lid1.T.L","rigify_parameters.skin_chain_connect_mirror","[False, False]"),("lid1.B.L","rigify_parameters.skin_chain_pivot_pos","2"),("lid1.B.L","rigify_parameters.bbones","5"),("lid1.B.L","rigify_parameters.skin_chain_connect_mirror","[False, False]")];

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


/// Eyelid follow influence from signed corner-space angle: quadratic
/// falloff from eye axis (angle 0, influence 1) to either corner
/// (influence 0); outside the corner range it is 0.
pub fn lid_follow_influence(angle:f64,angle_min:f64,angle_max:f64)->f64{
    if angle_min<angle&&angle<0.0{1.0-(angle/angle_min).min(1.0).powi(2)}
    else if 0.0<angle&&angle<angle_max{1.0-(angle/angle_max).min(1.0).powi(2)}
    else if angle==0.0{1.0}else{0.0}
}
/// Corner-space validation: exactly 2 corners and the eye axis angle 0
/// must lie inside their signed angle range.
pub fn validate_corners(corner_count:usize,angle_min:f64,angle_max:f64)->Result<(),String>{
    if corner_count!=2{return Err(format!("Expected 2 eye corners, but found {}",corner_count));}
    if !(angle_min<=0.0&&0.0<=angle_max){
        return Err(format!("Bad relative angles of eye corners: {}..{}",angle_min.to_degrees(),angle_max.to_degrees()));
    }
    Ok(())
}
/// A corner node merges TOP and BOTTOM sibling chains.
pub fn is_corner(has_top:bool,has_bottom:bool)->bool{has_top&&has_bottom}
pub fn derived(org:&str,kind:&str,suffix:&str)->String{
    let base=org.strip_prefix("ORG-").unwrap_or(org);
    match kind{"ctrl"=>format!("{}{}",base,suffix),"mch"=>format!("MCH-{}{}",base,suffix),
        "def"=>format!("DEF-{}{}",base,suffix),_=>base.to_string()}
}
/// Generated bone set: ctrl master/target, mch master/track (1/4 scale
/// at org tail), deform master (3/2) plus eye/iris (1/2) if make_deform.
pub fn generated_bones(org:&str,make_deform:bool)->Vec<String>{
    let mut out=vec![derived(org,"ctrl","_master"),derived(org,"mch",""),derived(org,"mch","_track"),derived(org,"def","_master")];
    if make_deform{out.push(derived(org,"def",""));out.push(derived(org,"def","_iris"));}
    out
}
/// Track rigging: mch.master DAMPED_TRACK to target; mch.track copies
/// location X and Z separately (head_tail=1, custom space = org) with
/// lid_follow drivers, split or scaled by eyelid_follow_default.
#[derive(Debug,Clone,Copy,PartialEq)]
pub enum FollowDriver{Split(usize),Scaled(f64)}
pub fn follow_drivers(split:bool,defaults:[f64;2])->(FollowDriver,FollowDriver){
    if split{(FollowDriver::Split(0),FollowDriver::Split(1))}
    else{(FollowDriver::Scaled(defaults[0]),FollowDriver::Scaled(defaults[1]))}
}
/// Custom properties on the target control.
pub fn custom_properties(split:bool,detach:bool)->Vec<(&'static str,&'static str)>{
    let mut out=vec![("lid_follow",if split{"[x,z]"}else{"1.0"})];
    if detach{out.push(("lid_attach","1.0"));}
    out
}
/// Cluster control: common name strips differing side suffix; child
/// controls are plain ctrl names, master gets _common suffix.
pub fn cluster_master_name(common:&str)->String{format!("{}_common",common)}
pub const MASTER_WIDGET_RADIUS:f64=1.0;
pub const MASTER_WIDGET_HEAD_TAIL:f64=0.25;

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
