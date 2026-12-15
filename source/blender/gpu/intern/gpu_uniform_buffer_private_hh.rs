//! Rust mirror of `source/blender/gpu/intern/gpu_uniform_buffer_private.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_uniform_buffer_private.hh";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

pub const DEBUG_NAME_LEN:usize=if cfg!(debug_assertions){
    64}
else{
    8};
#[derive(Clone,Debug,PartialEq)] pub enum UniformBufAction{
    Update(usize),ClearToZero,Bind(i32),BindAsSsbo(i32),Unbind,AttachData(usize)}
pub trait UniformBuf{
    fn size_in_bytes(&self)->usize;
    fn name(&self)->&str;
    fn update(&mut self,data:&[u8])->UniformBufAction;
    fn clear_to_zero(&mut self)->UniformBufAction;
    fn bind(&mut self,slot:i32)->UniformBufAction;
    fn bind_as_ssbo(&mut self,slot:i32)->UniformBufAction;
    fn unbind(&mut self)->UniformBufAction;
    fn attach_data(&mut self,data:Vec<u8>)->UniformBufAction;
}
pub struct UniformBufBase{
    size:usize,data:Vec<u8>,name:String,bound:Option<(i32,bool)>,pub actions:Vec<UniformBufAction>}
impl UniformBufBase{
    pub fn new(size:usize,name:&str)->Self{
        Self{
            size,data:vec![0;
            size],name:name.chars().take(DEBUG_NAME_LEN-1).collect(),bound:None,actions:vec![]}
    }
    fn rec(&mut self,a:UniformBufAction)->UniformBufAction{
        self.actions.push(a.clone());
        a}
}
impl UniformBuf for UniformBufBase{
    fn size_in_bytes(&self)->usize{
        self.size}
    fn name(&self)->&str{
        &self.name}
    fn update(&mut self,d:&[u8])->UniformBufAction{
        let n=d.len().min(self.data.len());
        self.data[..n].copy_from_slice(&d[..n]);
        self.rec(UniformBufAction::Update(n))}
    fn clear_to_zero(&mut self)->UniformBufAction{
        self.data.iter_mut().for_each(|b|*b=0);
        self.rec(UniformBufAction::ClearToZero)}
    fn bind(&mut self,s:i32)->UniformBufAction{
        self.bound=Some((s,false));
        self.rec(UniformBufAction::Bind(s))}
    fn bind_as_ssbo(&mut self,s:i32)->UniformBufAction{
        self.bound=Some((s,true));
        self.rec(UniformBufAction::BindAsSsbo(s))}
    fn unbind(&mut self)->UniformBufAction{
        self.bound=None;
        self.rec(UniformBufAction::Unbind)}
    fn attach_data(&mut self,d:Vec<u8>)->UniformBufAction{
        let n=d.len();
        self.data=d;
        self.size=n;
        self.rec(UniformBufAction::AttachData(n))}
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn attach(){
        let mut b=UniformBufBase::new(4,"u");
        b.attach_data(vec![1;
        8]);
        assert_eq!(b.size_in_bytes(),8);
    }
}
