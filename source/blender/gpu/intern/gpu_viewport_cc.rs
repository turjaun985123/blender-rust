//! Rust mirror of `source/blender/gpu/intern/gpu_viewport.cc`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_viewport.cc";
pub const ORIGINAL_LINES: u32 = 657;
pub const STATUS: &str = "written-partial: offscreen framebuffer, color-management shader draws and stereo compositing recorded as actions; texture lifecycle and state mirrored";

#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum StereoMode{
    Mono,SideBySide,TopBottom,Anaglyph}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    TexturesCreate{
        w:i32,h:i32,stereo:bool},TexturesFree,Bind,BindFromOffscreen(u64),ColorspaceSet(String),ColorspaceClear,StereoComposite(StereoMode),DrawColormanaged{
        rect:[i32;
        4]},DrawToScreen{
        rect:[i32;
        4]},Unbind,UnbindFromOffscreen,Free}
#[derive(Clone,Debug)] pub struct ViewportBatch{
    pub id:u64,pub prim_type:u32,pub vertex_count:i32}
#[derive(Clone,Debug)] pub struct Viewport{
    pub w:i32,pub h:i32,pub stereo:bool,pub active_view:i32,pub color_tex:Option<u64>,pub depth_tex:Option<u64>,pub overlay_tex:Option<u64>,pub framebuffer:Option<u64>,pub dirty:bool,pub colorspace:Option<String>,pub batches:Vec<ViewportBatch>,pub actions:Vec<Action>}
impl Viewport{
    pub fn new(w:i32,h:i32,stereo:bool)->Self{
        Self{
            w,h,stereo,active_view:0,color_tex:None,depth_tex:None,overlay_tex:None,framebuffer:None,dirty:true,colorspace:None,batches:vec![],actions:vec![]}
    }
    pub fn tag_update(&mut self){
        self.dirty=true;
    }
    pub fn do_update(&mut self,next_id:&mut u64){
        if self.dirty{
            self.textures_free();
            self.textures_create(next_id);
            self.dirty=false;
        }
    }
    fn textures_create(&mut self,next_id:&mut u64){
        let mut alloc=||{
            let id=*next_id;
            *next_id+=1;
            id};
        self.color_tex=Some(alloc());
        self.depth_tex=Some(alloc());
        self.overlay_tex=Some(alloc());
        self.framebuffer=Some(alloc());
        self.actions.push(Action::TexturesCreate{
            w:self.w,h:self.h,stereo:self.stereo});
    }
    fn textures_free(&mut self){
        if self.color_tex.is_some(){
            self.actions.push(Action::TexturesFree);
        }
        self.color_tex=None;
        self.depth_tex=None;
        self.overlay_tex=None;
        self.framebuffer=None;
    }
    pub fn bind(&mut self){
        self.actions.push(Action::Bind);
    }
    pub fn bind_from_offscreen(&mut self,offscreen:u64){
        self.actions.push(Action::BindFromOffscreen(offscreen));
    }
    pub fn colorspace_set(&mut self,name:&str){
        self.colorspace=Some(name.into());
        self.actions.push(Action::ColorspaceSet(name.into()));
    }
    pub fn colorspace_clear(&mut self){
        self.colorspace=None;
        self.actions.push(Action::ColorspaceClear);
    }
    pub fn stereo_composite(&mut self,mode:StereoMode){
        if self.stereo{
            self.actions.push(Action::StereoComposite(mode));
        }
    }
    pub fn batch_create(&mut self,id:u64){
        self.batches.push(ViewportBatch{
            id,prim_type:6,vertex_count:4});
    }
    pub fn batch_free(&mut self,id:u64){
        self.batches.retain(|b|b.id!=id);
    }
    pub fn draw_colormanaged(&mut self,rect:[i32;
    4]){
        self.actions.push(Action::DrawColormanaged{
            rect});
    }
    pub fn draw_to_screen_ex(&mut self,rect:[i32;
    4],mode:StereoMode){
        if self.stereo{
            self.stereo_composite(mode);
        }
        self.draw_colormanaged(rect);
        self.actions.push(Action::DrawToScreen{
            rect});
    }
    pub fn draw_to_screen(&mut self,rect:[i32;
    4]){
        self.draw_to_screen_ex(rect,StereoMode::Mono);
    }
    pub fn unbind_from_offscreen(&mut self){
        self.actions.push(Action::UnbindFromOffscreen);
    }
    pub fn unbind(&mut self){
        self.actions.push(Action::Unbind);
    }
    pub fn active_view_get(&self)->i32{
        self.active_view}
    pub fn is_stereo_get(&self)->bool{
        self.stereo}
    pub fn resize(&mut self,w:i32,h:i32){
        if w!=self.w||h!=self.h{
            self.w=w;
            self.h=h;
            self.tag_update();
        }
    }
    pub fn free(&mut self){
        self.textures_free();
        self.batches.clear();
        self.actions.push(Action::Free);
    }
}
pub fn impact_rect(viewport:[i32;
4],region:[i32;
4])->bool{
    viewport[0]<region[0]+region[2]&&region[0]<viewport[0]+viewport[2]&&viewport[1]<region[1]+region[3]&&region[1]<viewport[1]+viewport[3]}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn lifecycle(){
        let mut v=Viewport::new(800,600,true);
        let mut n=1;
        v.do_update(&mut n);
        assert!(v.color_tex.is_some());
        v.resize(1024,600);
        v.do_update(&mut n);
        v.draw_to_screen([0,0,1024,600]);
        assert!(v.actions.iter().any(|a|matches!(a,Action::DrawToScreen{
            ..})));
    }
}
