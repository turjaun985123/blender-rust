//! Altering mesh data from frame_change_pre handler.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.app.handlers.2.py";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written-partial: bpy data/object mesh rebuild and render threading (geometry logic over stand-ins)";
pub const OBJECT_NAME:&str="The Object";
pub fn triangle(frame_current:i32)->([(f64,f64,f64);3],[(usize,usize,usize);1]){
    let z=frame_current as f64*0.1;
    ([(-1.0,-1.0,z),(1.0,-1.0,z),(0.0,1.0,z)],[(0,1,2)]) }
#[derive(Clone,Debug,Default,PartialEq)] pub struct Mesh{ pub vertices:Vec<(f64,f64,f64)>,
    pub triangles:Vec<(usize,usize,usize)> }
pub fn frame_change_pre(frame_current:i32,mesh:&mut Mesh)->Vec<&'static str>{
    let (verts,tris)=triangle(frame_current);
    mesh.vertices.clear(); mesh.triangles.clear(); // clear_geometry()
    mesh.vertices.extend(verts); mesh.triangles.extend(tris); // from_pydata(v,[],t)
    vec!["clear_geometry","from_pydata"] }
pub const WARNING:&str="lock interface when rendering: handler thread vs viewport thread";
#[cfg(test)] mod tests{ use super::*;
    #[test] fn shifts_with_frame(){ let mut m=Mesh::default();
        frame_change_pre(10,&mut m); assert_eq!(m.vertices[2],(0.0,1.0,1.0));
        assert_eq!(m.triangles,vec![(0,1,2)]); } }
