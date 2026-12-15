//! Print polygon vertices and UVs via loops.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Mesh.0.py";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written-partial: bpy Mesh polygons/loops/uv_layers access (iteration logic over stand-ins)";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Polygon{ pub index:usize,
    pub loop_start:usize, pub loop_total:usize }
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Loop{ pub vertex_index:usize, pub uv:[f64;2] }
pub fn polygon_lines(polygons:&[Polygon],loops:&[Loop])->Vec<String>{
    let mut lines=Vec::new();
    for poly in polygons{
        lines.push(format!("Polygon index: {}, length: {}",poly.index,poly.loop_total));
        for loop_index in poly.loop_start..poly.loop_start+poly.loop_total{
            lines.push(format!("    Vertex: {}",loops[loop_index].vertex_index));
            lines.push(format!("    UV: {:?}",loops[loop_index].uv)); } }
    lines }
pub const ARRAYS:[&str;4]=["vertices","edges","loops","polygons"];
#[cfg(test)] mod tests{ use super::*;
    #[test] fn loops(){ let polys=[Polygon{index:0,loop_start:0,loop_total:2}];
        let loops=[Loop{vertex_index:0,uv:[0.0,0.0]},Loop{vertex_index:1,uv:[1.0,0.0]}];
        let lines=polygon_lines(&polys,&loops);
        assert_eq!(lines.len(),5); assert!(lines[1].contains("Vertex: 0")); } }
