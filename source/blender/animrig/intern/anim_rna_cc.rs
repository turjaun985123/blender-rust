//! Rust port of upstream Blender file `source/blender/animrig/intern/anim_rna.cc` (self-contained stand-ins; no module wiring).
pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/anim_rna.cc";
pub const ORIGINAL_LINES: u32 = 362;
pub const STATUS: &str = "written-partial: RNA pointer/IDProperty traversal over property records";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RotationMode{AxisAngle=0,Quaternion=1,Xyz=2,Xzy=3,Yxz=4,Yzx=5,Zxy=6,Zyx=7}
impl RotationMode{pub fn path(&self)->&'static str{match self{
    Self::AxisAngle=>"rotation_axis_angle",Self::Quaternion=>"rotation_quaternion",
    _=>"rotation_euler"}}
    pub fn component_count(&self)->usize{match self{
        Self::AxisAngle=>4,Self::Quaternion=>4,_=>3}} }
pub fn escape_rna_name(name:&str)->String{name.replace('\\',"\\\\").replace('"',"\\\"")}
pub fn unescape_rna_name(name:&str)->String{
    let mut out=String::new(); let mut chars=name.chars();
    while let Some(c)=chars.next(){ if c=='\\'{ if let Some(n)=chars.next(){out.push(n);} }
        else{out.push(c);} } out }
pub fn get_pose_bone_rna_path(bone_name:&str)->String{
    format!("pose.bones[\"{}\"]",escape_rna_name(bone_name)) }
fn quoted_name_after<'a>(path:&'a str,prefix:&str)->Option<String>{
    let rest=path.strip_prefix(prefix)?;
    let mut name=String::new(); let mut chars=rest.chars();
    while let Some(c)=chars.next(){
        if c=='\\'{name.push(chars.next()?);}
        else if c=='"'{return Some(name);}
        else{name.push(c);} }
    None }
pub fn pose_bone_name_from_rna_path(path:&str)->Option<String>{
    quoted_name_after(path,"pose.bones[\"") }
pub fn shape_key_name_from_rna_path(path:&str)->Option<String>{
    quoted_name_after(path,"key_blocks[\"")
        .or_else(||quoted_name_after(path,"data.shape_keys.key_blocks[\"")) }
pub fn get_rotation_mode_path(mode:RotationMode)->&'static str{mode.path()}
pub fn get_rotation_mode_from_path(path:&str)->Option<RotationMode>{
    let leaf=path.rsplit('.').next().unwrap_or(path);
    match leaf{"rotation_axis_angle"=>Some(RotationMode::AxisAngle),
        "rotation_quaternion"=>Some(RotationMode::Quaternion),
        "rotation_euler"=>Some(RotationMode::Xyz),_=>None} }
pub fn is_rotation_path(path:&str)->bool{get_rotation_mode_from_path(path).is_some()}
#[derive(Clone,Debug,PartialEq)]
pub struct RnaProperty{pub name:String,pub prop_type:String,pub values:Vec<f32>,
    pub is_array:bool,pub animatable:bool}
pub fn get_rna_values(prop:&RnaProperty)->Vec<f32>{prop.values.clone()}
pub fn rna_property_get_as_float(prop:&RnaProperty)->Vec<f32>{
    match prop.prop_type.as_str(){
        "BOOLEAN"|"INT"|"FLOAT"=>prop.values.clone(),_=>Vec::new()} }
pub fn rna_property_set_as_float(prop:&mut RnaProperty,values:&[f32]){
    if !matches!(prop.prop_type.as_str(),"BOOLEAN"|"INT"|"FLOAT"){return;}
    if prop.is_array{ for (dst,src) in prop.values.iter_mut().zip(values){*dst=*src;} }
    else if let (Some(dst),Some(src))=(prop.values.first_mut(),values.first()){*dst=*src;} }
#[derive(Clone,Debug,PartialEq)]
pub struct IdProperty{pub name:String,pub prop_type:String,pub animatable:bool,
    pub subtype:String}
pub fn get_keyable_id_property_paths(ptr_type:&str,props:&[IdProperty])->Vec<String>{
    if !matches!(ptr_type,"Object"|"PoseBone"|"ID"){return Vec::new();}
    props.iter().filter(|p|p.animatable
            &&matches!(p.prop_type.as_str(),"FLOAT"|"INT"|"BOOLEAN"))
        .map(|p|format!("[\"{}\"]",escape_rna_name(&p.name))).collect() }
pub fn get_rotation_mode_from_rna_pointer(struct_name:&str,mode:Option<RotationMode>)
    ->Option<RotationMode>{
    if matches!(struct_name,"Object"|"PoseBone"){mode}else{None} }

pub fn get_rna_values_typed(prop_type:&str,values:&[f32])->Vec<f32>{
    match prop_type{"BOOLEAN"=>values.iter()
            .map(|v|if *v!=0.0{1.0}else{0.0}).collect(),
        "INT"=>values.iter().map(|v|v.round()).collect(),
        _=>values.to_vec()} }
pub fn is_idproperty_keyable(prop:&IdProperty,ptr_type:&str)->bool{
    if !prop.animatable{return false;}
    if !matches!(prop.prop_type.as_str(),"FLOAT"|"INT"|"BOOLEAN"){return false;}
    // Pointer/array ID properties are not keyable through this path.
    matches!(ptr_type,"Object"|"PoseBone"|"ID"|"Material"|"World") }
pub fn get_keyable_id_property_paths_full(ptr_type:&str,props:&[IdProperty])->Vec<String>{
    props.iter().filter(|p|is_idproperty_keyable(p,ptr_type))
        .map(|p|format!("[\"{}\"]",escape_rna_name(&p.name))).collect() }
pub fn rna_property_get_as_float_full(prop:&RnaProperty)->Vec<f32>{
    get_rna_values_typed(&prop.prop_type,&rna_property_get_as_float(prop)) }
pub fn rotation_mode_component_count(mode:RotationMode)->usize{mode.component_count()}
#[cfg(test)] mod tests{use super::*;
    #[test] fn values_and_keyable(){
        assert_eq!(get_rna_values_typed("BOOLEAN",&[0.0,2.0]),vec![0.0,1.0]);
        let props=vec![IdProperty{name:"speed".into(),prop_type:"FLOAT".into(),
                animatable:true,subtype:String::new()},
            IdProperty{name:"label".into(),prop_type:"STRING".into(),
                animatable:true,subtype:String::new()}];
        assert_eq!(get_keyable_id_property_paths_full("Object",&props),
            vec!["[\"speed\"]"]);}
    #[test] fn pose_bone_and_shape_key_paths(){
        assert_eq!(pose_bone_name_from_rna_path(
            "pose.bones[\"Root\"].rotation_euler").unwrap(),"Root");
        assert_eq!(shape_key_name_from_rna_path(
            "key_blocks[\"Smile\"].value").unwrap(),"Smile");}
}

