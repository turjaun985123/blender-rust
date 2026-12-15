//! Rust port of upstream Blender file `source/blender/animrig/intern/anim_rna_test.cc` (self-contained stand-ins; no module wiring).
pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/anim_rna_test.cc";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written-partial: gtest fixtures replaced by direct path checks";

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

#[cfg(test)] mod tests{use super::*;
    #[test] fn is_rotation_path_cases(){
        assert!(is_rotation_path("rotation_euler"));
        assert!(is_rotation_path("pose.bones[\"Root\"].rotation_quaternion"));
        assert!(is_rotation_path("rotation_axis_angle"));
        assert!(!is_rotation_path("location"));
        assert!(!is_rotation_path("pose.bones[\"Root\"].scale"));}
    #[test] fn rotation_mode_from_path_cases(){
        assert_eq!(get_rotation_mode_from_path("rotation_euler"),
            Some(RotationMode::Xyz));
        assert_eq!(get_rotation_mode_from_path("rotation_quaternion"),
            Some(RotationMode::Quaternion));
        assert_eq!(get_rotation_mode_from_path("rotation_axis_angle"),
            Some(RotationMode::AxisAngle));
        assert_eq!(get_rotation_mode_from_path("location"),None);}
}

