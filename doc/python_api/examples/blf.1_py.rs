//! Drawing wrapped text into an image buffer with blf/imbuf.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/blf.1.py";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written-partial: blf/imbuf font, image buffer and file write (call sequence over stand-ins)";
pub const IMAGE_SIZE:(u32,u32)=(512,512); pub const FONT_SIZE:u32=20;
pub const FONT_PATH:&str="/path/to/font.ttf"; pub const OUTPUT_PATH:&str="/path/to/image.png";
#[derive(Clone,Debug,PartialEq)] pub enum Call{ NewImage(u32,u32), Load(String),
    Color(i32,[f64;4]), Size(i32,u32), Position(i32,i32,i32,i32), EnableWordWrap(i32),
    WordWrap(i32,u32), BindImbuf(i32,String), DrawBuffer(i32,String), Write(String) }
pub fn example(font_id:i32)->Vec<Call>{
    vec![Call::NewImage(IMAGE_SIZE.0,IMAGE_SIZE.1),Call::Load(FONT_PATH.into()),
        Call::Color(font_id,[1.0,1.0,1.0,1.0]),Call::Size(font_id,FONT_SIZE),
        Call::Position(font_id,0,(IMAGE_SIZE.1-FONT_SIZE) as i32,0),
        Call::EnableWordWrap(font_id),Call::WordWrap(font_id,IMAGE_SIZE.0),
        Call::BindImbuf(font_id,"sRGB".into()),
        Call::DrawBuffer(font_id,"Lots of wrapped text. ".repeat(50)),
        Call::Write(OUTPUT_PATH.into())] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn sequence(){ let calls=example(3); assert_eq!(calls.len(),10);
        assert_eq!(calls[4],Call::Position(3,0,492,0));
        match &calls[8]{Call::DrawBuffer(_,t)=>assert_eq!(t.len(),22*50),_=>panic!()} } }
