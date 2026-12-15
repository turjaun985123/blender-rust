//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_shader.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_shader.mm";
pub const ORIGINAL_LINES: u32 = 1191;
pub const STATUS: &str = "written-partial: native MTLLibrary/MTLFunction creation, GLSL->MSL translation, pipeline-state baking and reflection parsing recorded as actions";

#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum ShaderStage { Vertex, Fragment, Geometry, Compute }
impl ShaderStage {
    pub fn label(self)->&'static str{match self{Self::Vertex=>"Vertex Shader",Self::Fragment=>"Fragment Shader",Self::Compute=>"Compute Shader",Self::Geometry=>"Geometry Shader"}}
    pub fn define(self)->&'static str{match self{Self::Vertex=>"GPU_VERTEX_SHADER",Self::Fragment=>"GPU_FRAGMENT_SHADER",Self::Geometry=>"GPU_GEOMETRY_SHADER",Self::Compute=>"GPU_COMPUTE_SHADER"}}
    pub fn entry_suffix(self)->&'static str{match self{Self::Vertex=>"_vert",Self::Fragment=>"_frag",Self::Geometry=>"_geom",Self::Compute=>"_comp"}}
}
#[derive(Clone,Debug,PartialEq)]
pub enum MtlShaderAction{
    CreateLibrary{stage:ShaderStage,source_len:usize,fast_math:bool},
    GetFunction{name:String}, CreateRenderPipeline{vertex:String,fragment:Option<String>},
    CreateComputePipeline{compute:String}, BindPipeline{id:u64}, Unbind,
    SetUniformFloat{location:i32,values:Vec<f32>}, SetUniformInt{location:i32,values:Vec<i32>},
    WarmCache{variants:usize}, CompileSpecialized{key:String},
}
#[derive(Clone,Debug,Default)]
pub struct CompileOptions{pub fast_math:bool,pub language_version:(u32,u32),pub preserve_invariance:bool}
impl CompileOptions{pub fn new()->Self{Self{fast_math:true,language_version:(2,4),preserve_invariance:false}}}
#[derive(Clone,Debug,Default)]
pub struct CreateInfoPatch{pub defines:Vec<(String,String)>,pub stage_defines:Vec<String>}
pub fn patch_create_info(stage:ShaderStage,has_geometry:bool,defines:&[(String,String)])->CreateInfoPatch{
    let mut p=CreateInfoPatch{defines:defines.to_vec(),stage_defines:vec![stage.define().into()]};
    if has_geometry{p.stage_defines.push(ShaderStage::Geometry.define().into());}
    // Upstream sanitises identifiers for MSL: non-alphanumeric/underscore dropped.
    for (k,_) in &mut p.defines{*k=k.chars().filter(|c|c.is_ascii_alphanumeric()||*c=='_').collect();}
    p
}
pub fn entry_point_name_get(base:&str,stage:ShaderStage)->String{
    let clean:String=base.chars().map(|c|if c.is_ascii_alphanumeric()||c=='_'{c}else{'_'}).collect();
    format!("{}{}",if clean.is_empty(){"main".to_string()}else{clean},stage.entry_suffix())
}
#[derive(Clone,Debug)]
pub struct MtlShader{
    pub name:String,pub vertex_source:Option<String>,pub fragment_source:Option<String>,
    pub geometry_source:Option<String>,pub compute_source:Option<String>,
    pub finalized:bool,pub bound:bool,pub pipeline_id:Option<u64>,
    pub uniforms_f:Vec<(i32,Vec<f32>)>,pub uniforms_i:Vec<(i32,Vec<i32>)>,
    pub actions:Vec<MtlShaderAction>,next_pipeline:u64,
}
impl MtlShader{
    pub fn new(name:&str)->Self{Self{name:name.into(),vertex_source:None,fragment_source:None,geometry_source:None,compute_source:None,finalized:false,bound:false,pipeline_id:None,uniforms_f:vec![],uniforms_i:vec![],actions:vec![],next_pipeline:1}}
    fn set_stage(&mut self,stage:ShaderStage,src:&str)->Result<(),String>{
        if src.trim().is_empty(){return Err(format!("empty {} source",stage.label()));}
        match stage{ShaderStage::Vertex=>self.vertex_source=Some(src.into()),ShaderStage::Fragment=>self.fragment_source=Some(src.into()),ShaderStage::Geometry=>self.geometry_source=Some(src.into()),ShaderStage::Compute=>self.compute_source=Some(src.into())}
        self.finalized=false;Ok(())
    }
    pub fn vertex_shader_from_glsl(&mut self,s:&str)->Result<(),String>{self.set_stage(ShaderStage::Vertex,s)}
    pub fn geometry_shader_from_glsl(&mut self,s:&str)->Result<(),String>{self.set_stage(ShaderStage::Geometry,s)}
    pub fn fragment_shader_from_glsl(&mut self,s:&str)->Result<(),String>{self.set_stage(ShaderStage::Fragment,s)}
    pub fn compute_shader_from_glsl(&mut self,s:&str)->Result<(),String>{self.set_stage(ShaderStage::Compute,s)}
    pub fn is_compute(&self)->bool{self.compute_source.is_some()}
    pub fn get_compile_options(&self)->CompileOptions{CompileOptions::new()}
    pub fn create_shader_library(&mut self,stage:ShaderStage)->Result<String,String>{
        let src=match stage{ShaderStage::Vertex=>&self.vertex_source,ShaderStage::Fragment=>&self.fragment_source,ShaderStage::Geometry=>&self.geometry_source,ShaderStage::Compute=>&self.compute_source};
        let src=src.as_ref().ok_or_else(||format!("missing {}",stage.label()))?;
        let opts=self.get_compile_options();
        self.actions.push(MtlShaderAction::CreateLibrary{stage,source_len:src.len(),fast_math:opts.fast_math});
        let entry=entry_point_name_get(&self.name,stage);
        self.actions.push(MtlShaderAction::GetFunction{name:entry.clone()});Ok(entry)
    }
    pub fn finalize(&mut self)->Result<u64,String>{
        if self.is_compute(){let e=self.create_shader_library(ShaderStage::Compute)?;self.actions.push(MtlShaderAction::CreateComputePipeline{compute:e});}
        else{
            if self.vertex_source.is_none(){return Err("graphics shader needs vertex stage".into());}
            let v=self.create_shader_library(ShaderStage::Vertex)?;
            let f=if self.fragment_source.is_some(){Some(self.create_shader_library(ShaderStage::Fragment)?)}else{None};
            if self.geometry_source.is_some(){let _=self.create_shader_library(ShaderStage::Geometry)?;}
            self.actions.push(MtlShaderAction::CreateRenderPipeline{vertex:v,fragment:f});
        }
        let id=self.next_pipeline;self.next_pipeline+=1;self.pipeline_id=Some(id);self.finalized=true;Ok(id)
    }
    pub fn bake_current_pipeline_state(&mut self)->Result<u64,String>{if self.finalized{Ok(self.pipeline_id.unwrap_or(0))}else{self.finalize()}}
    pub fn bake_graphic_pipeline_state(&mut self)->Result<u64,String>{if self.is_compute(){Err("not a graphics shader".into())}else{self.bake_current_pipeline_state()}}
    pub fn bake_compute_pipeline_state(&mut self)->Result<u64,String>{if !self.is_compute(){Err("not a compute shader".into())}else{self.bake_current_pipeline_state()}}
    pub fn bind(&mut self)->Result<(),String>{let id=self.bake_current_pipeline_state()?;self.bound=true;self.actions.push(MtlShaderAction::BindPipeline{id});Ok(())}
    pub fn unbind(&mut self){self.bound=false;self.actions.push(MtlShaderAction::Unbind);}
    pub fn uniform_float(&mut self,loc:i32,vals:&[f32]){self.uniforms_f.retain(|(l,_)|*l!=loc);self.uniforms_f.push((loc,vals.to_vec()));self.actions.push(MtlShaderAction::SetUniformFloat{location:loc,values:vals.to_vec()});}
    pub fn uniform_int(&mut self,loc:i32,vals:&[i32]){self.uniforms_i.retain(|(l,_)|*l!=loc);self.uniforms_i.push((loc,vals.to_vec()));self.actions.push(MtlShaderAction::SetUniformInt{location:loc,values:vals.to_vec()});}
    pub fn warm_cache(&mut self,variants:usize){self.actions.push(MtlShaderAction::WarmCache{variants});}
}
#[derive(Clone,Debug,Default)]
pub struct MtlShaderCompiler{pub compiled:Vec<String>,pub specialized:Vec<String>,pub actions:Vec<MtlShaderAction>}
impl MtlShaderCompiler{
    pub fn new()->Self{Self::default()}
    pub fn compile_shader(&mut self,shader:&mut MtlShader)->Result<u64,String>{let id=shader.finalize()?;self.compiled.push(shader.name.clone());Ok(id)}
    pub fn specialize_shader(&mut self,shader:&MtlShader,key:&str)->String{let k=format!("{}:{}",shader.name,key);self.specialized.push(k.clone());self.actions.push(MtlShaderAction::CompileSpecialized{key:k.clone()});k}
}
pub fn parse_reflection_data(names:&[&str])->Vec<(String,usize)>{names.iter().enumerate().map(|(i,n)|(n.to_string(),i)).collect()}
#[cfg(test)]mod tests{use super::*;
#[test]fn graphics_finalize_and_bind(){let mut s=MtlShader::new("my shader");s.vertex_shader_from_glsl("void main(){}").unwrap();s.fragment_shader_from_glsl("void main(){}").unwrap();s.bind().unwrap();assert!(s.bound&&s.finalized);}
#[test]fn compute_only(){let mut s=MtlShader::new("c");s.compute_shader_from_glsl("kernel").unwrap();assert!(s.bake_compute_pipeline_state().is_ok());assert!(s.bake_graphic_pipeline_state().is_err());}
#[test]fn entry_names_sanitised(){assert_eq!(entry_point_name_get("a-b",ShaderStage::Vertex),"a_b_vert");}}
