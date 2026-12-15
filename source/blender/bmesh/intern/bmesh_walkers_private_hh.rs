//! Rust port of upstream `source/blender/bmesh/intern/bmesh_walkers_private.hh`.
//! Status: written (written, unverified; no build run).
//! Private per-walker state records. Upstream embeds a list link + depth
//! header in every state and hides element pointers; here ids are typed
//! and the header is a plain field. No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_walkers_private.hh";
pub const ORIGINAL_LINES: u32 = 99;
pub const STATUS: &str = "written";
macro_rules! id { ($n:ident) => {
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] pub struct $n(pub usize);
}}
id!(VertId); id!(EdgeId); id!(FaceId); id!(LoopId);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ElemId { Vert(VertId), Edge(EdgeId), Loop(LoopId), Face(FaceId) }

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct GenericWalker { pub depth: i32 }
#[derive(Clone, Copy, Debug)] pub struct ShellWalker {
    pub header: GenericWalker, pub cur_edge: EdgeId }
#[derive(Clone, Copy, Debug)] pub struct LoopShellWalker {
    pub header: GenericWalker, pub cur_loop: LoopId }
#[derive(Clone, Copy, Debug)] pub struct LoopShellWireWalker {
    pub header: GenericWalker, pub cur_elem: ElemId }
#[derive(Clone, Copy, Debug)] pub struct IslandBoundWalker {
    pub header: GenericWalker, pub base: LoopId,
    pub last_vert: VertId, pub cur_loop: LoopId }
#[derive(Clone, Copy, Debug)] pub struct IslandWalker {
    pub header: GenericWalker, pub cur: FaceId }
#[derive(Clone, Copy, Debug)] pub struct EdgeLoopWalker {
    pub header: GenericWalker, pub cur: EdgeId, pub start: EdgeId,
    pub last_vert: VertId, pub start_vert: VertId,
    /// Ngon hub face when looping around a 5+-gon, if detected.
    pub face_hub: Option<FaceId>,
    pub is_boundary: bool, pub is_single: bool }
#[derive(Clone, Copy, Debug)] pub struct FaceLoopWalker {
    pub header: GenericWalker, pub loop_: LoopId, pub no_calc: bool }
#[derive(Clone, Copy, Debug)] pub struct EdgeRingWalker {
    pub header: GenericWalker, pub loop_: Option<LoopId>,
    pub wire_edge: Option<EdgeId>, pub no_calc: bool }
#[derive(Clone, Copy, Debug)] pub struct EdgeBoundaryWalker {
    pub header: GenericWalker, pub edge: EdgeId }
#[derive(Clone, Copy, Debug)] pub struct NonManifoldEdgeLoopWalker {
    pub header: GenericWalker, pub start: EdgeId, pub cur: EdgeId,
    pub start_vert: VertId, pub last_vert: VertId, pub face_count: i32 }
#[derive(Clone, Copy, Debug)] pub struct UvEdgeWalker {
    pub header: GenericWalker, pub loop_: LoopId }
#[derive(Clone, Copy, Debug)] pub struct ConnectedVertexWalker {
    pub header: GenericWalker, pub cur_vert: VertId }

/// Any private state, for the generic worklist engine.
#[derive(Clone, Copy, Debug)]
pub enum WalkerState {
    Shell(ShellWalker), LoopShell(LoopShellWalker),
    LoopShellWire(LoopShellWireWalker), IslandBound(IslandBoundWalker),
    Island(IslandWalker), EdgeLoop(EdgeLoopWalker),
    FaceLoop(FaceLoopWalker), EdgeRing(EdgeRingWalker),
    EdgeBoundary(EdgeBoundaryWalker),
    NonManifold(NonManifoldEdgeLoopWalker), UvEdge(UvEdgeWalker),
    ConnectedVertex(ConnectedVertexWalker),
}
impl WalkerState {
    pub fn depth(&self) -> i32 {
        use WalkerState::*;
        match self { Shell(s)=>s.header.depth, LoopShell(s)=>s.header.depth,
            LoopShellWire(s)=>s.header.depth, IslandBound(s)=>s.header.depth,
            Island(s)=>s.header.depth, EdgeLoop(s)=>s.header.depth,
            FaceLoop(s)=>s.header.depth, EdgeRing(s)=>s.header.depth,
            EdgeBoundary(s)=>s.header.depth, NonManifold(s)=>s.header.depth,
            UvEdge(s)=>s.header.depth, ConnectedVertex(s)=>s.header.depth }
    }
}
/// Number of builtin walker types in the upstream table.
pub const TOT_WALKERS: usize = 14;
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn state_depth() {
        let s = WalkerState::Island(IslandWalker {
            header: GenericWalker { depth: 3 }, cur: FaceId(1) });
        assert_eq!(s.depth(), 3);
        assert_eq!(TOT_WALKERS, 14);
    }
}
