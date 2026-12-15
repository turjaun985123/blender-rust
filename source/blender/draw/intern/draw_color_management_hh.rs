//! Viewport color-management entry point declaration.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_color_management.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_color_management.hh";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default,PartialEq)] pub struct Texture { pub id:u64, pub width:u32, pub height:u32 }
#[derive(Clone,Debug,Default,PartialEq)] pub struct ViewSettings { pub view_transform:String, pub look:String, pub exposure:f32, pub gamma:f32 }
#[derive(Clone,Debug,Default,PartialEq)] pub struct DisplaySettings { pub display_device:String }
#[derive(Clone,Debug,Default)] pub struct GpuViewport {
    pub color_texture: Option<Texture>,
    pub view_settings: ViewSettings,
    pub display_settings: DisplaySettings,
    pub dither: f32,
    pub colorspace_applied: bool,
}
impl GpuViewport {
    pub fn colorspace_set(&mut self, view:ViewSettings, display:DisplaySettings, dither:f32){
        self.view_settings=view; self.display_settings=display; self.dither=dither; self.colorspace_applied=true;
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SpaceType { View3d, Image, Node, Other }
#[derive(Clone,Debug,Default)] pub struct DrwContextRef {
    pub scene_dither_intensity: f32,
    pub scene_view_settings: ViewSettings,
    pub display_settings: DisplaySettings,
    pub space_type: Option<SpaceType>,
    pub has_view3d: bool,
}
/// Declaration mirrored from the header; the policy implementation lives in
/// the companion .cc translation unit. This recorded-plan version applies
/// full render settings when no narrower policy is supplied.
pub fn viewport_color_management_set(viewport:&mut GpuViewport, ctx:&DrwContextRef){
    viewport.colorspace_set(ctx.scene_view_settings.clone(), ctx.display_settings.clone(), ctx.scene_dither_intensity);
}
#[cfg(test)] mod tests{ use super::*; #[test] fn applies(){ let mut v=GpuViewport::default(); let c=DrwContextRef{scene_dither_intensity:0.5,..Default::default()}; viewport_color_management_set(&mut v,&c); assert!(v.colorspace_applied); assert_eq!(v.dither,0.5);} }

