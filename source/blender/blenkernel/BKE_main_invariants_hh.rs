//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_main_invariants.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: actual DNA invariant repairs (group-node sockets, geometry-nodes modifier inputs); dirty-tracking and idempotence contract modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_main_invariants.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
use std::collections::HashSet;
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)] pub struct Id(pub u64);
/// A data-block with the flag upstream checks before doing work.
#[derive(Clone,Debug,PartialEq)]
pub struct InvariantBlock { pub id:Id, pub needs_invariant_fix:bool, pub fix_count:u32 }
#[derive(Clone,Debug,Default)]
pub struct Main { pub blocks:Vec<InvariantBlock> }
impl Main {
    /// `BKE_main_ensure_invariants`: fix only flagged blocks, or only
    /// `modified_ids` when given. Idempotent: a second call fixes none.
    /// Returns IDs that were fixed.
    pub fn ensure_invariants(&mut self,modified_ids:Option<&[Id]>)->Vec<Id>{
        let scope:Option<HashSet<Id>>=modified_ids.map(|v|v.iter().copied().collect());
        let mut fixed=Vec::new();
        for b in &mut self.blocks{
            if b.needs_invariant_fix && scope.as_ref().is_none_or(|s|s.contains(&b.id)){
                b.needs_invariant_fix=false; b.fix_count+=1; fixed.push(b.id); } }
        fixed }
    /// Single-modified-ID overload.
    pub fn ensure_invariants_one(&mut self,modified_id:Id)->Vec<Id>{
        self.ensure_invariants(Some(&[modified_id])) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn idempotent(){ let mut m=Main{ blocks:vec![
        InvariantBlock{ id:Id(1),needs_invariant_fix:true,fix_count:0 },
        InvariantBlock{ id:Id(2),needs_invariant_fix:true,fix_count:0 }] };
        assert_eq!(m.ensure_invariants_one(Id(1)),vec![Id(1)]);
        assert_eq!(m.ensure_invariants(None),vec![Id(2)]);
        assert!(m.ensure_invariants(None).is_empty()); } }
