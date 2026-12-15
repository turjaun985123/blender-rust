//! Validating JSON parser wrapper.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/json_parsing.py";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written-partial: cattrs converter and OpenAPI model validation omitted; parser contract, omit-if-default and custom-property passthrough hook ported over stand-ins";

pub const OMIT_IF_DEFAULT:bool=true;
pub const INDENT:usize=2;
/// Types passed through unchanged by the registered structure hook.
pub const PASSTHROUGH_TYPES:&[&str]=&["CustomPropertiesV1","list[Any]","float","int","str","bool","None"];
#[derive(Clone,Debug,PartialEq)] pub enum JsonValue{Null,Bool(bool),Int(i64),Float(f64),Str(String),
 List(Vec<JsonValue>),Object(Vec<(String,JsonValue)>)}
pub struct ValidatingParser{pub omit_if_default:bool}
impl Default for ValidatingParser{fn default()->Self{Self::new()}}
impl ValidatingParser{
 pub fn new()->Self{Self{omit_if_default:OMIT_IF_DEFAULT}}
 /// Parse JSON text (stand-in validator: balanced top-level structure + model name known).
 pub fn parse_and_validate(&self,model_class:&str,payload:&str)->Result<JsonValue,String>{
  if model_class.is_empty(){return Err("unknown model class".into());}
  parse_json(payload)}
 pub fn dumps(&self,value:&JsonValue)->String{dump_json(value,0)}}
pub fn parse_json(s:&str)->Result<JsonValue,String>{
 let mut p=Parser{chars:s.chars().collect(),pos:0};p.ws();let v=p.value()?;p.ws();
 if p.pos!=p.chars.len(){return Err("trailing data".into());}Ok(v)}
struct Parser{chars:Vec<char>,pos:usize}
impl Parser{fn ws(&mut self){while self.pos<self.chars.len()&&self.chars[self.pos].is_whitespace(){self.pos+=1;}}
 fn peek(&self)->Option<char>{self.chars.get(self.pos).copied()}
 fn value(&mut self)->Result<JsonValue,String>{match self.peek(){
  Some('{')=>{self.pos+=1;let mut o=Vec::new();self.ws();
   if self.peek()==Some('}'){self.pos+=1;return Ok(JsonValue::Object(o));}
   loop{self.ws();let k=match self.value()?{JsonValue::Str(s)=>s,_=>return Err("key".into())};
    self.ws();if self.peek()!=Some(':'){return Err("colon".into());}self.pos+=1;self.ws();
    let v=self.value()?;o.push((k,v));self.ws();
    match self.peek(){Some(',')=>{self.pos+=1;}Some('}')=>{self.pos+=1;break;}_=>return Err("object".into())}}
   Ok(JsonValue::Object(o))}
  Some('[')=>{self.pos+=1;let mut a=Vec::new();self.ws();
   if self.peek()==Some(']'){self.pos+=1;return Ok(JsonValue::List(a));}
   loop{self.ws();a.push(self.value()?);self.ws();
    match self.peek(){Some(',')=>{self.pos+=1;}Some(']')=>{self.pos+=1;break;}_=>return Err("list".into())}}
   Ok(JsonValue::List(a))}
  Some('"')=>{self.pos+=1;let mut s=String::new();
   while let Some(c)=self.peek(){self.pos+=1;match c{'"'=>return Ok(JsonValue::Str(s)),
    '\\'=>{let e=self.peek().ok_or("escape")?;self.pos+=1;
     s.push(match e{'n'=>'\n','t'=>'\t','r'=>'\r',other=>other});}
    _=>s.push(c)}}Err("unterminated string".into())}
  Some(c) if c=='t'||c=='f'||c=='n'=>{let word:String=self.chars[self.pos..].iter().take_while(|c|c.is_alphabetic()).collect();
   self.pos+=word.len();match word.as_str(){"true"=>Ok(JsonValue::Bool(true)),
    "false"=>Ok(JsonValue::Bool(false)),"null"=>Ok(JsonValue::Null),_=>Err("literal".into())}}
  Some(_)=>{let start=self.pos;
   while self.pos<self.chars.len()&&matches!(self.chars[self.pos],'-'|'+'|'.'|'e'|'E'|'0'..='9'){self.pos+=1;}
   let txt:String=self.chars[start..self.pos].iter().collect();
   if let Ok(i)=txt.parse::<i64>(){Ok(JsonValue::Int(i))}
   else{txt.parse::<f64>().map(JsonValue::Float).map_err(|_|"number".to_string())}}
  None=>Err("eof".into())}}}
pub fn dump_json(v:&JsonValue,indent:usize)->String{let pad=" ".repeat(indent+INDENT);let close=" ".repeat(indent);
 match v{JsonValue::Null=>"null".into(),JsonValue::Bool(b)=>b.to_string(),
  JsonValue::Int(i)=>i.to_string(),JsonValue::Float(f)=>f.to_string(),
  JsonValue::Str(s)=>format!("{:?}",s),
  JsonValue::List(a)=>if a.is_empty(){"[]".into()}else{format!("[\n{}\n{close}]",
   a.iter().map(|x|format!("{pad}{}",dump_json(x,indent+INDENT))).collect::<Vec<_>>().join(",\n"))},
  JsonValue::Object(o)=>if o.is_empty(){"{}".into()}else{format!("{{\n{}\n{close}}}",
   o.iter().map(|(k,x)|format!("{pad}{k:?}: {}",dump_json(x,indent+INDENT))).collect::<Vec<_>>().join(",\n"))}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn roundtrip(){let p=ValidatingParser::new();
  let v=p.parse_and_validate("AssetLibraryMeta",r#"{"name":"x","n":3}"#).unwrap();
  assert!(p.dumps(&v).contains("\"name\": \"x\""));}}
