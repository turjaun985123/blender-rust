//! Freestyle scene graph: ScenePrettyPrinter header.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/ScenePrettyPrinter.h";
pub const ORIGINAL_LINES: u32 = 85;
pub const STATUS: &str = "written";


#[derive(Clone, Debug, Default, PartialEq)] pub struct ScenePrettyPrinter{pub indent:usize,pub output:String}
impl ScenePrettyPrinter{pub fn new()->Self{Self::default()}
 fn line(&mut self,label:&str){self.output.push_str(&"  ".repeat(self.indent)); self.output.push_str(label); self.output.push('\n');}
 pub fn begin_scene(&mut self){self.line("Scene");}
 pub fn end_scene(&mut self){self.line("/Scene");}
 pub fn visit_before(&mut self,kind:&str){self.line(kind); self.indent+=1;}
 pub fn visit_after(&mut self,kind:&str){self.indent=self.indent.saturating_sub(1); self.line(&format!("/{kind}"));}
 pub fn visit_node_shape_before(&mut self){self.visit_before("NodeShape");}
 pub fn visit_node_shape_after(&mut self){self.visit_after("NodeShape");}
 pub fn visit_node_group_before(&mut self){self.visit_before("NodeGroup");}
 pub fn visit_node_group_after(&mut self){self.visit_after("NodeGroup");}
 pub fn visit_node_drawing_style_before(&mut self){self.visit_before("NodeDrawingStyle");}
 pub fn visit_node_drawing_style_after(&mut self){self.visit_after("NodeDrawingStyle");}
 pub fn visit_node_transform_before(&mut self){self.visit_before("NodeTransform");}
 pub fn visit_node_transform_after(&mut self){self.visit_after("NodeTransform");}
 pub fn visit_indexed_face_set(&mut self,vertex_count:usize,face_count:usize){self.line(&format!("IndexedFaceSet vertices={vertex_count} faces={face_count}"));}
 pub fn visit(&mut self,kind:&str){self.line(kind);}
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut p=ScenePrettyPrinter::new(); p.visit_node_group_before(); p.visit_indexed_face_set(3,1); p.visit_node_group_after(); assert!(p.output.contains("  IndexedFaceSet")); }
}
