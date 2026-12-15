//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/demo/arg_parser_demo.cc` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/demo/arg_parser_demo.cc";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written";

use std::collections::HashMap;
#[derive(Clone,Debug,PartialEq)]
pub enum Value{Int(i64),Double(f64),Str(String),Bool(bool)}
#[derive(Clone,Debug)]
pub struct OptionDef{pub name:String,pub help:String,pub kind:&'static str,
 pub mandatory:bool,pub default:Option<Value>}
#[derive(Clone,Debug,Default)]
pub struct ArgParser{pub command:String,defs:Vec<OptionDef>,
 synonyms:HashMap<String,String>,groups:HashMap<String,Vec<String>>,
 mandatory_groups:Vec<String>,only_one_groups:Vec<String>,
 pub values:HashMap<String,Value>,pub files:Vec<String>,pub other_names:Vec<String>}
#[derive(Debug)] pub struct ArgParserException(pub String);
impl std::fmt::Display for ArgParserException{
 fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{}",self.0)}}
impl std::error::Error for ArgParserException{}
impl ArgParser{
 pub fn new(argv:&[String])->Self{
  Self{command:argv.first().cloned().unwrap_or_default(),..Default::default()}}
 pub fn int_option(&mut self,name:&str,help:&str,mandatory:bool)->&mut Self{
  self.defs.push(OptionDef{name:name.into(),help:help.into(),kind:"int",mandatory,default:None});self}
 pub fn double_option(&mut self,name:&str,help:&str,default:f64)->&mut Self{
  self.defs.push(OptionDef{name:name.into(),help:help.into(),kind:"double",mandatory:false,
   default:Some(Value::Double(default))});self}
 pub fn string_option(&mut self,name:&str,help:&str)->&mut Self{
  self.defs.push(OptionDef{name:name.into(),help:help.into(),kind:"string",mandatory:false,default:None});self}
 pub fn bool_option(&mut self,name:&str,help:&str)->&mut Self{
  self.defs.push(OptionDef{name:name.into(),help:help.into(),kind:"bool",mandatory:false,
   default:Some(Value::Bool(false))});self}
 pub fn synonym(&mut self,alias:&str,target:&str)->&mut Self{
  self.synonyms.insert(alias.into(),target.into());self}
 pub fn option_group(&mut self,group:&str,option:&str)->&mut Self{
  self.groups.entry(group.into()).or_default().push(option.into());self}
 pub fn mandatory_group(&mut self,group:&str)->&mut Self{
  self.mandatory_groups.push(group.into());self}
 pub fn only_one_group(&mut self,group:&str)->&mut Self{
  self.only_one_groups.push(group.into());self}
 pub fn other(&mut self,name:&str)->&mut Self{self.other_names.push(name.into());self}
 fn resolve(&self,name:&str)->String{
  self.synonyms.get(name).cloned().unwrap_or_else(||name.to_string())}
 pub fn given(&self,name:&str)->bool{self.values.contains_key(&self.resolve(name))}
 pub fn get(&self,name:&str)->Option<Value>{
  let key=self.resolve(name);
  self.values.get(&key).cloned().or_else(||{
   self.defs.iter().find(|d|d.name==key).and_then(|d|d.default.clone())})}
 pub fn command_name(&self)->&str{&self.command}
 pub fn files(&self)->&[String]{&self.files}
 pub fn parse(&mut self,argv:&[String])->Result<(),ArgParserException>{
  let mut i=1;
  while i<argv.len(){
   let arg=&argv[i];
   if let Some(raw)=arg.strip_prefix('-'){
    if raw=="help"||raw=="h"{return Err(ArgParserException(self.usage()));}
    let (name,inline_val)=match raw.split_once('='){
     Some((n,v))=>(n.to_string(),Some(v.to_string())),None=>(raw.to_string(),None)};
    let key=self.resolve(&name);
    let def=self.defs.iter().find(|d|d.name==key).cloned()
     .ok_or_else(||ArgParserException(format!("unknown option -{name}")))?;
    if def.kind=="bool"{self.values.insert(key,Value::Bool(true));}
    else{
     let raw_val=match inline_val{Some(v)=>v,None=>{
      i+=1;argv.get(i).cloned()
       .ok_or_else(||ArgParserException(format!("missing value for -{name}")))?}};
     let value=match def.kind{
      "int"=>Value::Int(raw_val.parse().map_err(|_|ArgParserException(format!("bad int {raw_val}")))?),
      "double"=>Value::Double(raw_val.parse().map_err(|_|ArgParserException(format!("bad double {raw_val}")))?),
      _=>Value::Str(raw_val)};
     self.values.insert(key,value);}}
   else{self.files.push(arg.clone());}
   i+=1;}
  for def in &self.defs{
   if def.mandatory&&!self.values.contains_key(&def.name){
    return Err(ArgParserException(format!("mandatory option -{} missing",def.name)));}}
  for g in &self.mandatory_groups{
   let members=self.groups.get(g).cloned().unwrap_or_default();
   let given=members.iter().filter(|m|self.values.contains_key(*m)).count();
   if given==0{return Err(ArgParserException(format!("one of group {g} is mandatory")));}
   if self.only_one_groups.contains(g)&&given>1{
    return Err(ArgParserException(format!("only one of group {g} allowed")));}}
  Ok(())}
 pub fn usage(&self)->String{
  let mut out=format!("Usage: {} [options] [files]\n",self.command);
  for d in &self.defs{out+=&format!("  -{}  {}\n",d.name,d.help);}
  out}
}
/// Demo wiring exactly as upstream main().
pub fn build_demo_parser(argv:&[String])->ArgParser{
 let mut ap=ArgParser::new(argv);
 ap.int_option("n","An integer input.",true);
 ap.double_option("val","A double input.",1.0);
 ap.double_option("val2","A double input.",3.14);
 ap.synonym("vals","val");
 ap.string_option("name","A string input.");
 ap.bool_option("f","A switch.").bool_option("nohelp","")
   .bool_option("gra","Choice A").bool_option("grb","Choice B").bool_option("grc","Choice C");
 ap.option_group("gr","gra").option_group("gr","grb").option_group("gr","grc");
 ap.mandatory_group("gr");ap.only_one_group("gr");
 ap.other("infile").other("...");
 ap}
pub fn demo_report(ap:&ArgParser)->String{
 let mut out=format!("Parameters of '{}':\n",ap.command_name());
 if let Some(Value::Int(n))=ap.get("n"){out+=&format!("  Value of -n: {n}\n");}
 if ap.given("val"){if let Some(Value::Double(d))=ap.get("val"){
  out+=&format!("  Value of -val: {d}\n");}}
 if ap.given("val2"){if let Some(Value::Double(d))=ap.get("val2"){
  out+=&format!("  Value of -val2: {d}\n");}}
 if ap.given("name"){if let Some(Value::Str(s))=ap.get("name"){
  out+=&format!("  Value of -name: {s}\n");}}
 if ap.given("f"){out+="  -f is given\n";}
 for g in ["gra","grb","grc"]{if ap.given(g){out+=&format!("  -{g} is given\n");}}
 match ap.files().len(){
  0=>out+="  No file argument was given.\n",
  1=>out+="  1 file argument was given. It is:\n",
  n=>out+=&format!("  {n} file arguments were given. They are:\n")}
 for f in ap.files(){out+=&format!("    '{f}'\n");}
 out}
pub fn main_like(argv:&[String])->i32{
 let mut ap=build_demo_parser(argv);
 match ap.parse(argv){Ok(())=>{print!("{}",demo_report(&ap));0}Err(_)=>1}}
#[cfg(test)] mod tests{use super::*;
 fn argv(v:&[&str])->Vec<String>{v.iter().map(|s|s.to_string()).collect()}
 #[test] fn demo_parse(){let a=argv(&["demo","-n","3","-vals","2.5","-gra","in.txt"]);
  let mut ap=build_demo_parser(&a);ap.parse(&a).unwrap();
  assert_eq!(ap.get("n"),Some(Value::Int(3)));
  assert_eq!(ap.get("val"),Some(Value::Double(2.5)));
  assert_eq!(ap.files(),&["in.txt".to_string()]);
  assert!(demo_report(&ap).contains("-gra is given"));}
 #[test] fn mandatory_and_only_one(){
  let a=argv(&["demo","-gra"]);let mut ap=build_demo_parser(&a);
  assert!(ap.parse(&a).is_err()); // -n missing
  let a=argv(&["demo","-n","1","-gra","-grb"]);let mut ap=build_demo_parser(&a);
  assert!(ap.parse(&a).is_err());}
}
