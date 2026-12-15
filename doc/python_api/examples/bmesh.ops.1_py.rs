//! Two chain links built with bmesh operators.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bmesh.ops.1.py";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written-partial: bpy/bmesh/mathutils geometry operations (operator sequence and parameters over stand-ins)";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Op{ pub name:&'static str, pub detail:&'static str }
pub const CIRCLE_RADIUS:f64=0.2; pub const CIRCLE_SEGMENTS:u32=8;
pub fn chain_link_steps()->Vec<Op>{ vec![
    Op{name:"create_circle",detail:"cap_ends=false radius=0.2 segments=8"},
    Op{name:"spin",detail:"side a: angle=180deg steps=8 axis=(1,0,0) cent=(0,1,0)"},
    Op{name:"extrude_edge_only",detail:"edges_start_a -> geom_extrude_mid"},
    Op{name:"translate",detail:"verts_extrude_b vec=(0,0,1)"},
    Op{name:"spin",detail:"side b: angle=-180deg steps=8 axis=(1,0,0) cent=(0,1,1)"},
    Op{name:"bridge_loops",detail:"edges_end_a + edges_end_b"},
    Op{name:"duplicate",detail:"all verts+edges+faces"},
    Op{name:"translate",detail:"verts_dupe vec=(0,0,2)"},
    Op{name:"rotate",detail:"verts_dupe cent=(0,1,0) matrix=Rotation(90deg,3,Z)"},
    Op{name:"to_mesh",detail:"meshes.new(Mesh); bm.free()"},
    Op{name:"link_object",detail:"objects.new(Object,me); collection.link; active; select"} ] }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GeomKind{ Vert, Edge, Face }
pub fn filter_kind(geom:&[GeomKind],kind:GeomKind)->usize{
    geom.iter().filter(|g|**g==kind).count() }
pub fn boundary_edges(edges:&[(bool,bool)])->usize{ // (is_edge,is_boundary)
    edges.iter().filter(|(e,b)|*e&&*b).count() }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn steps_and_filters(){ let s=chain_link_steps(); assert_eq!(s.len(),11);
        assert_eq!(s[0].name,"create_circle"); assert_eq!(s[5].name,"bridge_loops");
        assert_eq!(filter_kind(&[GeomKind::Vert,GeomKind::Edge,GeomKind::Vert],GeomKind::Vert),2);
        assert_eq!(boundary_edges(&[(true,true),(true,false),(false,true)]),1); } }
