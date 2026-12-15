
//! SVM closure node: BSDF/BSSRDF/volume/emission/background/holdout setup and weights.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/closure.h";
pub const ORIGINAL_LINES: u32 = 1764;
pub const STATUS: &str = "written-partial: principled/OpenPBR/hair/conductor layer internals approximated by parameter structs and weight attenuation; exact SVM stack offsets per closure approximated";
pub type Vec3 = [f32; 3];
pub type Color = [f32; 3];
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { if lo <= hi { x.clamp(lo, hi) } else { x.clamp(hi, lo) } }
pub fn sat(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn safe_div(a: f32, b: f32) -> f32 { if b != 0.0 { a / b } else { 0.0 } }
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vmul(a: Vec3, b: Vec3) -> Vec3 { [a[0]*b[0], a[1]*b[1], a[2]*b[2]] }
pub fn vdot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn vlen(a: Vec3) -> f32 { vdot(a, a).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l > 0.0 { vscale(a, 1.0/l) } else { [0.0;3] } }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn vmax0(a: Vec3) -> Vec3 { [a[0].max(0.0), a[1].max(0.0), a[2].max(0.0)] }
pub fn hash_u32(mut x: u32) -> u32 { x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16; x }
pub fn hash_f32(x: u32) -> f32 { (hash_u32(x) >> 8) as f32 * (1.0/16_777_216.0) }
/// Closure stand-in: kind tag plus linear weight (colour already folded in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Closure { pub kind: &'static str, pub weight: Color }
impl Closure { pub fn new(kind: &'static str, weight: Color) -> Self { Self { kind, weight } } }
/// OSL node descriptor (own words): socket names only.
#[derive(Clone, Copy, Debug)]
pub struct ShaderDesc { pub name: &'static str, pub inputs: &'static [&'static str], pub outputs: &'static [&'static str] }
pub type Stack=Vec<f32>;
pub fn load(s:&Stack,o:usize)->f32{s.get(o).copied().unwrap_or(0.0)}
pub fn load3(s:&Stack,o:usize)->Vec3{[load(s,o),load(s,o+1),load(s,o+2)]}
pub fn store(s:&mut Stack,o:Option<usize>,v:f32){if let Some(o)=o{if o>=s.len(){s.resize(o+1,0.0);}s[o]=v;}}
pub fn store3(s:&mut Stack,o:Option<usize>,v:Vec3){if let Some(o)=o{store(s,Some(o),v[0]);store(s,Some(o+1),v[1]);store(s,Some(o+2),v[2]);}}

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ClosureType{
 Principled,HairChiang,HairHuang,PhysicalConductor,F82Conductor,Diffuse,OrenNayar,Burley,
 Sheen,AshikhminVelvet,Translucent,Transparent,RayPortal,MicrofacetGgx,MicrofacetBeckmann,
 AshikhminShirley,MicrofacetMultiGgx,MicrofacetGgxRefraction,MicrofacetBeckmannRefraction,
 MicrofacetGgxGlass,MicrofacetBeckmannGlass,MicrofacetMultiGgxGlass,GlossyToon,DiffuseToon,
 HairReflection,HairTransmission,BssrdfBurley,BssrdfRandomWalk,BssrdfRandomWalkLegacy,
 BssrdfRandomWalkSkin,OpenPbr}
/// Stack slots consumed per closure type (skip distance stand-ins).
pub fn closure_skip(t:ClosureType)->usize{match t{
 ClosureType::Principled=>48,ClosureType::OpenPbr=>56,
 ClosureType::HairChiang|ClosureType::HairHuang=>20,
 ClosureType::PhysicalConductor|ClosureType::F82Conductor=>16,
 ClosureType::Diffuse|ClosureType::Translucent|ClosureType::Transparent=>8,
 ClosureType::BssrdfBurley|ClosureType::BssrdfRandomWalk
 |ClosureType::BssrdfRandomWalkLegacy|ClosureType::BssrdfRandomWalkSkin=>16,
 _=>12}}
#[derive(Clone,Copy,Debug)] pub struct BsdfParams{
 pub color:Color,pub roughness:f32,pub ior:f32,pub normal:Vec3,pub tangent:Vec3,
 pub anisotropy:f32,pub alpha:f32,pub subsurface_radius:Vec3,pub subsurface_scale:f32}
impl Default for BsdfParams{fn default()->Self{Self{color:[0.8;3],roughness:0.5,ior:1.45,
 normal:[0.0,0.0,1.0],tangent:[1.0,0.0,0.0],anisotropy:0.0,alpha:1.0,
 subsurface_radius:[0.1;3],subsurface_scale:1.0}}}
#[derive(Clone,Debug,Default)] pub struct ClosureList{pub closures:Vec<Closure>,pub emission:Color,pub holdout:f32}
impl ClosureList{
 pub fn add(&mut self,kind:&'static str,weight:Color){self.closures.push(Closure::new(kind,weight));}
 pub fn total_weight(&self)->Color{let mut s=[0.0;3];
  for c in &self.closures{s=vadd(s,c.weight);}s}}
fn kind_name(t:ClosureType)->&'static str{match t{
 ClosureType::Principled=>"principled",ClosureType::OpenPbr=>"open_pbr",
 ClosureType::Diffuse=>"diffuse",ClosureType::OrenNayar=>"oren_nayar",
 ClosureType::Burley=>"burley",ClosureType::Sheen=>"sheen",
 ClosureType::Translucent=>"translucent",ClosureType::Transparent=>"transparent",
 ClosureType::HairChiang=>"hair_chiang",ClosureType::HairHuang=>"hair_huang",
 ClosureType::BssrdfBurley=>"bssrdf_burley",ClosureType::BssrdfRandomWalk=>"bssrdf_random_walk",
 ClosureType::BssrdfRandomWalkLegacy=>"bssrdf_random_walk_legacy",
 ClosureType::BssrdfRandomWalkSkin=>"bssrdf_random_walk_skin",
 ClosureType::GlossyToon=>"glossy_toon",ClosureType::DiffuseToon=>"diffuse_toon",
 _=>"microfacet"}}
/// Principled emission attenuated by coat/sheen; returns remaining layer weight.
pub fn principled_emission(list:&mut ClosureList,emission_color:Color,emission_strength:f32,
 coat:f32,sheen:f32,mix_weight:f32)->f32{
 let emission=vscale(emission_color,emission_strength*mix_weight);
 if emission!=[0.0;3]{list.emission=vadd(list.emission,emission);}
 (1.0-sat(coat))*(1.0-sat(sheen))*mix_weight}
pub fn openpbr_emission(list:&mut ClosureList,emission_color:Color,emission_luminance:f32,
 coat:f32,mix_weight:f32)->f32{
 let emission=vscale(vmax0(emission_color),emission_luminance.max(0.0)*mix_weight);
 if emission!=[0.0;3]{list.emission=vadd(list.emission,emission);}
 (1.0-sat(coat))*mix_weight}
/// Set up one BSDF closure; transparent alpha splits into transparent closure.
pub fn closure_bsdf(list:&mut ClosureList,t:ClosureType,params:&BsdfParams,mix_weight:f32,
 is_surface:bool)->usize{
 if !is_surface{return closure_skip(t);}
 let weight=vscale(vmax0(params.color),mix_weight*sat(params.alpha));
 list.add(kind_name(t),weight);
 if params.alpha<1.0{
  list.add("transparent",vscale([1.0;3],mix_weight*(1.0-sat(params.alpha))));}
 closure_skip(t)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum VolumeType{Scatter,Absorption,Emission,HenyeyGreenstein,FournierForand,Draine,Rayleigh}
pub fn closure_volume(list:&mut ClosureList,t:VolumeType,coefficients:Color,anisotropy:f32,mix_weight:f32){
 let _=anisotropy;
 let kind=match t{VolumeType::Scatter=>"volume_scatter",VolumeType::Absorption=>"volume_absorption",
  VolumeType::Emission=>"volume_emission",VolumeType::HenyeyGreenstein=>"henyey_greenstein",
  VolumeType::FournierForand=>"fournier_forand",VolumeType::Draine=>"draine",
  VolumeType::Rayleigh=>"rayleigh"};
 if t==VolumeType::Emission{list.emission=vadd(list.emission,vscale(coefficients,mix_weight));}
 else{list.add(kind,vscale(coefficients,mix_weight));}}
pub fn volume_coefficients(list:&mut ClosureList,scatter:Color,absorption:Color,emission:Color,
 anisotropy:f32,mix_weight:f32){
 closure_volume(list,VolumeType::HenyeyGreenstein,scatter,anisotropy,mix_weight);
 closure_volume(list,VolumeType::Absorption,absorption,0.0,mix_weight);
 closure_volume(list,VolumeType::Emission,emission,0.0,mix_weight);}
pub fn principled_volume(list:&mut ClosureList,color:Color,density:f32,anisotropy:f32,
 absorption_color:Color,emission_strength:f32,emission_color:Color,mix_weight:f32){
 let d=density.max(0.0);
 closure_volume(list,VolumeType::HenyeyGreenstein,vscale(color,d),anisotropy,mix_weight);
 closure_volume(list,VolumeType::Absorption,vscale(absorption_color,d),0.0,mix_weight);
 closure_volume(list,VolumeType::Emission,vscale(emission_color,emission_strength),0.0,mix_weight);}
pub fn closure_emission(list:&mut ClosureList,color:Color,strength:f32,mix_weight:f32){
 list.emission=vadd(list.emission,vscale(color,strength*mix_weight));}
pub fn closure_background(list:&mut ClosureList,color:Color,strength:f32,mix_weight:f32){
 list.add("background",vscale(color,strength*mix_weight));}
pub fn closure_holdout(list:&mut ClosureList,mix_weight:f32){list.holdout+=mix_weight;}
/// Weight node: scale all closure weights and emission.
pub fn closure_weight(list:&mut ClosureList,weight:f32){
 for c in &mut list.closures{c.weight=vscale(c.weight,weight);}
 list.emission=vscale(list.emission,weight);}
pub fn emission_weight(list:&mut ClosureList,weight:f32){
 list.emission=vscale(list.emission,weight);}
#[cfg(test)] mod tests{use super::*;#[test]fn setup_and_weights(){
 let mut list=ClosureList::default();
 let skip=closure_bsdf(&mut list,ClosureType::Diffuse,&BsdfParams::default(),1.0,true);
 assert_eq!(skip,8);assert_eq!(list.closures.len(),1);
 let rem=principled_emission(&mut list,[1.0;3],2.0,0.5,0.0,1.0);
 assert_eq!(rem,0.5);assert_eq!(list.emission,[2.0;3]);
 closure_weight(&mut list,0.5);assert_eq!(list.emission,[1.0;3]);
 let mut vol=ClosureList::default();
 volume_coefficients(&mut vol,[1.0;3],[0.5;3],[0.25;3],0.0,1.0);
 assert_eq!(vol.closures.len(),2);assert_eq!(vol.emission,[0.25;3]);
 assert!(closure_skip(ClosureType::Principled)>closure_skip(ClosureType::Diffuse));}}
