//! Image loading entry points: probe file types, resolve colorspace and
//! alpha handling, thumbnails.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/readimage.cc";
pub const ORIGINAL_LINES: u32 = 281;
pub const STATUS: &str = "written-partial: OCIO colorspace lookup/file-rules/linearize and mmap behind provider traits; file-type probing via loader callbacks";
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ImBufFlags(pub u32);
impl ImBufFlags{
    pub const ZERO:Self=Self(0);pub const BYTE_DATA:Self=Self(1);
    pub const METADATA:Self=Self(8);pub const ALPHA_DETECT:Self=Self(16);
    pub const ALPHA_PREMUL:Self=Self(32);pub const ALPHA_IGNORE:Self=Self(64);
    pub const ALPHA_CHANNEL_PACKED:Self=Self(128);
    pub const NO_COLORSPACE_CONVERT:Self=Self(256);pub const TEST:Self=Self(4);
    pub fn contains(self,o:Self)->bool{self.0&o.0==o.0}}
impl std::ops::BitOr for ImBufFlags{type Output=Self;
    fn bitor(self,o:Self)->Self{Self(self.0|o.0)}}
impl std::ops::BitOrAssign for ImBufFlags{
    fn bitor_assign(&mut self,o:Self){self.0|=o.0;}}
pub const COLOR_ROLE_DEFAULT_FLOAT:i32=1;
pub const COLOR_ROLE_DEFAULT_BYTE:i32=0;
/// 100 MiB thumbnail skip limit (THUMB_SIZE_MAX upstream value class).
pub const THUMB_SIZE_MAX:usize=100*1024*1024;
#[derive(Clone,Debug,Default)]
pub struct ImBuf{pub x:usize,pub y:usize,pub flags:ImBufFlags,
    pub byte_data:Option<Vec<u8>>,pub float_data:Option<Vec<f32>>,
    pub channels:usize,pub filepath:String,
    pub byte_colorspace:Option<String>,pub float_colorspace:Option<String>,
    pub metadata:Vec<(String,String)>}
#[derive(Clone,Debug,Default)]
pub struct ImFileColorSpace{pub is_hdr_float:bool,
    pub metadata_colorspace:String}
#[derive(Clone,Debug,Default)]
pub struct ColorspaceSettings{pub name:String}

pub trait ColorManagement{
    fn colorspace_exists(&self,name:&str)->bool;
    fn space_from_filepath_rules(&self,filepath:&str)->Option<String>;
    fn role_colorspace_name(&self,role:i32)->String;
    fn space_name_is_data(&self,name:&str)->bool;
    fn make_linear(&mut self,ibuf:&mut ImBuf,colorspace:&str);
}
fn premultiply(ibuf:&mut ImBuf){
    if let Some(f)=ibuf.float_data.as_mut(){
        for px in f.chunks_exact_mut(4){let a=px[3];
            px[0]*=a;px[1]*=a;px[2]*=a;} } }
fn unpremultiply(ibuf:&mut ImBuf){
    if let Some(b)=ibuf.byte_data.as_mut(){
        for px in b.chunks_exact_mut(4){
            if px[3]!=0&&px[3]!=255{
                for c in 0..3{
                    px[c]=((px[c] as u32*255)/px[3] as u32).min(255) as u8; } } } } }
fn rectfill_alpha(ibuf:&mut ImBuf,value:f32){
    if let Some(f)=ibuf.float_data.as_mut(){
        for px in f.chunks_exact_mut(4){px[3]=value;} }
    if let Some(b)=ibuf.byte_data.as_mut(){
        for px in b.chunks_exact_mut(4){px[3]=(value*255.0) as u8;} } }

