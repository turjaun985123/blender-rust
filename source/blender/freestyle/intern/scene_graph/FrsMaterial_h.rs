//! Freestyle scene graph: FrsMaterial header.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/FrsMaterial.h";
pub const ORIGINAL_LINES: u32 = 462;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrsMaterial { pub line:[f32;4], pub diffuse:[f32;4], pub specular:[f32;4], pub ambient:[f32;4], pub emission:[f32;4], pub shininess:f32, pub priority:i32 }
impl Default for FrsMaterial { fn default()->Self{ Self{line:[0.0,0.0,0.0,1.0],diffuse:[0.8,0.8,0.8,1.0],specular:[0.0,0.0,0.0,1.0],ambient:[0.2,0.2,0.2,1.0],emission:[0.0,0.0,0.0,1.0],shininess:0.0,priority:0} } }

impl FrsMaterial {
    pub fn new(line:[f32;4],diffuse:[f32;4],ambient:[f32;4],specular:[f32;4],emission:[f32;4],shininess:f32,priority:i32)->Self{Self{line,diffuse,specular,ambient,emission,shininess,priority}}
    pub fn line(&self)->[f32;4]{self.line} pub fn diffuse(&self)->[f32;4]{self.diffuse}
    pub fn specular(&self)->[f32;4]{self.specular} pub fn ambient(&self)->[f32;4]{self.ambient}
    pub fn emission(&self)->[f32;4]{self.emission} pub fn shininess(&self)->f32{self.shininess} pub fn priority(&self)->i32{self.priority}
    pub fn line_r(&self)->f32{self.line[0]} pub fn line_g(&self)->f32{self.line[1]} pub fn line_b(&self)->f32{self.line[2]} pub fn line_a(&self)->f32{self.line[3]}
    pub fn diffuse_r(&self)->f32{self.diffuse[0]} pub fn diffuse_g(&self)->f32{self.diffuse[1]} pub fn diffuse_b(&self)->f32{self.diffuse[2]} pub fn diffuse_a(&self)->f32{self.diffuse[3]}
    pub fn specular_r(&self)->f32{self.specular[0]} pub fn specular_g(&self)->f32{self.specular[1]} pub fn specular_b(&self)->f32{self.specular[2]} pub fn specular_a(&self)->f32{self.specular[3]}
    pub fn ambient_r(&self)->f32{self.ambient[0]} pub fn ambient_g(&self)->f32{self.ambient[1]} pub fn ambient_b(&self)->f32{self.ambient[2]} pub fn ambient_a(&self)->f32{self.ambient[3]}
    pub fn emission_r(&self)->f32{self.emission[0]} pub fn emission_g(&self)->f32{self.emission[1]} pub fn emission_b(&self)->f32{self.emission[2]} pub fn emission_a(&self)->f32{self.emission[3]}
    pub fn set_line(&mut self,r:f32,g:f32,b:f32,a:f32){self.line=[r,g,b,a];}
    pub fn set_diffuse(&mut self,r:f32,g:f32,b:f32,a:f32){self.diffuse=[r,g,b,a];}
    pub fn set_specular(&mut self,r:f32,g:f32,b:f32,a:f32){self.specular=[r,g,b,a];}
    pub fn set_ambient(&mut self,r:f32,g:f32,b:f32,a:f32){self.ambient=[r,g,b,a];}
    pub fn set_emission(&mut self,r:f32,g:f32,b:f32,a:f32){self.emission=[r,g,b,a];}
    pub fn set_shininess(&mut self,s:f32){self.shininess=s;} pub fn set_priority(&mut self,p:i32){self.priority=p;}
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let m=FrsMaterial::default(); assert_eq!(m.diffuse(),[0.8,0.8,0.8,1.0]); assert_eq!(m.ambient_r(),0.2); assert_eq!(m.line_a(),1.0); }
}
