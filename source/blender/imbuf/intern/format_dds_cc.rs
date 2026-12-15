//! DDS via OpenImageIO, plus DXT1/3/5 compressed-data vertical flip.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/format_dds.cc";
pub const ORIGINAL_LINES: u32 = 374;
pub const STATUS: &str = "written-partial: OIIO codec behind OiioProvider trait; DXT flip and header parsing ported";
pub const FILE_EXTENSIONS: &[&str] = &[".dds"];
pub const DDS_COMPRESSED_DXT1:u32=1;
pub const DDS_COMPRESSED_DXT3:u32=2;
pub const DDS_COMPRESSED_DXT5:u32=4;
pub const FOURCC_DXT1:u32=0x3154_5844;
pub const FOURCC_DXT3:u32=0x3354_5844;
pub const FOURCC_DXT5:u32=0x3554_5844;
pub const DDS_HEADER_SIZE:usize=128;
pub const DDSD_MIPMAPCOUNT:u32=0x0002_0000;
#[derive(Clone,Debug,Default)]
pub struct ImBuf{pub foptions_flag:u32}
#[derive(Clone,Debug,Default)]
pub struct ImFileColorSpace{pub is_hdr_float:bool}
pub trait OiioProvider{
    fn check(&mut self,mem:&[u8],format:&str)->bool;
    fn read(&mut self,mem:&[u8])->Option<(ImBuf,String)>;
    fn set_global_attribute(&mut self,name:&str,value:i32);
}
/// BC5 as normal maps, unless OPENIMAGEIO_OPTIONS already says otherwise.
pub fn init_dds(p:&mut dyn OiioProvider,oiio_env:Option<&str>){
    let bc5="dds:bc5normal";
    let mentioned=oiio_env.map_or(false,
        |e|e.to_lowercase().contains(bc5));
    if !mentioned{p.set_global_attribute(bc5,1);} }
pub fn is_a_dds(p:&mut dyn OiioProvider,mem:&[u8])->bool{p.check(mem,"dds")}
pub fn load_dds(p:&mut dyn OiioProvider,mem:&[u8],
    _cs:&mut ImFileColorSpace)->Option<ImBuf>{
    p.read(mem).map(|(mut ib,compression)|{
        match compression.as_str(){
            "DXT1"=>ib.foptions_flag|=DDS_COMPRESSED_DXT1,
            "DXT3"=>ib.foptions_flag|=DDS_COMPRESSED_DXT3,
            "DXT5"=>ib.foptions_flag|=DDS_COMPRESSED_DXT5,
            _=>{} }
        ib}) }

pub fn flip_dxt1_block_full(block:&mut [u8]){
    block.swap(4,7);block.swap(5,6); }
pub fn flip_dxt1_block_half(block:&mut [u8]){block.swap(4,5);}
pub fn flip_dxt3_block_full(block:&mut [u8]){
    block.swap(0,6);block.swap(1,7);block.swap(2,4);block.swap(3,5);
    flip_dxt1_block_full(&mut block[8..]); }
pub fn flip_dxt3_block_half(block:&mut [u8]){
    block.swap(0,2);block.swap(1,3);
    flip_dxt1_block_half(&mut block[8..]); }
fn swap_alpha_lines(v:u32)->u32{((v&0x000f_ff)<<12)|((v&0xff_f000)>>12)}
pub fn flip_dxt5_block_full(block:&mut [u8]){
    let line01=block[2] as u32+256*(block[3] as u32+256*block[4] as u32);
    let line23=block[5] as u32+256*(block[6] as u32+256*block[7] as u32);
    let (l10,l32)=(swap_alpha_lines(line01),swap_alpha_lines(line23));
    block[2]=(l32&0xff) as u8;block[3]=((l32&0xff00)>>8) as u8;
    block[4]=((l32&0xff0000)>>16) as u8;
    block[5]=(l10&0xff) as u8;block[6]=((l10&0xff00)>>8) as u8;
    block[7]=((l10&0xff0000)>>16) as u8;
    flip_dxt1_block_full(&mut block[8..]); }
pub fn flip_dxt5_block_half(block:&mut [u8]){
    let line01=block[2] as u32+256*(block[3] as u32+256*block[4] as u32);
    let l10=swap_alpha_lines(line01);
    block[2]=(l10&0xff) as u8;block[3]=((l10&0xff00)>>8) as u8;
    block[4]=((l10&0xff0000)>>16) as u8;
    flip_dxt1_block_half(&mut block[8..]); }

