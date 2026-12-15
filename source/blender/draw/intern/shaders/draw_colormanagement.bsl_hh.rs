//! Rust equivalent of upstream `source/blender/draw/intern/shaders/draw_colormanagement.bsl.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_colormanagement.bsl.hh";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderStage{Vertex,Fragment,Compute,Library}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Access{Read,Write,ReadWrite}
#[derive(Clone,Debug)]
pub struct Binding{pub slot:i32,pub kind:&'static str,pub name:&'static str,
                   pub access:Access}
#[derive(Clone,Debug)]
pub struct Pipeline{pub name:&'static str,pub stages:&'static [ShaderStage],
                    pub local_size:Option<[u32;3]>}

pub const STAGE: ShaderStage = ShaderStage::Library;
pub const BINDINGS: &[Binding] = &[
    Binding{slot:0,kind:"sampler2D",name:"tex",access:Access::Read},
];
pub const SHADER_SOURCE: &str = r#"
float linearrgb_to_srgb(float c) {
  if (c < 0.0031308) { return c < 0.0 ? 0.0 : c * 12.92; }
  return 1.055 * pow(c, 1.0 / 2.4) - 0.055;
}
vec4 texture_read_as_linearrgb(sampler2D tex, bool premultiplied, vec2 co) {
  vec4 col = texture(tex, co);
  if (premultiplied && col.a != 0.0 && col.a != 1.0) { col.rgb /= col.a; }
  return col;
}
vec4 texture_read_as_srgb(sampler2D tex, bool premultiplied, vec2 co) {
  vec4 col = texture_read_as_linearrgb(tex, premultiplied, co);
  col.r = linearrgb_to_srgb(col.r);
  col.g = linearrgb_to_srgb(col.g);
  col.b = linearrgb_to_srgb(col.b);
  return col;
}
"#;
pub type Float2=[f32;2]; pub type Float4=[f32;4];
pub fn linearrgb_to_srgb(c:f32)->f32{
    if c<0.0031308{
        if c<0.0{0.0}else{c*12.92}
    } else {
        1.055*c.powf(1.0/2.4)-0.055
    }
}
pub trait Sampler2d{fn sample(&self,co:Float2)->Float4;}
pub fn texture_read_as_linearrgb(tex:&dyn Sampler2d,premultiplied:bool,co:Float2)->Float4{
    let mut col=tex.sample(co);
    if premultiplied && col[3]!=0.0 && col[3]!=1.0{
        for i in 0..3{col[i]/=col[3];}
    }
    col
}
pub fn texture_read_as_srgb(tex:&dyn Sampler2d,premultiplied:bool,co:Float2)->Float4{
    let mut col=texture_read_as_linearrgb(tex,premultiplied,co);
    for i in 0..3{col[i]=linearrgb_to_srgb(col[i]);}
    col
}
#[cfg(test)]
mod tests{
    use super::*;
    struct Const(Float4);
    impl Sampler2d for Const{fn sample(&self,_co:Float2)->Float4{self.0}}
    #[test] fn srgb_curve(){
        assert_eq!(linearrgb_to_srgb(-1.0),0.0);
        assert!((linearrgb_to_srgb(1.0)-1.0).abs()<1e-6);
        assert!((linearrgb_to_srgb(0.001)-0.01292).abs()<1e-6);
    }
    #[test] fn unpremultiply(){
        let tex=Const([0.25,0.25,0.25,0.5]);
        assert_eq!(texture_read_as_linearrgb(&tex,true,[0.0;2])[0],0.5);
        assert_eq!(texture_read_as_linearrgb(&tex,false,[0.0;2])[0],0.25);
    }
}
