//! asset_listing CLI entry point.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/cli.py";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written";

pub const PROG:&str="blender -c asset_listing";
pub const DESCRIPTION:&str="Manage asset library index files.";
pub const LOG_FORMAT:&str="%(asctime)-15s %(levelname)8s %(threadName)10s %(name)16s %(message)s";
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum LogLevel{Debug,Info,Warning}
impl LogLevel{pub fn value(self)->u32{match self{Self::Debug=>10,Self::Info=>20,Self::Warning=>30}}}
pub const CLI_TABLE:&[(&str,&str)]=&[("-v/--verbose","Log DEBUG level and higher"),
 ("-q/--quiet","Log at WARNING level and higher"),
 ("generate","listing generator subcommand"),("download","listing downloader subcommand")];
#[derive(Clone,Debug,PartialEq)] pub struct ParsedArgs{pub loglevel:LogLevel,pub subcommand:Option<String>,pub rest:Vec<String>}
pub fn parse_args(args:&[String])->Result<ParsedArgs,String>{
 let mut level=LogLevel::Info;let mut i=0;
 while i<args.len(){match args[i].as_str(){
  "-v"|"--verbose"=>{level=LogLevel::Debug;i+=1;}
  "-q"|"--quiet"=>{level=LogLevel::Warning;i+=1;}
  _=>break}}
 if i>=args.len(){return Err("No subcommand was given".into());}
 Ok(ParsedArgs{loglevel:level,subcommand:Some(args[i].clone()),rest:args[i+1..].to_vec()})}
pub fn config_logging(level:LogLevel)->(u32,&'static str){(level.value(),LOG_FORMAT)}
/// Runs the subcommand stand-in, returning elapsed seconds for the info log.
pub fn main<F:FnMut(&ParsedArgs)>(args:&[String],mut dispatch:F)->Result<f64,String>{
 let parsed=parse_args(args)?;let _=config_logging(parsed.loglevel);
 let start=std::time::Instant::now();dispatch(&parsed);Ok(start.elapsed().as_secs_f64())}
#[cfg(test)] mod tests{use super::*;
 #[test] fn flags(){let p=parse_args(&["-v".into(),"generate".into()]).unwrap();
  assert_eq!(p.loglevel,LogLevel::Debug);assert!(parse_args(&[]).is_err());}}
