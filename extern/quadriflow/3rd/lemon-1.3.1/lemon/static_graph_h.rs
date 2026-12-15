//! StaticDigraph: immutable digraph with sorted contiguous arcs.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/static_graph.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/static_graph.h";
pub const ORIGINAL_LINES: u32 = 476;
pub const STATUS: &str = "written-partial: DigraphExtender map/notifier machinery and templated build over arbitrary LEMON digraphs omitted; sorted-arc storage, build/build_from, first/next and fast out-iterators ported";
/// Node handle; id -1 is INVALID, as in the original.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub struct Node(pub i32);
/// Arc handle; id -1 is INVALID.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub struct Arc(pub i32);
pub const INVALID_NODE:Node=Node(-1);
pub const INVALID_ARC:Arc=Arc(-1);
impl Node{pub fn id(&self)->i32{self.0} pub fn valid(&self)->bool{self.0>=0}}
impl Arc{pub fn id(&self)->i32{self.0} pub fn valid(&self)->bool{self.0>=0}}
/// StaticDigraphBase: arcs sorted by (source,target) so out-arcs of a
/// node are contiguous; in-arcs chained through arc_next_in.
#[derive(Clone,Debug,Default)]
pub struct StaticDigraphBase{
    node_num:usize, arc_num:usize,
    arc_source:Vec<i32>, arc_target:Vec<i32>,
    node_first_out:Vec<i32>, node_first_in:Vec<i32>,
    arc_next_out:Vec<i32>, arc_next_in:Vec<i32>,
}
impl StaticDigraphBase{
    pub fn new()->Self{Self::default()}
    pub fn node_num(&self)->usize{self.node_num}
    pub fn arc_num(&self)->usize{self.arc_num}
    pub fn clear(&mut self){*self=Self::default();}
    /// build(n, arc list): validates endpoints, sorts arcs by source
    /// then target (ArcLess), wires first/next chains. Returns the
    /// permutation arc_ref[old]=new id.
    pub fn build(&mut self,n:usize,arcs:&[(usize,usize)])->Vec<usize>{
        for &(u,v) in arcs{assert!(u<n&&v<n,"Wrong arc list for StaticDigraph::build()");}
        let mut order:Vec<usize>=(0..arcs.len()).collect();
        order.sort_by_key(|&i|arcs[i]);
        let mut arc_ref=vec![0usize;arcs.len()];
        self.node_num=n;self.arc_num=arcs.len();
        self.arc_source=vec![0;arcs.len()];self.arc_target=vec![0;arcs.len()];
        for (new,&old) in order.iter().enumerate(){arc_ref[old]=new;
            self.arc_source[new]=arcs[old].0 as i32;
            self.arc_target[new]=arcs[old].1 as i32;}
        self.node_first_out=vec![-1;n];self.node_first_in=vec![-1;n];
        self.arc_next_out=vec![-1;arcs.len()];self.arc_next_in=vec![-1;arcs.len()];
        for a in (0..arcs.len()).rev(){
            let (u,v)=(self.arc_source[a] as usize,self.arc_target[a] as usize);
            self.arc_next_out[a]=self.node_first_out[u];self.node_first_out[u]=a as i32;
            self.arc_next_in[a]=self.node_first_in[v];self.node_first_in[v]=a as i32;}
        arc_ref}
    /// build from another digraph given as node/arc lists with erased
    /// items (None): compacts live items, returns (node_ref, arc_ref)
    /// with -1 for erased, mirroring the templated build().
    pub fn build_from(&mut self,nodes:&[bool],arcs:&[Option<(usize,usize)>])
        ->(Vec<i32>,Vec<i32>){
        let mut node_ref=vec![-1i32;nodes.len()];let mut live=Vec::new();
        for (i,&alive) in nodes.iter().enumerate(){
            if alive{node_ref[i]=live.len() as i32;live.push(i);}}
        let mut arc_ref=vec![-1i32;arcs.len()];let mut list=Vec::new();
        let mut old_ids=Vec::new();
        for (i,a) in arcs.iter().enumerate(){if let Some((u,v))=*a{
            if nodes[u]&&nodes[v]{old_ids.push(i);
                list.push((node_ref[u] as usize,node_ref[v] as usize));}}}
        let perm=self.build(live.len(),&list);
        for (k,&old) in old_ids.iter().enumerate(){arc_ref[old]=perm[k] as i32;}
        (node_ref,arc_ref)}
    pub fn source(&self,a:Arc)->Node{Node(self.arc_source[a.0 as usize])}
    pub fn target(&self,a:Arc)->Node{Node(self.arc_target[a.0 as usize])}
    pub fn valid_node(&self,n:Node)->bool{n.0>=0&&(n.0 as usize)<self.node_num}
    pub fn valid_arc(&self,a:Arc)->bool{a.0>=0&&(a.0 as usize)<self.arc_num}
    // Iteration protocol: first/next walk ids downward, as upstream.
    pub fn first_node(&self)->Node{if self.node_num==0{INVALID_NODE}
        else{Node(self.node_num as i32-1)}}
    pub fn next_node(&self,n:Node)->Node{Node(n.0-1)}
    pub fn first_arc(&self)->Arc{if self.arc_num==0{INVALID_ARC}
        else{Arc(self.arc_num as i32-1)}}
    pub fn next_arc(&self,a:Arc)->Arc{Arc(a.0-1)}
    pub fn first_out(&self,n:Node)->Arc{Arc(self.node_first_out[n.0 as usize])}
    pub fn next_out(&self,a:Arc)->Arc{Arc(self.arc_next_out[a.0 as usize])}
    pub fn first_in(&self,n:Node)->Arc{Arc(self.node_first_in[n.0 as usize])}
    pub fn next_in(&self,a:Arc)->Arc{Arc(self.arc_next_in[a.0 as usize])}
    pub fn out_arcs(&self,n:Node)->Vec<Arc>{let mut v=Vec::new();
        let mut a=self.first_out(n);while a.valid(){v.push(a);a=self.next_out(a);}v}
    pub fn in_arcs(&self,n:Node)->Vec<Arc>{let mut v=Vec::new();
        let mut a=self.first_in(n);while a.valid(){v.push(a);a=self.next_in(a);}v}
    pub fn nodes(&self)->Vec<Node>{(0..self.node_num as i32).map(Node).collect()}
    pub fn arcs(&self)->Vec<Arc>{(0..self.arc_num as i32).map(Arc).collect()}
    pub fn out_degree(&self,n:Node)->usize{self.out_arcs(n).len()}
    pub fn in_degree(&self,n:Node)->usize{self.in_arcs(n).len()}
    pub fn find_arc(&self,u:Node,v:Node)->Arc{
        for a in self.out_arcs(u){if self.target(a)==v{return a;}} INVALID_ARC}
    // fastFirstOut/fastNextOut/fastLastOut: contiguous out-range.
    pub fn fast_first_out(&self,n:Node)->Arc{self.first_out(n)}
    pub fn fast_next_out(a:Arc)->Arc{Arc(a.0+1)}
    pub fn fast_last_out(&self,n:Node)->Arc{
        let first=self.node_first_out[n.0 as usize];
        if first<0{return INVALID_ARC;}
        let mut last=first;
        while last+1<self.arc_num as i32&&self.arc_source[(last+1) as usize]==n.0{last+=1;}
        Arc(last)}
    pub fn base_node_out(&self,a:Arc)->Node{self.source(a)}
    pub fn running_node_out(&self,a:Arc)->Node{self.target(a)}
    pub fn base_node_in(&self,a:Arc)->Node{self.target(a)}
    pub fn running_node_in(&self,a:Arc)->Node{self.source(a)}
}
/// StaticDigraph: base plus the extended iterator surface.
#[derive(Clone,Debug,Default)]
pub struct StaticDigraph{pub base:StaticDigraphBase}
impl StaticDigraph{
    pub fn new()->Self{Self::default()}
    pub fn build(&mut self,n:usize,arcs:&[(usize,usize)])->Vec<usize>{
        self.base.build(n,arcs)}
    pub fn build_from(&mut self,nodes:&[bool],arcs:&[Option<(usize,usize)>])
        ->(Vec<i32>,Vec<i32>){self.base.build_from(nodes,arcs)}
    pub fn clear(&mut self){self.base.clear();}
    pub fn node_num(&self)->usize{self.base.node_num()}
    pub fn arc_num(&self)->usize{self.base.arc_num()}
    pub fn source(&self,a:Arc)->Node{self.base.source(a)}
    pub fn target(&self,a:Arc)->Node{self.base.target(a)}
    pub fn out_arc_it(&self,n:Node)->OutArcIt{OutArcIt::new(self,n)}
    pub fn in_arc_it(&self,n:Node)->InArcIt{InArcIt::new(self,n)}
}
/// OutArcIt over the contiguous out-range (fast iterator).
#[derive(Clone,Copy,Debug)]
pub struct OutArcIt{cur:Arc,last:Arc}
impl OutArcIt{
    pub fn new(g:&StaticDigraph,n:Node)->Self{
        Self{cur:g.base.fast_first_out(n),last:g.base.fast_last_out(n)}}
    pub fn from_arc(g:&StaticDigraph,a:Arc)->Self{
        Self{cur:a,last:g.base.fast_last_out(g.source(a))}}
    pub fn valid(&self)->bool{self.cur.valid()&&self.cur.0<=self.last.0}
    pub fn arc(&self)->Arc{self.cur}
}
impl Iterator for OutArcIt{type Item=Arc;
    fn next(&mut self)->Option<Arc>{if !self.valid(){return None;}
        let a=self.cur;self.cur=StaticDigraphBase::fast_next_out(self.cur);Some(a)}}
