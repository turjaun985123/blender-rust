//! Fluid/smoke volume texture creation and ensure/free lifecycle.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_fluid.cc` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_fluid.cc";
pub const ORIGINAL_LINES: u32 = 610;
pub const STATUS: &str = "written-partial: Mantaflow field access and GPU texture upload recorded as plans; blackbody table approximated";


pub const TFUNC_FLAME_SPECTRUM:i32=0;
pub const TFUNC_COLOR_RAMP:i32=1;
pub const TFUNC_WIDTH:usize=256;
pub const FIRE_THRESH:usize=7;
pub const MAX_FIRE_ALPHA:f32=0.06;
pub const FULL_ON_FIRE:usize=100;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TextureFormat{ Srgba8888, Unorm8, Unorm8888, Sfloat16, Sfloat32, Uint8 }
impl TextureFormat{ pub fn channels(&self)->usize{ match self{Self::Unorm8|Self::Sfloat16|Self::Sfloat32|Self::Uint8=>1,_=>4} } }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DataFormat{ Float, Int }
#[derive(Clone,Debug,PartialEq)]
pub struct Texture{ pub name:String, pub dim:[i32;3], pub format:TextureFormat, pub swizzle:Option<String>, pub is_error:bool, pub data_len:usize }
impl Texture{ pub fn error_3d()->Self{Self{name:"error".into(),dim:[1,1,1],format:TextureFormat::Unorm8,swizzle:None,is_error:true,data_len:0}} }
/// Approximate blackbody RGB for temperature in [1500,3000]K mapped over the
/// table (upstream: IMB_colormanagement_blackbody_temperature_to_rgb_table).
pub fn blackbody_rgb(t:f32)->[f32;3]{
    // Tanner Helland approximation, normalized.
    let temp=(1500.0+t.clamp(0.0,1.0)*1500.0)/100.0;
    let r=if temp<=66.0{255.0}else{329.698_727_446*(temp-60.0).powf(-0.133_204_759_2)};
    let g=if temp<=66.0{99.470_802_586_1*temp.ln()-161.119_568_166_1}else{288.122_169_528_3*(temp-60.0).powf(-0.075_514_849_2)};
    let b=if temp>=66.0{255.0}else if temp<=19.0{0.0}else{138.517_731_223_1*(temp-10.0).ln()-305.044_792_730_7};
    [ (r/255.0).clamp(0.0,1.0),(g/255.0).clamp(0.0,1.0),(b/255.0).clamp(0.0,1.0) ]
}
pub fn create_flame_spectrum_texture()->Vec<f32>{
    let mut data=vec![0.0f32;TFUNC_WIDTH*4];
    for k in 0..TFUNC_WIDTH{
        if k>=FIRE_THRESH{
            let rgb=blackbody_rgb(k as f32/TFUNC_WIDTH as f32);
            data[k*4]=rgb[0]; data[k*4+1]=rgb[1]; data[k*4+2]=rgb[2];
            data[k*4+3]=MAX_FIRE_ALPHA*if k>FULL_ON_FIRE{1.0}else{(k-FIRE_THRESH) as f32/(FULL_ON_FIRE-FIRE_THRESH) as f32};
        }
    }
    data
}
#[derive(Clone,Debug,Default)] pub struct ColorBand{ pub stops:Vec<(f32,[f32;4])> }
impl ColorBand{
    pub fn evaluate(&self,t:f32)->[f32;4]{
        if self.stops.is_empty(){ return [t,t,t,1.0]; }
        let mut prev=self.stops[0];
        for &stop in &self.stops{
            if t<=stop.0{
                let span=(stop.0-prev.0).max(1e-6); let f=((t-prev.0)/span).clamp(0.0,1.0);
                let mut out=[0.0;4]; for i in 0..4{ out[i]=prev.1[i]+(stop.1[i]-prev.1[i])*f; }
                return out;
            }
            prev=stop;
        }
        self.stops.last().unwrap().1
    }
}
pub fn create_color_ramp(coba:&ColorBand)->Vec<f32>{
    let mut data=vec![0.0f32;TFUNC_WIDTH*4];
    for i in 0..TFUNC_WIDTH{
        let mut rgba=coba.evaluate(i as f32/TFUNC_WIDTH as f32);
        // straight_to_premul
        rgba[0]*=rgba[3]; rgba[1]*=rgba[3]; rgba[2]*=rgba[3];
        data[i*4..i*4+4].copy_from_slice(&rgba);
    }
    data
}
pub fn create_transfer_function(kind:i32,coba:Option<&ColorBand>)->Texture{
    let data=match kind{ TFUNC_FLAME_SPECTRUM=>create_flame_spectrum_texture(),
        _=>create_color_ramp(coba.unwrap_or(&ColorBand::default())) };
    Texture{name:"transf_func".into(),dim:[TFUNC_WIDTH as i32,1,1],format:TextureFormat::Srgba8888,
            swizzle:None,is_error:false,data_len:data.len()}
}
pub fn swizzle_texture_channel_single(tex:&mut Texture){ tex.swizzle=Some("rrr1".into()); }
/// Nearest-neighbour rescale, matching upstream index arithmetic.
pub fn rescale_3d(dim:[i32;3],final_dim:[i32;3],channels:usize,fpixels:&[f32])->Vec<f32>{
    let (w,h,_d)=(dim[0] as usize,dim[1] as usize,dim[2] as usize);
    let (fw,fh,fd)=(final_dim[0] as usize,final_dim[1] as usize,final_dim[2] as usize);
    let (xf,yf,zf)=(w/fw.max(1),h/fh.max(1),dim[2] as usize/fd.max(1));
    let mut out=vec![0.0f32;channels*fw*fh*fd];
    for k in 0..fd{ for j in 0..fh{ for i in 0..fw{
        let (xb,yb,zb)=(i*xf,j*yf,k*zf);
        let offset=k*(fw*fh)+i*fh+j;
        let offset_orig=zb*(w*h)+xb*h+yb;
        if channels==4{
            if offset_orig*4+4<=fpixels.len(){ out[offset*4..offset*4+4].copy_from_slice(&fpixels[offset_orig*4..offset_orig*4+4]); }
        } else if channels==1{
            if offset_orig<fpixels.len(){ out[offset]=fpixels[offset_orig]; }
        } else { debug_assert!(false,"unsupported channel count"); }
    }}}
    out
}
/// Halve dimensions until allocation fits `max_dim` (GL limit stand-in).
pub fn create_volume_texture(dim:[i32;3],format:TextureFormat,data_format:DataFormat,
                             data:Option<&[f32]>,max_dim:i32)->Option<Texture>{
    let data=data?;
    let mut final_dim=dim;
    loop{
        if final_dim.iter().all(|&d|d<=max_dim){ break; }
        if final_dim==[1,1,1]{ break; }
        for d in &mut final_dim{ *d=(*d/2).max(1); }
    }
    if final_dim.iter().any(|&d|d>max_dim) && final_dim!=[1,1,1]{
        return Some(Texture::error_3d());
    }
    if dim!=final_dim && data_format!=DataFormat::Float{
        return Some(Texture::error_3d());
    }
    let data_len=if dim==final_dim{ data.len() } else {
        rescale_3d(dim,final_dim,format.channels(),data).len()
    };
    Some(Texture{name:"volume".into(),dim:final_dim,format,swizzle:None,is_error:false,data_len})
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FluidField{ Density, Heat, Fuel, React, Flame, VelocityX, VelocityY, VelocityZ,
    ColorR, ColorG, ColorB, ForceX, ForceY, ForceZ, Phi, PhiIn, PhiOut, PhiObstacle, Flags, Pressure }
impl FluidField{
    pub fn format(&self,single_precision:bool)->(TextureFormat,DataFormat){
        match self{
            Self::Phi|Self::PhiIn|Self::PhiOut|Self::PhiObstacle|Self::Pressure=>(TextureFormat::Sfloat16,DataFormat::Float),
            Self::Flags=>(TextureFormat::Uint8,DataFormat::Int),
            _=>(if single_precision{TextureFormat::Sfloat32}else{TextureFormat::Unorm8},DataFormat::Float),
        }
    }
    pub fn needs_color_ramp(&self)->bool{
        !matches!(self,Self::Phi|Self::PhiIn|Self::PhiOut|Self::PhiObstacle|Self::Flags|Self::Pressure)
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum VectorField{ Velocity, GuideVelocity, Force }
#[derive(Clone,Debug,Default)]
pub struct FluidDomainSettings{
    pub res:[i32;3], pub res_noise:[i32;3], pub total_cells:i32,
    pub coba_field:Option<FluidField>, pub vector_field:VectorField,
    pub has_colors:bool, pub has_fuel:bool, pub has_colors_noise:bool, pub has_fuel_noise:bool,
    pub tex_field:Option<Texture>, pub tex_coba:Option<Texture>,
    pub tex_density:Option<Texture>, pub tex_color:Option<Texture>,
    pub tex_flame:Option<Texture>, pub tex_flame_coba:Option<Texture>,
    pub tex_shadow:Option<Texture>,
    pub tex_velocity_x:Option<Texture>, pub tex_velocity_y:Option<Texture>, pub tex_velocity_z:Option<Texture>,
    pub tex_flags:Option<Texture>, pub tex_range_field:Option<Texture>,
    pub coba:ColorBand,
}
impl Default for VectorField{ fn default()->Self{Self::Velocity} }
#[derive(Clone,Debug,Default)]
pub struct FluidModifierData{ pub is_domain:bool, pub domain:Option<FluidDomainSettings> }
#[derive(Clone,Debug,Default)]
pub struct DrwData{ pub smoke_textures:Vec<String> }
fn field_data(cells:usize)->Vec<f32>{ vec![0.0;cells] }
pub fn create_field_texture(fds:&FluidDomainSettings,single_precision:bool)->Option<Texture>{
    let field=fds.coba_field?;
    let (format,data_format)=field.format(single_precision);
    let cells=(fds.res[0]*fds.res[1]*fds.res[2]).max(0) as usize;
    let data=field_data(cells);
    let mut tex=create_volume_texture(fds.res,format,data_format,Some(&data),i32::MAX)?;
    swizzle_texture_channel_single(&mut tex);
    Some(tex)
}
pub fn create_density_texture(fds:&FluidDomainSettings,highres:bool)->Option<Texture>{
    let dim=if highres{fds.res_noise}else{fds.res};
    let cells=(dim[0]*dim[1]*dim[2]).max(0) as usize;
    let data=field_data(cells);
    let mut tex=create_volume_texture(dim,TextureFormat::Unorm8,DataFormat::Float,Some(&data),i32::MAX)?;
    swizzle_texture_channel_single(&mut tex);
    Some(tex)
}
pub fn create_color_texture(fds:&FluidDomainSettings,highres:bool)->Option<Texture>{
    let has_color=if highres{fds.has_colors_noise}else{fds.has_colors};
    if !has_color{ return None; }
    let dim=if highres{fds.res_noise}else{fds.res};
    let cells=(dim[0]*dim[1]*dim[2]).max(0) as usize;
    let data=vec![0.0f32;cells*4];
    create_volume_texture(dim,TextureFormat::Unorm8888,DataFormat::Float,Some(&data),i32::MAX)
}
pub fn create_flame_texture(fds:&FluidDomainSettings,highres:bool)->Option<Texture>{
    let has_fuel=if highres{fds.has_fuel_noise}else{fds.has_fuel};
    if !has_fuel{ return None; }
    let dim=if highres{fds.res_noise}else{fds.res};
    let cells=(dim[0]*dim[1]*dim[2]).max(0) as usize;
    let data=field_data(cells);
    let mut tex=create_volume_texture(dim,TextureFormat::Unorm8,DataFormat::Float,Some(&data),i32::MAX)?;
    swizzle_texture_channel_single(&mut tex);
    Some(tex)
}
pub fn drw_smoke_ensure_coba_field(fmd:&mut FluidModifierData,data:&mut DrwData){
    if !fmd.is_domain{ return; }
    let Some(fds)=&mut fmd.domain else{return};
    if fds.tex_field.is_none(){ fds.tex_field=create_field_texture(fds,false); data.smoke_textures.push("tex_field".into()); }
    let needs_ramp=fds.coba_field.map(|f|f.needs_color_ramp()).unwrap_or(false);
    if fds.tex_coba.is_none() && needs_ramp{
        fds.tex_coba=Some(create_transfer_function(TFUNC_COLOR_RAMP,Some(&fds.coba.clone())));
        data.smoke_textures.push("tex_coba".into());
    }
}
pub fn drw_smoke_ensure(fmd:&mut FluidModifierData,highres:bool,data:&mut DrwData){
    if !fmd.is_domain{ return; }
    let Some(fds)=&mut fmd.domain else{return};
    if fds.tex_density.is_none(){ fds.tex_density=create_density_texture(fds,highres); data.smoke_textures.push("tex_density".into()); }
    if fds.tex_color.is_none(){ fds.tex_color=create_color_texture(fds,highres); data.smoke_textures.push("tex_color".into()); }
    if fds.tex_flame.is_none(){ fds.tex_flame=create_flame_texture(fds,highres); data.smoke_textures.push("tex_flame".into()); }
    if fds.tex_flame_coba.is_none() && fds.tex_flame.is_some(){
        fds.tex_flame_coba=Some(create_transfer_function(TFUNC_FLAME_SPECTRUM,None));
        data.smoke_textures.push("tex_flame_coba".into());
    }
    if fds.tex_shadow.is_none(){
        let cells=(fds.res[0]*fds.res[1]*fds.res[2]).max(0) as usize;
        let shadow=field_data(cells);
        fds.tex_shadow=create_volume_texture(fds.res,TextureFormat::Unorm8,DataFormat::Float,Some(&shadow),i32::MAX);
        data.smoke_textures.push("tex_shadow".into());
    }
}
pub fn drw_smoke_ensure_velocity(fmd:&mut FluidModifierData,data:&mut DrwData,fields_available:bool){
    if !fmd.is_domain{ return; }
    let Some(fds)=&mut fmd.domain else{return};
    if !fields_available{
        // Fall back to velocity field; if still unavailable, bail.
        fds.vector_field=VectorField::Velocity;
        return;
    }
    if fds.tex_velocity_x.is_none(){
        for (slot,name) in [(&mut fds.tex_velocity_x,"velx"),(&mut fds.tex_velocity_y,"vely"),(&mut fds.tex_velocity_z,"velz")]{
            *slot=Some(Texture{name:name.into(),dim:fds.res,format:TextureFormat::Sfloat16,swizzle:None,is_error:false,data_len:0});
            data.smoke_textures.push(name.into());
        }
    }
}
pub fn drw_fluid_ensure_flags(fmd:&mut FluidModifierData,data:&mut DrwData){
    if !fmd.is_domain{ return; }
    let Some(fds)=&mut fmd.domain else{return};
    if fds.tex_flags.is_none(){
        let cells=(fds.res[0]*fds.res[1]*fds.res[2]).max(0) as usize;
        let flags=field_data(cells);
        fds.tex_flags=create_volume_texture(fds.res,TextureFormat::Uint8,DataFormat::Int,Some(&flags),i32::MAX);
        if let Some(tex)=&mut fds.tex_flags{ swizzle_texture_channel_single(tex); }
        data.smoke_textures.push("tex_flags".into());
    }
}
pub fn drw_fluid_ensure_range_field(fmd:&mut FluidModifierData,data:&mut DrwData){
    if !fmd.is_domain{ return; }
    let Some(fds)=&mut fmd.domain else{return};
    if fds.tex_range_field.is_none(){
        fds.tex_range_field=create_field_texture(fds,true);
        data.smoke_textures.push("tex_range_field".into());
    }
}
pub fn drw_smoke_begin_sync(data:&mut DrwData){
    if data.smoke_textures.is_empty(){ return; }
    drw_smoke_exit(data);
}
pub fn drw_smoke_exit(data:&mut DrwData){ data.smoke_textures.clear(); }
#[cfg(test)] mod tests{ use super::*; #[test] fn fluid_textures(){
 let flame=create_flame_spectrum_texture();
 assert_eq!(flame.len(),TFUNC_WIDTH*4);
 assert_eq!(flame[3],0.0); // below FIRE_THRESH
 assert!((flame[(TFUNC_WIDTH-1)*4+3]-MAX_FIRE_ALPHA).abs()<1e-6);
 let ramp=create_color_ramp(&ColorBand{stops:vec![(0.0,[0.0,0.0,0.0,1.0]),(1.0,[1.0,1.0,1.0,1.0])]});
 assert!(ramp[TFUNC_WIDTH*4-4]>0.99);
 let data=vec![1.0f32;8*8*8];
 let tex=create_volume_texture([8,8,8],TextureFormat::Unorm8,DataFormat::Float,Some(&data),4).unwrap();
 assert_eq!(tex.dim,[4,4,4]);
 let mut fmd=FluidModifierData{is_domain:true,domain:Some(FluidDomainSettings{res:[4,4,4],res_noise:[8,8,8],
    coba_field:Some(FluidField::Density),has_fuel:true,..Default::default()})};
 let mut drw=DrwData::default();
 drw_smoke_ensure(&mut fmd,false,&mut drw);
 assert!(fmd.domain.as_ref().unwrap().tex_flame_coba.is_some());
 drw_smoke_begin_sync(&mut drw); assert!(drw.smoke_textures.is_empty());} }

