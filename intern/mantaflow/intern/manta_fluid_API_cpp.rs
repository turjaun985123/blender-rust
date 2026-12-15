//! C-style wrappers over a stand-in solver; RGBA/index logic exact.
//! Write-only conversion; not built or tested (standing order).
pub const ORIGINAL_PATH: &str = "intern/mantaflow/intern/manta_fluid_API.cpp";
pub const ORIGINAL_LINES: u32 = 759;
pub const STATUS: &str = "written";
use std::collections::{HashMap,HashSet};
#[derive(Clone,Copy,Debug,Default)] pub struct PData{pub pos:[f32;3],pub flag:i32}
#[derive(Clone,Copy,Debug,Default)] pub struct PVel{pub pos:[f32;3]}
#[derive(Clone,Copy,Debug,Default)] pub struct Node{pub flags:i32,pub pos:[f32;3],pub normal:[f32;3]}
#[derive(Clone,Copy,Debug,Default)] pub struct Triangle{pub c:[i32;3],pub flags:i32}
#[derive(Clone,Debug,Default)] pub struct FluidModifierData{pub res_min:[i32;3],pub res_max:[i32;3]}
#[derive(Clone,Debug,Default)] pub struct Manta{pub grids:HashMap<&'static str,Vec<f32>>,pub flags:Vec<i32>,pub res:[i32;3],pub res_noise:[i32;3],pub res_mesh:[i32;3],pub res_particle:[i32;3],pub upres_mesh:i32,pub upres_particle:i32,pub using_noise:bool,pub frame:i32,pub timestep:f32,pub log:Vec<String>,pub initialized:HashSet<&'static str>,pub mesh_nodes:Vec<Node>,pub mesh_triangles:Vec<Triangle>,pub mesh_velocities:Vec<PVel>,pub flip_data:Vec<PData>,pub flip_vel:Vec<PVel>,pub snd_data:Vec<PData>,pub snd_vel:Vec<PVel>}
impl Manta{pub fn total_cells(&self)->usize{(self.res[0].max(0)*self.res[1].max(0)*self.res[2].max(0)) as usize}
 pub fn total_cells_high(&self)->usize{(self.res_noise[0].max(0)*self.res_noise[1].max(0)*self.res_noise[2].max(0)) as usize}
 fn init(&mut self,name:&'static str)->bool{if !self.initialized.insert(name){return false;}self.log.push(name.to_string());true}
 fn grid(&self,k:&str)->Option<&[f32]>{self.grids.get(k).map(|v|v.as_slice())}}
pub fn manta_init(res:[i32;3],_fmd:&FluidModifierData)->Manta{Manta{res,..Default::default()}}
pub fn manta_free(_fluid:Manta){}
pub fn manta_get_index(x:i32,max_x:i32,y:i32,max_y:i32,z:i32)->usize{(x+y*max_x+z*max_x*max_y) as usize}
pub fn manta_get_index2d(x:i32,max_x:i32,y:i32)->usize{(x+y*max_x) as usize}
pub fn manta_ensure_obstacle(f:&mut Manta,_fmd:&FluidModifierData)->bool{f.init("obstacle")}
pub fn manta_ensure_guiding(f:&mut Manta,_fmd:&FluidModifierData)->bool{f.init("guiding")}
pub fn manta_ensure_invelocity(f:&mut Manta,_fmd:&FluidModifierData)->bool{f.init("invelocity")}
pub fn manta_ensure_outflow(f:&mut Manta,_fmd:&FluidModifierData)->bool{f.init("outflow")}
pub fn manta_liquid_ensure_sndparts(f:&mut Manta,_fmd:&FluidModifierData)->bool{f.init("sndparts")}
pub fn manta_smoke_ensure_heat(f:&mut Manta,_fmd:&FluidModifierData)->bool{f.init("heat")}
pub fn manta_smoke_ensure_fire(f:&mut Manta,_fmd:&FluidModifierData)->bool{let mut r=f.init("fire");if f.using_noise{r&=f.init("fire_high");}r}
pub fn manta_smoke_ensure_colors(f:&mut Manta,_fmd:&FluidModifierData)->bool{let mut r=f.init("colors");if f.using_noise{r&=f.init("colors_high");}r}
pub fn manta_write_config(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32)->bool{f.log.push(format!("manta_write_config:{}",framenr));true}
pub fn manta_write_data(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32)->bool{f.log.push(format!("manta_write_data:{}",framenr));true}
pub fn manta_write_noise(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32)->bool{f.log.push(format!("manta_write_noise:{}",framenr));true}
pub fn manta_read_config(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32)->bool{f.log.push(format!("manta_read_config:{}",framenr));true}
pub fn manta_read_mesh(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32)->bool{f.log.push(format!("manta_read_mesh:{}",framenr));true}
pub fn manta_bake_data(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32)->bool{f.log.push(format!("manta_bake_data:{}",framenr));true}
pub fn manta_bake_noise(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32)->bool{f.log.push(format!("manta_bake_noise:{}",framenr));true}
pub fn manta_bake_mesh(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32)->bool{f.log.push(format!("manta_bake_mesh:{}",framenr));true}
pub fn manta_bake_particles(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32)->bool{f.log.push(format!("manta_bake_particles:{}",framenr));true}
pub fn manta_bake_guiding(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32)->bool{f.log.push(format!("manta_bake_guiding:{}",framenr));true}
pub fn manta_smoke_export_script(f:&mut Manta,_fmd:&FluidModifierData)->bool{f.log.push("manta_smoke_export_script".into());true}
pub fn manta_liquid_export_script(f:&mut Manta,_fmd:&FluidModifierData)->bool{f.log.push("manta_liquid_export_script".into());true}
pub fn manta_read_data(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32,resumable:bool)->bool{f.log.push(format!("manta_read_data:{}:{}",framenr,resumable));true}
pub fn manta_read_noise(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32,resumable:bool)->bool{f.log.push(format!("manta_read_noise:{}:{}",framenr,resumable));true}
pub fn manta_read_particles(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32,resumable:bool)->bool{f.log.push(format!("manta_read_particles:{}:{}",framenr,resumable));true}
pub fn manta_read_guiding(f:&mut Manta,_fmd:&FluidModifierData,framenr:i32,source_domain:bool)->bool{f.log.push(format!("manta_read_guiding:{}:{}",framenr,source_domain));true}
pub fn manta_has_data(_f:&Manta,_fmd:&FluidModifierData,_framenr:i32)->bool{false}
pub fn manta_has_noise(_f:&Manta,_fmd:&FluidModifierData,_framenr:i32)->bool{false}
pub fn manta_has_mesh(_f:&Manta,_fmd:&FluidModifierData,_framenr:i32)->bool{false}
pub fn manta_has_particles(_f:&Manta,_fmd:&FluidModifierData,_framenr:i32)->bool{false}
pub fn manta_has_guiding(_f:&Manta,_fmd:&FluidModifierData,_framenr:i32,_domain:bool)->bool{false}
pub fn manta_update_variables(f:&mut Manta,_fmd:&FluidModifierData){f.log.push("update_variables".into());}
pub fn manta_get_frame(f:&Manta)->i32{f.frame} pub fn manta_get_timestep(f:&Manta)->f32{f.timestep}
pub fn manta_adapt_timestep(f:&mut Manta){f.log.push("adapt_timestep".into());}
pub fn manta_needs_realloc(f:&Manta,fmd:&FluidModifierData)->bool{(0..3).any(|i|fmd.res_max[i]-fmd.res_min[i]!=f.res[i])}
pub fn manta_update_pointers(f:&mut Manta,_fmd:&FluidModifierData,flush:bool){if flush{f.grids.clear();f.flags.clear();}}
pub fn manta_get_res_x(f:&Manta)->i32{f.res[0]} pub fn manta_get_res_y(f:&Manta)->i32{f.res[1]} pub fn manta_get_res_z(f:&Manta)->i32{f.res[2]}
fn get_rgba(r:&[f32],g:&[f32],b:&[f32],a:&[f32],total:usize,data:&mut [f32],sequential:i32){
 let (m,ig,ib,ia)=if sequential!=0{(1,total,2*total,3*total)}else{(4,1,2,3)};
 for i in 0..total.min(r.len()).min(g.len()).min(b.len()).min(a.len()){let alpha=a[i];if i*m+ia<data.len(){data[i*m]=r[i]*alpha;data[i*m+ig]=g[i]*alpha;data[i*m+ib]=b[i]*alpha;data[i*m+ia]=alpha;}}}
fn get_rgba_fixed(color:[f32;3],total:usize,data:&mut [f32],sequential:i32){
 let (m,ig,ib,ia)=if sequential!=0{(1,total,2*total,3*total)}else{(4,1,2,3)};
 for i in 0..total{if i*m+ia<data.len(){data[i*m]=color[0];data[i*m+ig]=color[1];data[i*m+ib]=color[2];data[i*m+ia]=1.0;}}}
pub fn manta_smoke_get_rgba(f:&Manta,data:&mut [f32],sequential:i32){let e:&[f32]=&[];get_rgba(f.grid("color_r").unwrap_or(e),f.grid("color_g").unwrap_or(e),f.grid("color_b").unwrap_or(e),f.grid("density").unwrap_or(e),f.total_cells(),data,sequential);}
pub fn manta_noise_get_rgba(f:&Manta,data:&mut [f32],sequential:i32){let e:&[f32]=&[];get_rgba(f.grid("color_r_high").unwrap_or(e),f.grid("color_g_high").unwrap_or(e),f.grid("color_b_high").unwrap_or(e),f.grid("density_high").unwrap_or(e),f.total_cells_high(),data,sequential);}
pub fn manta_smoke_get_rgba_fixed_color(f:&Manta,color:[f32;3],data:&mut [f32],sequential:i32){get_rgba_fixed(color,f.total_cells(),data,sequential);}
pub fn manta_noise_get_rgba_fixed_color(f:&Manta,color:[f32;3],data:&mut [f32],sequential:i32){get_rgba_fixed(color,f.total_cells_high(),data,sequential);}
pub fn manta_smoke_get_flags(f:&Manta)->Option<&[i32]>{if f.flags.is_empty(){None}else{Some(&f.flags)}}
pub fn manta_smoke_has_heat(f:&Manta)->bool{f.grids.contains_key("heat")}
pub fn manta_smoke_has_fuel(f:&Manta)->bool{f.grids.contains_key("fuel")}
pub fn manta_smoke_has_colors(f:&Manta)->bool{f.grids.contains_key("color_r")}
pub fn manta_noise_has_fuel(f:&Manta)->bool{f.grids.contains_key("fuel_high")}
pub fn manta_noise_has_colors(f:&Manta)->bool{f.grids.contains_key("color_r_high")}
pub fn manta_noise_get_res(f:&Manta,res:&mut [i32;3]){*res=f.res_noise;}
pub fn manta_noise_get_cells(f:&Manta)->i32{f.total_cells_high() as i32}
pub fn manta_get_velocity_x(f:&Manta)->Option<&[f32]>{f.grid("velocity_x")}
pub fn manta_get_velocity_y(f:&Manta)->Option<&[f32]>{f.grid("velocity_y")}
pub fn manta_get_velocity_z(f:&Manta)->Option<&[f32]>{f.grid("velocity_z")}
pub fn manta_get_ob_velocity_x(f:&Manta)->Option<&[f32]>{f.grid("ob_velocity_x")}
pub fn manta_get_ob_velocity_y(f:&Manta)->Option<&[f32]>{f.grid("ob_velocity_y")}
pub fn manta_get_ob_velocity_z(f:&Manta)->Option<&[f32]>{f.grid("ob_velocity_z")}
pub fn manta_get_guide_velocity_x(f:&Manta)->Option<&[f32]>{f.grid("guide_velocity_x")}
pub fn manta_get_guide_velocity_y(f:&Manta)->Option<&[f32]>{f.grid("guide_velocity_y")}
pub fn manta_get_guide_velocity_z(f:&Manta)->Option<&[f32]>{f.grid("guide_velocity_z")}
pub fn manta_get_in_velocity_x(f:&Manta)->Option<&[f32]>{f.grid("in_velocity_x")}
pub fn manta_get_in_velocity_y(f:&Manta)->Option<&[f32]>{f.grid("in_velocity_y")}
pub fn manta_get_in_velocity_z(f:&Manta)->Option<&[f32]>{f.grid("in_velocity_z")}
pub fn manta_get_force_x(f:&Manta)->Option<&[f32]>{f.grid("force_x")}
pub fn manta_get_force_y(f:&Manta)->Option<&[f32]>{f.grid("force_y")}
pub fn manta_get_force_z(f:&Manta)->Option<&[f32]>{f.grid("force_z")}
pub fn manta_get_phiguide_in(f:&Manta)->Option<&[f32]>{f.grid("phi_guide_in")}
pub fn manta_get_num_obstacle(f:&Manta)->Option<&[f32]>{f.grid("num_obstacle")}
pub fn manta_get_num_guide(f:&Manta)->Option<&[f32]>{f.grid("num_guide")}
pub fn manta_get_phi_in(f:&Manta)->Option<&[f32]>{f.grid("phi_in")}
pub fn manta_get_phistatic_in(f:&Manta)->Option<&[f32]>{f.grid("phi_static_in")}
pub fn manta_get_phiobs_in(f:&Manta)->Option<&[f32]>{f.grid("phi_obs_in")}
pub fn manta_get_phiobsstatic_in(f:&Manta)->Option<&[f32]>{f.grid("phi_obs_static_in")}
pub fn manta_get_phiout_in(f:&Manta)->Option<&[f32]>{f.grid("phi_out_in")}
pub fn manta_get_phioutstatic_in(f:&Manta)->Option<&[f32]>{f.grid("phi_out_static_in")}
pub fn manta_get_phi(f:&Manta)->Option<&[f32]>{f.grid("phi")}
pub fn manta_get_pressure(f:&Manta)->Option<&[f32]>{f.grid("pressure")}
pub fn manta_smoke_get_density(f:&Manta)->Option<&[f32]>{f.grid("density")}
pub fn manta_smoke_get_fuel(f:&Manta)->Option<&[f32]>{f.grid("fuel")}
pub fn manta_smoke_get_react(f:&Manta)->Option<&[f32]>{f.grid("react")}
pub fn manta_smoke_get_heat(f:&Manta)->Option<&[f32]>{f.grid("heat")}
pub fn manta_smoke_get_flame(f:&Manta)->Option<&[f32]>{f.grid("flame")}
pub fn manta_smoke_get_shadow(f:&Manta)->Option<&[f32]>{f.grid("shadow")}
pub fn manta_smoke_get_color_r(f:&Manta)->Option<&[f32]>{f.grid("color_r")}
pub fn manta_smoke_get_color_g(f:&Manta)->Option<&[f32]>{f.grid("color_g")}
pub fn manta_smoke_get_color_b(f:&Manta)->Option<&[f32]>{f.grid("color_b")}
pub fn manta_smoke_get_density_in(f:&Manta)->Option<&[f32]>{f.grid("density_in")}
pub fn manta_smoke_get_heat_in(f:&Manta)->Option<&[f32]>{f.grid("heat_in")}
pub fn manta_smoke_get_color_r_in(f:&Manta)->Option<&[f32]>{f.grid("color_r_in")}
pub fn manta_smoke_get_color_g_in(f:&Manta)->Option<&[f32]>{f.grid("color_g_in")}
pub fn manta_smoke_get_color_b_in(f:&Manta)->Option<&[f32]>{f.grid("color_b_in")}
pub fn manta_smoke_get_fuel_in(f:&Manta)->Option<&[f32]>{f.grid("fuel_in")}
pub fn manta_smoke_get_react_in(f:&Manta)->Option<&[f32]>{f.grid("react_in")}
pub fn manta_smoke_get_emission_in(f:&Manta)->Option<&[f32]>{f.grid("emission_in")}
pub fn manta_noise_get_density(f:&Manta)->Option<&[f32]>{f.grid("density_high")}
pub fn manta_noise_get_fuel(f:&Manta)->Option<&[f32]>{f.grid("fuel_high")}
pub fn manta_noise_get_react(f:&Manta)->Option<&[f32]>{f.grid("react_high")}
pub fn manta_noise_get_color_r(f:&Manta)->Option<&[f32]>{f.grid("color_r_high")}
pub fn manta_noise_get_color_g(f:&Manta)->Option<&[f32]>{f.grid("color_g_high")}
pub fn manta_noise_get_color_b(f:&Manta)->Option<&[f32]>{f.grid("color_b_high")}
pub fn manta_noise_get_texture_u(f:&Manta)->Option<&[f32]>{f.grid("texture_u")}
pub fn manta_noise_get_texture_v(f:&Manta)->Option<&[f32]>{f.grid("texture_v")}
pub fn manta_noise_get_texture_w(f:&Manta)->Option<&[f32]>{f.grid("texture_w")}
pub fn manta_noise_get_texture_u2(f:&Manta)->Option<&[f32]>{f.grid("texture_u2")}
pub fn manta_noise_get_texture_v2(f:&Manta)->Option<&[f32]>{f.grid("texture_v2")}
pub fn manta_noise_get_texture_w2(f:&Manta)->Option<&[f32]>{f.grid("texture_w2")}
pub fn manta_noise_get_flame(f:&Manta)->Option<&[f32]>{f.grid("flame_high")}
pub fn manta_liquid_get_particle_res_x(f:&Manta)->i32{f.res_particle[0]} pub fn manta_liquid_get_particle_res_y(f:&Manta)->i32{f.res_particle[1]} pub fn manta_liquid_get_particle_res_z(f:&Manta)->i32{f.res_particle[2]}
pub fn manta_liquid_get_mesh_res_x(f:&Manta)->i32{f.res_mesh[0]} pub fn manta_liquid_get_mesh_res_y(f:&Manta)->i32{f.res_mesh[1]} pub fn manta_liquid_get_mesh_res_z(f:&Manta)->i32{f.res_mesh[2]}
pub fn manta_liquid_get_particle_upres(f:&Manta)->i32{f.upres_particle} pub fn manta_liquid_get_mesh_upres(f:&Manta)->i32{f.upres_mesh}
pub fn manta_liquid_get_num_verts(f:&Manta)->i32{f.mesh_nodes.len() as i32} pub fn manta_liquid_get_num_normals(f:&Manta)->i32{f.mesh_nodes.len() as i32} pub fn manta_liquid_get_num_triangles(f:&Manta)->i32{f.mesh_triangles.len() as i32}
pub fn manta_liquid_get_num_flip_particles(f:&Manta)->i32{f.flip_data.len() as i32} pub fn manta_liquid_get_num_snd_particles(f:&Manta)->i32{f.snd_data.len() as i32}
pub fn manta_liquid_get_vertex_x_at(f:&Manta,i:i32)->f32{f.mesh_nodes.get(i.max(0) as usize).map(|n|n.pos[0]).unwrap_or(0.0)}
pub fn manta_liquid_get_normal_x_at(f:&Manta,i:i32)->f32{f.mesh_nodes.get(i.max(0) as usize).map(|n|n.normal[0]).unwrap_or(0.0)}
pub fn manta_liquid_get_triangle_x_at(f:&Manta,i:i32)->i32{f.mesh_triangles.get(i.max(0) as usize).map(|n|n.c[0]).unwrap_or(0)}
pub fn manta_liquid_get_vertvel_x_at(f:&Manta,i:i32)->f32{f.mesh_velocities.get(i.max(0) as usize).map(|n|n.pos[0]).unwrap_or(0.0)}
pub fn manta_liquid_get_flip_particle_position_x_at(f:&Manta,i:i32)->f32{f.flip_data.get(i.max(0) as usize).map(|p|p.pos[0]).unwrap_or(0.0)}
pub fn manta_liquid_get_flip_particle_velocity_x_at(f:&Manta,i:i32)->f32{f.flip_vel.get(i.max(0) as usize).map(|p|p.pos[0]).unwrap_or(0.0)}
pub fn manta_liquid_get_snd_particle_position_x_at(f:&Manta,i:i32)->f32{f.snd_data.get(i.max(0) as usize).map(|p|p.pos[0]).unwrap_or(0.0)}
pub fn manta_liquid_get_snd_particle_velocity_x_at(f:&Manta,i:i32)->f32{f.snd_vel.get(i.max(0) as usize).map(|p|p.pos[0]).unwrap_or(0.0)}
pub fn manta_liquid_get_vertex_y_at(f:&Manta,i:i32)->f32{f.mesh_nodes.get(i.max(0) as usize).map(|n|n.pos[1]).unwrap_or(0.0)}
pub fn manta_liquid_get_normal_y_at(f:&Manta,i:i32)->f32{f.mesh_nodes.get(i.max(0) as usize).map(|n|n.normal[1]).unwrap_or(0.0)}
pub fn manta_liquid_get_triangle_y_at(f:&Manta,i:i32)->i32{f.mesh_triangles.get(i.max(0) as usize).map(|n|n.c[1]).unwrap_or(0)}
pub fn manta_liquid_get_vertvel_y_at(f:&Manta,i:i32)->f32{f.mesh_velocities.get(i.max(0) as usize).map(|n|n.pos[1]).unwrap_or(0.0)}
pub fn manta_liquid_get_flip_particle_position_y_at(f:&Manta,i:i32)->f32{f.flip_data.get(i.max(0) as usize).map(|p|p.pos[1]).unwrap_or(0.0)}
pub fn manta_liquid_get_flip_particle_velocity_y_at(f:&Manta,i:i32)->f32{f.flip_vel.get(i.max(0) as usize).map(|p|p.pos[1]).unwrap_or(0.0)}
pub fn manta_liquid_get_snd_particle_position_y_at(f:&Manta,i:i32)->f32{f.snd_data.get(i.max(0) as usize).map(|p|p.pos[1]).unwrap_or(0.0)}
pub fn manta_liquid_get_snd_particle_velocity_y_at(f:&Manta,i:i32)->f32{f.snd_vel.get(i.max(0) as usize).map(|p|p.pos[1]).unwrap_or(0.0)}
pub fn manta_liquid_get_vertex_z_at(f:&Manta,i:i32)->f32{f.mesh_nodes.get(i.max(0) as usize).map(|n|n.pos[2]).unwrap_or(0.0)}
pub fn manta_liquid_get_normal_z_at(f:&Manta,i:i32)->f32{f.mesh_nodes.get(i.max(0) as usize).map(|n|n.normal[2]).unwrap_or(0.0)}
pub fn manta_liquid_get_triangle_z_at(f:&Manta,i:i32)->i32{f.mesh_triangles.get(i.max(0) as usize).map(|n|n.c[2]).unwrap_or(0)}
pub fn manta_liquid_get_vertvel_z_at(f:&Manta,i:i32)->f32{f.mesh_velocities.get(i.max(0) as usize).map(|n|n.pos[2]).unwrap_or(0.0)}
pub fn manta_liquid_get_flip_particle_position_z_at(f:&Manta,i:i32)->f32{f.flip_data.get(i.max(0) as usize).map(|p|p.pos[2]).unwrap_or(0.0)}
pub fn manta_liquid_get_flip_particle_velocity_z_at(f:&Manta,i:i32)->f32{f.flip_vel.get(i.max(0) as usize).map(|p|p.pos[2]).unwrap_or(0.0)}
pub fn manta_liquid_get_snd_particle_position_z_at(f:&Manta,i:i32)->f32{f.snd_data.get(i.max(0) as usize).map(|p|p.pos[2]).unwrap_or(0.0)}
pub fn manta_liquid_get_snd_particle_velocity_z_at(f:&Manta,i:i32)->f32{f.snd_vel.get(i.max(0) as usize).map(|p|p.pos[2]).unwrap_or(0.0)}
pub fn manta_liquid_get_flip_particle_flag_at(f:&Manta,i:i32)->i32{f.flip_data.get(i.max(0) as usize).map(|p|p.flag).unwrap_or(0)}
pub fn manta_liquid_get_snd_particle_flag_at(f:&Manta,i:i32)->i32{f.snd_data.get(i.max(0) as usize).map(|p|p.flag).unwrap_or(0)}
#[cfg(test)] mod tests{use super::*;#[test]fn t(){assert_eq!(manta_get_index(1,4,2,3,5),1+8+60);assert_eq!(manta_get_index2d(1,4,2),9);
 let mut f=manta_init([2,1,1],&FluidModifierData::default());f.grids.insert("density",vec![0.5,1.0]);f.grids.insert("color_r",vec![1.0,0.0]);f.grids.insert("color_g",vec![0.0,1.0]);f.grids.insert("color_b",vec![0.0,0.0]);
 let mut d=vec![0.0;8];manta_smoke_get_rgba(&f,&mut d,0);assert_eq!(d,vec![0.5,0.0,0.0,0.5,0.0,1.0,0.0,1.0]);
 let mut s=vec![0.0;8];manta_smoke_get_rgba(&f,&mut s,1);assert_eq!(s,vec![0.5,0.0,0.0,1.0,0.0,0.0,0.5,1.0]);
 let mut fx=vec![0.0;8];manta_smoke_get_rgba_fixed_color(&f,[0.1,0.2,0.3],&mut fx,1);assert_eq!(fx[6],1.0);}}
