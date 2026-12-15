//! Subsurface intersection kernel entry point.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/intersect_subsurface.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/intersect_subsurface.h";
pub const ORIGINAL_LINES:u32=24;
pub const STATUS:&str="written";
pub const DEVICE_KERNEL_INTEGRATOR_INTERSECT_SUBSURFACE:u32=4;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SubsurfaceOutcome{
    /// Scattering scheduled its own continuation; kernel is done.
    Scattered,
    /// Feature disabled or scatter failed: terminate with this kernel
    /// recorded as the current kernel.
    Terminate{current_kernel:u32}}
/// `subsurface_enabled` models the compile-time feature guard: when off,
/// the scatter routine is not even attempted.
pub fn integrator_intersect_subsurface(subsurface_enabled:bool,
    scatter:&mut dyn FnMut()->bool)->SubsurfaceOutcome{
    if subsurface_enabled&&scatter(){return SubsurfaceOutcome::Scattered;}
    SubsurfaceOutcome::Terminate{
        current_kernel:DEVICE_KERNEL_INTEGRATOR_INTERSECT_SUBSURFACE}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn outcomes(){
   assert_eq!(integrator_intersect_subsurface(true,&mut||true),
              SubsurfaceOutcome::Scattered);
   assert_eq!(integrator_intersect_subsurface(true,&mut||false),
              SubsurfaceOutcome::Terminate{current_kernel:4});
   let mut called=false;
   let out=integrator_intersect_subsurface(false,
       &mut||{called=true;true});
   assert!(!called);
   assert_eq!(out,SubsurfaceOutcome::Terminate{current_kernel:4});}}
