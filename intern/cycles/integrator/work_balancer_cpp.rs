//! Rust port of upstream Blender file `intern/cycles/integrator/work_balancer.cpp` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/work_balancer.cpp";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug)]
pub struct WorkBalanceInfo { pub time_spent:f64, pub occupancy:f32, pub weight:f64 }
impl Default for WorkBalanceInfo { fn default()->Self{
    Self{time_spent:0.0,occupancy:1.0,weight:1.0} } }
pub fn work_balance_do_initial(infos:&mut [WorkBalanceInfo]){
    match infos.len(){ 0=>{}, 1=>infos[0].weight=1.0,
        n=>{ let w=1.0/n as f64; for i in infos{ i.weight=w; } } } }
fn total_time(infos:&[WorkBalanceInfo])->f64{ infos.iter().map(|i|i.time_spent).sum() }
fn mix(a:f64,b:f64,t:f64)->f64{ a+(b-a)*t }
/// Equalize overall average time rather than jumping straight to it: a device
/// 10% faster than another should take ~5% more work, not 10%. Changes below
/// a 2% target deviation are ignored to avoid oscillation.
pub fn work_balance_do_rebalance(infos:&mut [WorkBalanceInfo])->bool{
    let n=infos.len(); if n==0 { return false; }
    let time_average=total_time(infos)/n as f64;
    let lerp_weight=1.0/n as f64;
    let mut new_weights=Vec::with_capacity(n);
    let mut total_weight=0.0; let mut has_big_difference=false;
    for info in infos.iter() {
        let time_target=mix(info.time_spent,time_average,lerp_weight);
        let new_weight=info.weight*time_target/info.time_spent;
        new_weights.push(new_weight); total_weight+=new_weight;
        if (1.0-time_target/time_average).abs()>0.02 { has_big_difference=true; }
    }
    if !has_big_difference { return false; }
    let inv=1.0/total_weight;
    for (info,w) in infos.iter_mut().zip(new_weights) {
        info.weight=w*inv; info.time_spent=0.0; }
    true }
#[cfg(test)] mod tests { use super::*;
  #[test] fn faster_device_gets_more(){ let mut v=vec![
      WorkBalanceInfo{time_spent:1.0,occupancy:1.0,weight:0.5},
      WorkBalanceInfo{time_spent:2.0,occupancy:1.0,weight:0.5}];
    assert!(work_balance_do_rebalance(&mut v));
    assert!(v[0].weight>v[1].weight);
    assert!((v[0].weight+v[1].weight-1.0).abs()<1e-12);
    assert_eq!(v[0].time_spent,0.0); }
  #[test] fn equal_times_no_change(){ let mut v=vec![
      WorkBalanceInfo{time_spent:1.0,occupancy:1.0,weight:0.5};2];
    assert!(!work_balance_do_rebalance(&mut v)); } }
