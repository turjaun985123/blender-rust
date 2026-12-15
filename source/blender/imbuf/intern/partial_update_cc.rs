//! Partial-update tracking: 256x256 dirty chunks, changeset history
//! (max 4), global changeset IDs, region coalescing.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/partial_update.cc";
pub const ORIGINAL_LINES: u32 = 476;
pub const STATUS: &str = "written-partial: tracker owned by value instead of ImBuf pointer+mutex; GPU texture presence is a flag";
use std::sync::atomic::{AtomicU64,Ordering};
pub const CHUNK_SIZE:i32=256;
pub const MAX_HISTORY_LEN:usize=4;
pub type ChangesetId=i64;
static CHANGE_ID_COUNTER:AtomicU64=AtomicU64::new(0);
pub fn changeset_id_next()->ChangesetId{
    (CHANGE_ID_COUNTER.fetch_add(1,Ordering::Relaxed)+1) as ChangesetId }
pub fn changeset_id_current()->ChangesetId{
    CHANGE_ID_COUNTER.load(Ordering::Relaxed) as ChangesetId }
fn chunk_number_for_pixel(pixel_offset:i32)->i32{
    let mut c=pixel_offset/CHUNK_SIZE;
    if pixel_offset<0{c-=1;} c }
fn divide_ceil_u(a:i32,b:i32)->i32{if a<=0{0}else{(a+b-1)/b}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RectI{pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32}

#[derive(Clone,Debug,Default)]
pub struct Changeset{
    flags:Vec<bool>,has_modified:bool,
    pub changeset_id:ChangesetId,
    pub buffer_width:i32,pub buffer_height:i32,
    pub chunk_x_len:i32,pub chunk_y_len:i32,
}
impl Changeset{
    pub fn clear(&mut self){let (x,y)=(self.chunk_x_len,self.chunk_y_len);
        self.init_chunks(x,y);}
    pub fn update_resolution(&mut self,w:i32,h:i32)->bool{
        if self.buffer_width==w&&self.buffer_height==h{return false;}
        self.buffer_width=w;self.buffer_height=h;
        self.init_chunks(divide_ceil_u(w,CHUNK_SIZE),divide_ceil_u(h,CHUNK_SIZE));
        true }
    pub fn mark_region(&mut self,r:RectI){
        let sx=chunk_number_for_pixel(r.xmin).max(0);
        let sy=chunk_number_for_pixel(r.ymin).max(0);
        let ex=chunk_number_for_pixel(r.xmax-1).min(self.chunk_x_len-1);
        let ey=chunk_number_for_pixel(r.ymax-1).min(self.chunk_y_len-1);
        if sx>=self.chunk_x_len||sy>=self.chunk_y_len||ex<0||ey<0{return;}
        self.mark_chunks_modified(sx,sy,ex,ey); }
    pub fn mark_chunks_modified(&mut self,sx:i32,sy:i32,ex:i32,ey:i32){
        for cy in sy..=ey{for cx in sx..=ex{
            self.flags[(cy*self.chunk_x_len+cx) as usize]=true; }}
        self.has_modified=true; }
    pub fn has_modified_chunks(&self)->bool{self.has_modified}
    pub fn init_chunks(&mut self,x:i32,y:i32){
        self.chunk_x_len=x;self.chunk_y_len=y;
        self.flags=vec![false;(x*y).max(0) as usize];
        self.has_modified=false; }
    pub fn merge(&mut self,other:&Changeset){
        assert_eq!(self.chunk_x_len,other.chunk_x_len);
        assert_eq!(self.chunk_y_len,other.chunk_y_len);
        for (a,b) in self.flags.iter_mut().zip(other.flags.iter()){*a=*a||*b;}
        self.has_modified|=other.has_modified; }
    pub fn is_modified(&self,cx:i32,cy:i32)->bool{
        self.flags[(cy*self.chunk_x_len+cx) as usize] }
    pub fn extract_modified_flags(&mut self)->Vec<bool>{
        std::mem::take(&mut self.flags) }
}

#[derive(Debug)]
pub struct Tracker{
    pub first_changeset_id:ChangesetId,
    pub last_changeset_id:ChangesetId,
    pub last_resize_changeset_id:ChangesetId,
    pub buffer_width:i32,pub buffer_height:i32,
    history:Vec<Changeset>,current:Changeset,
}
impl Tracker{
    pub fn new(change_id:ChangesetId)->Self{Self{
        first_changeset_id:change_id,last_changeset_id:change_id,
        last_resize_changeset_id:0,buffer_width:0,buffer_height:0,
        history:Vec::new(),current:Changeset::default()} }
    pub fn update_resolution(&mut self,w:i32,h:i32){
        self.current.update_resolution(w,h);
        if self.buffer_width==w&&self.buffer_height==h{return;}
        let had=self.buffer_width!=0||self.buffer_height!=0;
        self.buffer_width=w;self.buffer_height=h;
        if had{self.mark_full_update();
            self.last_resize_changeset_id=self.last_changeset_id;} }
    pub fn mark_full_update(&mut self){
        self.history.clear();self.current.clear();
        self.last_changeset_id=changeset_id_next();
        self.first_changeset_id=self.last_changeset_id; }
    pub fn mark_region(&mut self,r:RectI){self.current.mark_region(r);}
    pub fn ensure_empty_changeset(&mut self){
        if !self.current.has_modified_chunks(){return;}
        self.commit_current_changeset();self.limit_history(); }
    fn commit_current_changeset(&mut self){
        self.last_changeset_id=changeset_id_next();
        self.current.changeset_id=self.last_changeset_id;
        let done=std::mem::take(&mut self.current);
        self.history.push(done); }
    fn limit_history(&mut self){
        let remove=self.history.len().saturating_sub(MAX_HISTORY_LEN);
        if remove==0{return;}
        self.first_changeset_id=self.history[remove-1].changeset_id;
        self.history.drain(..remove); }
    pub fn changed_chunks_since(&self,from:ChangesetId)->Option<Changeset>{
        let mut out:Option<Changeset>=None;
        for cs in &self.history{
            if cs.changeset_id<=from||!cs.has_modified_chunks(){continue;}
            let entry=out.get_or_insert_with(||{
                let mut c=Changeset::default();
                c.init_chunks(cs.chunk_x_len,cs.chunk_y_len);c});
            entry.merge(cs); }
        out }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ChangesKind{None,Partial,Full,Resized}
#[derive(Clone,Debug)]
pub struct Changes{
    pub kind:ChangesKind,pub buffer_width:i32,pub buffer_height:i32,
    pub chunk_x_len:i32,pub chunk_y_len:i32,pub modified_chunks:Vec<bool>,
}
impl Changes{
    pub fn set_all_chunks_modified(&mut self){
        self.chunk_x_len=divide_ceil_u(self.buffer_width,CHUNK_SIZE);
        self.chunk_y_len=divide_ceil_u(self.buffer_height,CHUNK_SIZE);
        self.modified_chunks=vec![true;
            (self.chunk_x_len*self.chunk_y_len).max(0) as usize]; }
    /// Coalesce modified chunks into rectangles (right, then up).
    pub fn modified_regions(&self)->Vec<RectI>{
        assert_eq!(self.modified_chunks.len(),
            (self.chunk_x_len*self.chunk_y_len) as usize);
        let mut remaining=self.modified_chunks.clone();
        let mut regions=Vec::new();
        for sy in 0..self.chunk_y_len{
            let mut sx=0;
            while sx<self.chunk_x_len{
                if !remaining[(sy*self.chunk_x_len+sx) as usize]{sx+=1;continue;}
                let mut ex=sx;
                while ex<self.chunk_x_len
                    &&remaining[(sy*self.chunk_x_len+ex) as usize]{ex+=1;}
                let mut ey=sy+1;
                while ey<self.chunk_y_len
                    &&(sx..ex).all(|x|remaining[(ey*self.chunk_x_len+x) as usize]){
                    ey+=1; }
                for y in sy..ey{for x in sx..ex{
                    remaining[(y*self.chunk_x_len+x) as usize]=false; }}
                regions.push(RectI{xmin:sx*CHUNK_SIZE,
                    xmax:(ex*CHUNK_SIZE).min(self.buffer_width),
                    ymin:sy*CHUNK_SIZE,
                    ymax:(ey*CHUNK_SIZE).min(self.buffer_height)});
                sx=ex; } }
        regions }
}

/// Per-ImBuf partial-update state.
#[derive(Debug)]
pub struct PartialUpdate{
    pub tracker:Option<Tracker>,
    pub has_gpu_texture:bool,
    pub gpu_changeset_id:ChangesetId,
    pub full_update_changeset_id:ChangesetId,
    pub bitmap_dirty:bool,
}
impl Default for PartialUpdate{
    fn default()->Self{Self{tracker:None,has_gpu_texture:false,
        gpu_changeset_id:-1,full_update_changeset_id:0,
        bitmap_dirty:false}} }
impl PartialUpdate{
    fn track_updates(&self)->bool{self.tracker.is_some()||self.has_gpu_texture}
    fn tracker_ensure(&mut self)->&mut Tracker{
        if self.tracker.is_none(){
            let id=if self.gpu_changeset_id>=0{
                    self.gpu_changeset_id}
                else{changeset_id_next()};
            self.tracker=Some(Tracker::new(id)); }
        self.tracker.as_mut().unwrap() }
    pub fn mark_region(&mut self,w:i32,h:i32,r:RectI){
        if !self.track_updates(){return;}
        let t=self.tracker_ensure();
        t.update_resolution(w,h);t.mark_region(r); }
    pub fn mark_full(&mut self){
        self.full_update_changeset_id=changeset_id_next();
        if !self.track_updates(){return;}
        self.tracker_ensure().mark_full_update(); }
    pub fn mark_dirty(&mut self){self.bitmap_dirty=true;}
    pub fn flush(&mut self,w:i32,h:i32){
        let t=self.tracker_ensure();
        t.update_resolution(w,h);t.ensure_empty_changeset(); }
    pub fn collect(&mut self,w:i32,h:i32,last:ChangesetId)->Changes{
        let t=self.tracker_ensure();
        let mut changes=Changes{kind:ChangesKind::None,buffer_width:w,
            buffer_height:h,chunk_x_len:0,chunk_y_len:0,modified_chunks:Vec::new()};
        if last<t.first_changeset_id{
            let resized=t.last_resize_changeset_id!=0
                &&last<t.last_resize_changeset_id;
            changes.kind=if resized{ChangesKind::Resized}else{ChangesKind::Full};
            return changes; }
        if last>=t.last_changeset_id{return changes;}
        match t.changed_chunks_since(last){
            Some(mut cs) if cs.has_modified_chunks()=>{
                changes.kind=ChangesKind::Partial;
                changes.chunk_x_len=cs.chunk_x_len;
                changes.chunk_y_len=cs.chunk_y_len;
                changes.modified_chunks=cs.extract_modified_flags();
                changes }
            _=>changes } }
    pub fn free(&mut self){self.tracker=None;}
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn tracking(){
        assert_eq!(chunk_number_for_pixel(-1),-1);
        assert_eq!(chunk_number_for_pixel(256),1);
        let mut pu=PartialUpdate{has_gpu_texture:true,gpu_changeset_id:-1,
            ..Default::default()};
        pu.flush(512,256);
        let base=pu.tracker.as_ref().unwrap().last_changeset_id;
        pu.mark_region(512,256,RectI{xmin:0,xmax:10,ymin:0,ymax:10});
        pu.flush(512,256);
        let ch=pu.collect(512,256,base);
        assert_eq!(ch.kind,ChangesKind::Partial);
        assert_eq!(ch.modified_regions(),
            vec![RectI{xmin:0,xmax:256,ymin:0,ymax:256}]);
        let last=pu.tracker.as_ref().unwrap().last_changeset_id;
        assert_eq!(pu.collect(512,256,last).kind,ChangesKind::None);
        assert_eq!(pu.collect(512,256,0).kind,ChangesKind::Full); } }
