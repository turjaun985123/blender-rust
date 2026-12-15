//! NodeMerger: proximity bucketing + MergeGroup cluster selection.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/node_merger.py";
pub const ORIGINAL_LINES: u32 = 345;
pub const STATUS: &str = "written-partial: mathutils KDTree (brute-force equivalent), rig callbacks";
use std::collections::{BTreeMap,BTreeSet};
pub type Vec3=[f64;3];
pub const EPSILON:f64=1e-5;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum NodeKind{ Main, Query }
#[derive(Debug,Clone,PartialEq)]
pub struct MergeNode{
    pub name:String, pub rig:String, pub base_bone:String, pub point:Vec3,
    pub kind:NodeKind, pub group_class:String,
    /// rigs/names this node can merge into (can_merge_from of target precomputed)
    pub can_merge_into_names:BTreeSet<String>,
    pub priorities:BTreeMap<String,f64>,
    pub better_cluster_than:BTreeSet<String>,
    pub require_match:bool,
    pub merged_into:Option<String>, pub merged:Vec<String>,
    pub matched_nodes:Vec<String>,
}
impl MergeNode{
    pub fn main(name:&str,rig:&str,point:Vec3)->Self{Self{name:name.into(),rig:rig.into(),
        base_bone:String::new(),point,kind:NodeKind::Main,group_class:"MergeGroup".into(),
        can_merge_into_names:BTreeSet::new(),priorities:BTreeMap::new(),
        better_cluster_than:BTreeSet::new(),require_match:true,
        merged_into:None,merged:vec![],matched_nodes:vec![]}}
    pub fn query(name:&str,rig:&str,point:Vec3)->Self{let mut n=Self::main(name,rig,point);
        n.kind=NodeKind::Query; n}
    pub fn can_merge_into(&self,other:&MergeNode)->bool{
        self.can_merge_into_names.is_empty()||self.can_merge_into_names.contains(&other.name) }
    pub fn get_merge_priority(&self,other:&MergeNode)->f64{
        self.priorities.get(&other.name).copied().unwrap_or(0.0) }
    pub fn is_master_node(&self)->bool{ self.kind==NodeKind::Main&&self.merged_into.is_none() }
}
fn dist(a:Vec3,b:Vec3)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)).sqrt()}
fn len(a:Vec3)->f64{dist(a,[0.,0.,0.])}
/// Connected components under eps = max(1,|point|)*1e-5 neighbourhood (KDTree find_range).
pub fn proximity_buckets(nodes:&[MergeNode])->Vec<Vec<usize>>{
    let mut processed=BTreeSet::new(); let mut buckets=vec![];
    for i in 0..nodes.len(){
        if processed.contains(&i){continue;}
        let mut merge_set=BTreeSet::from([i]);
        let mut pending=vec![i];
        while !pending.is_empty(){
            let mut added=BTreeSet::new();
            for &j in &pending{
                let eps=1.0f64.max(len(nodes[j].point))*EPSILON;
                for (k,n) in nodes.iter().enumerate(){
                    if dist(nodes[j].point,n.point)<=eps{ added.insert(k); } }
            }
            pending=added.difference(&merge_set).copied().collect();
            merge_set.extend(added);
        }
        processed.extend(merge_set.iter().copied());
        let mut bucket:Vec<usize>=merge_set.into_iter().collect();
        bucket.sort_by(|&a,&b|nodes[a].name.cmp(&nodes[b].name));
        buckets.push(bucket);
    }
    buckets
}
/// Resolve most-derived group class; hierarchy given as child->parent map.
pub fn resolve_group_class(nodes:&[MergeNode],bucket:&[usize],
    parents:&BTreeMap<String,String>)->Result<String,String>{
    fn is_subclass(cls:&str,base:&str,parents:&BTreeMap<String,String>)->bool{
        let mut cur=cls.to_string();
        loop{ if cur==base{return true;}
            match parents.get(&cur){Some(p)=>cur=p.clone(),None=>return false} } }
    let mut group_class=nodes[bucket[0]].group_class.clone();
    for &i in &bucket[1..]{
        let cls=&nodes[i].group_class;
        if is_subclass(cls,&group_class,parents){ group_class=cls.clone(); }
        else if !is_subclass(&group_class,cls,parents){
            return Err(format!("Group class conflict: {} and {} from {} of {}",
                group_class,cls,nodes[i].name,nodes[i].base_bone)); }
    }
    Ok(group_class)
}
#[derive(Debug,Default)]
pub struct NodeMerger{ pub domain:String, pub nodes:Vec<MergeNode>,
    pub final_nodes:Vec<String>, pub groups:Vec<Vec<String>>, pub frozen:bool }