pub fn handle_colorspace_and_alpha(cm:&mut dyn ColorManagement,
    ibuf:&mut ImBuf,flags:ImBufFlags,filepath:Option<&str>,
    file_colorspace:&ImFileColorSpace,
    settings:Option<&mut ColorspaceSettings>){
    let settings_present=settings.is_some();
    let new_colorspace=
        if let Some(s)=settings.as_deref().filter(|s|!s.name.is_empty()){
            s.name.clone()
        } else if !file_colorspace.metadata_colorspace.is_empty()
            &&cm.colorspace_exists(&file_colorspace.metadata_colorspace){
            file_colorspace.metadata_colorspace.clone()
        } else if let Some(fp)=filepath
            .and_then(|p|cm.space_from_filepath_rules(p)){
            fp
        } else {
            cm.role_colorspace_name(if file_colorspace.is_hdr_float{
                COLOR_ROLE_DEFAULT_FLOAT}else{COLOR_ROLE_DEFAULT_BYTE}) };
    if let Some(s)=settings{
        if s.name.is_empty(){s.name=new_colorspace.clone();}
        if ibuf.byte_data.is_some()&&ibuf.float_data.is_none(){
            ibuf.byte_colorspace=Some(new_colorspace.clone()); } }
    let is_data=settings_present&&settings_is_data(cm,&new_colorspace);
    let alpha_flags=if flags.contains(ImBufFlags::ALPHA_DETECT){
        ibuf.flags}else{flags};
    if is_data||flags.contains(ImBufFlags::ALPHA_CHANNEL_PACKED){
        ibuf.flags|=ImBufFlags::ALPHA_CHANNEL_PACKED;
    } else if flags.contains(ImBufFlags::ALPHA_IGNORE){
        rectfill_alpha(ibuf,1.0);
        ibuf.flags|=ImBufFlags::ALPHA_IGNORE;
    } else if alpha_flags.contains(ImBufFlags::ALPHA_PREMUL){
        if ibuf.byte_data.is_some(){unpremultiply(ibuf);}
        // Floats are expected premultiplied: pass.
    } else if ibuf.float_data.is_some(){
        premultiply(ibuf);
        // Bytes are expected straight: pass.
    }
    if flags.contains(ImBufFlags::NO_COLORSPACE_CONVERT){
        if ibuf.float_data.is_some(){
            ibuf.float_colorspace=Some(new_colorspace); }
    } else {
        cm.make_linear(ibuf,&new_colorspace);
    }
}
fn settings_is_data(cm:&dyn ColorManagement,name:&str)->bool{
    // Upstream gates on colorspace_settings being present; the name check
    // is the substantive part.
    cm.space_name_is_data(name) }

pub type Loader<'a>=&'a mut dyn FnMut(&[u8],ImBufFlags,
    &mut ImFileColorSpace)->Option<ImBuf>;
