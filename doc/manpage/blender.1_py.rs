//! Generate blender.1 man page from --help/--version text.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/manpage/blender.1.py";
pub const ORIGINAL_LINES: u32 = 230;
pub const STATUS: &str = "written-partial: subprocess extraction from Blender binary and file writing (parsing/formatting over supplied text)";
pub fn man_format(data:&str)->String{
    data.replace('-',r"\-").replace('\t',"  ").replace('\'',r"\(aq") }
#[derive(Clone,Debug,Default,PartialEq)] pub struct BlenderInfo{
    pub help:String, pub version:String, pub date:String }
pub fn asan_options(existing:&str)->String{
    format!("{existing}:exitcode=0:check_initialization_order=0:strict_init_order=0")
        .trim_start_matches(':').to_string() }
/// Parse `--version` output; date kept ISO here, caller formats "%B %d, %Y".
/// Returns (info with help trimmed of the version line, found_date).
pub fn extract_info(help:&str,version_output:&str)->BlenderInfo{
    let mut version=String::new(); let mut date=String::new(); let mut version_text=String::new();
    for line in version_output.split('\n'){
        if let Some(rest)=line.strip_prefix("Blender "){
            if version_text.is_empty(){ version_text=line.to_string(); }
            version=rest.trim().to_string();
        }else if line.trim_start().starts_with("build date:"){
            date=line.splitn(2,':').nth(1).unwrap_or("").trim().to_string(); }
        if !version.is_empty() && !date.is_empty(){ break; } }
    let mut help=help.to_string();
    if !version_text.is_empty(){
        if let Some(i)=help.find(&version_text){
            help=help[i+version_text.len()+1..].to_string(); } }
    BlenderInfo{help,version,date} }
pub const SECTIONS:[&str;6]=["NAME","SYNOPSIS","DESCRIPTION","OPTIONS","SEE ALSO","AUTHORS"];
pub fn man_page(info:&BlenderInfo)->String{
    let mut out=format!(".TH \"BLENDER\" \"1\" \"{}\" \"Blender {}\"\n",
        info.date,info.version.replace('.',r"\&."));
    out+="\n.SH NAME\nblender \\- a full-featured 3D application";
    out+="\n.SH SYNOPSIS\n.B blender [args ...] [file] [args ...]";
    out+="\n.br\n.SH DESCRIPTION\n.PP\n.B blender\nis a full-featured 3D application. ";
    out+="It supports the entirety of the 3D pipeline - modeling, rigging, animation, ";
    out+="simulation, rendering, compositing, motion tracking, and video editing.\n\n";
    out+="Use Blender to create 3D images and animations, films and commercials, ";
    out+="content for games, architectural and industrial visualizations, and ";
    out+="scientific visualizations.\n\nhttps://www.blender.org";
    out+="\n.SH OPTIONS\n\n";
    let mut lines:Vec<&str>=info.help.split('\n').map(|l|l.trim_end()).collect();
    while !lines.is_empty(){
        let mut l=lines.remove(0);
        if l.starts_with("Environment Variables:"){
            out+=".SH \"ENVIRONMENT VARIABLES\"\n";
        }else if l.ends_with(':'){
            out+=&format!(".SS \"{l}\"\n\n");
        }else if l.starts_with('-')||l.starts_with('/'){
            out+=".TP\n"; out+=&format!(".B {}\n",man_format(l));
            while !lines.is_empty(){
                let next=lines[0];
                if !next.trim().is_empty() && next.trim_start().len()==next.len(){ break; }
                out+=if l.is_empty(){".IP\n"}else{".br\n"};
                l=lines.remove(0);
                let body=l.strip_prefix('\t').unwrap_or(l);
                out+=&format!("{}\n",man_format(body)); }
        }else if l.trim().is_empty(){ out+=".br\n";
        }else{ out+=&format!("{}\n",man_format(l)); } }
    out+="\n.br\n.SH SEE ALSO\n.B luxrender(1)\n";
    out+="\n.br\n.SH AUTHORS\nThis manpage was written for a Debian GNU/Linux system by ";
    out+="Daniel Mester <mester@uni-bremen.de> and updated by Cyril Brulebois ";
    out+="<cyril.brulebois@enst-bretagne.fr> and Dan Eicher <dan@trollwerks.org>.\n";
    out }
#[derive(Clone,Debug,PartialEq)] pub struct Args{ pub output:String, pub blender:String, pub verbose:bool }
pub const ARG_SPECS:[(&str,bool,&str);3]=[
    ("--output",true,"The man page to write to."),
    ("--blender",true,"Path to the Blender binary."),
    ("--verbose",false,"Print additional progress.")];
pub fn parse_args(argv:&[&str])->Result<Args,String>{
    let (mut output,mut blender,mut verbose)=(None,None,false); let mut i=0;
    while i<argv.len(){ match argv[i]{
        "--output"=>{ i+=1; output=argv.get(i).map(|s|s.to_string()); }
        "--blender"=>{ i+=1; blender=argv.get(i).map(|s|s.to_string()); }
        "--verbose"=>verbose=true,
        other=>return Err(format!("unknown argument: {other}")) } i+=1; }
    Ok(Args{output:output.ok_or("--output required")?,
        blender:blender.ok_or("--blender required")?,verbose}) }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn format_parse_render(){
        assert_eq!(man_format("-a\t'b"),r"\-a  \(aqb");
        let info=extract_info("Blender 4.2\nRender Options:\n-b <file>\n\tRender frame",
            "noise\nBlender 4.2\n build date: 2024-07-16\n");
        assert_eq!((info.version.as_str(),info.date.as_str()),("4.2","2024-07-16"));
        let page=man_page(&info);
        assert!(page.contains(".SS \"Render Options:\"")); assert!(page.contains(r".B \-b <file>"));
        assert!(parse_args(&["--output","o","--blender","b","--verbose"]).unwrap().verbose); } }
