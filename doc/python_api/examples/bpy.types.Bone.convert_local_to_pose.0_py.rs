//! Set all pose bone matrices in one recursive walk.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Bone.convert_local_to_pose.0.py";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written-partial: bpy Bone.convert_local_to_pose matrix math (recursion/conversion over stand-ins)";
use std::collections::BTreeMap;
pub type Mat4=[[f64;4];4];
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
    [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn mul(a:&Mat4,b:&Mat4)->Mat4{ let mut out=[[0.0;4];4];
    for i in 0..4{ for j in 0..4{ for k in 0..4{ out[i][j]+=a[i][k]*b[k][j]; } } } out }
/// Stand-in conversion: pose = parent * local_basis; invert solves basis from
/// a target pose matrix relative to the parent (translation-level model).
pub fn convert_local_to_pose(matrix:&Mat4,matrix_local:&Mat4,
    parent_matrix:Option<&Mat4>,parent_matrix_local:Option<&Mat4>,invert:bool)->Mat4{
    let _=(matrix_local,parent_matrix_local);
    match (parent_matrix,invert){
        (Some(parent),false)=>mul(parent,matrix),
        (Some(parent),true)=>{ let mut out=*matrix;
            out[3][0]-=parent[3][0]; out[3][1]-=parent[3][1]; out[3][2]-=parent[3][2]; out }
        (None,_)=>*matrix } }
#[derive(Clone,Debug,PartialEq)] pub struct PoseBone{ pub name:String,
    pub matrix_local:Mat4, pub matrix_basis:Mat4, pub children:Vec<PoseBone> }
fn rec(pbone:&mut PoseBone,parent_matrix:Option<Mat4>,
    parent_local:Option<Mat4>,map:&BTreeMap<String,Mat4>){
    let matrix=if let Some(target)=map.get(&pbone.name){
        pbone.matrix_basis=convert_local_to_pose(target,&pbone.matrix_local,
            parent_matrix.as_ref(),parent_local.as_ref(),true);
        *target
    }else{ convert_local_to_pose(&pbone.matrix_basis,&pbone.matrix_local,
        parent_matrix.as_ref(),parent_local.as_ref(),false) };
    let local=pbone.matrix_local;
    for child in pbone.children.iter_mut(){ rec(child,Some(matrix),Some(local),map); } }
pub fn set_pose_matrices(roots:&mut [PoseBone],map:&BTreeMap<String,Mat4>){
    for root in roots.iter_mut(){ rec(root,None,None,map); } }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn recursive_assign(){ let mut child=PoseBone{name:"child".into(),
            matrix_local:IDENTITY,matrix_basis:IDENTITY,children:vec![]};
        child.matrix_basis[3][0]=1.0;
        let mut roots=vec![PoseBone{name:"root".into(),matrix_local:IDENTITY,
            matrix_basis:IDENTITY,children:vec![child]}];
        let mut map=BTreeMap::new(); let mut target=IDENTITY; target[3][0]=5.0;
        map.insert("root".to_string(),target);
        set_pose_matrices(&mut roots,&map);
        assert_eq!(roots[0].matrix_basis[3][0],5.0); } }
