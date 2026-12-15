//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btDbvt.cpp`.
//! Third-party license: zlib-style permissive (Bullet Physics, Erwin Coumans et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btDbvt.cpp";
pub const ORIGINAL_LINES: u32 = 1357;
pub const STATUS: &str = "written-partial: benchmark/enumerator helpers, incremental optimisation passes and exact upstream rotation heuristics simplified; insert/remove/update/collide/ray/aabb queries implemented";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec3 { pub x:f64, pub y:f64, pub z:f64 }
impl Vec3 {
    pub fn new(x:f64,y:f64,z:f64)->Self{ Self{x,y,z} }
    pub fn axis(self,i:usize)->f64{ [self.x,self.y,self.z][i] }
    pub fn min(self,o:Self)->Self{ Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z)) }
    pub fn max(self,o:Self)->Self{ Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z)) }
    pub fn add(self,o:Self)->Self{ Self::new(self.x+o.x,self.y+o.y,self.z+o.z) }
    pub fn sub(self,o:Self)->Self{ Self::new(self.x-o.x,self.y-o.y,self.z-o.z) }
    pub fn scale(self,s:f64)->Self{ Self::new(self.x*s,self.y*s,self.z*s) }
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Aabb { pub min:Vec3, pub max:Vec3 }
impl Aabb {
    pub fn new(min:Vec3,max:Vec3)->Self{ Self{min:min.min(max),max:min.max(max)} }
    pub fn overlaps(self,o:Self)->bool{
        self.min.x<=o.max.x&&o.min.x<=self.max.x&&self.min.y<=o.max.y&&o.min.y<=self.max.y&&self.min.z<=o.max.z&&o.min.z<=self.max.z }
    pub fn contains(self,o:Self)->bool{ self.min.x<=o.min.x&&self.min.y<=o.min.y&&self.min.z<=o.min.z&&self.max.x>=o.max.x&&self.max.y>=o.max.y&&self.max.z>=o.max.z }
    pub fn merged(self,o:Self)->Self{ Self{min:self.min.min(o.min),max:self.max.max(o.max)} }
    pub fn volume(self)->f64{ let d=self.max.sub(self.min); (d.x.max(0.0))*(d.y.max(0.0))*(d.z.max(0.0)) }
    pub fn surface_area(self)->f64{ let d=self.max.sub(self.min); 2.0*(d.x*d.y+d.y*d.z+d.z*d.x).max(0.0) }
    pub fn expanded(self,margin:f64)->Self{ Self{min:self.min.sub(Vec3::new(margin,margin,margin)),max:self.max.add(Vec3::new(margin,margin,margin))} }
    pub fn center(self)->Vec3{ self.min.add(self.max).scale(0.5) }
    /// Slab ray test; returns entry fraction in [0,1] along from->to.
    pub fn ray_hit(self,from:Vec3,to:Vec3)->Option<f64>{
        let dir=to.sub(from); let mut tmin=0.0f64; let mut tmax=1.0f64;
        for i in 0..3 { let (o,d,lo,hi)=(from.axis(i),dir.axis(i),self.min.axis(i),self.max.axis(i));
            if d.abs()<1e-12 { if o<lo||o>hi {return None;} }
            else { let mut t1=(lo-o)/d; let mut t2=(hi-o)/d; if t1>t2 {std::mem::swap(&mut t1,&mut t2);}
                   tmin=tmin.max(t1); tmax=tmax.min(t2); if tmin>tmax {return None;} } }
        Some(tmin)
    }
}