#[derive(Clone,Copy,Debug)]
pub struct InArcIt{cur:Arc}
impl InArcIt{
    pub fn new(g:&StaticDigraph,n:Node)->Self{Self{cur:g.base.first_in(n)}}
    pub fn valid(&self)->bool{self.cur.valid()}
    pub fn arc(&self)->Arc{self.cur}
    pub fn advance(&mut self,g:&StaticDigraph){self.cur=g.base.next_in(self.cur);}
}
/// NodeMap/ArcMap equivalents: dense vectors sized to the graph.
pub fn node_map<T:Clone>(g:&StaticDigraph,v:T)->Vec<T>{vec![v;g.node_num()]}
pub fn arc_map<T:Clone>(g:&StaticDigraph,v:T)->Vec<T>{vec![v;g.arc_num()]}
#[cfg(test)]mod tests{use super::*;
 #[test]fn build(){let mut g=StaticDigraph::new();
  let r=g.build(3,&[(0,1),(0,2),(1,2),(2,0)]);
  assert_eq!(g.node_num(),3);assert_eq!(g.arc_num(),4);assert_eq!(r.len(),4);
  assert_eq!(g.out_arc_it(Node(0)).count(),2);
  assert_eq!(g.base.in_degree(Node(2)),2);
  assert!(g.base.find_arc(Node(2),Node(0)).valid());
  assert!(!g.base.find_arc(Node(1),Node(0)).valid());}}
