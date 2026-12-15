//! SVG thumbnail rasterization only; full ImBuf loading deliberately
//! unsupported (would need resolution options, see upstream #109567).
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/format_svg.cc";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written-partial: SVG parser/rasterizer behind SvgProvider trait; thumbnail scaling/flip ported";
#[derive(Clone,Debug,Default)]
pub struct ImBuf{pub x:usize,pub y:usize,pub byte_data:Vec<u8>}
pub trait SvgProvider{
    fn size(&self)->(f32,f32);
    fn rasterize(&mut self,dst:&mut [u8],w:usize,h:usize,scale:f32,
        offset:(f32,f32))->bool;
}
pub fn flip_y(ibuf:&mut ImBuf){
    let row=ibuf.x*4;
    for y in 0..ibuf.y/2{
        let (a,b)=(y*row,(ibuf.y-1-y)*row);
        for i in 0..row{ibuf.byte_data.swap(a+i,b+i);} } }
/// Returns (thumbnail, full_width, full_height).
pub fn load_filepath_thumbnail_svg(image:Option<&mut dyn SvgProvider>,
    max_thumb_size:usize)->Option<(ImBuf,usize,usize)>{
    let image=image?;
    let (sx,sy)=image.size();
    if sx==0.0||sy==0.0{return None;}
    let (w,h)=(sx as i32,sy as i32);
    let scale=max_thumb_size as f32/w.max(h) as f32;
    let dest_w=((w as f32*scale) as i32).max(1) as usize;
    let dest_h=((h as f32*scale) as i32).max(1) as usize;
    let mut ibuf=ImBuf{x:dest_w,y:dest_h,
        byte_data:vec![0;dest_w*dest_h*4]};
    if !image.rasterize(&mut ibuf.byte_data,dest_w,dest_h,scale,(0.0,0.0)){
        return None; }
    flip_y(&mut ibuf);
    Some((ibuf,w as usize,h as usize)) }
#[cfg(test)] mod tests{use super::*;
    struct S;impl SvgProvider for S{
        fn size(&self)->(f32,f32){(200.0,100.0)}
        fn rasterize(&mut self,dst:&mut [u8],w:usize,_h:usize,_s:f32,
            _o:(f32,f32))->bool{
            for (i,b) in dst.iter_mut().enumerate(){
                *b=if i<w*4{1}else{2};} true} }
    #[test] fn thumb(){
        let mut s=S;
        let (ib,w,h)=load_filepath_thumbnail_svg(Some(&mut s),50).unwrap();
        assert_eq!((ib.x,ib.y,w,h),(50,25,200,100));
        assert_eq!(ib.byte_data[0],2); // flipped
        assert!(load_filepath_thumbnail_svg(None,50).is_none());} }
