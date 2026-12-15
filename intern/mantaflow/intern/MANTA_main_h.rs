//! MANTA solver object: grids, mesh/particle mirrors, resolutions, feature flags, accessors.
//! Write-only conversion; not built or tested (standing order).
pub const ORIGINAL_PATH: &str = "intern/mantaflow/intern/MANTA_main.h";
pub const ORIGINAL_LINES: u32 = 877;
pub const STATUS: &str = "written";
use std::collections::HashMap; use std::sync::atomic::{AtomicI32,Ordering};
pub static SOLVER_ID: AtomicI32 = AtomicI32::new(0);
pub static WITH_DEBUG: AtomicI32 = AtomicI32::new(0);
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct PData{pub pos:[f32;3],pub flag:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct PVel{pub pos:[f32;3]}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Node{pub flags:i32,pub pos:[f32;3],pub normal:[f32;3]}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Triangle{pub c:[i32;3],pub flags:i32}
#[derive(Clone,Debug,Default)] pub struct FluidModifierData{pub max_res:i32,pub time:f32}
#[derive(Clone,Debug,Default)] pub struct Manta{
 pub current_id:i32,pub max_res:i32,pub total_cells:usize,pub total_cells_high:usize,pub total_cells_mesh:usize,pub total_cells_particles:usize,
 pub rna_map:HashMap<String,String>,pub res:[i32;3],pub res_noise:[i32;3],pub res_mesh:[i32;3],pub res_particle:[i32;3],pub res_guiding:[i32;3],
 pub upres_mesh:i32,pub upres_particle:i32,pub frame:i32,pub timestep:f32,pub commands:Vec<String>,
 pub using_heat:bool,pub using_colors:bool,pub using_fire:bool,pub using_obstacle:bool,pub using_guiding:bool,pub using_fractions:bool,pub using_invel:bool,pub using_outflow:bool,pub using_noise:bool,pub using_mesh:bool,pub using_diffusion:bool,pub using_viscosity:bool,pub using_mvel:bool,pub using_liquid:bool,pub using_smoke:bool,pub using_drops:bool,pub using_bubbles:bool,pub using_floats:bool,pub using_tracers:bool,
 pub flip_from_file:bool,pub mesh_from_file:bool,pub particles_from_file:bool,pub smoke_from_file:bool,pub noise_from_file:bool,
 pub flags:Option<Vec<i32>>,pub mesh_nodes:Vec<Node>,pub mesh_triangles:Vec<Triangle>,pub mesh_velocities:Vec<PVel>,
 pub flip_particle_data:Vec<PData>,pub flip_particle_velocity:Vec<PVel>,pub particle_data:Vec<PData>,pub particle_velocity:Vec<PVel>,pub particle_life:Vec<f32>,
 pub velocity_x:Option<Vec<f32>>,
 pub velocity_y:Option<Vec<f32>>,
 pub velocity_z:Option<Vec<f32>>,
 pub ob_velocity_x:Option<Vec<f32>>,
 pub ob_velocity_y:Option<Vec<f32>>,
 pub ob_velocity_z:Option<Vec<f32>>,
 pub guide_velocity_x:Option<Vec<f32>>,
 pub guide_velocity_y:Option<Vec<f32>>,
 pub guide_velocity_z:Option<Vec<f32>>,
 pub in_velocity_x:Option<Vec<f32>>,
 pub in_velocity_y:Option<Vec<f32>>,
 pub in_velocity_z:Option<Vec<f32>>,
 pub force_x:Option<Vec<f32>>,
 pub force_y:Option<Vec<f32>>,
 pub force_z:Option<Vec<f32>>,
 pub num_obstacle:Option<Vec<f32>>,
 pub num_guide:Option<Vec<f32>>,
 pub pressure:Option<Vec<f32>>,
 pub density:Option<Vec<f32>>,
 pub heat:Option<Vec<f32>>,
 pub flame:Option<Vec<f32>>,
 pub fuel:Option<Vec<f32>>,
 pub react:Option<Vec<f32>>,
 pub color_r:Option<Vec<f32>>,
 pub color_g:Option<Vec<f32>>,
 pub color_b:Option<Vec<f32>>,
 pub shadow:Option<Vec<f32>>,
 pub density_in:Option<Vec<f32>>,
 pub heat_in:Option<Vec<f32>>,
 pub fuel_in:Option<Vec<f32>>,
 pub react_in:Option<Vec<f32>>,
 pub emission_in:Option<Vec<f32>>,
 pub color_r_in:Option<Vec<f32>>,
 pub color_g_in:Option<Vec<f32>>,
 pub color_b_in:Option<Vec<f32>>,
 pub density_high:Option<Vec<f32>>,
 pub flame_high:Option<Vec<f32>>,
 pub fuel_high:Option<Vec<f32>>,
 pub react_high:Option<Vec<f32>>,
 pub color_r_high:Option<Vec<f32>>,
 pub color_g_high:Option<Vec<f32>>,
 pub color_b_high:Option<Vec<f32>>,
 pub texture_u:Option<Vec<f32>>,
 pub texture_v:Option<Vec<f32>>,
 pub texture_w:Option<Vec<f32>>,
 pub texture_u2:Option<Vec<f32>>,
 pub texture_v2:Option<Vec<f32>>,
 pub texture_w2:Option<Vec<f32>>,
 pub phi_in:Option<Vec<f32>>,
 pub phi_static_in:Option<Vec<f32>>,
 pub phi_obs_in:Option<Vec<f32>>,
 pub phi_obs_static_in:Option<Vec<f32>>,
 pub phi_guide_in:Option<Vec<f32>>,
 pub phi_out_in:Option<Vec<f32>>,
 pub phi_out_static_in:Option<Vec<f32>>,
 pub phi:Option<Vec<f32>>,
}
impl Manta{
 pub fn new(res:[i32;3],fmd:&FluidModifierData)->Self{let id=SOLVER_ID.fetch_add(1,Ordering::SeqCst)+1;let cells=(res[0].max(0)*res[1].max(0)*res[2].max(0)) as usize;Self{current_id:id,max_res:fmd.max_res,res,total_cells:cells,res_noise:[-1;3],res_mesh:[-1;3],res_particle:[-1;3],upres_mesh:-1,upres_particle:-1,..Default::default()}}
 pub fn total_cells(&self)->usize{self.total_cells} pub fn total_cells_high(&self)->usize{self.total_cells_high}
 pub fn using_noise(&self)->bool{self.using_noise}
 pub fn res_x(&self)->i32{self.res[0]} pub fn res_y(&self)->i32{self.res[1]} pub fn res_z(&self)->i32{self.res[2]}
 pub fn particle_res_x(&self)->i32{self.res_particle[0]} pub fn particle_res_y(&self)->i32{self.res_particle[1]} pub fn particle_res_z(&self)->i32{self.res_particle[2]}
 pub fn mesh_res_x(&self)->i32{self.res_mesh[0]} pub fn mesh_res_y(&self)->i32{self.res_mesh[1]} pub fn mesh_res_z(&self)->i32{self.res_mesh[2]}
 pub fn res_x_high(&self)->i32{self.res_noise[0]} pub fn res_y_high(&self)->i32{self.res_noise[1]} pub fn res_z_high(&self)->i32{self.res_noise[2]}
 pub fn mesh_upres(&self)->i32{self.upres_mesh} pub fn particle_upres(&self)->i32{self.upres_particle}
 pub fn get_velocity_x(&self)->Option<&[f32]>{self.velocity_x.as_deref()}
 pub fn get_velocity_y(&self)->Option<&[f32]>{self.velocity_y.as_deref()}
 pub fn get_velocity_z(&self)->Option<&[f32]>{self.velocity_z.as_deref()}
 pub fn get_ob_velocity_x(&self)->Option<&[f32]>{self.ob_velocity_x.as_deref()}
 pub fn get_ob_velocity_y(&self)->Option<&[f32]>{self.ob_velocity_y.as_deref()}
 pub fn get_ob_velocity_z(&self)->Option<&[f32]>{self.ob_velocity_z.as_deref()}
 pub fn get_guide_velocity_x(&self)->Option<&[f32]>{self.guide_velocity_x.as_deref()}
 pub fn get_guide_velocity_y(&self)->Option<&[f32]>{self.guide_velocity_y.as_deref()}
 pub fn get_guide_velocity_z(&self)->Option<&[f32]>{self.guide_velocity_z.as_deref()}
 pub fn get_in_velocity_x(&self)->Option<&[f32]>{self.in_velocity_x.as_deref()}
 pub fn get_in_velocity_y(&self)->Option<&[f32]>{self.in_velocity_y.as_deref()}
 pub fn get_in_velocity_z(&self)->Option<&[f32]>{self.in_velocity_z.as_deref()}
 pub fn get_force_x(&self)->Option<&[f32]>{self.force_x.as_deref()}
 pub fn get_force_y(&self)->Option<&[f32]>{self.force_y.as_deref()}
 pub fn get_force_z(&self)->Option<&[f32]>{self.force_z.as_deref()}
 pub fn get_num_obstacle(&self)->Option<&[f32]>{self.num_obstacle.as_deref()}
 pub fn get_num_guide(&self)->Option<&[f32]>{self.num_guide.as_deref()}
 pub fn get_pressure(&self)->Option<&[f32]>{self.pressure.as_deref()}
 pub fn get_density(&self)->Option<&[f32]>{self.density.as_deref()}
 pub fn get_heat(&self)->Option<&[f32]>{self.heat.as_deref()}
 pub fn get_flame(&self)->Option<&[f32]>{self.flame.as_deref()}
 pub fn get_fuel(&self)->Option<&[f32]>{self.fuel.as_deref()}
 pub fn get_react(&self)->Option<&[f32]>{self.react.as_deref()}
 pub fn get_color_r(&self)->Option<&[f32]>{self.color_r.as_deref()}
 pub fn get_color_g(&self)->Option<&[f32]>{self.color_g.as_deref()}
 pub fn get_color_b(&self)->Option<&[f32]>{self.color_b.as_deref()}
 pub fn get_shadow(&self)->Option<&[f32]>{self.shadow.as_deref()}
 pub fn get_density_in(&self)->Option<&[f32]>{self.density_in.as_deref()}
 pub fn get_heat_in(&self)->Option<&[f32]>{self.heat_in.as_deref()}
 pub fn get_fuel_in(&self)->Option<&[f32]>{self.fuel_in.as_deref()}
 pub fn get_react_in(&self)->Option<&[f32]>{self.react_in.as_deref()}
 pub fn get_emission_in(&self)->Option<&[f32]>{self.emission_in.as_deref()}
 pub fn get_color_r_in(&self)->Option<&[f32]>{self.color_r_in.as_deref()}
 pub fn get_color_g_in(&self)->Option<&[f32]>{self.color_g_in.as_deref()}
 pub fn get_color_b_in(&self)->Option<&[f32]>{self.color_b_in.as_deref()}
 pub fn get_density_high(&self)->Option<&[f32]>{self.density_high.as_deref()}
 pub fn get_flame_high(&self)->Option<&[f32]>{self.flame_high.as_deref()}
 pub fn get_fuel_high(&self)->Option<&[f32]>{self.fuel_high.as_deref()}
 pub fn get_react_high(&self)->Option<&[f32]>{self.react_high.as_deref()}
 pub fn get_color_r_high(&self)->Option<&[f32]>{self.color_r_high.as_deref()}
 pub fn get_color_g_high(&self)->Option<&[f32]>{self.color_g_high.as_deref()}
 pub fn get_color_b_high(&self)->Option<&[f32]>{self.color_b_high.as_deref()}
 pub fn get_texture_u(&self)->Option<&[f32]>{self.texture_u.as_deref()}
 pub fn get_texture_v(&self)->Option<&[f32]>{self.texture_v.as_deref()}
 pub fn get_texture_w(&self)->Option<&[f32]>{self.texture_w.as_deref()}
 pub fn get_texture_u2(&self)->Option<&[f32]>{self.texture_u2.as_deref()}
 pub fn get_texture_v2(&self)->Option<&[f32]>{self.texture_v2.as_deref()}
 pub fn get_texture_w2(&self)->Option<&[f32]>{self.texture_w2.as_deref()}
 pub fn get_phi_in(&self)->Option<&[f32]>{self.phi_in.as_deref()}
 pub fn get_phi_static_in(&self)->Option<&[f32]>{self.phi_static_in.as_deref()}
 pub fn get_phi_obs_in(&self)->Option<&[f32]>{self.phi_obs_in.as_deref()}
 pub fn get_phi_obs_static_in(&self)->Option<&[f32]>{self.phi_obs_static_in.as_deref()}
 pub fn get_phi_guide_in(&self)->Option<&[f32]>{self.phi_guide_in.as_deref()}
 pub fn get_phi_out_in(&self)->Option<&[f32]>{self.phi_out_in.as_deref()}
 pub fn get_phi_out_static_in(&self)->Option<&[f32]>{self.phi_out_static_in.as_deref()}
 pub fn get_phi(&self)->Option<&[f32]>{self.phi.as_deref()}
 pub fn get_flags(&self)->Option<&[i32]>{self.flags.as_deref()}
 pub fn num_vertices(&self)->i32{self.mesh_nodes.len() as i32} pub fn num_normals(&self)->i32{self.mesh_nodes.len() as i32}
 pub fn num_triangles(&self)->i32{self.mesh_triangles.len() as i32}
 pub fn vertex_at(&self,i:i32)->[f32;3]{self.mesh_nodes.get(i.max(0) as usize).map(|n|n.pos).unwrap_or([0.0;3])}
 pub fn normal_at(&self,i:i32)->[f32;3]{self.mesh_nodes.get(i.max(0) as usize).map(|n|n.normal).unwrap_or([0.0;3])}
 pub fn triangle_at(&self,i:i32)->[i32;3]{self.mesh_triangles.get(i.max(0) as usize).map(|n|n.c).unwrap_or([0;3])}
 pub fn vert_vel_at(&self,i:i32)->[f32;3]{self.mesh_velocities.get(i.max(0) as usize).map(|n|n.pos).unwrap_or([0.0;3])}
 pub fn flip_particle_flag_at(&self,i:i32)->i32{self.flip_particle_data.get(i.max(0) as usize).map(|p|p.flag).unwrap_or(0)}
 pub fn snd_particle_flag_at(&self,i:i32)->i32{self.particle_data.get(i.max(0) as usize).map(|p|p.flag).unwrap_or(0)}
 pub fn flip_particle_position_at(&self,i:i32)->[f32;3]{self.flip_particle_data.get(i.max(0) as usize).map(|p|p.pos).unwrap_or([0.0;3])}
 pub fn snd_particle_position_at(&self,i:i32)->[f32;3]{self.particle_data.get(i.max(0) as usize).map(|p|p.pos).unwrap_or([0.0;3])}
 pub fn flip_particle_velocity_at(&self,i:i32)->[f32;3]{self.flip_particle_velocity.get(i.max(0) as usize).map(|p|p.pos).unwrap_or([0.0;3])}
 pub fn snd_particle_velocity_at(&self,i:i32)->[f32;3]{self.particle_velocity.get(i.max(0) as usize).map(|p|p.pos).unwrap_or([0.0;3])}
 pub fn num_flip_particles(&self)->i32{self.flip_particle_data.len() as i32}
 pub fn num_snd_particles(&self)->i32{self.particle_data.len() as i32}
 pub fn using_flip_from_file(&self)->bool{self.flip_from_file} pub fn using_mesh_from_file(&self)->bool{self.mesh_from_file} pub fn using_particle_from_file(&self)->bool{self.particles_from_file}
 pub fn get_frame(&self)->i32{self.frame} pub fn get_timestep(&self)->f32{self.timestep}
 pub fn adapt_timestep(&mut self){self.commands.push(format!("fluid_adapt_time_step_{}()",self.current_id));}
 pub fn needs_realloc(&self,res_min:[i32;3],res_max:[i32;3])->bool{(0..3).any(|i|res_max[i]-res_min[i]!=self.res[i])}
 fn record(&mut self,name:&str)->bool{self.commands.push(name.to_string());true}
 pub fn init_heat(&mut self)->bool{if self.heat.is_some(){return false;}self.heat=Some(vec![0.0;self.total_cells]);self.using_heat=true;self.record("init_heat")}
 pub fn init_fire(&mut self)->bool{if self.fuel.is_some(){return false;}self.fuel=Some(vec![0.0;self.total_cells]);self.using_fire=true;self.record("init_fire")}
 pub fn init_colors(&mut self)->bool{if self.color_r.is_some(){return false;}self.color_r=Some(vec![0.0;self.total_cells]);self.using_colors=true;self.record("init_colors")}
 pub fn init_fire_high(&mut self)->bool{if self.fuel_high.is_some(){return false;}self.fuel_high=Some(vec![0.0;self.total_cells]);self.using_fire=true;self.record("init_fire_high")}
 pub fn init_colors_high(&mut self)->bool{if self.color_r_high.is_some(){return false;}self.color_r_high=Some(vec![0.0;self.total_cells]);self.using_colors=true;self.record("init_colors_high")}
 pub fn init_liquid(&mut self)->bool{if self.phi_in.is_some(){return false;}self.phi_in=Some(vec![0.0;self.total_cells]);self.using_liquid=true;self.record("init_liquid")}
 pub fn init_obstacle(&mut self)->bool{if self.phi_obs_in.is_some(){return false;}self.phi_obs_in=Some(vec![0.0;self.total_cells]);self.using_obstacle=true;self.record("init_obstacle")}
 pub fn init_guiding(&mut self)->bool{if self.phi_guide_in.is_some(){return false;}self.phi_guide_in=Some(vec![0.0;self.total_cells]);self.using_guiding=true;self.record("init_guiding")}
 pub fn init_in_velocity(&mut self)->bool{if self.in_velocity_x.is_some(){return false;}self.in_velocity_x=Some(vec![0.0;self.total_cells]);self.using_invel=true;self.record("init_in_velocity")}
 pub fn init_outflow(&mut self)->bool{if self.phi_out_in.is_some(){return false;}self.phi_out_in=Some(vec![0.0;self.total_cells]);self.using_outflow=true;self.record("init_outflow")}
 pub fn init_liquid_mesh(&mut self)->bool{self.using_mesh=true;self.record("init_liquid_mesh")}
 pub fn init_liquid_viscosity(&mut self)->bool{self.using_viscosity=true;self.record("init_liquid_viscosity")}
 pub fn init_curvature(&mut self)->bool{self.using_diffusion=true;self.record("init_curvature")}
 pub fn init_fractions(&mut self)->bool{self.using_fractions=true;self.record("init_fractions")}
 pub fn init_snd_parts(&mut self)->bool{self.using_drops=true;self.record("init_snd_parts")}
 pub fn init_liquid_snd_parts(&mut self)->bool{if !self.particle_data.is_empty(){return false;}self.record("init_liquid_snd_parts")}
 pub fn update_pointers(&mut self,flush:bool){if flush{
self.velocity_x=None;self.velocity_y=None;self.velocity_z=None;self.ob_velocity_x=None;self.ob_velocity_y=None;self.ob_velocity_z=None;self.guide_velocity_x=None;self.guide_velocity_y=None;self.guide_velocity_z=None;self.in_velocity_x=None;self.in_velocity_y=None;self.in_velocity_z=None;self.force_x=None;self.force_y=None;self.force_z=None;self.num_obstacle=None;self.num_guide=None;self.pressure=None;self.density=None;self.heat=None;self.flame=None;self.fuel=None;self.react=None;self.color_r=None;self.color_g=None;self.color_b=None;self.shadow=None;self.density_in=None;self.heat_in=None;self.fuel_in=None;self.react_in=None;self.emission_in=None;self.color_r_in=None;self.color_g_in=None;self.color_b_in=None;self.density_high=None;self.flame_high=None;self.fuel_high=None;self.react_high=None;self.color_r_high=None;self.color_g_high=None;self.color_b_high=None;self.texture_u=None;self.texture_v=None;self.texture_w=None;self.texture_u2=None;self.texture_v2=None;self.texture_w2=None;self.phi_in=None;self.phi_static_in=None;self.phi_obs_in=None;self.phi_obs_static_in=None;self.phi_guide_in=None;self.phi_out_in=None;self.phi_out_static_in=None;self.phi=None;self.flags=None;}self.flip_from_file=false;self.mesh_from_file=false;self.particles_from_file=false;self.smoke_from_file=false;self.noise_from_file=false;}
 pub fn write_configuration(&mut self,framenr:i32)->bool{self.commands.push(format!("write_configuration:{}",framenr));true}
 pub fn write_data(&mut self,framenr:i32)->bool{self.commands.push(format!("write_data:{}",framenr));true}
 pub fn write_noise(&mut self,framenr:i32)->bool{self.commands.push(format!("write_noise:{}",framenr));true}
 pub fn read_configuration(&mut self,framenr:i32)->bool{self.commands.push(format!("read_configuration:{}",framenr));true}
 pub fn read_mesh(&mut self,framenr:i32)->bool{self.commands.push(format!("read_mesh:{}",framenr));true}
 pub fn bake_data(&mut self,framenr:i32)->bool{self.commands.push(format!("bake_data:{}",framenr));true}
 pub fn bake_noise(&mut self,framenr:i32)->bool{self.commands.push(format!("bake_noise:{}",framenr));true}
 pub fn bake_mesh(&mut self,framenr:i32)->bool{self.commands.push(format!("bake_mesh:{}",framenr));true}
 pub fn bake_particles(&mut self,framenr:i32)->bool{self.commands.push(format!("bake_particles:{}",framenr));true}
 pub fn bake_guiding(&mut self,framenr:i32)->bool{self.commands.push(format!("bake_guiding:{}",framenr));true}
 pub fn export_smoke_script(&mut self,framenr:i32)->bool{self.commands.push(format!("export_smoke_script:{}",framenr));true}
 pub fn export_liquid_script(&mut self,framenr:i32)->bool{self.commands.push(format!("export_liquid_script:{}",framenr));true}
 pub fn read_data(&mut self,framenr:i32,resumable:bool)->bool{self.commands.push(format!("read_data:{}:{}",framenr,resumable));true}
 pub fn read_noise(&mut self,framenr:i32,resumable:bool)->bool{self.commands.push(format!("read_noise:{}:{}",framenr,resumable));true}
 pub fn read_guiding(&mut self,framenr:i32,source_domain:bool)->bool{self.commands.push(format!("read_guiding:{}:{}",framenr,source_domain));true}
 pub fn update_variables(&mut self)->bool{self.record("update_variables")}
 pub fn has_config(&self,_framenr:i32)->bool{false}
 pub fn has_data(&self,_framenr:i32)->bool{false}
 pub fn has_noise(&self,_framenr:i32)->bool{false}
 pub fn has_mesh(&self,_framenr:i32)->bool{false}
 pub fn has_particles(&self,_framenr:i32)->bool{false}
 pub fn has_guiding(&self,_framenr:i32,_source_domain:bool)->bool{false}
}
#[cfg(test)] mod tests{use super::*;#[test]fn t(){let mut m=Manta::new([2,3,4],&FluidModifierData{max_res:4,time:0.0});assert_eq!(m.total_cells(),24);assert!(m.init_heat());assert!(!m.init_heat());m.update_pointers(true);assert!(m.get_heat().is_none());assert!(m.needs_realloc([0,0,0],[2,3,5]));}}
