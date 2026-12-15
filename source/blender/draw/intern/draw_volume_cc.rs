//! Rust equivalent of upstream `source/blender/draw/intern/draw_volume.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_volume.cc";
pub const ORIGINAL_LINES: u32 = 307;
pub const STATUS: &str = "written-partial: GPU textures/passes and volume/fluid data loading are local stand-ins";

pub const DRW_GRID_PER_VOLUME_MAX: usize = 16;
pub const OB_VOLUME: i32 = 29;
pub const FLUID_DOMAIN_TYPE_GAS: i32 = 0;
pub const FLUID_DOMAIN_USE_NOISE: i32 = 1 << 1;
pub const FLUID_DOMAIN_ACTIVE_COLORS: i32 = 1 << 2;
pub const FLUID_DOMAIN_ACTIVE_COLOR_SET: i32 = 1 << 3;

pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub type Float4x4=[[f32;4];4];
pub fn identity()->Float4x4{[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GpuDefaultValue { Default0=0, Default1=1 }
#[derive(Clone,Debug)]
pub struct Texture { pub size:[i32;3], pub texel:Float4, pub repeat:bool }
impl Texture {
    pub fn ensure_3d(&mut self, size:[i32;3], texel:Float4){self.size=size;self.texel=texel;}
}
#[derive(Clone,Debug)]
pub struct VolumeInfos {
    pub density_scale:f32, pub color_mul:Float4,
    pub temperature_mul:f32, pub temperature_bias:f32,
    pub grids_xform:[Float4x4;DRW_GRID_PER_VOLUME_MAX],
    pub pushed:bool,
}
impl Default for VolumeInfos {
    fn default()->Self{Self{density_scale:1.0,color_mul:[1.0;4],temperature_mul:1.0,
        temperature_bias:0.0,grids_xform:[identity();DRW_GRID_PER_VOLUME_MAX],pushed:false}}
}
impl VolumeInfos { pub fn push_update(&mut self){self.pushed=true;} }

#[derive(Default)]
pub struct VolumeUniformBufPool { pub ubos:Vec<VolumeInfos>, pub used:usize }
impl VolumeUniformBufPool {
    pub fn reset(&mut self){self.used=0;}
    pub fn alloc(&mut self)->&mut VolumeInfos{
        if self.used>=self.ubos.len(){self.ubos.push(VolumeInfos::default());}
        let i=self.used; self.used+=1; &mut self.ubos[i]
    }
}

pub struct VolumeModule {
    pub ubo_pool:VolumeUniformBufPool,
    pub dummy_zero:Texture, pub dummy_one:Texture,
}
impl VolumeModule {
    pub fn new()->Self{
        let mut z=Texture{size:[0;3],texel:[0.0;4],repeat:false};
        let mut o=Texture{size:[0;3],texel:[0.0;4],repeat:false};
        z.ensure_3d([1;3],[0.0;4]); z.repeat=true;
        o.ensure_3d([1;3],[1.0;4]); o.repeat=true;
        Self{ubo_pool:VolumeUniformBufPool::default(),dummy_zero:z,dummy_one:o}
    }
    pub fn grid_default_texture(&self, v:GpuDefaultValue)->&Texture{
        match v { GpuDefaultValue::Default1=>&self.dummy_one, GpuDefaultValue::Default0=>&self.dummy_zero }
    }
}
impl Default for VolumeModule { fn default()->Self{Self::new()} }

#[derive(Default)]
pub struct DrwData { pub volume_module:Option<Box<VolumeModule>> }
pub fn drw_volume_init(data:&mut DrwData){
    if data.volume_module.is_none(){data.volume_module=Some(Box::new(VolumeModule::new()));}
    data.volume_module.as_mut().unwrap().ubo_pool.reset();
}
pub fn drw_volume_module_free(module:Option<Box<VolumeModule>>){ drop(module); }

#[derive(Clone,Debug)]
pub struct GpuMaterialAttribute { pub name:String, pub input_name:String, pub default_value:GpuDefaultValue }
#[derive(Clone,Debug,Default)]
pub struct Pass {
    pub name:String,
    pub textures:Vec<(String,Float4)>,
    pub ubo_name:Option<String>,
    pub sub_passes:Vec<Pass>,
}
impl Pass {
    pub fn sub(&mut self, name:&str)->usize{
        self.sub_passes.push(Pass{name:name.to_string(),..Default::default()});
        self.sub_passes.len()-1
    }
    pub fn bind_texture(&mut self, name:&str, tex:&Texture){
        self.textures.push((name.to_string(),tex.texel));
    }
    pub fn bind_ubo(&mut self, name:&str){ self.ubo_name=Some(name.to_string()); }
}
pub type PassMain=Pass; pub type PassSimple=Pass;

fn default_infos(module:&mut VolumeModule)->&mut VolumeInfos{
    let info=module.ubo_pool.alloc();
    info.density_scale=1.0; info.color_mul=[1.0;4];
    info.temperature_mul=1.0; info.temperature_bias=0.0;
    info.grids_xform=[identity();DRW_GRID_PER_VOLUME_MAX];
    info
}

pub fn volume_world_grids_init(ps:&mut Pass, module:&mut VolumeModule,
                               attrs:&[GpuMaterialAttribute])->usize{
    // Split borrows: build bindings first, then attach the sub-pass.
    let bindings:Vec<(String,Float4)>=attrs.iter()
        .map(|a|(a.input_name.clone(),module.grid_default_texture(a.default_value).texel)).collect();
    let info=default_infos(module); info.push_update();
    let idx=ps.sub("World Volume");
    ps.sub_passes[idx].textures=bindings;
    ps.sub_passes[idx].bind_ubo("drw_volume");
    idx
}

#[derive(Clone,Debug)]
pub struct VolumeGrid { pub name:String, pub texture:Option<Texture>, pub object_to_texture:Float4x4 }
#[derive(Clone,Debug,Default)]
pub struct Volume { pub grids:Vec<VolumeGrid>, pub density_scale:f32 }
impl Volume {
    pub fn num_grids(&self)->usize{self.grids.len()}
    pub fn grid_find(&self,name:&str)->Option<&VolumeGrid>{self.grids.iter().find(|g|g.name==name)}
}
#[derive(Clone,Debug)]
pub struct Object { pub object_type:i32, pub volume:Option<Volume>, pub mesh_texspace:Option<(Float3,Float3)> }

pub fn volume_object_grids_init(ps:&mut Pass, module:&mut VolumeModule, ob:&Object,
                                attrs:&[GpuMaterialAttribute])->Option<usize>{
    let volume=ob.volume.as_ref()?;
    if volume.num_grids()==0 { return None; }
    let mut bindings=Vec::new(); let mut xforms=Vec::new();
    for attr in attrs {
        match volume.grid_find(&attr.name) {
            Some(grid)=>match &grid.texture {
                Some(tex)=>{bindings.push((attr.input_name.clone(),tex.texel));
                            xforms.push(grid.object_to_texture);}
                None=>{bindings.push((attr.input_name.clone(),module.dummy_zero.texel));
                       xforms.push(identity());}
            },
            None=>{bindings.push((attr.input_name.clone(),
                        module.grid_default_texture(attr.default_value).texel));
                   xforms.push(identity());}
        }
    }
    let info=module.ubo_pool.alloc();
    info.density_scale=volume.density_scale; info.color_mul=[1.0;4];
    info.temperature_mul=1.0; info.temperature_bias=0.0;
    for (i,x) in xforms.iter().enumerate().take(DRW_GRID_PER_VOLUME_MAX){info.grids_xform[i]=*x;}
    info.push_update();
    let idx=ps.sub("Volume Object SubPass");
    ps.sub_passes[idx].textures=bindings;
    ps.sub_passes[idx].bind_ubo("drw_volume");
    Some(idx)
}

#[derive(Clone,Debug,Default)]
pub struct FluidDomain {
    pub domain_type:i32, pub flags:i32, pub has_fluid:bool,
    pub tex_density:Option<Texture>, pub tex_color:Option<Texture>, pub tex_flame:Option<Texture>,
    pub active_fields:i32, pub active_color:Float3,
    pub flame_max_temp:f32, pub flame_ignition:f32,
}
#[derive(Clone,Debug,Default)]
pub struct FluidModifier { pub enabled_realtime:bool, pub domain:Option<FluidDomain> }

pub fn drw_volume_object_mesh_init(ps:&mut Pass, module:&mut VolumeModule, ob:&Object,
                                   fluid:Option<&FluidModifier>,
                                   attrs:&[GpuMaterialAttribute])->Option<usize>{
    let has_fluid=fluid.map(|f|f.enabled_realtime && f.domain.is_some()).unwrap_or(false);
    let domain=if has_fluid{fluid.unwrap().domain.as_ref()}else{None};
    let is_gas=domain.map(|d|d.domain_type==FLUID_DOMAIN_TYPE_GAS).unwrap_or(false);

    if !has_fluid || !is_gas {
        let bindings:Vec<_>=attrs.iter().map(|a|(a.input_name.clone(),
            module.grid_default_texture(a.default_value).texel)).collect();
        let info=default_infos(module);
        for i in 0..attrs.len().min(DRW_GRID_PER_VOLUME_MAX){info.grids_xform[i]=identity();}
        info.push_update();
        let idx=ps.sub("Volume Mesh SubPass");
        ps.sub_passes[idx].textures=bindings;
        ps.sub_passes[idx].bind_ubo("drw_volume");
        return Some(idx);
    }
    let fds=domain.unwrap();
    if !fds.has_fluid { return None; }
    // Smoke: ensure is a no-op stand-in; noise flag recorded via bindings choice.
    let _use_noise=fds.flags & FLUID_DOMAIN_USE_NOISE != 0;
    let (location,scale)=ob.mesh_texspace.unwrap_or(([0.0;3],[1.0;3]));
    let orco_mul=[0,1,2].map(|i|{let s=scale[i]*2.0; if s==0.0{0.0}else{1.0/s}});
    let orco_add=[0,1,2].map(|i|(location[i]-scale[i])*-orco_mul[i]);
    let mut orco_mat=identity();
    orco_mat[0][0]=orco_mul[0]; orco_mat[1][1]=orco_mul[1]; orco_mat[2][2]=orco_mul[2];
    orco_mat[3][0]=orco_add[0]; orco_mat[3][1]=orco_add[1]; orco_mat[3][2]=orco_add[2];

    let mut bindings=Vec::new();
    for attr in attrs {
        let texel=match attr.name.as_str() {
            "density"=>fds.tex_density.as_ref().map(|t|t.texel).unwrap_or(module.dummy_one.texel),
            "color"=>fds.tex_color.as_ref().map(|t|t.texel).unwrap_or(module.dummy_one.texel),
            "flame"|"temperature"=>fds.tex_flame.as_ref().map(|t|t.texel).unwrap_or(module.dummy_zero.texel),
            _=>module.grid_default_texture(attr.default_value).texel,
        };
        bindings.push((attr.input_name.clone(),texel));
    }
    let info=module.ubo_pool.alloc();
    info.density_scale=1.0; info.color_mul=[1.0;4];
    for i in 0..attrs.len().min(DRW_GRID_PER_VOLUME_MAX){info.grids_xform[i]=orco_mat;}
    if fds.active_fields & FLUID_DOMAIN_ACTIVE_COLORS==0
        && fds.active_fields & FLUID_DOMAIN_ACTIVE_COLOR_SET!=0 {
        info.color_mul=[fds.active_color[0],fds.active_color[1],fds.active_color[2],1.0];
    }
    info.temperature_mul=fds.flame_max_temp-fds.flame_ignition;
    info.temperature_bias=fds.flame_ignition;
    info.push_update();
    let idx=ps.sub("Volume Modifier SubPass");
    ps.sub_passes[idx].textures=bindings;
    ps.sub_passes[idx].bind_ubo("drw_volume");
    Some(idx)
}

pub fn volume_sub_pass(ps:&mut Pass, module:&mut VolumeModule, ob:Option<&Object>,
                       fluid:Option<&FluidModifier>, attrs:&[GpuMaterialAttribute])->Option<usize>{
    match ob {
        None=>Some(volume_world_grids_init(ps,module,attrs)),
        Some(o) if o.object_type==OB_VOLUME=>volume_object_grids_init(ps,module,o,attrs),
        Some(o)=>drw_volume_object_mesh_init(ps,module,o,fluid,attrs),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn attr(name:&str)->GpuMaterialAttribute{
        GpuMaterialAttribute{name:name.into(),input_name:name.into(),default_value:GpuDefaultValue::Default1}}
    #[test] fn world_binds_defaults() {
        let mut m=VolumeModule::new(); let mut ps=Pass::default();
        let idx=volume_sub_pass(&mut ps,&mut m,None,None,&[attr("density")]).unwrap();
        assert_eq!(ps.sub_passes[idx].textures[0].1,[1.0;4]);
        assert_eq!(m.ubo_pool.used,1);
    }
    #[test] fn empty_volume_no_pass() {
        let mut m=VolumeModule::new(); let mut ps=Pass::default();
        let ob=Object{object_type:OB_VOLUME,volume:Some(Volume::default()),mesh_texspace:None};
        assert!(volume_sub_pass(&mut ps,&mut m,Some(&ob),None,&[]).is_none());
    }
    #[test] fn pool_reuses_after_reset() {
        let mut d=DrwData::default(); drw_volume_init(&mut d);
        d.volume_module.as_mut().unwrap().ubo_pool.alloc();
        drw_volume_init(&mut d);
        assert_eq!(d.volume_module.as_ref().unwrap().ubo_pool.used,0);
    }
}