fn is_power_of_2(v:i32)->bool{v>0&&(v&(v-1))==0}
/// Flip DXTC image vertically; returns number of valid mip levels.
/// Height must be power-of-two.
pub fn flip_dxtc_image(data:&mut [u8],width:i32,height:i32,levels:i32,
    fourcc:u32)->i32{
    if width==0||height==0||!is_power_of_2(height){return 0;}
    let (full,half,block_bytes):(fn(&mut [u8]),fn(&mut [u8]),usize)=
        match fourcc{
            FOURCC_DXT1=>(flip_dxt1_block_full,flip_dxt1_block_half,8),
            FOURCC_DXT3=>(flip_dxt3_block_full,flip_dxt3_block_half,16),
            FOURCC_DXT5=>(flip_dxt5_block_full,flip_dxt5_block_half,16),
            _=>return 0 };
    let (mut mip_w,mut mip_h)=(width,height);
    let mut offset=0usize;
    for level in 0..levels{
        let blocks_per_row=((mip_w+3)/4) as usize;
        let blocks_per_col=((mip_h+3)/4) as usize;
        let blocks=blocks_per_row*blocks_per_col;
        if offset+block_bytes*blocks>data.len(){return level;}
        if mip_h==1{break;}
        if mip_h==2{
            for i in 0..blocks_per_row{
                half(&mut data[offset+i*block_bytes..]); }
        } else {
            for i in 0..blocks{
                full(&mut data[offset+i*block_bytes..]); }
            let row_bytes=block_bytes*blocks_per_row;
            for y in 0..blocks_per_col/2{
                let (a,b)=(offset+y*row_bytes,
                    offset+(blocks_per_col-y-1)*row_bytes);
                for i in 0..row_bytes{data.swap(a+i,b+i);} } }
        offset+=block_bytes*blocks;
        mip_w=(mip_w>>1).max(1);
        mip_h=(mip_h>>1).max(1);
    }
    levels
}
fn read_u32_le(data:&[u8],offset:usize)->u32{
    u32::from_le_bytes(data[offset..offset+4].try_into().unwrap()) }
/// Extract + flip compressed DDS payload. Returns (data, mipcount).
/// Only DXT1/3/5 with power-of-two height (BC7 partitions not flippable).
pub fn load_dds_compressed_data(file_data:&[u8],width:i32,height:i32)
    ->Option<(Vec<u8>,i32)>{
    if !is_power_of_2(height)||file_data.len()<DDS_HEADER_SIZE{
        return None; }
    let flags=read_u32_le(file_data,8);
    let mut mipcount=read_u32_le(file_data,28) as i32;
    let fourcc=read_u32_le(file_data,84);
    if ![FOURCC_DXT1,FOURCC_DXT3,FOURCC_DXT5].contains(&fourcc){
        return None; }
    if flags&DDSD_MIPMAPCOUNT==0{mipcount=1;}
    let mut result=file_data[DDS_HEADER_SIZE..].to_vec();
    let valid=flip_dxtc_image(&mut result,width,height,mipcount,fourcc);
    Some((result,valid)) }
#[cfg(test)] mod tests{use super::*;
    #[test] fn flip(){
        let mut block=[0u8;8];block[4]=1;block[5]=2;block[6]=3;block[7]=4;
        flip_dxt1_block_full(&mut block);
        assert_eq!(&block[4..],&[4,3,2,1]);
        // 4x4 DXT1, one block: flip in place.
        let mut img=vec![0u8;8];img[4]=1;img[7]=4;
        assert_eq!(flip_dxtc_image(&mut img,4,4,1,FOURCC_DXT1),1);
        assert_eq!((img[4],img[7]),(4,1));
        assert_eq!(flip_dxtc_image(&mut img,4,3,1,FOURCC_DXT1),0);
        let mut file=vec![0u8;128+8];
        file[84..88].copy_from_slice(&FOURCC_DXT1.to_le_bytes());
        file[128+4]=9;
        let (data,mips)=load_dds_compressed_data(&file,4,4).unwrap();
        assert_eq!(mips,1);assert_eq!(data[7],9);} }
