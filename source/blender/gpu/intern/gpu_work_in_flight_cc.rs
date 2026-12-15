//! Rust mirror of `source/blender/gpu/intern/gpu_work_in_flight.cc`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_work_in_flight.cc";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,PartialEq)] pub enum Action{
    Alloc(u32),Wait,Signal,Free}
pub trait WorkInFlight{
    fn max_in_flight(&self)->u32;
    fn wait(&mut self)->Action;
    fn signal(&mut self)->Action;
}
pub struct RecordingWorkInFlight{
    max:u32,in_flight:u32,pub actions:Vec<Action>}
impl RecordingWorkInFlight{
    pub fn new(max:u32)->Self{
        Self{
            max:max.max(1),in_flight:0,actions:vec![Action::Alloc(max)]}
    }
    pub fn submit(&mut self){
        if self.in_flight>=self.max{
            self.wait();
        }
        self.in_flight+=1;
    }
    pub fn in_flight(&self)->u32{
        self.in_flight}
}
impl WorkInFlight for RecordingWorkInFlight{
    fn max_in_flight(&self)->u32{
        self.max}
    fn wait(&mut self)->Action{
        self.in_flight=self.in_flight.saturating_sub(1);
        self.actions.push(Action::Wait);
        Action::Wait}
    fn signal(&mut self)->Action{
        self.in_flight=self.in_flight.saturating_sub(1);
        self.actions.push(Action::Signal);
        Action::Signal}
}
pub type WorkInFlightPtr=Box<dyn WorkInFlight>;
pub fn create(max_in_flight:u32,alloc:impl FnOnce(u32)->WorkInFlightPtr)->WorkInFlightPtr{
    alloc(max_in_flight)}
pub fn deleter(mut w:WorkInFlightPtr)->Action{
    let _=&mut w;
    Action::Free}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn throttles(){
        let mut w=RecordingWorkInFlight::new(2);
        w.submit();
        w.submit();
        w.submit();
        assert_eq!(w.in_flight(),2);
    }
}
