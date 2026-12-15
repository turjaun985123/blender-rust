//! Bone Info: pose/rest transforms and bone properties by name.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_bone_info.cc";
pub const ORIGINAL_LINES: u32 = 409;
pub const STATUS: &str = "written-partial: armature/pose evaluation and compositor operation omitted; bone record lookup modeled";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SocketType { Float, Int, Bool, Vector, Color, Geometry, String, Object,
    Collection, Material, Image, Rotation, Matrix, Bundle, Closure, List, Grid, Menu, Dynamic }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction { Input, Output }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef { pub direction: Direction, pub socket_type: SocketType, pub name: &'static str }
pub type Vec3 = [f32; 3];
pub fn v_add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn v_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn v_scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn v_dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn v_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn v_len(a: Vec3) -> f32 { v_dot(a, a).sqrt() }
pub fn v_norm(a: Vec3) -> Vec3 { let l=v_len(a); if l>1e-8 { v_scale(a,1.0/l) } else { [0.0;3] } }
pub fn socket_named(name: &str, direction: Direction) -> Option<&'static SocketDef> {
    SOCKETS.iter().find(|s| s.name==name && s.direction==direction) }

pub const SOCKETS: &[SocketDef] = &[
    SocketDef { direction: Direction::Output, socket_type: SocketType::Matrix, name: "Pose" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Matrix, name: "Local Pose" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Matrix, name: "Transform Pose" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Matrix, name: "Rest Pose" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Float, name: "Rest Length" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::String, name: "Parent Name" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Bool, name: "Exists" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Float, name: "Envelope Distance" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Float, name: "Radius Head" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Float, name: "Radius Tail" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Object, name: "Armature" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::String, name: "Bone Name" },
];


pub const NODE_IDNAME:&str="GeometryNodeBoneInfo";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TransformSpace{ Original, Relative }
#[derive(Clone,Debug,PartialEq)]
pub struct Properties{ pub transform_space:TransformSpace }
impl Default for Properties{fn default()->Self{Self{transform_space:TransformSpace::Original}}}
pub type Mat4=[[f32;4];4];
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
    [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone,Debug,PartialEq)]
pub struct Bone{ pub name:String, pub parent_name:String, pub pose:Mat4,
    pub local_pose:Mat4, pub rest_pose:Mat4, pub rest_length:f32,
    pub envelope_distance:f32, pub radius_head:f32, pub radius_tail:f32 }
#[derive(Clone,Debug,PartialEq)]
pub struct BoneInfo{ pub pose:Mat4, pub local_pose:Mat4, pub transform_pose:Mat4,
    pub rest_pose:Mat4, pub rest_length:f32, pub parent_name:String, pub exists:bool,
    pub envelope_distance:f32, pub radius_head:f32, pub radius_tail:f32 }
impl Default for BoneInfo{fn default()->Self{Self{pose:IDENTITY,local_pose:IDENTITY,
    transform_pose:IDENTITY,rest_pose:IDENTITY,rest_length:0.0,parent_name:String::new(),
    exists:false,envelope_distance:0.0,radius_head:0.0,radius_tail:0.0}}}
/// Missing armature/bone yields identity transforms and exists=false.
/// Relative space reports the pose relative to rest (translation delta
/// modeled here); original space reports the pose as stored.
pub fn compute_bone_info(armature:Option<&[Bone]>, bone_name:&str,
    space:TransformSpace)->Result<BoneInfo,&'static str>{
    let bones=match armature{Some(b)=>b,None=>return Err("Object is not an armature")};
    let bone=match bones.iter().find(|b|b.name==bone_name){
        Some(b)=>b,None=>return Ok(BoneInfo::default())};
    let mut transform_pose=bone.pose;
    if space==TransformSpace::Relative{
        for i in 0..3{ transform_pose[i][3]-=bone.rest_pose[i][3]; } }
    Ok(BoneInfo{pose:bone.pose,local_pose:bone.local_pose,transform_pose,
        rest_pose:bone.rest_pose,rest_length:bone.rest_length,
        parent_name:bone.parent_name.clone(),exists:true,
        envelope_distance:bone.envelope_distance,radius_head:bone.radius_head,
        radius_tail:bone.radius_tail}) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn bone(){ let b=Bone{name:"spine".into(),parent_name:"hips".into(),
            pose:IDENTITY,local_pose:IDENTITY,rest_pose:IDENTITY,rest_length:0.5,
            envelope_distance:0.1,radius_head:0.02,radius_tail:0.01};
        let info=compute_bone_info(Some(&[b]),"spine",TransformSpace::Original).unwrap();
        assert!(info.exists); assert_eq!(info.parent_name,"hips");
        assert!(!compute_bone_info(Some(&[]),"x",TransformSpace::Original).unwrap().exists);
        assert!(compute_bone_info(None,"x",TransformSpace::Original).is_err()); }
}
