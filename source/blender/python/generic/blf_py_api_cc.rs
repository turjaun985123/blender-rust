//! Bridge port of `source/blender/python/generic/blf_py_api.cc`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/blf_py_api.cc";
pub const ORIGINAL_LINES: u32 = 1155;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) and live BLF/font/ImBuf rendering not implemented; bridge logic over stand-ins only";


use std::collections::BTreeMap;
pub mod options{
    pub const ROTATION:i32=1<<0;
    pub const CLIPPING:i32=1<<1;
    pub const SHADOW:i32=1<<2;
    pub const ASPECT:i32=1<<5;
    pub const WORD_WRAP:i32=1<<6;
    pub const MONOCHROME:i32=1<<7;
    pub const NO_FALLBACK:i32=1<<19;
    pub fn from_name(name:&str)->Option<i32>{match name{
        "ROTATION"=>Some(ROTATION),"CLIPPING"=>Some(CLIPPING),"SHADOW"=>Some(SHADOW),
        "ASPECT"=>Some(ASPECT),"WORD_WRAP"=>Some(WORD_WRAP),"MONOCHROME"=>Some(MONOCHROME),
        "NO_FALLBACK"=>Some(NO_FALLBACK),_=>None}}
}
/// Per-font Python-side state (position/size/color/... set via blf.* calls).
#[derive(Clone,Debug,PartialEq)]
pub struct FontState{
    pub position:[f32;3],pub size:f32,pub aspect:f32,pub color:[f32;4],
    pub clipping:[f32;4],pub word_wrap:i32,pub rotation:f32,
    pub shadow_level:i32,pub shadow_color:[f32;4],pub shadow_offset:[i32;2],
    pub options:i32,
}
impl Default for FontState{
    fn default()->Self{Self{position:[0.0;3],size:11.0,aspect:1.0,color:[1.0;4],
        clipping:[0.0;4],word_wrap:0,rotation:0.0,shadow_level:0,
        shadow_color:[0.0,0.0,0.0,1.0],shadow_offset:[0,0],options:0}}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum BlfError{UnknownOption(String),LoadFailed(String),NotLoaded(String),NoBoundBuffer}
impl std::fmt::Display for BlfError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{:?}",self)}}
impl std::error::Error for BlfError{}
/// Registry of loaded fonts + per-font state; fontid 0 means default font.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct BlfModule{
    pub states:BTreeMap<i32,FontState>,
    pub loaded:BTreeMap<String,i32>,
    pub default_fontid:i32,
    pub builtin_fontid:i32,
    pub next_fontid:i32,
    pub bound_imbuf:Option<u64>,
}
impl BlfModule{
    pub fn new()->Self{Self{default_fontid:-1,builtin_fontid:1,next_fontid:2,..Default::default()}}
    /// Resolve 0 to the default/builtin font, pass others through.
    pub fn font_id(&self,fontid:i32)->i32{
        if fontid==0{if self.default_fontid!=-1{self.default_fontid}else{self.builtin_fontid}}else{fontid}
    }
    fn state(&mut self,fontid:i32)->&mut FontState{self.states.entry(fontid).or_default()}
    pub fn position(&mut self,fontid:i32,x:f32,y:f32,z:f32){self.state(fontid).position=[x,y,z];}
    pub fn size(&mut self,fontid:i32,size:f32){
        // NaN becomes 0; size clamps to the u16-ish range upstream allows.
        self.state(fontid).size=if size.is_nan(){0.0}else{size.clamp(0.0,65535.0)};
    }
    pub fn aspect(&mut self,fontid:i32,aspect:f32){let s=self.state(fontid);s.aspect=aspect;s.options|=options::ASPECT;}
    pub fn color(&mut self,fontid:i32,r:f32,g:f32,b:f32,a:f32){self.state(fontid).color=[r,g,b,a];}
    pub fn clipping(&mut self,fontid:i32,xmin:f32,ymin:f32,xmax:f32,ymax:f32){
        let s=self.state(fontid);s.clipping=[xmin,ymin,xmax,ymax];s.options|=options::CLIPPING;
    }
    pub fn word_wrap(&mut self,fontid:i32,wrap_width:i32){
        let s=self.state(fontid);s.word_wrap=wrap_width;
        if wrap_width>0{s.options|=options::WORD_WRAP;}else{s.options&=!options::WORD_WRAP;}
    }
    pub fn rotation(&mut self,fontid:i32,angle:f32){let s=self.state(fontid);s.rotation=angle;s.options|=options::ROTATION;}
    pub fn shadow(&mut self,fontid:i32,level:i32,r:f32,g:f32,b:f32,a:f32){
        let s=self.state(fontid);s.shadow_level=level;s.shadow_color=[r,g,b,a];
        if level>0{s.options|=options::SHADOW;}else{s.options&=!options::SHADOW;}
    }
    pub fn shadow_offset(&mut self,fontid:i32,x:i32,y:i32){self.state(fontid).shadow_offset=[x,y];}
    pub fn enable(&mut self,fontid:i32,option:&str)->Result<(),BlfError>{
        let flag=options::from_name(option).ok_or_else(||BlfError::UnknownOption(option.to_string()))?;
        self.state(fontid).options|=flag;Ok(())
    }
    pub fn disable(&mut self,fontid:i32,option:&str)->Result<(),BlfError>{
        let flag=options::from_name(option).ok_or_else(||BlfError::UnknownOption(option.to_string()))?;
        self.state(fontid).options&=!flag;Ok(())
    }
    /// Stand-in text metrics: width scales with size/aspect and char count,
    /// height is the font size; real glyph shaping is omitted.
    pub fn dimensions(&mut self,fontid:i32,text:&str)->(f32,f32){
        let s=self.state(fontid).clone();
        let aspect=if s.options&options::ASPECT!=0{s.aspect}else{1.0};
        let widest=text.lines().map(|l|l.chars().count()).max().unwrap_or(0) as f32;
        let lines=text.lines().count().max(1) as f32;
        (widest*s.size*0.5*aspect,s.size*lines)
    }
    /// Record a draw call; returns the state snapshot that would be used.
    pub fn draw(&mut self,fontid:i32,text:&str)->DrawCall{
        let state=self.state(fontid).clone();
        DrawCall{fontid:self.font_id(fontid),text:text.to_string(),state,to_buffer:false}
    }
    pub fn draw_buffer(&mut self,fontid:i32,text:&str)->Result<DrawCall,BlfError>{
        if self.bound_imbuf.is_none(){return Err(BlfError::NoBoundBuffer);}
        let mut call=self.draw(fontid,text);call.to_buffer=true;Ok(call)
    }
    /// Load is idempotent per filepath.
    pub fn load(&mut self,filepath:&str)->Result<i32,BlfError>{
        if filepath.is_empty(){return Err(BlfError::LoadFailed(filepath.to_string()));}
        if let Some(id)=self.loaded.get(filepath){return Ok(*id);}
        let id=self.next_fontid;self.next_fontid+=1;
        self.loaded.insert(filepath.to_string(),id);Ok(id)
    }
    pub fn unload(&mut self,filepath:&str)->Result<(),BlfError>{
        match self.loaded.remove(filepath){Some(id)=>{self.states.remove(&id);Ok(())}None=>Err(BlfError::NotLoaded(filepath.to_string()))}
    }
    /// Context manager stand-in for `blf.bind_imbuf(...)`.
    pub fn bind_imbuf(&mut self,fontid:i32,imbuf:u64,display_name:Option<String>)->ImBufContext{
        ImBufContext{fontid,imbuf,display_name,entered:false,previous:self.bound_imbuf}
    }
}
#[derive(Clone,Debug,PartialEq)]
pub struct DrawCall{pub fontid:i32,pub text:String,pub state:FontState,pub to_buffer:bool}
#[derive(Clone,Debug,PartialEq)]
pub struct ImBufContext{pub fontid:i32,pub imbuf:u64,pub display_name:Option<String>,pub entered:bool,pub previous:Option<u64>}
impl ImBufContext{
    pub fn enter(&mut self,module:&mut BlfModule){self.previous=module.bound_imbuf;module.bound_imbuf=Some(self.imbuf);self.entered=true;}
    pub fn exit(&mut self,module:&mut BlfModule){module.bound_imbuf=self.previous;self.entered=false;}
}
pub const FUNCTIONS:[&str;17]=["position","size","aspect","color","draw","draw_buffer","dimensions","clipping","word_wrap","disable","enable","rotation","shadow","shadow_offset","load","unload","bind_imbuf"];
pub fn bpy_init_blf()->Vec<&'static str>{FUNCTIONS.to_vec()}
#[cfg(test)] mod tests{use super::*;
#[test]fn state(){let mut m=BlfModule::new();assert_eq!(m.font_id(0),1);
m.size(0,f32::NAN);assert_eq!(m.states[&0].size,0.0);
m.enable(0,"SHADOW").unwrap();assert!(m.states[&0].options&options::SHADOW!=0);
assert!(m.enable(0,"NOPE").is_err());
let id=m.load("/tmp/f.ttf").unwrap();assert_eq!(m.load("/tmp/f.ttf").unwrap(),id);
m.unload("/tmp/f.ttf").unwrap();assert!(m.unload("/tmp/f.ttf").is_err());}
#[test]fn buffer(){let mut m=BlfModule::new();assert!(m.draw_buffer(0,"hi").is_err());
let mut ctx=m.bind_imbuf(0,42,None);ctx.enter(&mut m);
assert!(m.draw_buffer(0,"hi").unwrap().to_buffer);ctx.exit(&mut m);assert!(m.bound_imbuf.is_none());}}
