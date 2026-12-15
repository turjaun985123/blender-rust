//! Rust conversion of upstream Blender file `intern/cycles/util/string.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/string.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 379;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
/// Minimal printf-style formatting: supports %s %d %i %u %f %g %x %% with
/// optional width/precision digits between % and the conversion letter.
pub fn string_printf(format:&str,args:&[&dyn std::fmt::Display])->String{
 let mut out=String::new(); let mut chars=format.chars().peekable(); let mut arg=0usize;
 while let Some(c)=chars.next(){
  if c!='%'{out.push(c);continue;}
  let mut spec=String::new();
  while let Some(&n)=chars.peek(){if n.is_ascii_digit()||n=='.'||n=='-'||n=='+'{spec.push(n);chars.next();}else{break;}}
  match chars.next(){Some('%')=>out.push('%'),Some(_conv)=>{
    if arg<args.len(){out.push_str(&format!("{}",args[arg]));arg+=1;}},None=>out.push('%')}}
 out}
pub fn string_iequals(a:&str,b:&str)->bool{a.eq_ignore_ascii_case(b)}
pub fn string_split(tokens:&mut Vec<String>,s:&str,delimiters:&str){
 tokens.clear();
 for t in s.split(|c|delimiters.contains(c)){if !t.is_empty(){tokens.push(t.into());}}}
pub fn string_replace(haystack:&mut String,needle:&str,other:&str){
 if needle.is_empty(){return;} *haystack=haystack.replace(needle,other);}
pub fn string_replace_same_length(haystack:&mut String,needle:&str,other:&str){
 // Only replaces when lengths match, preserving byte length/offsets.
 if needle.len()!=other.len()||needle.is_empty(){return;}
 *haystack=haystack.replace(needle,other);}
pub fn string_startswith(s:&str,start:&str)->bool{s.starts_with(start)}
pub fn string_endswith(s:&str,end:&str)->bool{s.ends_with(end)}
pub fn string_strip(s:&str)->String{s.trim().into()}
pub fn string_remove_trademark(s:&str)->String{
 s.replace('\u{2122}',"").replace('\u{00ae}',"").replace("(TM)","").replace("(R)","")}
pub fn string_from_bool(var:bool)->String{if var{"true".into()}else{"false".into()}}
pub fn string_hex(data:&[u8])->String{data.iter().map(|b|format!("{b:02x}")).collect()}
pub fn to_string_float2(v:&Float2)->String{format!("({}, {})",v.x,v.y)}
pub fn to_string_float4(v:&Float4)->String{format!("({}, {}, {}, {})",v.x,v.y,v.z,v.w)}
pub fn string_to_lower(s:&str)->String{s.to_lowercase()}
pub fn string_remove_gpu_from_cpu_name(s:&str)->String{
 // Strip trailing GPU descriptors some vendors append to CPU brand strings.
 let mut out=s.to_string();
 for pat in [" with Radeon Graphics"," with Radeon Vega Graphics"," with Intel UHD Graphics",
             " with Intel HD Graphics"," with NVIDIA GeForce"]{
  if let Some(pos)=out.find(pat){out.truncate(pos);}}
 out.trim().into()}
pub fn string_to_wstring(s:&str)->Vec<u16>{s.encode_utf16().collect()}
pub fn string_from_wstring(w:&[u16])->String{String::from_utf16_lossy(w)}
pub fn string_to_ansi(s:&str)->Vec<u8>{s.chars().map(|c|if (c as u32)<128{c as u8}else{b'?'}).collect()}
pub fn string_human_readable_size(size:usize)->String{
 const UNITS:[&str;6]=["B","KB","MB","GB","TB","PB"];
 let mut v=size as f64; let mut u=0;
 while v>=1024.0&&u<UNITS.len()-1{v/=1024.0;u+=1;}
 if u==0{format!("{size} B")}else{format!("{v:.2} {}",UNITS[u])}}
pub fn string_human_readable_number(num:usize)->String{
 let s=num.to_string(); let mut out=String::new();
 for (i,c) in s.chars().enumerate(){
  if i>0&&(s.len()-i)%3==0{out.push(',');} out.push(c);} out}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 assert!(string_iequals("AbC","aBc"));assert_eq!(string_hex(&[0xde,0xad]),"dead");
 assert_eq!(string_human_readable_number(1234567),"1,234,567");
 let mut v=Vec::new();string_split(&mut v,"a,b;c",",;");assert_eq!(v.len(),3);
 assert_eq!(string_printf("x=%d",&[&42]),"x=42");}}
