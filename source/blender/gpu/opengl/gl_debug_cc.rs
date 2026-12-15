// Rust conversion of upstream Blender `source/blender/gpu/opengl/gl_debug.cc` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_debug.cc";
pub const ORIGINAL_LINES: u32 = 495;
pub const STATUS: &str = "written-partial: native KHR_debug callback registration, timer queries and RenderDoc capture recorded as actions; message filtering/labelling logic reproduced";

pub const TRIM_NVIDIA_BUFFER_INFO:bool=true;
pub const TRIM_SHADER_STATS_INFO:bool=true;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum DebugType{Error,DeprecatedBehavior,UndefinedBehavior,Portability,Performance,Marker,PushGroup,PopGroup,Other}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Severity{High,Medium,Low,Notification}
pub fn should_log(ty:DebugType,severity:Severity,message:&str)->bool{
    // Push/pop group messages only mark grouping for frame analyzers.
    if matches!(ty,DebugType::PushGroup|DebugType::PopGroup){return false;}
    if TRIM_NVIDIA_BUFFER_INFO&&message.contains("Buffer detailed info"){return false;}
    if TRIM_SHADER_STATS_INFO&&message.contains("Shader Stats"){return false;}
    severity!=Severity::Notification||ty==DebugType::Error}
pub fn severity_label(s:Severity)->&'static str{match s{Severity::High=>"High",Severity::Medium=>"Medium",Severity::Low=>"Low",Severity::Notification=>"Notification"}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum GlError{NoError,InvalidEnum,InvalidValue,InvalidOperation,StackOverflow,StackUnderflow,OutOfMemory,InvalidFramebufferOperation,Unknown(u32)}
pub fn gl_error_name(e:GlError)->String{match e{
    GlError::NoError=>"GL_NO_ERROR".into(),GlError::InvalidEnum=>"GL_INVALID_ENUM".into(),
    GlError::InvalidValue=>"GL_INVALID_VALUE".into(),GlError::InvalidOperation=>"GL_INVALID_OPERATION".into(),
    GlError::StackOverflow=>"GL_STACK_OVERFLOW".into(),GlError::StackUnderflow=>"GL_STACK_UNDERFLOW".into(),
    GlError::OutOfMemory=>"GL_OUT_OF_MEMORY".into(),GlError::InvalidFramebufferOperation=>"GL_INVALID_FRAMEBUFFER_OPERATION".into(),
    GlError::Unknown(code)=>format!("Unknown GL error: {:x}",code)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum ObjectType{FragmentShader,GeometryShader,VertexShader,ComputeShader,Shader,Program,Sampler,Texture,Framebuffer,VertexArray,UniformBuffer,Buffer,Other}
pub fn object_label_prefix(t:ObjectType)->&'static str{match t{
    ObjectType::FragmentShader|ObjectType::GeometryShader|ObjectType::VertexShader|ObjectType::ComputeShader|ObjectType::Shader|ObjectType::Program=>"SHD-",
    ObjectType::Sampler=>"SAM-",ObjectType::Texture=>"TEX-",ObjectType::Framebuffer=>"FBO-",
    ObjectType::VertexArray=>"VAO-",ObjectType::UniformBuffer=>"UBO-",ObjectType::Buffer=>"BUF-",ObjectType::Other=>""}}
