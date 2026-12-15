//! Column filter, mask extend/clear, edge-extend filter, premultiply.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/filter.cc";
pub const ORIGINAL_LINES: u32 = 459;
pub const STATUS: &str = "written";
pub const FILTER_MASK_NULL: i8 = 0;
pub const FILTER_MASK_MARGIN: i8 = 1;
pub const FILTER_MASK_USED: i8 = 2;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ImColorMode { Bw, BwA, Rgb, Rgba }
impl ImColorMode { pub fn channels(self)->usize{
    match self{Self::Bw=>1,Self::BwA=>2,Self::Rgb=>3,Self::Rgba=>4} } }
#[derive(Clone,Debug,Default)]
pub struct ImBuf{pub x:usize,pub y:usize,pub channels:usize,
    pub color_mode:Option<ImColorMode>,
    pub byte_data:Option<Vec<u8>>,pub float_data:Option<Vec<f32>>}

/// [1,2,1]/4 vertical filter on one byte channel column (error carried).
fn filtcolum(buf:&mut [u8],start:usize,y:usize,skip:usize){
    if y<=1{return;}
    let (mut c1,mut c2)=(buf[start] as u32,buf[start] as u32);
    let mut point=start; let mut error=2u32;
    for _ in 1..y{
        let next=point+skip; let c3=buf[next] as u32;
        c1+=(c2<<1)+c3+error; error=c1&3;
        buf[point]=(c1>>2) as u8; point=next; c1=c2; c2=c3; }
    buf[point]=((c1+(c2<<1)+c2+error)>>2) as u8; }
fn filtcolumf(buf:&mut [f32],start:usize,y:usize,skip:usize){
    if y<=1{return;}
    let (mut c1,mut c2)=(buf[start],buf[start]);
    let mut point=start;
    for _ in 1..y{
        let next=point+skip; let c3=buf[next];
        c1+=c2*2.0+c3; buf[point]=0.25*c1; point=next; c1=c2; c2=c3; }
    buf[point]=0.25*(c1+c2*2.0+c2); }

/// Vertical [1,2,1] filter. Upstream quirk: for non-alpha color modes the
/// first channel is skipped and channels 1..=3 are filtered (point still
/// advances 4 per pixel); reproduced.
pub fn filtery(ibuf:&mut ImBuf){
    let (x,y)=(ibuf.x,ibuf.y); let skip=x*4;
    let has_alpha=matches!(ibuf.color_mode,Some(ImColorMode::Rgba)|Some(ImColorMode::BwA));
    if let Some(b)=ibuf.byte_data.as_mut(){
        for px in 0..x{let base=px*4;
            let first=if has_alpha{0}else{1};
            for c in first..=3{ if base+c<b.len(){filtcolum(b,base+c,y,skip);} } } }
    if let Some(f)=ibuf.float_data.as_mut(){
        for px in 0..x{let base=px*4;
            let first=if has_alpha{0}else{1};
            for c in first..=3{ if base+c<f.len(){filtcolumf(f,base+c,y,skip);} } } }
}

/// Grow mask by one pixel (8-neighborhood of the copy, clamped rows).
pub fn mask_filter_extend(mask:&mut [i8],width:usize,height:usize){
    let temp=mask.to_vec(); let rowlen=width;
    let at=|t:&[i8],xx:isize,yy:isize|->i8{
        let yy=yy.clamp(0,height.saturating_sub(1) as isize);
        let xx=xx.clamp(0,rowlen.saturating_sub(1) as isize);
        t.get(yy as usize*rowlen+xx as usize).copied().unwrap_or(0) };
    for y in 0..height{ for x in 0..width{
        if mask[y*rowlen+x]==0{
            let mut hit=false;
            for dy in -1isize..=1{for dx in -1isize..=1{
                if at(&temp,x as isize+dx,y as isize+dy)!=0{hit=true;} }}
            if hit{mask[y*rowlen+x]=FILTER_MASK_MARGIN;} } } }
}

