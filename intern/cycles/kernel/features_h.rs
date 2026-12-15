//! Kernel feature flags, node masks, guard resolution, feature requests.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/features.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/features.h";
pub const ORIGINAL_LINES: u32 = 246;
pub const STATUS: &str = "written";
pub const KERNEL_FEATURE_NODE_BSDF:u64=1<<0; pub const KERNEL_FEATURE_NODE_EMISSION:u64=1<<1;
pub const KERNEL_FEATURE_NODE_VOLUME:u64=1<<2; pub const KERNEL_FEATURE_NODE_BUMP:u64=1<<3;
pub const KERNEL_FEATURE_NODE_BUMP_STATE:u64=1<<4; pub const KERNEL_FEATURE_NODE_VORONOI_EXTRA:u64=1<<5;
pub const KERNEL_FEATURE_NODE_RAYTRACE:u64=1<<6; pub const KERNEL_FEATURE_NODE_AOV:u64=1<<7;
pub const KERNEL_FEATURE_NODE_LIGHT_PATH:u64=1<<8; pub const KERNEL_FEATURE_NODE_PRINCIPLED_HAIR:u64=1<<9;
pub const KERNEL_FEATURE_NODE_PORTAL:u64=1<<10; pub const KERNEL_FEATURE_PATH_TRACING:u64=1<<11;
pub const KERNEL_FEATURE_POINTCLOUD:u64=1<<12; pub const KERNEL_FEATURE_HAIR_RIBBON:u64=1<<13;
pub const KERNEL_FEATURE_HAIR_THICK:u64=1<<14;
pub const KERNEL_FEATURE_HAIR:u64=KERNEL_FEATURE_HAIR_RIBBON|KERNEL_FEATURE_HAIR_THICK;
pub const KERNEL_FEATURE_OBJECT_MOTION:u64=1<<15; pub const KERNEL_FEATURE_BAKING:u64=1<<16;
pub const KERNEL_FEATURE_SUBSURFACE:u64=1<<17; pub const KERNEL_FEATURE_VOLUME:u64=1<<18;
pub const KERNEL_FEATURE_TRANSPARENT:u64=1<<19; pub const KERNEL_FEATURE_SHADOW_CATCHER:u64=1<<20;
pub const KERNEL_FEATURE_LIGHT_PASSES:u64=1<<21; pub const KERNEL_FEATURE_AO_PASS:u64=1<<22;
pub const KERNEL_FEATURE_AO_ADDITIVE:u64=1<<23;
pub const KERNEL_FEATURE_AO:u64=KERNEL_FEATURE_AO_PASS|KERNEL_FEATURE_AO_ADDITIVE;
pub const KERNEL_FEATURE_MNEE:u64=1<<24; pub const KERNEL_FEATURE_PATH_GUIDING:u64=1<<25;
pub const KERNEL_FEATURE_OSL_SHADING:u64=1<<26; pub const KERNEL_FEATURE_OSL_CAMERA:u64=1<<27;
pub const KERNEL_FEATURE_LIGHT_LINKING:u64=1<<28; pub const KERNEL_FEATURE_SHADOW_LINKING:u64=1<<29;
pub const KERNEL_FEATURE_DENOISING:u64=1<<30; pub const KERNEL_FEATURE_LIGHT_TREE:u64=1<<31;
pub const KERNEL_FEATURE_GSPLATS:u64=1<<32;
pub const MASK_SURFACE_LIGHT:u64=KERNEL_FEATURE_NODE_EMISSION|KERNEL_FEATURE_NODE_VORONOI_EXTRA|KERNEL_FEATURE_NODE_LIGHT_PATH|KERNEL_FEATURE_NODE_PORTAL;
pub const MASK_SURFACE_BACKGROUND:u64=MASK_SURFACE_LIGHT|KERNEL_FEATURE_NODE_AOV;
pub const MASK_SURFACE_SHADOW:u64=KERNEL_FEATURE_NODE_BSDF|KERNEL_FEATURE_NODE_EMISSION|KERNEL_FEATURE_NODE_BUMP|KERNEL_FEATURE_NODE_BUMP_STATE|KERNEL_FEATURE_NODE_VORONOI_EXTRA|KERNEL_FEATURE_NODE_LIGHT_PATH|KERNEL_FEATURE_NODE_PRINCIPLED_HAIR|KERNEL_FEATURE_NODE_PORTAL;
pub const MASK_SURFACE:u64=MASK_SURFACE_SHADOW|KERNEL_FEATURE_NODE_RAYTRACE|KERNEL_FEATURE_NODE_AOV|KERNEL_FEATURE_NODE_LIGHT_PATH;
pub const MASK_VOLUME:u64=KERNEL_FEATURE_NODE_EMISSION|KERNEL_FEATURE_NODE_VOLUME|KERNEL_FEATURE_NODE_VORONOI_EXTRA|KERNEL_FEATURE_NODE_LIGHT_PATH|KERNEL_FEATURE_NODE_PORTAL;
pub const MASK_DISPLACEMENT:u64=KERNEL_FEATURE_NODE_VORONOI_EXTRA|KERNEL_FEATURE_NODE_BUMP|KERNEL_FEATURE_NODE_BUMP_STATE|KERNEL_FEATURE_NODE_PORTAL;
pub const MASK_BUMP:u64=MASK_DISPLACEMENT;
pub fn has(features:u64,flag:u64)->bool{features&flag!=0}
pub fn node_feature_enabled(mask:u64,flag:u64)->bool{mask&flag!=0}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct KernelFeatureRequest{pub on:u64,pub off:u64}
impl KernelFeatureRequest{
  pub fn new(on:u64)->Self{Self{on,off:0}}
  pub fn with_off(on:u64,off:u64)->Self{Self{on,off}}
  pub fn test(&self,features:u64)->bool{(features&self.on)!=0&&(features&self.off)==0}}