pub fn object_label_suffix(t:ObjectType)->&'static str{match t{ObjectType::FragmentShader=>"-Frag",ObjectType::GeometryShader=>"-Geom",ObjectType::VertexShader=>"-Vert",_=>""}}
pub fn object_label(t:ObjectType,name:&str)->String{format!("{}{}{}",object_label_prefix(t),name,object_label_suffix(t))}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{EnableDebugOutput{synchronous:bool},RegisterCallback,Log{severity:Severity,message:String,groups:Vec<String>},PushDebugGroup(String),PopDebugGroup,BeginTimerQuery(String),EndTimerQuery,ProfileReport(Vec<(String,f64)>),CaptureBegin(String),CaptureEnd,CreateCaptureScope(String),BeginCaptureScope,EndCaptureScope,UnbindAllUbo,UnbindAllSsbo,ObjectLabel(String),CheckError(String)}
#[derive(Clone,Debug,Default)]
pub struct GlDebug{pub groups:Vec<String>,pub callbacks:bool,pub bound_ubo:u16,pub bound_ssbo:u16,pub timings:Vec<(String,f64)>,pub actions:Vec<Action>}
impl GlDebug{
    pub fn new()->Self{Self::default()}
    pub fn init_gl_callbacks(&mut self,supported:bool){
        if supported&&!self.callbacks{self.callbacks=true;self.actions.push(Action::EnableDebugOutput{synchronous:true});self.actions.push(Action::RegisterCallback);}}
    pub fn debug_callback(&mut self,ty:DebugType,severity:Severity,message:&str){
        if should_log(ty,severity,message){self.actions.push(Action::Log{severity,message:message.into(),groups:self.groups.clone()});}}
    pub fn raise_gl_error(&mut self,info:&str){self.actions.push(Action::Log{severity:Severity::High,message:info.into(),groups:self.groups.clone()});}
    pub fn check_gl_error(&mut self,info:&str,error:GlError)->bool{
        self.actions.push(Action::CheckError(info.into()));
        if error!=GlError::NoError{self.raise_gl_error(&format!("{} : {}",gl_error_name(error),info));return false;}true}
    pub fn check_gl_resources(&mut self,info:&str){self.actions.push(Action::CheckError(info.into()));}
    pub fn object_label(&mut self,t:ObjectType,name:&str){self.actions.push(Action::ObjectLabel(object_label(t,name)));}
    pub fn debug_group_begin(&mut self,name:&str,_index:i32){self.groups.push(name.into());self.actions.push(Action::PushDebugGroup(name.into()));}
    pub fn debug_group_end(&mut self){self.groups.pop();self.actions.push(Action::PopDebugGroup);}
    pub fn process_frame_timings(&mut self,queries:&[(String,u64,u64,bool)])->Vec<(String,f64)>{
        // Timer results are nanosecond timestamps; report milliseconds.
        let out:Vec<(String,f64)>=queries.iter().filter(|q|q.3).map(|q|(q.0.clone(),(q.2.saturating_sub(q.1))as f64/1_000_000.0)).collect();
        self.timings.extend(out.clone());self.actions.push(Action::ProfileReport(out.clone()));out}
    pub fn debug_capture_begin(&mut self,title:&str)->bool{self.actions.push(Action::CaptureBegin(title.into()));true}
    pub fn debug_capture_end(&mut self){self.actions.push(Action::CaptureEnd);}
    pub fn debug_capture_scope_create(&mut self,name:&str)->u64{self.actions.push(Action::CreateCaptureScope(name.into()));1}
    pub fn debug_capture_scope_begin(&mut self,_scope:u64)->bool{self.actions.push(Action::BeginCaptureScope);true}
    pub fn debug_capture_scope_end(&mut self,_scope:u64){self.actions.push(Action::EndCaptureScope);}
    pub fn debug_unbind_all_ubo(&mut self){self.bound_ubo=0;self.actions.push(Action::UnbindAllUbo);}
    pub fn debug_unbind_all_ssbo(&mut self){self.bound_ssbo=0;self.actions.push(Action::UnbindAllSsbo);}
}
#[cfg(test)]mod tests{use super::*;
#[test]fn filtering(){assert!(!should_log(DebugType::PushGroup,Severity::High,"x"));assert!(!should_log(DebugType::Other,Severity::High,"Buffer detailed info: foo"));assert!(should_log(DebugType::Error,Severity::High,"boom"));}
#[test]fn labels(){assert_eq!(object_label(ObjectType::VertexShader,"main"),"SHD-main-Vert");assert_eq!(object_label(ObjectType::Texture,"albedo"),"TEX-albedo");}
#[test]fn timings_ms(){let mut d=GlDebug::new();let out=d.process_frame_timings(&[("passes".into(),1_000_000,3_500_000,true)]);assert_eq!(out[0].1,2.5);}}
