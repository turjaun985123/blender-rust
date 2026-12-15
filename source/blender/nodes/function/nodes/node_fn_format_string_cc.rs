// Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_format_string.cc`.
//
// Node definition (socket/property tables) plus execution logic over
// local stand-in types; no upstream code copied. Self-contained: this
// file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_format_string.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 863;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: dynamic width/precision identifiers and full fmt spec grammar omitted; positional/named items with common format specs implemented";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeFormatString";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Format String";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Insert values into a string using a Python and path template compatible formatting syntax";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_CONVERTER";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketKind{Bool,Int,Float,Vector,Color,String,Rotation,Matrix,
 IntVector,Menu,Geometry,Bundle,Closure,Extend}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{Input,Output}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketDecl{pub name:&'static str,pub identifier:&'static str,
 pub kind:SocketKind,pub direction:Direction}
/// Declared sockets in declaration order (dynamic sockets, where the
/// original builds them from storage, are represented by their static
/// declaration entries).
pub const SOCKETS:&[SocketDecl]=&[
 SocketDecl{name:"Format",identifier:"Format",kind:SocketKind::String,direction:Direction::Input},
 SocketDecl{name:"String",identifier:"String",kind:SocketKind::String,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

#[derive(Clone,Debug,PartialEq)]
pub enum FormatValue{Int(i32),Float(f32),String(String)}
#[derive(Clone,Debug,PartialEq)]
pub struct FormatItem{pub name:String,pub value:FormatValue}
fn format_value(value:&FormatValue,spec:&str)->Result<String,String>{
 // Spec subset: [[fill]align][sign][#][0][width][.precision][type]
 let chars:Vec<char>=spec.chars().collect();
 let mut i=0usize;
 let mut fill=' ';let mut align:Option<char>=None;
 if chars.len()>=2&&matches!(chars[1], '<' | '>' | '^'){
  fill=chars[0];align=Some(chars[1]);i=2;}
 else if !chars.is_empty()&&matches!(chars[0], '<' | '>' | '^'){
  align=Some(chars[0]);i=1;}
 let mut sign='-';
 if i<chars.len()&&matches!(chars[i],'+'|'-'|' '){sign=chars[i];i+=1;}
 let mut alt=false;
 if i<chars.len()&&chars[i]=='#' {alt=true;i+=1;}
 let mut zero_pad=false;
 if i<chars.len()&&chars[i]=='0'{zero_pad=true;i+=1;}
 let mut width=0usize;
 while i<chars.len()&&chars[i].is_ascii_digit(){
  width=width*10+chars[i].to_digit(10).unwrap()as usize;i+=1;}
 let mut precision:Option<usize>=None;
 if i<chars.len()&&chars[i]=='.'{i+=1;let mut p=0usize;
  while i<chars.len()&&chars[i].is_ascii_digit(){
   p=p*10+chars[i].to_digit(10).unwrap()as usize;i+=1;}
  precision=Some(p);}
 let ty=if i<chars.len(){Some(chars[i])}else{None};
 let body=match value{
  FormatValue::Int(v)=>{
   let neg=*v<0;let mag=(*v as i64).abs();
   let digits=match ty{
    Some('x')=>format!("{mag:x}"),Some('X')=>format!("{mag:X}"),
    Some('o')=>format!("{mag:o}"),Some('b')=>format!("{mag:b}"),
    Some('e')|Some('E')|Some('f')|Some('F')=>
      return format_value(&FormatValue::Float(*v as f32),spec),
    _=>format!("{mag}")};
   let prefix=if alt{match ty{Some('x')=>"0x",Some('X')=>"0X",
     Some('o')=>"0o",Some('b')=>"0b",_=>""}}else{""};
   let sign_str=if neg{"-"}else if sign=='+'{"+"}
     else if sign==' ' {" "}else{""};
   format!("{sign_str}{prefix}{digits}")}
  FormatValue::Float(v)=>{
   let p=precision.unwrap_or(6);
   let s=match ty{
    Some('e')=>format!("{:.*e}",p,v),Some('E')=>format!("{:.*E}",p,v),
    Some('%')=>format!("{:.*}%",p,v*100.0),
    Some('g')|Some('G')=>{
      let s=format!("{:.*}",p,v);
      s.trim_end_matches('0').trim_end_matches('.').to_string()}
    _=>format!("{:.*}",p,v)};
   if sign=='+'&&!s.starts_with('-'){format!("+{s}")}
   else if sign==' '&&!s.starts_with('-'){format!(" {s}")}else{s}}
  FormatValue::String(s)=>{
   match precision{Some(p)=>s.chars().take(p).collect(),None=>s.clone()}}};
 if body.chars().count()>=width{return Ok(body);}
 let pad=width-body.chars().count();
 let align=align.unwrap_or(
   if matches!(value,FormatValue::String(_)){'<'}else{'>'});
 if zero_pad&&align=='>'&&!matches!(value,FormatValue::String(_)){
  // Zero pad after sign/prefix.
  let split=body.find(|c:char|c.is_ascii_alphanumeric()).unwrap_or(0);
  let (head,tail)=body.split_at(split);
  return Ok(format!("{}{}{}",head,"0".repeat(pad),tail));}
 Ok(match align{
  '<'=>format!("{}{}",body,fill.to_string().repeat(pad)),
  '^'=>{let l=pad/2;format!("{}{}{}",
        fill.to_string().repeat(l),body,fill.to_string().repeat(pad-l))}
  _=>format!("{}{}",fill.to_string().repeat(pad),body)})}
/// Python/fmt-style: {}, {0}, {name}, {name:.2f}, {{ and }} escapes.
/// Mixing automatic and manual positional indices is an error, as in
/// the original. Unknown names/indices are errors.
pub fn format_string(format:&str,items:&[FormatItem])->Result<String,String>{
 let mut out=String::new();
 let chars:Vec<char>=format.chars().collect();
 let mut i=0usize;let mut auto_index=0usize;
 let mut used_auto=false;let mut used_manual=false;
 while i<chars.len(){
  match chars[i]{
   '{' if i+1<chars.len()&&chars[i+1]=='{'=>{out.push('{');i+=2;}
   '}' if i+1<chars.len()&&chars[i+1]=='}'=>{out.push('}');i+=2;}
   '}'=>{return Err(format!("Unescaped '}}' in format string: \"{format}\""));}
   '{'=>{
     let start=i;i+=1;let mut depth=1i32;let mut content=String::new();
     while i<chars.len()&&depth>0{
      match chars[i]{'{'=>{depth+=1;content.push(chars[i]);}
                     '}'=>{depth-=1;if depth>0{content.push(chars[i]);}}
                     c=>content.push(c)}
      i+=1;}
     if depth!=0{return Err(format!("Unclosed '{{' in format string: \"{format}\""));}
     let _=start;
     let (ident,spec)=match content.split_once(':'){
      Some((a,b))=>(a,b),None=>(content.as_str(),"")};
     let item=if ident.is_empty(){
       if used_manual{return Err(
         "Cannot switch from manual field specification to automatic".into());}
       used_auto=true;
       let it=items.get(auto_index)
         .ok_or_else(||format!("Input with index {auto_index} does not exist"))?;
       auto_index+=1;it}
      else if ident.chars().all(|c|c.is_ascii_digit()){
       if used_auto{return Err(
         "Cannot switch from automatic field numbering to manual".into());}
       used_manual=true;
       let idx:usize=ident.parse().map_err(|_|"Invalid index".to_string())?;
       items.get(idx)
         .ok_or_else(||format!("Input with index {idx} does not exist"))?}
      else{
       if ident.chars().next().map(|c|c.is_ascii_digit()).unwrap_or(false){
        return Err(format!("An input name cannot start with a digit: \"{ident}\""));}
       items.iter().find(|it|it.name==ident)
         .ok_or_else(||format!("Input does not exist: \"{ident}\""))?};
     out.push_str(&format_value(&item.value,spec)?);}
   c=>{out.push(c);i+=1;}}}
 Ok(out)}
pub fn execute(format:&str,items:&[FormatItem])->String{
 // On error the node reports and passes the format through stand-in.
 format_string(format,items).unwrap_or_else(|_|format.to_string())}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn formatting(){
  let items=vec![FormatItem{name:"x".into(),value:FormatValue::Float(1.23456)},
                 FormatItem{name:"n".into(),value:FormatValue::Int(42)}];
  assert_eq!(format_string("{} and {n}",&items).unwrap(),"1.234560 and 42");
  assert_eq!(format_string("{x:.2f}",&items).unwrap(),"1.23");
  assert_eq!(format_string("{n:05d}",&items).unwrap(),"00042");
  assert_eq!(format_string("{{literal}}",&items).unwrap(),"{literal}");
  assert!(format_string("{missing}",&items).is_err());
  assert!(format_string("{}", &[]).is_err());}
}