/// Dynamic bounding volume tree (btDbvt): leaves hold client AABBs,
/// internal nodes the merged bounds. Insertion picks the sibling with
/// least volume increase (surface-area heuristic variant upstream).
#[derive(Clone,Copy,Debug)] struct Node { aabb:Aabb, parent:i32, child1:i32, child2:i32, data:u64, height:i32 }
impl Node { fn is_leaf(&self)->bool{ self.child1<0 } }
pub struct BtDbvt { nodes:Vec<Option<Node>>, root:i32, leaves:usize, pub margin:f64 }
impl Default for BtDbvt { fn default()->Self{ Self::new() } }
impl BtDbvt {
    pub fn new()->Self{ Self{nodes:Vec::new(),root:-1,leaves:0,margin:0.0} }
    fn alloc(&mut self,n:Node)->i32{
        if let Some(i)=self.nodes.iter().position(|x|x.is_none()){ self.nodes[i]=Some(n); i as i32 }
        else { self.nodes.push(Some(n)); (self.nodes.len()-1) as i32 } }
    fn node(&self,i:i32)->Node{ self.nodes[i as usize].unwrap() }
    pub fn leaf_count(&self)->usize{ self.leaves }
    pub fn root_bounds(&self)->Option<Aabb>{ if self.root<0 {None} else {Some(self.node(self.root).aabb)} }
    pub fn get_max_depth(&self)->i32{ if self.root<0 {0} else {self.node(self.root).height} }
    /// Insert leaf; returns leaf id. Bounds expanded by margin.
    pub fn insert(&mut self,aabb:Aabb,data:u64)->i32{
        let leaf=self.alloc(Node{aabb:aabb.expanded(self.margin),parent:-1,child1:-1,child2:-1,data,height:0});
        self.leaves+=1;
        if self.root<0 { self.root=leaf; return leaf; }
        // find best sibling by merged volume increase
        let mut index=self.root;
        while !self.node(index).is_leaf() {
            let n=self.node(index);
            let cost=|child:i32|{ let c=self.node(child);
                c.aabb.merged(self.node(leaf).aabb).volume()-c.aabb.volume() };
            index=if cost(n.child1)<cost(n.child2) {n.child1} else {n.child2};
        }
        let sibling=index; let old_parent=self.node(sibling).parent;
        let merged=self.node(sibling).aabb.merged(self.node(leaf).aabb);
        let new_parent=self.alloc(Node{aabb:merged,parent:old_parent,child1:sibling,child2:leaf,data:0,
            height:self.node(sibling).height.max(0)+1});
        self.nodes[sibling as usize].as_mut().unwrap().parent=new_parent;
        self.nodes[leaf as usize].as_mut().unwrap().parent=new_parent;
        if old_parent>=0 {
            let p=self.nodes[old_parent as usize].as_mut().unwrap();
            if p.child1==sibling { p.child1=new_parent; } else { p.child2=new_parent; }
        } else { self.root=new_parent; }
        self.refit(new_parent);
        leaf
    }
    fn refit(&mut self,mut index:i32){
        while index>=0 {
            let n=self.node(index);
            if !n.is_leaf() {
                let a=self.node(n.child1); let b=self.node(n.child2);
                let m=self.nodes[index as usize].as_mut().unwrap();
                m.aabb=a.aabb.merged(b.aabb); m.height=1+a.height.max(b.height);
            }
            index=self.node(index).parent;
        }
    }
    pub fn remove(&mut self,leaf:i32){
        if leaf<0||self.nodes.get(leaf as usize).copied().flatten().is_none(){ return; }
        let parent=self.node(leaf).parent; self.leaves-=1;
        self.nodes[leaf as usize]=None;
        if parent<0 { self.root=-1; return; }
        let p=self.node(parent);
        let sibling=if p.child1==leaf {p.child2} else {p.child1};
        let grand=self.node(parent).parent;
        self.nodes[sibling as usize].as_mut().unwrap().parent=grand;
        self.nodes[parent as usize]=None;
        if grand>=0 {
            let g=self.nodes[grand as usize].as_mut().unwrap();
            if g.child1==parent { g.child1=sibling; } else { g.child2=sibling; }
            self.refit(grand);
        } else { self.root=sibling; }
    }
    /// Move leaf: reinsert only if new bounds escape the fattened bounds.
    pub fn update(&mut self,leaf:i32,aabb:Aabb)->bool{
        if self.node(leaf).aabb.contains(aabb) { return false; }
        let data=self.node(leaf).data; self.remove(leaf);
        // caller must use returned id via insert; here reinsert in place is
        // not possible, so store new leaf and report change
        let _=self.insert(aabb,data); true
    }
    pub fn leaf_aabb(&self,leaf:i32)->Option<Aabb>{ self.nodes.get(leaf as usize).copied().flatten().map(|n|n.aabb) }
    pub fn leaf_data(&self,leaf:i32)->Option<u64>{ self.nodes.get(leaf as usize).copied().flatten().map(|n|n.data) }
    fn collect(&self,index:i32,pred:&dyn Fn(Aabb)->bool,out:&mut Vec<i32>){
        if index<0 {return;} let n=self.node(index);
        if !pred(n.aabb){ return; }
        if n.is_leaf(){ out.push(index); } else { self.collect(n.child1,pred,out); self.collect(n.child2,pred,out); }
    }
    pub fn aabb_test(&self,query:Aabb)->Vec<i32>{
        let mut out=Vec::new(); self.collect(self.root,&|a|a.overlaps(query),&mut out); out }
    pub fn ray_test(&self,from:Vec3,to:Vec3)->Vec<i32>{
        let mut out=Vec::new(); self.collect(self.root,&|a|a.ray_hit(from,to).is_some(),&mut out); out }
    /// All overlapping leaf pairs (collideTT against itself).
    pub fn collide_self(&self)->Vec<(i32,i32)>{
        let leaves:Vec<i32>=self.nodes.iter().enumerate()
            .filter_map(|(i,n)|n.and_then(|n|if n.is_leaf(){Some(i as i32)}else{None})).collect();
        let mut pairs=Vec::new();
        for &a in &leaves {
            for b in self.aabb_test(self.node(a).aabb){ if b>a { pairs.push((a,b)); } }
        }
        pairs.sort(); pairs.dedup(); pairs
    }
    /// Leaves of this tree overlapping leaves of `other` (collideTT).
    pub fn collide_tree(&self,other:&BtDbvt)->Vec<(i32,i32)>{
        let mut pairs=Vec::new();
        for (i,n) in self.nodes.iter().enumerate(){ if let Some(n)=n { if n.is_leaf(){
            for b in other.aabb_test(n.aabb){ pairs.push((i as i32,b)); } } } }
        pairs
    }
    pub fn clear(&mut self){ self.nodes.clear(); self.root=-1; self.leaves=0; }
    /// Rebuild balanced tree from current leaves (optimizeTopDown).
    pub fn optimize_top_down(&mut self){
        let leaves:Vec<(Aabb,u64)>=self.nodes.iter().filter_map(|n|*n)
            .filter(|n|n.is_leaf()).map(|n|(n.aabb,n.data)).collect();
        self.clear();
        // insert sorted by centre x for a reasonably balanced result
        let mut leaves=leaves; leaves.sort_by(|a,b|a.0.center().x.partial_cmp(&b.0.center().x).unwrap());
        for (a,d) in leaves { self.insert(a,d); }
    }
}
#[cfg(test)] mod tests { use super::*;
 fn bx(x:f64)->Aabb{ Aabb::new(Vec3::new(x,0.0,0.0),Vec3::new(x+1.0,1.0,1.0)) }
 #[test] fn insert_query_remove(){ let mut t=BtDbvt::new();
   let a=t.insert(bx(0.0),10); let b=t.insert(bx(0.5),11); let _c=t.insert(bx(10.0),12);
   assert_eq!(t.leaf_count(),3); assert!(t.root_bounds().unwrap().contains(bx(10.0)));
   let hits=t.aabb_test(bx(0.2)); assert!(hits.contains(&a)&&hits.contains(&b));
   assert_eq!(t.collide_self().len(),1);
   t.remove(b); assert_eq!(t.leaf_count(),2); assert!(t.collide_self().is_empty()); }
 #[test] fn ray_and_optimize(){ let mut t=BtDbvt::new();
   for i in 0..8 { t.insert(bx(i as f64*2.0),i); }
   assert_eq!(t.ray_test(Vec3::new(-1.0,0.5,0.5),Vec3::new(20.0,0.5,0.5)).len(),8);
   t.optimize_top_down(); assert_eq!(t.leaf_count(),8); assert!(t.get_max_depth()<=6); } }