pub fn load_image_from_memory(cm:&mut dyn ColorManagement,
    loaders:&mut [Loader],mem:Option<&[u8]>,flags:ImBufFlags,
    _descr:&str,filepath:Option<&str>,
    settings:Option<&mut ColorspaceSettings>)->Option<ImBuf>{
    let mem=mem?;
    let mut file_colorspace=ImFileColorSpace::default();
    for load in loaders.iter_mut(){
        if let Some(mut ibuf)=load(mem,flags,&mut file_colorspace){
            handle_colorspace_and_alpha(cm,&mut ibuf,flags,filepath,
                &file_colorspace,settings);
            return Some(ibuf); } }
    None
}
pub trait FileSource{
    fn read_file(&mut self,filepath:&str)->Option<Vec<u8>>;
    fn file_size(&mut self,filepath:&str)->Option<usize>;
    fn test_image_type(&mut self,filepath:&str)->Option<usize>;
}
pub fn load_image_from_filepath(cm:&mut dyn ColorManagement,
    fs:&mut dyn FileSource,loaders:&mut [Loader],filepath:&str,
    flags:ImBufFlags,settings:Option<&mut ColorspaceSettings>)
    ->Option<ImBuf>{
    debug_assert!(!filepath.starts_with("//"),"path must not be relative");
    let mem=fs.read_file(filepath)?;
    let mut ibuf=load_image_from_memory(cm,loaders,Some(&mem),flags,
        filepath,Some(filepath),settings)?;
    ibuf.filepath=filepath.to_string();
    Some(ibuf)
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ThumbLoadFlags(pub u32);
impl ThumbLoadFlags{pub const LOAD_LARGE_FILES:Self=Self(1);
    pub fn contains(self,o:Self)->bool{self.0&o.0==o.0}}
pub type ThumbLoader<'a>=&'a mut dyn FnMut(&str,ImBufFlags,usize,
    &mut ImFileColorSpace,&mut usize,&mut usize)->Option<ImBuf>;
pub fn thumb_load_image(cm:&mut dyn ColorManagement,
    fs:&mut dyn FileSource,filepath:&str,max_thumb_size:usize,
    settings:Option<&mut ColorspaceSettings>,load_flags:ThumbLoadFlags,
    thumb_loader:Option<ThumbLoader>,loaders:&mut [Loader])
    ->Option<ImBuf>{
    fs.test_image_type(filepath)?;
    let flags=ImBufFlags::BYTE_DATA|ImBufFlags::METADATA;
    let (mut width,mut height)=(0usize,0usize);
    let mut ibuf=if let Some(loader)=thumb_loader{
        let mut fcs=ImFileColorSpace::default();
        let mut ib=loader(filepath,flags,max_thumb_size,&mut fcs,
            &mut width,&mut height)?;
        handle_colorspace_and_alpha(cm,&mut ib,flags,Some(filepath),
            &fcs,settings);
        ib
    } else {
        if !load_flags.contains(ThumbLoadFlags::LOAD_LARGE_FILES){
            if let Some(size)=fs.file_size(filepath){
                if size>THUMB_SIZE_MAX{return None;} } }
        let ib=load_image_from_filepath(cm,fs,loaders,filepath,flags,
            settings)?;
        width=ib.x;height=ib.y;ib };
    if width>0&&height>0{
        ibuf.metadata.push(("Thumb::Image::Width".into(),width.to_string()));
        ibuf.metadata.push(("Thumb::Image::Height".into(),height.to_string())); }
    Some(ibuf)
}
#[cfg(test)] mod tests { use super::*;
    struct Cm;
    impl ColorManagement for Cm{
        fn colorspace_exists(&self,n:&str)->bool{n=="sRGB"}
        fn space_from_filepath_rules(&self,_p:&str)->Option<String>{None}
        fn role_colorspace_name(&self,r:i32)->String{
            if r==COLOR_ROLE_DEFAULT_FLOAT{"Linear".into()}else{"sRGB".into()}}
        fn space_name_is_data(&self,n:&str)->bool{n=="Non-Color"}
        fn make_linear(&mut self,_i:&mut ImBuf,_c:&str){} }
    #[test] fn load_probe(){
        let mut cm=Cm;
        let mut l1=|_m:&[u8],_f:ImBufFlags,_c:&mut ImFileColorSpace|
            ->Option<ImBuf>{None};
        let mut l2=|_m:&[u8],_f:ImBufFlags,c:&mut ImFileColorSpace|
            ->Option<ImBuf>{c.is_hdr_float=true;
                Some(ImBuf{x:1,y:1,channels:4,
                    float_data:Some(vec![1.0,0.0,0.0,0.5]),
                    ..Default::default()})};
        let mut loaders:Vec<Loader>=vec![&mut l1,&mut l2];
        let ib=load_image_from_memory(&mut cm,&mut loaders,Some(b"x"),
            ImBufFlags::ZERO,"x",None,None).unwrap();
        // Straight float premultiplied.
        assert_eq!(ib.float_data.unwrap(),vec![0.5,0.0,0.0,0.5]);
        assert!(load_image_from_memory(&mut cm,&mut loaders,None,
            ImBufFlags::ZERO,"x",None,None).is_none()); } }
