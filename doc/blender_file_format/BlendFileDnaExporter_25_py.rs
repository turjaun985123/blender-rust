//! SDNA catalog to browsable HTML/CSS.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/blender_file_format/BlendFileDnaExporter_25.py";
pub const ORIGINAL_LINES: u32 = 461;
pub const STATUS: &str = "written-partial: bpy save/exit and BlendFileReader file loading in main (HTML/CSS generation over catalog stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct FieldInfo{ pub type_name:String, pub name:String,
    pub size:usize, pub nested:Option<Vec<FieldInfo>>, pub is_pointer:bool }
#[derive(Clone,Debug,PartialEq)] pub struct StructInfo{ pub name:String, pub size:usize, pub fields:Vec<FieldInfo> }
#[derive(Clone,Debug,PartialEq)] pub struct CatalogInfo{ pub version:String, pub revision:String,
    pub pointer_size:usize, pub little_endianness:bool, pub structs:Vec<StructInfo> }
pub const OPTIONS:[(&str,&str);4]=[
    ("--dna-keep-blend","doesn't delete the produced blend file"),
    ("--dna-debug","logging level DEBUG"),
    ("--dna-versioned","version information in html/blend filenames"),
    ("--dna-overwrite-css","overwrite dna.css")];
pub fn usage()->String{ let mut s=String::from(
    "Usage:\n\tblender --background --python BlendFileDnaExporter_25.py [-- [options]]\nOptions:\n");
    for (flag,help) in OPTIONS{ s+=&format!("\t{flag}: {help}\n"); } s }
pub fn output_stem(versioned:bool,arch:&str,byteorder:&str,version:&[u32],hash:&str)->String{
    if versioned{ let v=version.iter().map(|n|n.to_string()).collect::<Vec<_>>().join("_");
        format!("dna-{arch}-{byteorder}_endian-{v}-{hash}") } else { "dna".into() } }
pub fn should_write_css(exists:bool,args:&[&str])->bool{
    !exists || args.contains(&"--dna-overwrite-css") }
pub fn indent(input:&str,dent:i32)->String{ let mut out=String::new();
    for line in input.split('\n'){
        if dent<0{ let d=(-dent) as usize;
            out+=line.get(d..).unwrap_or(""); }
        else if dent==0{ out+=line.trim_start(); }
        else{ out+=&" ".repeat(dent as usize); out+=line; }
        out.push('\n'); } out }
pub fn format_html(input:&str)->String{
    let diff=[("\n<!DOCTYPE","<!DOCTYPE"),("\n</ul>","</ul>"),("<a name","\n<a name"),
        ("<tr>\n","<tr>"),("<tr>","  <tr>"),("</th>\n","</th>"),("</td>\n","</td>"),
        ("<tbody>\n","<tbody>")];
    let mut out=indent(input,0);
    for (k,v) in diff{ out=out.replace(k,v); } out }
fn short_name(name:&str)->String{ let s=name.replace(['*','(',')'],"");
    match s.find('['){Some(i)=>s[..i].to_string(),None=>s} }
fn field_rows(fields:&[FieldInfo],parent:Option<&str>,struct_name:&str,offset:&mut usize)->String{
    let mut out=String::new();
    for f in fields{
        let reference=match parent{Some(p)=>format!("{p}.{}",short_name(&f.name)),
            None=>short_name(&f.name)};
        if let Some(nested)=&f.nested{
            if !f.is_pointer{ out+=&field_rows(nested,Some(&reference),struct_name,offset); continue; } }
        let shown_struct=if parent.is_some(){
            format!("<a href=\"#{struct_name}\">{struct_name}</a>") } else { struct_name.to_string() };
        out+=&format!("<tr><td>{reference}</td><td>{shown_struct}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
            f.type_name,f.name,*offset,f.size);
        *offset+=f.size; }
    out }
pub fn structure_html(s:&StructInfo)->String{
    let mut offset=0usize;
    format!("<h2><a name=\"{0}\">{0}</a> ({1} bytes)</h2>\n<table>\n{2}</table>\n",
        s.name,s.size,field_rows(&s.fields,None,&s.name,&mut offset)) }
pub fn write_to_html(cat:&CatalogInfo)->String{
    let bitness=if cat.pointer_size==8{"64 bit"}else{"32 bit"};
    let endianness=if cat.little_endianness{"Little endianness"}else{"Big endianness"};
    let mut list=String::new(); let mut content=String::new();
    for (i,s) in cat.structs.iter().enumerate(){
        list+=&format!("<li class=\"multicolumn\">({i}) <a href=\"#{0}\">{0}</a></li>\n",s.name);
        content+=&structure_html(s); }
    format_html(&format!(concat!(
        "<!DOCTYPE html>\n<html>\n<head>\n",
        "<link rel=\"stylesheet\" type=\"text/css\" href=\"dna.css\" media=\"screen, print\" />\n",
        "<meta http-equiv=\"Content-Type\" content=\"text/html\"; charset=\"ISO-8859-1\" />\n",
        "<title>The mystery of the blend</title>\n</head>\n<body>\n",
        "<div class=title>\nBlender {}<br/>\nInternal SDNA structures\n</div>\n",
        "Architecture: {} {}<br/>\nBuild revision: {}<br/>\n",
        "<h1>Index of blender structures</h1>\n<ul class=multicolumn>\n{}</ul>\n{}</body>\n</html>"),
        cat.version,bitness,endianness,cat.revision,list,content)) }
pub const CSS_SELECTORS:[&str;16]=["body","div.title","h1","h1, h2","h1:hover","h3","table",
    "caption","th","tr","td","label","ul.multicolumn","li.multicolumn","a","a:hover"];
pub fn write_to_css()->String{
    let mut css=String::from("@CHARSET \"ISO-8859-1\";\n\n");
    for sel in CSS_SELECTORS{
        css+=sel; css+=" {\n";
        if sel=="h1"{ css+="page-break-before: always;\n"; }
        if sel=="ul.multicolumn"{ css+="list-style:none;\n"; }
        css+="}\n\n"; }
    indent(&css,0) }
/// Ordered main() steps; bpy/filesystem actions named, decisions kept as data.
pub fn main_steps(blend_exists:bool,keep_blend:bool,css_exists:bool,background:bool,args:&[&str])
    ->Vec<&'static str>{
    let mut steps=vec![if blend_exists{"found blend file"}else{"write temp blend file (bpy)"},
        "openBlendFile + BlendFile","close handle"];
    steps.push(if keep_blend{"keep blend"}else{"delete blend"});
    steps.push("export sdna to html");
    if should_write_css(css_exists,args){ steps.push("write css"); }
    if !background{ steps.push("quit blender (bpy)"); }
    steps }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn html_css_and_steps(){
        let cat=CatalogInfo{version:"2.54".into(),revision:"Unknown".into(),pointer_size:8,
            little_endianness:true,structs:vec![StructInfo{name:"ID".into(),size:8,fields:vec![
                FieldInfo{type_name:"char".into(),name:"name[8]".into(),size:8,nested:None,is_pointer:false}]}]};
        let html=write_to_html(&cat);
        assert!(html.contains("64 bit Little endianness")); assert!(html.contains("#ID"));
        assert!(write_to_css().contains("ul.multicolumn"));
        assert_eq!(output_stem(true,"x86_64","little",&[2,54],"abc"),
            "dna-x86_64-little_endian-2_54-abc");
        assert_eq!(main_steps(false,false,false,true,&[]).len(),5); } }
