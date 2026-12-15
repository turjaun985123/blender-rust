//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_boolean_math.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_boolean_math.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 229;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeBooleanMath";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Boolean Math";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Perform a logical operation on the given boolean inputs";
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
 SocketDecl{name:"Boolean",identifier:"Boolean",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Boolean",identifier:"Boolean_001",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Boolean",identifier:"Boolean",kind:SocketKind::Bool,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["operation"];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BooleanOperation{And,Or,Not,Nand,Nor,Xor,Xnor,Imply,Nimply}
impl BooleanOperation{
 pub fn all()->[Self;9]{[Self::And,Self::Or,Self::Not,Self::Nand,Self::Nor,
  Self::Xor,Self::Xnor,Self::Imply,Self::Nimply]}
 pub fn label(&self)->&'static str{match self{
  Self::And=>"And",Self::Or=>"Or",Self::Not=>"Not",Self::Nand=>"Not And",
  Self::Nor=>"Not Or",Self::Xor=>"Exclusive Or",Self::Xnor=>"Equal",
  Self::Imply=>"Imply",Self::Nimply=>"Not Imply"}}
 pub fn input_count(&self)->usize{if *self==Self::Not{1}else{2}}
 pub fn apply(&self,a:bool,b:bool)->bool{match self{
  Self::And=>a&&b,Self::Or=>a||b,Self::Not=>!a,Self::Nand=>!(a&&b),
  Self::Nor=>!(a||b),Self::Xor=>a^b,Self::Xnor=>a==b,
  Self::Imply=>!a||b,Self::Nimply=>a&&!b}}}
pub fn execute(op:BooleanOperation,a:bool,b:bool)->bool{op.apply(a,b)}
pub fn execute_slice(op:BooleanOperation,a:&[bool],b:&[bool])->Vec<bool>{
 let n=a.len().max(b.len());
 (0..n).map(|i|op.apply(a.get(i).copied().unwrap_or(false),
                        b.get(i).copied().unwrap_or(false))).collect()}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn truth_tables(){
  assert!(execute(BooleanOperation::Imply,false,false));
  assert!(!execute(BooleanOperation::Imply,true,false));
  assert!(execute(BooleanOperation::Nimply,true,false));
  assert!(execute(BooleanOperation::Xnor,true,true));
  assert_eq!(BooleanOperation::Not.input_count(),1);}
}
