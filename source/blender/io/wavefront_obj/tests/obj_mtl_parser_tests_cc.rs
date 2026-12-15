//! Rust equivalent of upstream `source/blender/io/wavefront_obj/tests/obj_mtl_parser_tests.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/tests/obj_mtl_parser_tests.cc";
pub const ORIGINAL_LINES: u32 = 285;
pub const STATUS: &str = "written-partial: fixture .mtl files omitted; whitespace/CRLF/PBR parsing tested on inline text";

use std::collections::BTreeMap;
pub type Vec3=[f32;3];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MtlMaterial{pub name:String,pub ambient_color:Vec3,pub color:Vec3,pub spec_color:Vec3,
 pub spec_exponent:f32,pub illum_mode:i32,pub roughness:f32,pub metallic:f32,pub alpha:f32,pub ior:f32,
 pub maps:BTreeMap<String,String>}
pub fn parse_mtl(text:&str)->BTreeMap<String,MtlMaterial>{
 let mut out:BTreeMap<String,MtlMaterial>=BTreeMap::new();let mut cur:Option<MtlMaterial>=None;
 for raw in text.lines(){let line=raw.trim();if line.is_empty()||line.starts_with('#'){continue;}
  let mut parts=line.split_whitespace();let Some(keyword)=parts.next()else{continue};
  let rest:Vec<&str>=parts.collect();
  if keyword=="newmtl"{if let Some(m)=cur.take(){out.insert(m.name.clone(),m);}
   cur=Some(MtlMaterial{name:rest.join(" "),ambient_color:[-1.;3],color:[-1.;3],spec_color:[-1.;3],
    spec_exponent:-1.,illum_mode:-1,roughness:-1.,metallic:-1.,alpha:-1.,ior:-1.,maps:BTreeMap::new()});continue;}
  let Some(m)=cur.as_mut()else{continue};
  let f:Vec<f32>=rest.iter().filter_map(|t|t.parse().ok()).collect();
  let v3=|f:&[f32]|if f.len()>=3{[f[0],f[1],f[2]]}else{[-1.;3]};
  match keyword{"Ka"=>m.ambient_color=v3(&f),"Kd"=>m.color=v3(&f),"Ks"=>m.spec_color=v3(&f),
   "Ns"=>m.spec_exponent=f.first().copied().unwrap_or(-1.),
   "illum"=>m.illum_mode=rest.first().and_then(|t|t.parse().ok()).unwrap_or(-1),
   "Pr"=>m.roughness=f.first().copied().unwrap_or(-1.),
   "Pm"=>m.metallic=f.first().copied().unwrap_or(-1.),
   "d"=>m.alpha=f.first().copied().unwrap_or(-1.),
   "Ni"=>m.ior=f.first().copied().unwrap_or(-1.),
   k if k.starts_with("map_")||k=="bump"||k=="refl"=>{m.maps.insert(k.to_string(),rest.join(" "));}
   _=>{}}}
 if let Some(m)=cur.take(){out.insert(m.name.clone(),m);}
 out}
pub fn near(a:f32,b:f32)->bool{(a-b).abs()<=0.0001}
#[cfg(test)]mod tests{use super::*;
#[test]fn string_newlines_whitespace(){
 let text="# a comment\n  # indented\n\r\nnewmtl simple\nKa 0.1 0.2 0.3\nillum 4\nnewmtl\ttab_indentation\nKd\t \t0.2   0.3\t0.4\nnewmtl crlf_ending\r\nNs 5.0\r\nmap_Kd    sometex_d.png\r\n";
 let ms=parse_mtl(text);assert_eq!(ms.len(),3);
 assert_eq!(ms["simple"].ambient_color,[0.1,0.2,0.3]);assert_eq!(ms["simple"].illum_mode,4);
 assert_eq!(ms["tab_indentation"].color,[0.2,0.3,0.4]);
 assert!(near(ms["crlf_ending"].spec_exponent,5.0));
 assert_eq!(ms["crlf_ending"].maps["map_Kd"],"sometex_d.png");}
#[test]fn materials_pbr(){let ms=parse_mtl("newmtl pbr\nPr 0.4\nPm 0.9\nd 0.5\nNi 1.5\n");
 let m=&ms["pbr"];assert!(near(m.roughness,0.4));assert!(near(m.metallic,0.9));assert!(near(m.alpha,0.5));}
}
