//! Rust mirror of `source/blender/nodes/NOD_math_functions.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_math_functions.hh";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written-partial: operation info tables in .cc omitted, common operations kept";

#[derive(Clone,Debug,PartialEq,Eq)] pub struct FloatMathOperationInfo{
 pub title_case_name:&'static str,pub shader_name:&'static str,pub multi_function_name:&'static str}
const fn info(t:&'static str,s:&'static str)->FloatMathOperationInfo{
 FloatMathOperationInfo{title_case_name:t,shader_name:s,multi_function_name:""}}
pub const FLOAT_OPERATIONS:&[FloatMathOperationInfo]=&[
 info("Add","add"),info("Subtract","subtract"),info("Multiply","multiply"),info("Divide","divide"),
 info("Power","power"),info("Logarithm","log"),info("Square Root","sqrt"),info("Inverse Square Root","inversesqrt"),
 info("Absolute","abs"),info("Exponent","exp"),info("Minimum","min"),info("Maximum","max"),
 info("Less Than","lessthan"),info("Greater Than","greaterthan"),info("Sign","sign"),
 info("Compare","compare"),info("Smooth Minimum","smoothmin"),info("Smooth Maximum","smoothmax"),
 info("Round","round"),info("Floor","floor"),info("Ceil","ceil"),info("Truncate","trunc"),
 info("Fraction","fract"),info("Modulo","mod"),info("Wrap","wrap"),info("Snap","snap"),
 info("Ping-Pong","pingpong"),info("Sine","sin"),info("Cosine","cos"),info("Tangent","tan"),
 info("Arcsine","asin"),info("Arccosine","acos"),info("Arctangent","atan"),info("Arctan2","atan2"),
 info("Hyperbolic Sine","sinh"),info("Hyperbolic Cosine","cosh"),info("Hyperbolic Tangent","tanh"),
 info("To Radians","radians"),info("To Degrees","degrees")];
pub fn get_float_math_operation_info(operation:i32)->Option<&'static FloatMathOperationInfo>{
 usize::try_from(operation).ok().and_then(|i|FLOAT_OPERATIONS.get(i))}
pub fn get_float3_math_operation_info(operation:i32)->Option<&'static FloatMathOperationInfo>{
 get_float_math_operation_info(operation)}
pub fn get_float_compare_operation_info(operation:i32)->Option<&'static FloatMathOperationInfo>{
 match operation{0=>FLOAT_OPERATIONS.get(12),1=>FLOAT_OPERATIONS.get(13),2=>FLOAT_OPERATIONS.get(15),_=>None}}
pub fn node_math_build_multi_function(operation:i32)->Option<String>{
 get_float_math_operation_info(operation).map(|i|format!("math:{}",i.shader_name))}
#[cfg(test)] mod tests{use super::*;#[test]fn ops(){
 assert_eq!(get_float_math_operation_info(0).unwrap().title_case_name,"Add");
 assert!(get_float_math_operation_info(999).is_none());
 assert_eq!(node_math_build_multi_function(2).as_deref(),Some("math:multiply"));}}
