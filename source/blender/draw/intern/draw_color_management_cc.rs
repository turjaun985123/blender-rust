//! Chooses view-transform / look / render color settings per editor space.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_color_management.cc` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_color_management.cc";
pub const ORIGINAL_LINES: u32 = 165;
pub const STATUS: &str = "written";


// Object shading types (DNA values): wire=1, solid=2, material=3, render=4.
pub const OB_WIRE:i32=1; pub const OB_SOLID:i32=2; pub const OB_MATERIAL:i32=3; pub const OB_RENDER:i32=4;
// SpaceImage flags / SpaceNode flags relevant here (values are stand-ins for
// the DNA bit positions; only the tested bits matter to the policy).
pub const SI_SHOW_ALPHA:i32=1<<0; pub const SI_SHOW_ZBUF:i32=1<<1; pub const SNODE_SHOW_ALPHA:i32=1<<0; pub const SNODE_BACKDRAW:i32=1<<1;
pub const IMA_SRC_GENERATED:i32=1; pub const IMA_VIEW_AS_RENDER:i32=1<<0;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DrwColorManagementType { ViewTransform=0, ViewTransformAndLook=1, UseRenderSettings=2 }
#[derive(Clone,Debug,Default,PartialEq)] pub struct ViewSettings{ pub view_transform:String, pub look:String, pub exposure:f32, pub gamma:f32 }
#[derive(Clone,Debug,Default,PartialEq)] pub struct DisplaySettings{ pub display_device:String }
#[derive(Clone,Debug,Default)] pub struct Scene{
    pub dither_intensity:f32, pub view_settings:ViewSettings, pub display_settings:DisplaySettings,
    pub uses_workbench:bool,
}
#[derive(Clone,Copy,Debug,Default)] pub struct View3d{ pub shading_type:i32, pub use_scene_lights:bool, pub use_scene_world:bool }
#[derive(Clone,Copy,Debug,Default)] pub struct ImageRef{ pub source:i32, pub flag:i32 }
#[derive(Clone,Copy,Debug,Default)] pub struct SpaceImage{ pub image:Option<ImageRef>, pub flag:i32 }
#[derive(Clone,Copy,Debug,Default)] pub struct SpaceNode{ pub flag:i32, pub is_compositor:bool, pub viewer_image:Option<ImageRef> }
#[derive(Clone,Copy,Debug)] pub enum SpaceData{ Image(SpaceImage), Node(SpaceNode), Other }
#[derive(Clone,Debug,Default)] pub struct GpuViewport{ pub view_settings:ViewSettings, pub display_settings:DisplaySettings, pub dither:f32, pub applied:bool }
impl GpuViewport{ pub fn colorspace_set(&mut self,v:ViewSettings,d:DisplaySettings,dither:f32){self.view_settings=v;self.display_settings=d;self.dither=dither;self.applied=true;} }
pub fn dither_get(t:DrwColorManagementType, scene:&Scene)->f32{
    match t{ DrwColorManagementType::ViewTransformAndLook|DrwColorManagementType::UseRenderSettings=>scene.dither_intensity, _=>0.0 }
}
pub fn type_for_v3d(scene:&Scene, v3d:&View3d)->DrwColorManagementType{
    if (scene.uses_workbench && v3d.shading_type==OB_RENDER) || v3d.use_scene_lights || v3d.use_scene_world {
        return DrwColorManagementType::UseRenderSettings;
    }
    if v3d.shading_type>=OB_MATERIAL { return DrwColorManagementType::ViewTransformAndLook; }
    DrwColorManagementType::ViewTransform
}
pub fn type_for_space_image(sima:&SpaceImage)->DrwColorManagementType{
    let display_color=(sima.flag & (SI_SHOW_ALPHA|SI_SHOW_ZBUF))==0;
    if display_color {
        if let Some(img)=sima.image {
            if img.source!=IMA_SRC_GENERATED && (img.flag & IMA_VIEW_AS_RENDER)!=0 {
                return DrwColorManagementType::UseRenderSettings;
            }
        }
    }
    DrwColorManagementType::ViewTransform
}
pub fn type_for_space_node(snode:&SpaceNode)->DrwColorManagementType{
    if (snode.flag & SNODE_BACKDRAW)!=0 && snode.is_compositor {
        if let Some(img)=snode.viewer_image {
            if (img.flag & IMA_VIEW_AS_RENDER)==0 { return DrwColorManagementType::ViewTransform; }
        }
    }
    if (snode.flag & SNODE_SHOW_ALPHA)==0 { DrwColorManagementType::UseRenderSettings } else { DrwColorManagementType::ViewTransform }
}
pub fn color_management_type_get(scene:&Scene, v3d:Option<&View3d>, space:Option<&SpaceData>)->DrwColorManagementType{
    if let Some(v)=v3d{ return type_for_v3d(scene,v); }
    match space{ Some(SpaceData::Image(s))=>type_for_space_image(s), Some(SpaceData::Node(s))=>type_for_space_node(s), _=>DrwColorManagementType::UseRenderSettings }
}
/// Default (config) view settings: no scene overrides.
pub fn default_view_settings(_display:&DisplaySettings)->ViewSettings{ ViewSettings{view_transform:"Standard".into(),look:"None".into(),exposure:0.0,gamma:1.0} }
pub fn viewport_settings_apply(viewport:&mut GpuViewport, scene:&Scene, t:DrwColorManagementType){
    let mut view=match t{
        DrwColorManagementType::ViewTransform=>default_view_settings(&scene.display_settings),
        DrwColorManagementType::ViewTransformAndLook=>{
            let mut v=default_view_settings(&scene.display_settings);
            v.view_transform=scene.view_settings.view_transform.clone();
            v.look=scene.view_settings.look.clone(); v
        }
        DrwColorManagementType::UseRenderSettings=>scene.view_settings.clone(),
    };
    let _=&mut view;
    let dither=dither_get(t,scene);
    viewport.colorspace_set(view, scene.display_settings.clone(), dither);
}
pub fn viewport_color_management_set(viewport:&mut GpuViewport, scene:&Scene, v3d:Option<&View3d>, space:Option<&SpaceData>){
    let t=color_management_type_get(scene,v3d,space);
    viewport_settings_apply(viewport,scene,t);
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn policy(){ let s=Scene{dither_intensity:1.0,..Default::default()};
   assert_eq!(type_for_v3d(&s,&View3d{shading_type:OB_SOLID,..Default::default()}),DrwColorManagementType::ViewTransform);
   assert_eq!(type_for_v3d(&s,&View3d{shading_type:OB_MATERIAL,..Default::default()}),DrwColorManagementType::ViewTransformAndLook);
   assert_eq!(dither_get(DrwColorManagementType::ViewTransform,&s),0.0);
   assert_eq!(dither_get(DrwColorManagementType::UseRenderSettings,&s),1.0); }
}