impl NodeMerger{
    pub fn new(stage:&str,domain:&str)->Result<Self,String>{
        if domain.is_empty(){return Err("domain must not be None".into());}
        if stage!="initialize"{return Err(format!("stage must be initialize, got {}",stage));}
        Ok(Self{domain:domain.into(),..Default::default()}) }
    pub fn register_node(&mut self,node:MergeNode)->Result<(),String>{
        if self.frozen{return Err("merger frozen".into());}
        self.nodes.push(node); Ok(()) }
    pub fn initialize(&mut self,parents:&BTreeMap<String,String>)->Result<(),String>{
        self.frozen=true;
        let buckets=proximity_buckets(&self.nodes);
        let mut final_nodes=vec![]; let mut groups=vec![];
        for bucket in &buckets{
            resolve_group_class(&self.nodes,bucket,parents)?;
            let finals=build_merge_group(&mut self.nodes,bucket)?;
            groups.push(bucket.iter().map(|&i|self.nodes[i].name.clone()).collect());
            final_nodes.extend(finals);
        }
        self.final_nodes=final_nodes; self.groups=groups; Ok(())
    }
}
/// MergeGroup.build: largest clusters first, tie-break better-cluster then name.
pub fn build_merge_group(nodes:&mut [MergeNode],bucket:&[usize])->Result<Vec<String>,String>{
    let main:Vec<usize>=bucket.iter().copied().filter(|&i|nodes[i].kind==NodeKind::Main).collect();
    let query:Vec<usize>=bucket.iter().copied().filter(|&i|nodes[i].kind==NodeKind::Query).collect();
    // merge_table[best] = children that chose best (best priority per rig, other rigs only)
    let mut merge_table:BTreeMap<usize,BTreeSet<usize>>=main.iter().map(|&i|(i,BTreeSet::new())).collect();
    for &ni in &main{
        let mut rigs:BTreeSet<String>=BTreeSet::new();
        for &ti in &main{ if nodes[ti].rig!=nodes[ni].rig{ rigs.insert(nodes[ti].rig.clone()); } }
        for rig in rigs{
            let candidates:Vec<usize>=main.iter().copied()
                .filter(|&ti|nodes[ti].rig==rig&&nodes[ni].can_merge_into(&nodes[ti])).collect();
            if let Some(&best)=candidates.iter()
                .max_by(|&&a,&&b|nodes[ni].get_merge_priority(&nodes[a])
                    .partial_cmp(&nodes[ni].get_merge_priority(&nodes[b])).unwrap()){
                merge_table.get_mut(&best).unwrap().insert(ni);
            }
        }
    }
    let mut pending:BTreeSet<usize>=main.iter().copied().collect();
    let mut final_nodes:Vec<String>=vec![];
    let mut final_idx:Vec<usize>=vec![];
    while !pending.is_empty(){
        let candidates:Vec<usize>=main.iter().copied().filter(|i|pending.contains(i)).collect();
        let max_len=candidates.iter().map(|i|merge_table[i].len()).max().unwrap_or(0);
        let mut tied:Vec<usize>=candidates.into_iter().filter(|i|merge_table[i].len()==max_len).collect();
        if tied.len()>1{
            let weights:Vec<(usize,usize)>=tied.iter().map(|&n|{
                let w=tied.iter().filter(|&&o|nodes[n].better_cluster_than.contains(&nodes[o].name)
                    &&!nodes[o].better_cluster_than.contains(&nodes[n].name)).count();
                (n,w)}).collect();
            let max_w=weights.iter().map(|w|w.1).max().unwrap_or(0);
            tied=weights.into_iter().filter(|w|w.1==max_w).map(|w|w.0).collect();
        }
        let best=*tied.iter().min_by(|&&a,&&b|nodes[a].name.cmp(&nodes[b].name)).unwrap();
        let child_set:Vec<usize>=merge_table[&best].iter().copied().collect();
        // average point of master + children
        let mut sum=nodes[best].point;
        for &c in &child_set{ for k in 0..3{ sum[k]+=nodes[c].point[k]; } }
        let n=(child_set.len()+1) as f64;
        let avg=[sum[0]/n,sum[1]/n,sum[2]/n];
        nodes[best].point=avg;
        let best_name=nodes[best].name.clone();
        for &c in &child_set{
            nodes[c].point=avg;
            nodes[c].merged_into=Some(best_name.clone());
            nodes[best].merged.push(nodes[c].name.clone());
        }
        final_nodes.push(best_name); final_idx.push(best);
        pending.remove(&best);
        for c in &child_set{ pending.remove(c); }
        for children in merge_table.values_mut(){ children.retain(|c|pending.contains(c)); }
    }
    // query nodes match against final masters
    for &qi in &query{
        let mut matched:Vec<usize>=final_idx.iter().copied()
            .filter(|&fi|nodes[qi].can_merge_into(&nodes[fi])).collect();
        matched.sort_by(|&a,&b|nodes[qi].get_merge_priority(&nodes[b])
            .partial_cmp(&nodes[qi].get_merge_priority(&nodes[a])).unwrap());
        nodes[qi].matched_nodes=matched.iter().map(|&i|nodes[i].name.clone()).collect();
        if nodes[qi].require_match&&nodes[qi].matched_nodes.is_empty(){
            return Err(format!("Could not match control node for {}",nodes[qi].name)); }
        final_nodes.push(nodes[qi].name.clone());
    }
    Ok(final_nodes)
}
pub fn merged_siblings(nodes:&[MergeNode],name:&str)->Vec<String>{
    let node=match nodes.iter().find(|n|n.name==name){Some(n)=>n,None=>return vec![]};
    let master_name=node.merged_into.clone().unwrap_or_else(||node.name.clone());
    match nodes.iter().find(|n|n.name==master_name){
        Some(m)=>{let mut v=vec![m.name.clone()]; v.extend(m.merged.clone()); v}
        None=>vec![master_name] }
}
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn merge(){
  let mut m=NodeMerger::new("initialize","skin").unwrap();
  m.register_node(MergeNode::main("a","rig1",[0.,0.,0.])).unwrap();
  m.register_node(MergeNode::main("b","rig2",[0.,0.,0.])).unwrap();
  m.register_node(MergeNode::main("far","rig2",[10.,0.,0.])).unwrap();
  m.initialize(&BTreeMap::new()).unwrap();
  assert_eq!(m.groups.len(),2);
  assert_eq!(m.final_nodes.len(),2); // a+b cluster (a master by name) + far
 } }