pub fn mask_clear(ibuf:&mut ImBuf,mask:&[i8],val:i8){
    if let Some(f)=ibuf.float_data.as_mut(){
        for i in 0..ibuf.x*ibuf.y{
            if mask.get(i)==Some(&val){
                for c in 0..4{if let Some(v)=f.get_mut(i*4+c){*v=0.0;}} } }
    } else if let Some(b)=ibuf.byte_data.as_mut(){
        // Upstream byte path indexes `byte_data + 4*x*y + x` (missing *4 on
        // x) — a latent bug; the intended 4*(x*y+x) is used here.
        for i in 0..ibuf.x*ibuf.y{
            if mask.get(i)==Some(&val){
                for c in 0..4{if let Some(v)=b.get_mut(i*4+c){*v=0;}} } } }
}

fn filter_make_index(x:i32,y:i32,w:i32,h:i32)->i32{
    if x<0||x>=w||y<0||y>=h{-1}else{y*w+x} }

/// Extend assigned pixels into unassigned ones, `filter` passes, with
/// 3x3 weights [1,2,1;2,0,2;1,2,1]. Assigned = mask nonzero, or alpha
/// nonzero when no mask. Only pixels with an assigned 4-neighbor fill.
pub fn filter_extend(ibuf:&mut ImBuf,mask:Option<&mut [i8]>,filter:i32){
    let (w,h)=(ibuf.x as i32,ibuf.y as i32);
    let is_float=ibuf.float_data.is_some();
    // Work in f32; byte values keep 0..255 scale like upstream.
    let mut src:Vec<f32>=if is_float{ibuf.float_data.clone().unwrap()}
        else{ibuf.byte_data.clone().unwrap_or_default().iter().map(|&v|v as f32).collect()};
    let mut srcmask:Option<Vec<i8>>=mask.as_deref().map(|m|m.to_vec());
    let weight=[1.0f32,2.0,1.0,2.0,0.0,2.0,1.0,2.0,1.0];
    let assigned=|buf:&[f32],m:&Option<Vec<i8>>,idx:i32|->bool{
        if idx<0{return false;}
        match m{Some(mm)=>mm.get(idx as usize).copied().unwrap_or(0)!=0,
            None=>buf.get(idx as usize*4+3).copied().unwrap_or(0.0)!=0.0} };
    for _ in 0..filter{
        let mut dst=src.clone();
        let mut dstmask=srcmask.clone();
        let mut any=false;
        for y in 0..h{for x in 0..w{
            let index=filter_make_index(x,y,w,h);
            if assigned(&src,&srcmask,index){continue;}
            let near=assigned(&src,&srcmask,filter_make_index(x-1,y,w,h))
                ||assigned(&src,&srcmask,filter_make_index(x+1,y,w,h))
                ||assigned(&src,&srcmask,filter_make_index(x,y-1,w,h))
                ||assigned(&src,&srcmask,filter_make_index(x,y+1,w,h));
            if !near{continue;}
            let (mut acc,mut wsum)=([0.0f32;4],0.0f32); let mut k=0;
            for i in -1..=1{for j in -1..=1{
                if i!=0||j!=0{
                    let t=filter_make_index(x+i,y+j,w,h);
                    if assigned(&src,&srcmask,t){
                        wsum+=weight[k];
                        for c in 0..4{acc[c]+=weight[k]*src[t as usize*4+c];} } }
                k+=1; }}
            if wsum!=0.0{
                for c in 0..4{dst[index as usize*4+c]=acc[c]/wsum;}
                if let Some(dm)=dstmask.as_mut(){dm[index as usize]=FILTER_MASK_MARGIN;}
                any=true; } }}
        src=dst; srcmask=dstmask;
        if !any{break;}
    }
    if is_float{ibuf.float_data=Some(src);}
    else if let Some(b)=ibuf.byte_data.as_mut(){
        for (d,&s) in b.iter_mut().zip(src.iter()){
            *d=if s>255.0{255}else if s<0.0{0}else{s.round() as u8}; } }
    if let (Some(m),Some(sm))=(mask,srcmask){m.copy_from_slice(&sm[..m.len()]);}
}

