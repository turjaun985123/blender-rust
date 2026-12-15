//! face.skin_jaw: jaw/mouth rig arranging lip child chains into layered mouth loops with lock/mouth MCH chains.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/face/skin_jaw.py";
pub const ORIGINAL_LINES:u32=880;
pub const STATUS:&str="written-partial: bpy/skin-node graph, mouth-space matrices, constraints and widgets";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("Rig",&["BaseSkinRig"])];
pub const PARAMETERS:&[Param]=&[
    Param{name:"jaw_mouth_influence",kind:"FloatProperty",ui_name:"Bottom Lip Influence",default:"0.5",description:"Influence of the jaw on the bottom lip chains",items:"",min:"0",max:"1"},
    Param{name:"jaw_locked_influence",kind:"FloatProperty",ui_name:"Locked Influence",default:"0.2",description:"Influence of the jaw on the locked mouth",items:"",min:"0",max:"1"},
    Param{name:"jaw_secondary_influence",kind:"FloatProperty",ui_name:"Secondary Influence Falloff",default:"0.5",description:"Reduction factor for each level of secondary mouth loops",items:"",min:"0",max:"1"},
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[("jaw_mouth_influence","",""),("jaw_locked_influence","",""),("jaw_secondary_influence","","")];
const DELEGATED_TABLE:&[(&str,&str)]=&[];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("Rig","find_org_bones",""),("Rig","initialize",""),("Rig","get_mouth_orientation",""),("Rig","is_corner_node",""),("Rig","init_child_chains",""),("Rig","arrange_child_chains",""),("Rig","position_mouth_bone",""),("Rig","get_node_parent_bones",""),("Rig","get_parent_for_name",""),("Rig","get_child_chain_parent",""),("Rig","build_control_node_parent",""),("Rig","make_master_control","stage.generate_bones"),("Rig","configure_master_control","stage.configure_bones"),("Rig","make_master_control_widget","stage.generate_widgets"),("Rig","make_mouth_control","stage.generate_bones"),("Rig","parent_mouth_control","stage.parent_bones"),("Rig","configure_mouth_control","stage.configure_bones"),("Rig","make_mouth_control_widget","stage.generate_widgets"),("Rig","make_mch_lock_bones","stage.generate_bones"),("Rig","make_mch_top_bone",""),("Rig","make_mch_bottom_bone",""),("Rig","make_mch_middle_bone",""),("Rig","parent_mch_lock_bones","stage.parent_bones"),("Rig","configure_mch_lock_bones","stage.configure_bones"),("Rig","rig_mch_track_bones","stage.rig_bones"),("Rig","make_mch_mouth_bones","stage.generate_bones"),("Rig","make_mch_mouth_bone",""),("Rig","make_mch_mouth_inout_bone",""),("Rig","parent_mch_mouth_bones","stage.parent_bones"),("Rig","rig_mch_mouth_bones","stage.rig_bones"),("Rig","rig_mch_mouth_layer_bone",""),("Rig","parent_org_chain","stage.parent_bones"),("Rig","make_deform_bone","stage.generate_bones"),("Rig","parent_deform_chain","stage.parent_bones"),("Rig","add_parameters",""),("Rig","parameters_ui",""),("","create_sample","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
    SampleBone{name:"jaw",head:[0.0,0.0,0.0],tail:[0.0,-0.0585,-0.0489],roll:0.0,connect:false,parent:"",rigify_type:"face.skin_jaw",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"teeth.T",head:[0.0,-0.0589,0.008],tail:[0.0,-0.0283,0.008],roll:0.0,connect:false,parent:"",rigify_type:"basic.super_copy",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip.T.L",head:[-0.0,-0.0684,0.003],tail:[0.0105,-0.0655,0.0033],roll:-0.0,connect:false,parent:"jaw",rigify_type:"skin.stretchy_chain",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip.B.L",head:[-0.0,-0.0655,-0.0078],tail:[0.0107,-0.0625,-0.0053],roll:-0.0551,connect:false,parent:"jaw",rigify_type:"skin.stretchy_chain",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip.T.R",head:[0.0,-0.0684,0.003],tail:[-0.0105,-0.0655,0.0033],roll:0.0,connect:false,parent:"jaw",rigify_type:"skin.stretchy_chain",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip.B.R",head:[0.0,-0.0655,-0.0078],tail:[-0.0107,-0.0625,-0.0053],roll:0.0551,connect:false,parent:"jaw",rigify_type:"skin.stretchy_chain",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"teeth.B",head:[0.0,-0.0543,-0.0136],tail:[0.0,-0.0237,-0.0136],roll:0.0,connect:false,parent:"jaw",rigify_type:"basic.super_copy",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip1.T.L",head:[0.0105,-0.0655,0.0033],tail:[0.0193,-0.0586,0.0007],roll:-0.0257,connect:true,parent:"lip.T.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip1.B.L",head:[0.0107,-0.0625,-0.0053],tail:[0.0194,-0.0573,-0.0029],roll:0.0716,connect:true,parent:"lip.B.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip1.T.R",head:[-0.0105,-0.0655,0.0033],tail:[-0.0193,-0.0586,0.0007],roll:0.0257,connect:true,parent:"lip.T.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip1.B.R",head:[-0.0107,-0.0625,-0.0053],tail:[-0.0194,-0.0573,-0.0029],roll:-0.0716,connect:true,parent:"lip.B.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip2.T.L",head:[0.0193,-0.0586,0.0007],tail:[0.0236,-0.0539,-0.0014],roll:0.0324,connect:true,parent:"lip1.T.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip2.B.L",head:[0.0194,-0.0573,-0.0029],tail:[0.0236,-0.0539,-0.0014],roll:0.0467,connect:true,parent:"lip1.B.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip2.T.R",head:[-0.0193,-0.0586,0.0007],tail:[-0.0236,-0.0539,-0.0014],roll:-0.0324,connect:true,parent:"lip1.T.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip2.B.R",head:[-0.0194,-0.0573,-0.0029],tail:[-0.0236,-0.0539,-0.0014],roll:-0.0467,connect:true,parent:"lip1.B.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
];
const SAMPLE_ASSIGNMENTS_TABLE:&[(&str,&str,&str)]=&[("teeth.T","rigify_parameters.make_deform","False"),("teeth.T","rigify_parameters.super_copy_widget_type","'teeth'"),("lip.T.L","rigify_parameters.bbones","3"),("lip.T.L","rigify_parameters.skin_chain_falloff_spherical","[True, False, True]"),("lip.T.L","rigify_parameters.skin_chain_falloff","[0.5, 1.0, -0.5]"),("lip.T.L","rigify_parameters.skin_chain_connect_mirror","[True, False]"),("lip.B.L","rigify_parameters.bbones","3"),("lip.B.L","rigify_parameters.skin_chain_falloff_spherical","[True, False, True]"),("lip.B.L","rigify_parameters.skin_chain_falloff","[0.5, 1.0, -0.5]"),("lip.B.L","rigify_parameters.skin_chain_connect_mirror","[True, False]"),("lip.T.R","rigify_parameters.bbones","3"),("lip.T.R","rigify_parameters.skin_chain_falloff_spherical","[True, False, True]"),("lip.T.R","rigify_parameters.skin_chain_falloff","[0.5, 1.0, -0.5]"),("lip.T.R","rigify_parameters.skin_chain_connect_mirror","[True, False]"),("lip.B.R","rigify_parameters.bbones","3"),("lip.B.R","rigify_parameters.skin_chain_falloff_spherical","[True, False, True]"),("lip.B.R","rigify_parameters.skin_chain_falloff","[0.5, 1.0, -0.5]"),("lip.B.R","rigify_parameters.skin_chain_connect_mirror","[True, False]"),("teeth.B","rigify_parameters.super_copy_widget_type","'teeth'"),("teeth.B","rigify_parameters.make_deform","False")];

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


#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Corner{Left,Right,Top,Bottom}
/// is_corner_node(): T+B siblings => L/R corner (left if any LEFT),
/// L+R siblings => T/B corner (top if any TOP), else not a corner.
pub fn classify_corner(has_top:bool,has_bottom:bool,has_left:bool,has_right:bool)->Option<Corner>{
    if has_top&&has_bottom{Some(if has_left{Corner::Left}else{Corner::Right})}
    else if has_left&&has_right{Some(if has_top{Corner::Top}else{Corner::Bottom})}
    else{None}
}
/// arrange_child_chains() validation: every corner kind present, equal
/// counts (= layer count), no L/R or T/B chain sharing, left corners on
/// the left_sign side of mouth space.
pub fn validate_corners(counts:[usize;4])->Result<usize,String>{
    if counts.iter().any(|c|*c==0){return Err("Could not find all mouth corners".to_string());}
    if counts.iter().any(|c|*c!=counts[2]){
        return Err(format!("Mouth corner counts differ: {:?} vs {}",counts,counts[2]));
    }
    Ok(counts[2])
}
pub fn mouth_center(inner_top:[f64;3],inner_bottom:[f64;3])->[f64;3]{
    [(inner_top[0]+inner_bottom[0])/2.0,(inner_top[1]+inner_bottom[1])/2.0,(inner_top[2]+inner_bottom[2])/2.0]
}
pub fn layer_width(left:[f64;3],right:[f64;3])->f64{
    let d=[left[0]-right[0],left[1]-right[1],left[2]-right[2]];
    (d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt()
}
pub fn derived(org:&str,kind:&str,suffix:&str)->String{
    let base=org.strip_prefix("ORG-").unwrap_or(org);
    match kind{"ctrl"=>format!("{}{}",base,suffix),"mch"=>format!("MCH-{}{}",base,suffix),
        "def"=>format!("DEF-{}{}",base,suffix),_=>base.to_string()}
}
/// MCH lock chain scales: lock 1/2, top 1/4, bottom 1/3, middle 2/3,
/// one top/bottom/middle per mouth layer.
pub fn lock_chain_scales()->[(&'static str,f64);4]{
    [("_lock",0.5),("_top",0.25),("_bottom",1.0/3.0),("_middle",2.0/3.0)]
}
/// Outer-layer influence decay: secondary^(1+i) for lock-chain copies,
/// secondary^i for mouth-layer location/rotation fade.
pub fn lock_layer_influence(secondary:f64,i:usize)->f64{secondary.powi(1+i as i32)}
pub fn mouth_layer_influence(secondary:f64,i:usize)->f64{secondary.powi(i as i32)}
/// Middle bones copy bottom with fixed 0.5 influence; innermost top and
/// bottom additionally copy the lock bone driven by mouth_lock.
pub const MIDDLE_INFLUENCE:f64=0.5;
pub const MOUTH_LOCK_PROPERTY:&str="mouth_lock";

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
