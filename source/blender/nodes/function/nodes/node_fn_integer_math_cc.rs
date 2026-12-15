//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_integer_math.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_integer_math.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 362;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeIntegerMath";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Integer Math";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Perform various math operations on the given integer inputs";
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
 SocketDecl{name:"Value",identifier:"Value",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Value",identifier:"Value_001",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Value",identifier:"Value_002",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Value",identifier:"Value",kind:SocketKind::Int,direction:Direction::Output},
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
pub enum IntegerMathOperation{Add,Subtract,Multiply,Divide,MultiplyAdd,
 Power,Minimum,Maximum,Absolute,Sign,Negate,Gcd,Lcm,
 DivideCeil,DivideFloor,DivideRound,FlooredModulo,Modulo}
impl IntegerMathOperation{
 pub fn all()->[Self;18]{[Self::Add,Self::Subtract,Self::Multiply,Self::Divide,
  Self::MultiplyAdd,Self::Power,Self::Minimum,Self::Maximum,Self::Absolute,
  Self::Sign,Self::Negate,Self::Gcd,Self::Lcm,Self::DivideCeil,Self::DivideFloor,
  Self::DivideRound,Self::FlooredModulo,Self::Modulo]}
 pub fn input_count(&self)->usize{match self{
  Self::Absolute|Self::Sign|Self::Negate=>1,
  Self::MultiplyAdd=>3,_=>2}}
 pub fn label(&self)->&'static str{match self{
  Self::Add=>"Add",Self::Subtract=>"Subtract",Self::Multiply=>"Multiply",
  Self::Divide=>"Divide",Self::MultiplyAdd=>"Multiply Add",Self::Power=>"Power",
  Self::Minimum=>"Minimum",Self::Maximum=>"Maximum",Self::Absolute=>"Absolute",
  Self::Sign=>"Sign",Self::Negate=>"Negate",Self::Gcd=>"Greatest Common Divisor",
  Self::Lcm=>"Least Common Multiple",Self::DivideCeil=>"Divide Ceil",
  Self::DivideFloor=>"Divide Floor",Self::DivideRound=>"Divide Round",
  Self::FlooredModulo=>"Floored Modulo",Self::Modulo=>"Modulo"}}
 /// Default for the second socket when the operation is chosen.
 pub fn second_input_default(&self)->i32{match self{
  Self::Multiply|Self::Divide|Self::MultiplyAdd|Self::DivideCeil
  |Self::DivideFloor|Self::DivideRound|Self::FlooredModulo|Self::Modulo=>1,
  _=>0}}
 pub fn apply(&self,a:i32,b:i32,c:i32)->i32{
  let (a,b,c)=(a as i64,b as i64,c as i64);
  let r: i64=match self{
   Self::Add=>a+b,Self::Subtract=>a-b,Self::Multiply=>a*b,
   Self::Divide=>if b==0{0}else{a/b},
   Self::MultiplyAdd=>a*b+c,
   Self::Power=>if b<0{if a==1{1}else if a==-1{if b%2==0{1}else{-1}}else{0}}
                 else{a.saturating_pow(b.min(63)as u32)},
   Self::Minimum=>a.min(b),Self::Maximum=>a.max(b),
   Self::Absolute=>a.abs(),Self::Sign=>a.signum(),Self::Negate=>-a,
   Self::Gcd=>gcd(a,b),
   Self::Lcm=>if a==0||b==0{0}else{(a/gcd(a,b)*b).abs()},
   Self::DivideCeil=>if b==0{0}else{div_ceil(a,b)},
   Self::DivideFloor=>if b==0{0}else{div_floor(a,b)},
   Self::DivideRound=>if b==0{0}else{div_round(a,b)},
   Self::FlooredModulo=>if b==0{0}else{a.rem_euclid(b)},
   Self::Modulo=>if b==0{0}else{a%b}};
  r.clamp(i32::MIN as i64,i32::MAX as i64)as i32}}
fn gcd(a:i64,b:i64)->i64{let(mut a,mut b)=(a.abs(),b.abs());
 while b!=0{let t=a%b;a=b;b=t;}a}
fn div_floor(a:i64,b:i64)->i64{let q=a/b;if a%b!=0&&(a<0)!=(b<0){q-1}else{q}}
fn div_ceil(a:i64,b:i64)->i64{let q=a/b;if a%b!=0&&(a<0)==(b<0){q+1}else{q}}
fn div_round(a:i64,b:i64)->i64{
 let q=div_floor(a,b);let r=a-q*b;
 // Round half away from zero on the floored remainder scale.
 if 2*r.abs()>=b.abs(){if (a<0)==(b<0){q+1}else{q}}else{q}}
pub fn execute(op:IntegerMathOperation,a:i32,b:i32,c:i32)->i32{op.apply(a,b,c)}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn ops(){
  assert_eq!(execute(IntegerMathOperation::DivideFloor,-7,2,0),-4);
  assert_eq!(execute(IntegerMathOperation::DivideCeil,-7,2,0),-3);
  assert_eq!(execute(IntegerMathOperation::FlooredModulo,-7,3,0),2);
  assert_eq!(execute(IntegerMathOperation::Modulo,-7,3,0),-1);
  assert_eq!(execute(IntegerMathOperation::Gcd,12,18,0),6);
  assert_eq!(execute(IntegerMathOperation::Lcm,4,6,0),12);
  assert_eq!(execute(IntegerMathOperation::MultiplyAdd,2,3,4),10);
  assert_eq!(execute(IntegerMathOperation::Divide,1,0,0),0);
  assert_eq!(execute(IntegerMathOperation::Power,2,10,0),1024);}
}
