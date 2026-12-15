//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_vertex_attribute_object.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_vertex_attribute_object.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 289;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: batch/immediate vertex formats modelled as attribute records; dummy buffer substitution preserved";

#[derive(Clone,Debug)] pub struct FormatAttr{pub name:String,pub format:u32,pub offset:u32,
  pub comp_len:u32}
#[derive(Clone,Debug)] pub struct VertexFormat{pub attrs:Vec<FormatAttr>,pub stride:u32,
  pub packed:bool}
#[derive(Clone,Debug)] pub struct ShaderAttr{pub name:String,pub location:u32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct BindingDesc{pub binding:u32,pub stride:u32,pub rate:u32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct AttributeDesc{pub location:u32,
  pub binding:u32,pub format:u32,pub offset:u32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct BufferBinding{pub binding:u32,
  pub buffer:u64,pub offset:u64}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct VertexInput{
  pub bindings:Vec<BindingDesc>,pub attributes:Vec<AttributeDesc>}
#[derive(Clone,Debug,Default)] pub struct Vao{pub input:VertexInput,
  pub buffers:Vec<BufferBinding>,pub key:i64}
impl Vao{
  pub fn clear(&mut self){*self=Self::default();self.key=-1;}
  pub fn update_bindings(&mut self,shader_attrs:&[ShaderAttr],
      buffers:&[(VertexFormat,u64,u64,bool)],dummy_buffer:u64){
    // buffers: (format, handle, offset, is_instance)
    self.input=VertexInput::default();self.buffers.clear();
    for(format,handle,offset,is_instance)in buffers{
      let binding=self.input.bindings.len()as u32;
      self.input.bindings.push(BindingDesc{binding,stride:format.stride,
        rate:if *is_instance{1}else{0}});
      self.buffers.push(BufferBinding{binding,
        buffer:if *handle==0{dummy_buffer}else{*handle},offset:*offset});
      for attr in &format.attrs{
        if let Some(sa)=shader_attrs.iter().find(|s|s.name==attr.name){
          self.input.attributes.push(AttributeDesc{location:sa.location,binding,
            format:attr.format,offset:attr.offset});}}}
    // Shader attributes with no matching buffer attribute get a dummy binding.
    for sa in shader_attrs{
      if !self.input.attributes.iter().any(|a|a.location==sa.location){
        let binding=self.input.bindings.len()as u32;
        self.input.bindings.push(BindingDesc{binding,stride:0,rate:0});
        self.buffers.push(BufferBinding{binding,buffer:dummy_buffer,offset:0});
        self.input.attributes.push(AttributeDesc{location:sa.location,binding,
          format:0,offset:0});}}
    self.input.attributes.sort_by_key(|a|a.location); }
  pub fn update_bindings_immediate(&mut self,shader_attrs:&[ShaderAttr],
      format:&VertexFormat,buffer:u64,offset:u64,dummy_buffer:u64){
    self.update_bindings(shader_attrs,&[(format.clone(),buffer,offset,false)],dummy_buffer);}
  pub fn update_key(&mut self,pool:&mut Vec<VertexInput>)->i64{
    if let Some(i)=pool.iter().position(|v|*v==self.input){self.key=i as i64;}
    else{pool.push(self.input.clone());self.key=(pool.len()-1)as i64;}
    self.key }
  pub fn bind(&self,out:&mut Vec<BufferBinding>){out.extend_from_slice(&self.buffers);}
  pub fn debug_print(&self)->String{format!("VAO bindings={:?} attributes={:?}",
    self.input.bindings,self.input.attributes)} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn missing_attr_uses_dummy(){let shader=vec![
   ShaderAttr{name:"pos".into(),location:0},ShaderAttr{name:"nor".into(),location:1}];
  let fmt=VertexFormat{attrs:vec![FormatAttr{name:"pos".into(),format:106,offset:0,comp_len:3}],
    stride:12,packed:false};
  let mut vao=Vao::default();vao.update_bindings(&shader,&[(fmt,10,0,false)],99);
  assert_eq!(vao.input.attributes.len(),2);
  assert!(vao.buffers.iter().any(|b|b.buffer==99));
  let mut pool=vec![];assert_eq!(vao.update_key(&mut pool),0);}
 #[test] fn instance_rate(){let shader=vec![ShaderAttr{name:"i".into(),location:0}];
  let fmt=VertexFormat{attrs:vec![FormatAttr{name:"i".into(),format:106,offset:0,comp_len:3}],
    stride:12,packed:false};
  let mut vao=Vao::default();vao.update_bindings(&shader,&[(fmt,5,0,true)],1);
  assert_eq!(vao.input.bindings[0].rate,1);}}