/// Compile-time guards that survive selective compilation for a feature set.
/// `None` features means no selective compilation: every guard stays on.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Guards{pub ao:bool,pub light_linking:bool,pub mnee:bool,pub object_motion:bool,
 pub pointcloud:bool,pub principled_hair:bool,pub shadow_catcher:bool,pub shadow_linking:bool,
 pub gsplats:bool,pub subsurface:bool,pub transparent_shadows:bool,pub volume:bool,
 pub denoising:bool,pub hair:bool,pub path_guiding:bool,pub svm:bool,pub osl:bool,pub bvh_local:bool}
pub fn resolve_guards(features:Option<u64>,gpu:bool,with_osl:bool,optix:bool,with_path_guiding:bool)->Guards{
  let mut g=Guards{ao:true,light_linking:true,mnee:true,object_motion:true,pointcloud:true,
   principled_hair:true,shadow_catcher:true,shadow_linking:true,gsplats:true,subsurface:true,
   transparent_shadows:true,volume:true,denoising:true,hair:true,
   path_guiding:!gpu&&with_path_guiding,svm:true,osl:with_osl,bvh_local:true};
  if with_osl&&optix{g.svm=false;}
  if let Some(f)=features{
    g.object_motion=has(f,KERNEL_FEATURE_OBJECT_MOTION); g.hair=has(f,KERNEL_FEATURE_HAIR);
    g.pointcloud=has(f,KERNEL_FEATURE_POINTCLOUD); g.volume=has(f,KERNEL_FEATURE_VOLUME);
    if !g.volume&&!has(f,KERNEL_FEATURE_TRANSPARENT){g.transparent_shadows=false;}
    g.subsurface=has(f,KERNEL_FEATURE_SUBSURFACE); g.shadow_catcher=has(f,KERNEL_FEATURE_SHADOW_CATCHER);
    g.denoising=has(f,KERNEL_FEATURE_DENOISING); g.ao=has(f,KERNEL_FEATURE_AO);
    g.mnee=has(f,KERNEL_FEATURE_MNEE);
    if !has(f,KERNEL_FEATURE_PATH_GUIDING){g.path_guiding=false;}
    g.principled_hair=has(f,KERNEL_FEATURE_NODE_PRINCIPLED_HAIR);
    g.light_linking=has(f,KERNEL_FEATURE_LIGHT_LINKING);
    g.shadow_linking=has(f,KERNEL_FEATURE_SHADOW_LINKING);
    g.gsplats=has(f,KERNEL_FEATURE_GSPLATS);}
  g.bvh_local=g.subsurface; // shader-raytrace guard is always on in the original
  g}
#[cfg(test)]mod tests{use super::*;
#[test]fn flags(){assert_eq!(KERNEL_FEATURE_GSPLATS,1u64<<32);assert!(has(KERNEL_FEATURE_HAIR,KERNEL_FEATURE_HAIR_THICK));
assert!(node_feature_enabled(MASK_SURFACE,KERNEL_FEATURE_NODE_RAYTRACE));
assert!(!node_feature_enabled(MASK_SURFACE_LIGHT,KERNEL_FEATURE_NODE_BSDF));
let r=KernelFeatureRequest::with_off(KERNEL_FEATURE_VOLUME,KERNEL_FEATURE_MNEE);
assert!(r.test(KERNEL_FEATURE_VOLUME));assert!(!r.test(KERNEL_FEATURE_VOLUME|KERNEL_FEATURE_MNEE));}
#[test]fn guards(){let g=resolve_guards(Some(0),true,false,false,false);
assert!(!g.hair&&!g.volume&&!g.transparent_shadows&&!g.ao);
let g2=resolve_guards(None,false,true,true,true);assert!(g2.osl&&!g2.svm&&g2.path_guiding);}}