pub fn premultiply_rect(rect:&mut [u8],color_mode:ImColorMode,w:usize,h:usize){
    for px in rect.chunks_exact_mut(4).take(w*h){
        if color_mode==ImColorMode::Rgb{px[3]=255;}
        else{let v=px[3] as u32;
            for c in 0..3{px[c]=((px[c] as u32*v)>>8) as u8;} } } }
pub fn premultiply_rect_float(rect:&mut [f32],channels:usize,w:usize,h:usize){
    if channels!=4{return;}
    for px in rect.chunks_exact_mut(4).take(w*h){
        let v=px[3];px[0]*=v;px[1]*=v;px[2]*=v; } }
pub fn premultiply_alpha(ibuf:&mut ImBuf){
    let (w,h,mode,ch)=(ibuf.x,ibuf.y,ibuf.color_mode.unwrap_or(ImColorMode::Rgba),ibuf.channels);
    if let Some(b)=ibuf.byte_data.as_mut(){premultiply_rect(b,mode,w,h);}
    if let Some(f)=ibuf.float_data.as_mut(){premultiply_rect_float(f,ch,w,h);} }
pub fn unpremultiply_rect(rect:&mut [u8],color_mode:ImColorMode,w:usize,h:usize){
    for px in rect.chunks_exact_mut(4).take(w*h){
        if color_mode==ImColorMode::Rgb{px[3]=255;}
        else{let v=if px[3]!=0{1.0/px[3] as f32}else{1.0};
            for c in 0..3{let f=px[c] as f32*v;
                px[c]=if f<=0.0{0}else if f>=1.0{255}else{(f*255.0+0.5) as u8};} } } }
pub fn unpremultiply_rect_float(rect:&mut [f32],channels:usize,w:usize,h:usize){
    if channels!=4{return;}
    for px in rect.chunks_exact_mut(4).take(w*h){
        let v=if px[3]!=0.0{1.0/px[3]}else{1.0};
        px[0]*=v;px[1]*=v;px[2]*=v; } }
pub fn unpremultiply_alpha(ibuf:&mut ImBuf){
    let (w,h,mode,ch)=(ibuf.x,ibuf.y,ibuf.color_mode.unwrap_or(ImColorMode::Rgba),ibuf.channels);
    if let Some(b)=ibuf.byte_data.as_mut(){unpremultiply_rect(b,mode,w,h);}
    if let Some(f)=ibuf.float_data.as_mut(){unpremultiply_rect_float(f,ch,w,h);} }
#[cfg(test)] mod tests { use super::*;
    #[test] fn filters(){
        let mut b=vec![0u8,0,0,255, 100,0,0,255, 0,0,0,255];
        // single column, RGBA: channel0 filtered [25,50,25]-ish with error carry
        let mut ib=ImBuf{x:1,y:3,channels:4,color_mode:Some(ImColorMode::Rgba),
            byte_data:Some(b.clone()),float_data:None};
        filtery(&mut ib); b=ib.byte_data.unwrap();
        assert_eq!(b[4],50);
        let mut rect=vec![200u8,100,50,128];
        premultiply_rect(&mut rect,ImColorMode::Rgba,1,1);
        assert_eq!(rect[0],100); // (200*128)>>8
        let mut mask=vec![0i8;9]; mask[4]=FILTER_MASK_USED;
        mask_filter_extend(&mut mask,3,3);
        assert!(mask.iter().all(|&m|m!=0));
        let mut ib2=ImBuf{x:2,y:1,channels:4,color_mode:Some(ImColorMode::Rgba),
            byte_data:Some(vec![255,0,0,255, 0,0,0,0]),float_data:None};
        filter_extend(&mut ib2,None,1);
        assert_eq!(ib2.byte_data.unwrap()[4],255); } }
