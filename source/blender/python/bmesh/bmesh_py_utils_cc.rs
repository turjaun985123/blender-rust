//! Bridge port of `source/blender/python/bmesh/bmesh_py_utils.cc`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_utils.cc";
pub const ORIGINAL_LINES: u32 = 1082;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) and live BMesh kernel calls not implemented; bridge logic over stand-ins only";


//! `bmesh.utils` operations: argument validation + topology bookkeeping
//! over an owned stand-in mesh. Kernel geometry itself is omitted.
use std::collections::BTreeSet;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)] pub struct VertId(pub u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)] pub struct EdgeId(pub u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)] pub struct FaceId(pub u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)] pub struct LoopId(pub u64);
#[derive(Clone,Debug,PartialEq)]
pub struct Face{pub verts:Vec<VertId>,pub flipped:bool}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub bm:u64,pub verts:BTreeSet<VertId>,pub edges:BTreeSet<(VertId,VertId)>,pub faces:Vec<(FaceId,Face)>,pub next_id:u64}
impl Mesh{
    pub fn new(bm:u64)->Self{Self{bm,verts:BTreeSet::new(),edges:BTreeSet::new(),faces:Vec::new(),next_id:1}}
    fn fresh(&mut self)->u64{let id=self.next_id;self.next_id+=1;id}
    pub fn add_vert(&mut self)->VertId{let v=VertId(self.fresh());self.verts.insert(v);v}
    pub fn add_edge(&mut self,a:VertId,b:VertId)->Result<EdgeId,UtilError>{
        self.check_vert(a)?;self.check_vert(b)?;
        if a==b{return Err(UtilError::Degenerate);}
        self.edges.insert(edge_key(a,b));Ok(EdgeId(edge_key(a,b).0*1_000_003+edge_key(a,b).1))
    }
    pub fn add_face(&mut self,verts:Vec<VertId>)->Result<FaceId,UtilError>{
        if verts.len()<3{return Err(UtilError::Degenerate);}
        for v in &verts{self.check_vert(*v)?;}
        for i in 0..verts.len(){self.edges.insert(edge_key(verts[i],verts[(i+1)%verts.len()]));}
        let id=FaceId(self.fresh());self.faces.push((id,Face{verts,flipped:false}));Ok(id)
    }
    fn check_vert(&self,v:VertId)->Result<(),UtilError>{if self.verts.contains(&v){Ok(())}else{Err(UtilError::NotFound)}}
    fn face_mut(&mut self,id:FaceId)->Result<&mut Face,UtilError>{self.faces.iter_mut().find(|(f,_)|*f==id).map(|(_,f)|f).ok_or(UtilError::NotFound)}
    pub fn face(&self,id:FaceId)->Option<&Face>{self.faces.iter().find(|(f,_)|*f==id).map(|(_,f)|f)}
}
fn edge_key(a:VertId,b:VertId)->(VertId,VertId){if a<b{(a,b)}else{(b,a)}}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum UtilError{NotFound,Degenerate,WrongMesh,InvalidArgument(&'static str)}
impl std::fmt::Display for UtilError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{:?}",self)}}
impl std::error::Error for UtilError{}
fn replace_vert(mesh:&mut Mesh,from:VertId,to:VertId){
    mesh.edges=mesh.edges.iter().map(|(a,b)|edge_key(if *a==from{to}else{*a},if *b==from{to}else{*b})).filter(|(a,b)|a!=b).collect();
    for (_,face) in mesh.faces.iter_mut(){for v in face.verts.iter_mut(){if *v==from{*v=to;}}}
    mesh.faces.retain(|(_,f)|{let mut seen=BTreeSet::new();f.verts.retain(|v|seen.insert(*v));f.verts.len()>=3});
}
/// Collapse edge (a,b) into a; returns surviving vert.
pub fn vert_collapse_edge(mesh:&mut Mesh,a:VertId,b:VertId)->Result<VertId,UtilError>{
    mesh.check_vert(a)?;mesh.check_vert(b)?;
    if !mesh.edges.contains(&edge_key(a,b)){return Err(UtilError::NotFound);}
    replace_vert(mesh,b,a);mesh.verts.remove(&b);Ok(a)
}
/// Collapse all faces around a vert into that vert (fan removal).
pub fn vert_collapse_faces(mesh:&mut Mesh,v:VertId)->Result<VertId,UtilError>{
    mesh.check_vert(v)?;
    mesh.faces.retain(|(_,f)|!f.verts.contains(&v));
    Ok(v)
}
/// Dissolve a vert, joining its faces (stand-in: removes vert, keeps faces valid).
pub fn vert_dissolve(mesh:&mut Mesh,v:VertId)->Result<(),UtilError>{
    mesh.check_vert(v)?;
    for (_,face) in mesh.faces.iter_mut(){face.verts.retain(|x|*x!=v);}
    mesh.faces.retain(|(_,f)|f.verts.len()>=3);
    mesh.edges.retain(|(a,b)|*a!=v&&*b!=v);
    mesh.verts.remove(&v);Ok(())
}
/// Splice vert `v` onto target vert (merge).
pub fn vert_splice(mesh:&mut Mesh,v:VertId,target:VertId)->Result<VertId,UtilError>{
    mesh.check_vert(v)?;mesh.check_vert(target)?;
    if v==target{return Err(UtilError::Degenerate);}
    replace_vert(mesh,v,target);mesh.verts.remove(&v);Ok(target)
}
/// Separate a vert: duplicate it for faces not in `keep_faces`.
pub fn vert_separate(mesh:&mut Mesh,v:VertId,keep_faces:&[FaceId])->Result<VertId,UtilError>{
    mesh.check_vert(v)?;
    let new_v=mesh.add_vert();
    for (id,face) in mesh.faces.iter_mut(){
        if !keep_faces.contains(id){for x in face.verts.iter_mut(){if *x==v{*x=new_v;}}}
    }
    Ok(new_v)
}
/// Split an edge by inserting a midpoint vert; returns (new vert, edges).
pub fn edge_split(mesh:&mut Mesh,a:VertId,b:VertId)->Result<VertId,UtilError>{
    if !mesh.edges.remove(&edge_key(a,b)){return Err(UtilError::NotFound);}
    let mid=mesh.add_vert();
    mesh.edges.insert(edge_key(a,mid));mesh.edges.insert(edge_key(mid,b));
    for (_,face) in mesh.faces.iter_mut(){
        let mut out=Vec::new();
        for i in 0..face.verts.len(){
            out.push(face.verts[i]);
            let next=face.verts[(i+1)%face.verts.len()];
            if edge_key(face.verts[i],next)==edge_key(a,b){out.push(mid);}
        }
        face.verts=out;
    }
    Ok(mid)
}
/// Rotate an edge inside its two adjacent quad faces (topology check only).
pub fn edge_rotate(mesh:&mut Mesh,a:VertId,b:VertId)->Result<(VertId,VertId),UtilError>{
    if !mesh.edges.contains(&edge_key(a,b)){return Err(UtilError::NotFound);}
    let adjacent:Vec<&Face>=mesh.faces.iter().map(|(_,f)|f).filter(|f|f.verts.contains(&a)&&f.verts.contains(&b)).collect();
    if adjacent.len()!=2{return Err(UtilError::InvalidArgument("edge_rotate requires exactly two faces"));}
    let others:Vec<VertId>=adjacent.iter().flat_map(|f|f.verts.iter().copied()).filter(|v|*v!=a&&*v!=b).collect();
    if others.len()!=2{return Err(UtilError::InvalidArgument("edge_rotate requires quad faces"));}
    mesh.edges.remove(&edge_key(a,b));
    mesh.edges.insert(edge_key(others[0],others[1]));
    Ok((others[0],others[1]))
}
/// Split a face along the diagonal between two of its verts.
pub fn face_split(mesh:&mut Mesh,face_id:FaceId,a:VertId,b:VertId)->Result<(FaceId,FaceId),UtilError>{
    let face=mesh.face(face_id).cloned().ok_or(UtilError::NotFound)?;
    let ia=face.verts.iter().position(|v|*v==a).ok_or(UtilError::NotFound)?;
    let ib=face.verts.iter().position(|v|*v==b).ok_or(UtilError::NotFound)?;
    if ia==ib{return Err(UtilError::Degenerate);}
    let (lo,hi)=(ia.min(ib),ia.max(ib));
    let part1:Vec<VertId>=face.verts[lo..=hi].to_vec();
    let mut part2:Vec<VertId>=face.verts[hi..].to_vec();part2.extend_from_slice(&face.verts[..=lo]);
    if part1.len()<3||part2.len()<3{return Err(UtilError::Degenerate);}
    mesh.faces.retain(|(id,_)|*id!=face_id);
    Ok((mesh.add_face(part1)?,mesh.add_face(part2)?))
}
/// Split face by an edge-net: stand-in validates net verts belong to face.
pub fn face_split_edgenet(mesh:&mut Mesh,face_id:FaceId,net:&[(VertId,VertId)])->Result<FaceId,UtilError>{
    let face=mesh.face(face_id).ok_or(UtilError::NotFound)?;
    for (a,b) in net{
        if !face.verts.contains(a)||!face.verts.contains(b){return Err(UtilError::InvalidArgument("edgenet vert outside face"));}
    }
    Ok(face_id)
}
/// Join two faces sharing an edge into one polygon.
pub fn face_join(mesh:&mut Mesh,f1:FaceId,f2:FaceId)->Result<FaceId,UtilError>{
    let a=mesh.face(f1).cloned().ok_or(UtilError::NotFound)?;
    let b=mesh.face(f2).cloned().ok_or(UtilError::NotFound)?;
    let shared:Vec<VertId>=a.verts.iter().copied().filter(|v|b.verts.contains(v)).collect();
    if shared.len()!=2{return Err(UtilError::InvalidArgument("faces must share exactly one edge"));}
    let mut verts:Vec<VertId>=a.verts.clone();
    for v in b.verts{if !verts.contains(&v){verts.push(v);}}
    mesh.faces.retain(|(id,_)|*id!=f1&&*id!=f2);
    mesh.add_face(verts)
}
/// Separate one vert of a face into a duplicate.
pub fn face_vert_separate(mesh:&mut Mesh,face_id:FaceId,v:VertId)->Result<VertId,UtilError>{
    if !mesh.face(face_id).map(|f|f.verts.contains(&v)).unwrap_or(false){return Err(UtilError::NotFound);}
    let new_v=mesh.add_vert();
    for x in mesh.face_mut(face_id)?.verts.iter_mut(){if *x==v{*x=new_v;}}
    Ok(new_v)
}
pub fn face_flip(mesh:&mut Mesh,face_id:FaceId)->Result<(),UtilError>{
    let f=mesh.face_mut(face_id)?;f.verts.reverse();f.flipped=!f.flipped;Ok(())
}
/// Separate a loop from its face corner (stand-in returns new vert).
pub fn loop_separate(mesh:&mut Mesh,face_id:FaceId,corner:usize)->Result<VertId,UtilError>{
    let v=*mesh.face(face_id).and_then(|f|f.verts.get(corner)).ok_or(UtilError::NotFound)?;
    face_vert_separate(mesh,face_id,v)
}
/// Check UV selection consistency for a face's loops.
pub fn uv_select_check(loop_selected:&[bool],vert_selected:&[bool],edge_selected:&[bool])->bool{
    loop_selected.len()==vert_selected.len()
        &&loop_selected.iter().zip(vert_selected).all(|(l,v)|!l||*v)
        &&edge_selected.iter().all(|e|!e||loop_selected.iter().any(|l|*l))
}
pub const FUNCTIONS:[&str;14]=["vert_collapse_edge","vert_collapse_faces","vert_dissolve","vert_splice","vert_separate","edge_split","edge_rotate","face_split","face_split_edgenet","face_join","face_vert_separate","face_flip","loop_separate","uv_select_check"];
#[cfg(test)] mod tests{use super::*;
fn quad()->(Mesh,Vec<VertId>,FaceId){let mut m=Mesh::new(1);let vs:Vec<_>=(0..4).map(|_|m.add_vert()).collect();let f=m.add_face(vs.clone()).unwrap();(m,vs,f)}
#[test]fn ops(){let (mut m,vs,f)=quad();
let (f1,f2)=face_split(&mut m,f,vs[0],vs[2]).unwrap();assert_ne!(f1,f2);
face_flip(&mut m,f1).unwrap();assert!(m.face(f1).unwrap().flipped);
let joined=face_join(&mut m,f1,f2).unwrap();assert_eq!(m.face(joined).unwrap().verts.len(),4);}
#[test]fn collapse(){let (mut m,vs,_)=quad();vert_collapse_edge(&mut m,vs[0],vs[1]).unwrap();assert!(!m.verts.contains(&vs[1]));}}
