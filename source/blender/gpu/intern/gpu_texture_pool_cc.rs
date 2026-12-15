//! Rust mirror of `source/blender/gpu/intern/gpu_texture_pool.cc`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_texture_pool.cc";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written";

// Pool implementation logic (acquire matching, deferred free) over stand-in ids.
pub const MAX_UNUSED_CYCLES:i32=8;
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum Kind{
    T1d,T1dArray,T2d,T2dArray,T3d,Cube,CubeArray}
impl Kind{
    pub fn dimensions(self)->i32{
        match self{
            Self::T1d|Self::T1dArray=>1,Self::T2d|Self::T2dArray|Self::Cube|Self::CubeArray=>2,Self::T3d=>3}
    }
    pub fn is_array(self)->bool{
        matches!(self,Self::T1dArray|Self::T2dArray|Self::CubeArray)}
}
#[derive(Clone,Debug,PartialEq)] pub struct Desc{
    pub extent:[i32;
    3],pub mips:i32,pub kind:Kind,pub format:u32,pub usage:u32}
impl Desc{
    pub fn matches(&self,req:&Desc)->bool{
        self.extent==req.extent&&self.mips==req.mips&&self.kind==req.kind&&self.format==req.format&&(self.usage&req.usage)==req.usage}
    pub fn texel_count(&self)->i64{
        self.extent.iter().map(|&e|e.max(1)as i64).product()}
}
#[derive(Clone,Debug)] struct Entry{
    id:u64,desc:Desc,users:i32,unused:i32}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    Alloc(u64),Reuse(u64),Free(u64)}
#[derive(Default)] pub struct TexturePool{
    pool:Vec<Entry>,acquired:Vec<Entry>,next:u64,pub actions:Vec<Action>}
impl TexturePool{
    pub fn new()->Self{
        Self{
            next:1,..Default::default()}
    }
    pub fn acquire(&mut self,desc:Desc)->u64{
        // Exact-match reuse first; a pooled texture is never handed out twice.
        if let Some(pos)=self.pool.iter().position(|e|e.desc.matches(&desc)){
            let mut e=self.pool.remove(pos);
            e.users=1;
            e.unused=0;
            let id=e.id;
            self.acquired.push(e);
            self.actions.push(Action::Reuse(id));
            return id;
        }
        let id=self.next;
        self.next+=1;
        self.acquired.push(Entry{
            id,desc,users:1,unused:0});
        self.actions.push(Action::Alloc(id));
        id}
    pub fn acquire_2d(&mut self,w:i32,h:i32,mips:i32,format:u32,usage:u32)->u64{
        self.acquire(Desc{
            extent:[w,h,0],mips,kind:Kind::T2d,format,usage})}
    pub fn release(&mut self,id:u64){
        if let Some(pos)=self.acquired.iter().position(|e|e.id==id){
            let mut e=self.acquired.remove(pos);
            e.users-=1;
            if e.users<=0{
                e.unused=0;
                self.pool.push(e);
            }
            else{
                self.acquired.push(e);
            }
        }
    }
    pub fn offset_users_count(&mut self,id:u64,offset:i32){
        if let Some(e)=self.acquired.iter_mut().find(|e|e.id==id){
            e.users+=offset;
            if e.users<=0{
                let id=e.id;
                self.release(id);
            }
        }
    }
    pub fn reset(&mut self,force_free:bool){
        let mut keep=Vec::new();
        for mut e in self.pool.drain(..){
            e.unused+=1;
            if force_free||e.unused>MAX_UNUSED_CYCLES{
                self.actions.push(Action::Free(e.id));
            }
            else{
                keep.push(e);
            }
        }
        self.pool=keep;
    }
    pub fn free_all(&mut self){
        for e in self.pool.drain(..).chain(self.acquired.drain(..)){
            self.actions.push(Action::Free(e.id));
        }
    }
    pub fn pooled(&self)->usize{
        self.pool.len()}
    pub fn in_use(&self)->usize{
        self.acquired.len()}
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn deferred_free_avoids_thrash(){
        let mut p=TexturePool::new();
        let a=p.acquire_2d(32,32,1,7,1);
        p.release(a);
        p.reset(false);
        assert_eq!(p.pooled(),1);
        let b=p.acquire_2d(32,32,1,7,1);
        assert_eq!(a,b);
    }
}
