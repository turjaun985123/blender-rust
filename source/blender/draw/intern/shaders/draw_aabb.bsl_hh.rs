//! Rust equivalent of upstream `source/blender/draw/intern/shaders/draw_aabb.bsl.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_aabb.bsl.hh";
pub const ORIGINAL_LINES: u32 = 76;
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
pub const BINDINGS: &[Binding] = &[];
pub const SHADER_SOURCE: &str = r#"
struct AABB { vec3 min; vec3 max; };
AABB shape_aabb(vec3 mn, vec3 mx) { return AABB(mn, mx); }
AABB aabb_init_min_max() { return AABB(vec3(1.0e30), vec3(-1.0e30)); }
void aabb_merge(inout AABB a, vec3 v) {
  a.min = min(a.min, v); a.max = max(a.max, v);
}
bool aabb_intersect(AABB a, AABB b) {
  return all(greaterThanEqual(min(a.max, b.max), max(a.min, b.min)));
}
bool aabb_clip(AABB a, AABB b, out AABB c) {
  c.min = max(a.min, b.min); c.max = min(a.max, b.max);
  return all(greaterThanEqual(c.max, c.min));
}
"#;
pub type Float3=[f32;3];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Aabb{pub min:Float3,pub max:Float3}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BoxShape{pub corners:[Float3;8]}
pub fn shape_aabb(min:Float3,max:Float3)->Aabb{Aabb{min,max}}
pub fn aabb_init_min_max()->Aabb{Aabb{min:[1.0e30;3],max:[-1.0e30;3]}}
pub fn aabb_merge(aabb:&mut Aabb,v:Float3){
    for i in 0..3{
        aabb.min[i]=aabb.min[i].min(v[i]);
        aabb.max[i]=aabb.max[i].max(v[i]);
    }
}
pub fn aabb_intersect(a:Aabb,b:Aabb)->bool{
    (0..3).all(|i|a.max[i].min(b.max[i])>=a.min[i].max(b.min[i]))}
pub fn aabb_clip(a:Aabb,b:Aabb)->(bool,Aabb){
    let c=Aabb{min:[0,1,2].map(|i|a.min[i].max(b.min[i])),
               max:[0,1,2].map(|i|a.max[i].min(b.max[i]))};
    ((0..3).all(|i|c.max[i]>=c.min[i]),c)
}
pub fn aabb_to_box(aabb:Aabb)->BoxShape{
    let (mn,mx)=(aabb.min,aabb.max);
    BoxShape{corners:[
        mn,
        [mx[0],mn[1],mn[2]],
        [mx[0],mx[1],mn[2]],
        [mn[0],mx[1],mn[2]],
        [mn[0],mn[1],mx[2]],
        [mx[0],mn[1],mx[2]],
        mx,
        [mn[0],mx[1],mx[2]],
    ]}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn merge_and_intersect(){
        let mut a=aabb_init_min_max();
        aabb_merge(&mut a,[0.0,0.0,0.0]);
        aabb_merge(&mut a,[1.0,2.0,3.0]);
        assert_eq!(a.max,[1.0,2.0,3.0]);
        assert!(aabb_intersect(a,shape_aabb([0.5;3],[2.0;3])));
        assert!(!aabb_intersect(a,shape_aabb([5.0;3],[6.0;3])));
    }
    #[test] fn clip_and_box(){
        let (ok,c)=aabb_clip(shape_aabb([0.0;3],[2.0;3]),
                             shape_aabb([1.0;3],[3.0;3]));
        assert!(ok); assert_eq!(c.min,[1.0;3]); assert_eq!(c.max,[2.0;3]);
        assert_eq!(aabb_to_box(c).corners[6],[2.0;3]);
    }
}
