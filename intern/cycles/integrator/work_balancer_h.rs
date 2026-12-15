//! Rust port of upstream Blender file `intern/cycles/integrator/work_balancer.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/work_balancer.h";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written-partial: rebalance declaration only, algorithm in cpp port";

#[derive(Clone,Copy,Debug)]
pub struct WorkBalanceInfo { pub time_spent:f64, pub occupancy:f32, pub weight:f64 }
impl Default for WorkBalanceInfo { fn default()->Self{
    Self{time_spent:0.0,occupancy:1.0,weight:1.0} } }
/// Equal split before any timing statistics exist.
pub fn work_balance_do_initial(infos:&mut [WorkBalanceInfo]){
    match infos.len(){ 0=>{}, 1=>infos[0].weight=1.0,
        n=>{ let w=1.0/n as f64; for i in infos{ i.weight=w; } } } }
/// Rebalance toward equal device times; true when weights changed.
pub trait WorkBalancer { fn work_balance_do_rebalance(&self,
    infos:&mut [WorkBalanceInfo])->bool; }
#[cfg(test)] mod tests { use super::*;
  #[test] fn initial_equal(){ let mut v=vec![WorkBalanceInfo::default();4];
    work_balance_do_initial(&mut v); assert!(v.iter().all(|i|i.weight==0.25)); } }
