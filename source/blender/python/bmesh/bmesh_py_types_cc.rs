//! Bridge port of `source/blender/python/bmesh/bmesh_py_types.cc`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_types.cc";
pub const ORIGINAL_LINES: u32 = 5795;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, mathutils Vector/Matrix types, module init), live BMesh kernel, edit-mesh/object/mesh conversion (from_object/from_mesh/to_mesh data transfer) and custom-data layer storage not implemented; bridge logic over stand-ins only";


use std::collections::BTreeSet;
// ---- small vector math (mathutils stand-in) -------------------------------
pub type Vec3=[f32;3];
pub fn v_add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v_sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v_scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v_dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v_cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v_len(a:Vec3)->f32{v_dot(a,a).sqrt()}
pub fn v_norm(a:Vec3)->Vec3{let l=v_len(a);if l==0.0{[0.0;3]}else{v_scale(a,1.0/l)}}
pub fn v_angle(a:Vec3,b:Vec3)->f32{
    let d=v_len(a)*v_len(b);
    if d==0.0{0.0}else{(v_dot(a,b)/d).clamp(-1.0,1.0).acos()}
}
/// 4x4 matrix, row-major, as accepted by `bm.transform(matrix, verts=...)`.
pub type Mat4=[[f32;4];4];
pub fn mat_identity()->Mat4{[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]}
pub fn mat_apply(m:&Mat4,v:Vec3)->Vec3{
    [0,1,2].map(|r|m[r][0]*v[0]+m[r][1]*v[1]+m[r][2]*v[2]+m[r][3])
}
pub fn mat_apply_dir(m:&Mat4,v:Vec3)->Vec3{
    [0,1,2].map(|r|m[r][0]*v[0]+m[r][1]*v[1]+m[r][2]*v[2])
}
// ---- element records -------------------------------------------------------
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)] pub struct VertId(pub usize);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)] pub struct EdgeId(pub usize);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)] pub struct FaceId(pub usize);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)] pub struct LoopId(pub usize);
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct HFlag{pub select:bool,pub hide:bool,pub tag:bool}
#[derive(Clone,Debug,PartialEq)]
pub struct Vert{pub co:Vec3,pub normal:Vec3,pub flag:HFlag,pub index:i32,pub alive:bool}
#[derive(Clone,Debug,PartialEq)]
pub struct Edge{pub verts:[VertId;2],pub flag:HFlag,pub index:i32,pub smooth:bool,pub seam:bool,pub alive:bool}
#[derive(Clone,Debug,PartialEq)]
pub struct Face{pub verts:Vec<VertId>,pub loops:Vec<LoopId>,pub normal:Vec3,pub flag:HFlag,pub index:i32,pub material_index:i32,pub smooth:bool,pub alive:bool}
#[derive(Clone,Debug,PartialEq)]
pub struct Loop{pub vert:VertId,pub edge:EdgeId,pub face:FaceId,pub next:LoopId,pub prev:LoopId,pub radial_next:LoopId,pub radial_prev:LoopId,pub flag:HFlag,pub index:i32,pub uv_select:bool,pub uv_select_vert:bool,pub uv_select_edge:bool,pub alive:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum ElemKind{Vert,Edge,Face,Loop}
impl ElemKind{pub fn name(self)->&'static str{match self{ElemKind::Vert=>"BMVert",ElemKind::Edge=>"BMEdge",ElemKind::Face=>"BMFace",ElemKind::Loop=>"BMLoop"}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum ElemRef{Vert(VertId),Edge(EdgeId),Face(FaceId),Loop(LoopId)}
impl ElemRef{pub fn kind(&self)->ElemKind{match self{ElemRef::Vert(_)=>ElemKind::Vert,ElemRef::Edge(_)=>ElemKind::Edge,ElemRef::Face(_)=>ElemKind::Face,ElemRef::Loop(_)=>ElemKind::Loop}}}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum BmError{InvalidMesh,NotFound,WrongMesh,Degenerate,InvalidArgument(&'static str),IndexOutOfRange}
impl std::fmt::Display for BmError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{:?}",self)}}
impl std::error::Error for BmError{}
pub mod select_mode{pub const VERT:i32=1;pub const EDGE:i32=2;pub const FACE:i32=4;}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FlushMode{Vert,Edge,Face}
// ---- BMesh -----------------------------------------------------------------
#[derive(Clone,Debug,PartialEq)]
pub struct BMesh{
    pub id:u64,
    pub verts:Vec<Vert>,pub edges:Vec<Edge>,pub faces:Vec<Face>,pub loops:Vec<Loop>,
    pub is_wrapped:bool,pub valid:bool,
    pub select_mode:i32,
    pub select_history:Vec<ElemRef>,
    pub uv_select_sync_valid:bool,
    pub active_face:Option<FaceId>,
    pub lookup_dirty:bool,
}
impl Default for BMesh{fn default()->Self{Self::new(0)}}
impl BMesh{
    pub fn new(id:u64)->Self{Self{id,verts:Vec::new(),edges:Vec::new(),faces:Vec::new(),loops:Vec::new(),
        is_wrapped:false,valid:true,select_mode:select_mode::VERT,select_history:Vec::new(),
        uv_select_sync_valid:false,active_face:None,lookup_dirty:false}}
    fn check(&self)->Result<(),BmError>{if self.valid{Ok(())}else{Err(BmError::InvalidMesh)}}
    pub fn is_valid(&self)->bool{self.valid}
    pub fn is_wrapped(&self)->bool{self.is_wrapped}
    /// `bm.free()`: wrapped (edit-mode owned) meshes warn instead of freeing.
    pub fn free(&mut self)->Result<(),BmError>{
        if self.is_wrapped{return Err(BmError::InvalidArgument("cannot free wrapped BMesh"));}
        self.valid=false;self.clear_inner();Ok(())
    }
    fn clear_inner(&mut self){self.verts.clear();self.edges.clear();self.faces.clear();self.loops.clear();self.select_history.clear();self.active_face=None;}
    pub fn clear(&mut self)->Result<(),BmError>{self.check()?;self.clear_inner();Ok(())}
    pub fn copy(&self)->BMesh{let mut c=self.clone();c.is_wrapped=false;c}
    // -- creation --
    pub fn vert_new(&mut self,co:Vec3)->Result<VertId,BmError>{
        self.check()?;
        let id=VertId(self.verts.len());
        self.verts.push(Vert{co,normal:[0.0;3],flag:HFlag::default(),index:-1,alive:true});
        self.lookup_dirty=true;Ok(id)
    }
    pub fn edge_new(&mut self,a:VertId,b:VertId)->Result<EdgeId,BmError>{
        self.check()?;self.vert(a)?;self.vert(b)?;
        if a==b{return Err(BmError::Degenerate);}
        if let Some(e)=self.find_edge(a,b){return Ok(e);}
        let id=EdgeId(self.edges.len());
        self.edges.push(Edge{verts:[a,b],flag:HFlag::default(),index:-1,smooth:false,seam:false,alive:true});
        self.lookup_dirty=true;Ok(id)
    }
    pub fn face_new(&mut self,verts:&[VertId])->Result<FaceId,BmError>{
        self.check()?;
        if verts.len()<3{return Err(BmError::Degenerate);}
        let unique:BTreeSet<_>=verts.iter().collect();
        if unique.len()!=verts.len(){return Err(BmError::Degenerate);}
        for v in verts{self.vert(*v)?;}
        let face_id=FaceId(self.faces.len());
        let mut loop_ids=Vec::new();
        for i in 0..verts.len(){
            let a=verts[i];let b=verts[(i+1)%verts.len()];
            let edge=self.edge_new(a,b)?;
            let lid=LoopId(self.loops.len());
            self.loops.push(Loop{vert:a,edge,face:face_id,next:lid,prev:lid,radial_next:lid,radial_prev:lid,
                flag:HFlag::default(),index:-1,uv_select:false,uv_select_vert:false,uv_select_edge:false,alive:true});
            loop_ids.push(lid);
        }
        let n=loop_ids.len();
        for i in 0..n{
            self.loops[loop_ids[i].0].next=loop_ids[(i+1)%n];
            self.loops[loop_ids[i].0].prev=loop_ids[(i+n-1)%n];
        }
        self.faces.push(Face{verts:verts.to_vec(),loops:loop_ids,normal:[0.0;3],flag:HFlag::default(),index:-1,material_index:0,smooth:false,alive:true});
        self.rebuild_radial();
        self.face_normal_update(face_id);
        self.lookup_dirty=true;Ok(face_id)
    }
    fn rebuild_radial(&mut self){
        // Radial links join loops sharing an edge, in loop order.
        for l in self.loops.iter_mut(){l.radial_next=LoopId(usize::MAX);l.radial_prev=LoopId(usize::MAX);}
        let mut by_edge:Vec<(EdgeId,LoopId)>=self.loops.iter().enumerate().filter(|(_,l)|l.alive).map(|(i,l)|(l.edge,LoopId(i))).collect();
        by_edge.sort();
        let mut i=0;
        while i<by_edge.len(){
            let mut j=i;
            while j<by_edge.len()&&by_edge[j].0==by_edge[i].0{j+=1;}
            for k in i..j{
                let cur=by_edge[k].1;
                self.loops[cur.0].radial_next=by_edge[i+(k-i+1)%(j-i)].1;
                self.loops[cur.0].radial_prev=by_edge[i+(k-i+j-i-1)%(j-i)].1;
            }
            i=j;
        }
    }
    pub fn find_edge(&self,a:VertId,b:VertId)->Option<EdgeId>{
        self.edges.iter().enumerate().find(|(_,e)|e.alive&&((e.verts==[a,b])||(e.verts==[b,a]))).map(|(i,_)|EdgeId(i))
    }
    // -- accessors with validity checks --
    pub fn vert(&self,id:VertId)->Result<&Vert,BmError>{self.verts.get(id.0).filter(|v|v.alive).ok_or(BmError::NotFound)}
    pub fn edge(&self,id:EdgeId)->Result<&Edge,BmError>{self.edges.get(id.0).filter(|e|e.alive).ok_or(BmError::NotFound)}
    pub fn face(&self,id:FaceId)->Result<&Face,BmError>{self.faces.get(id.0).filter(|f|f.alive).ok_or(BmError::NotFound)}
    pub fn loop_(&self,id:LoopId)->Result<&Loop,BmError>{self.loops.get(id.0).filter(|l|l.alive).ok_or(BmError::NotFound)}
    pub fn vert_mut(&mut self,id:VertId)->Result<&mut Vert,BmError>{self.verts.get_mut(id.0).filter(|v|v.alive).ok_or(BmError::NotFound)}
    pub fn edge_mut(&mut self,id:EdgeId)->Result<&mut Edge,BmError>{self.edges.get_mut(id.0).filter(|e|e.alive).ok_or(BmError::NotFound)}
    pub fn face_mut(&mut self,id:FaceId)->Result<&mut Face,BmError>{self.faces.get_mut(id.0).filter(|f|f.alive).ok_or(BmError::NotFound)}
    pub fn loop_mut(&mut self,id:LoopId)->Result<&mut Loop,BmError>{self.loops.get_mut(id.0).filter(|l|l.alive).ok_or(BmError::NotFound)}
    // -- removal (cascades to dependent elements) --
    pub fn vert_remove(&mut self,id:VertId)->Result<(),BmError>{
        self.vert(id)?;
        let faces:Vec<FaceId>=self.faces.iter().enumerate().filter(|(_,f)|f.alive&&f.verts.contains(&id)).map(|(i,_)|FaceId(i)).collect();
        for f in faces{self.face_remove(f)?;}
        let edges:Vec<EdgeId>=self.edges.iter().enumerate().filter(|(_,e)|e.alive&&e.verts.contains(&id)).map(|(i,_)|EdgeId(i)).collect();
        for e in edges{self.edge_remove(e)?;}
        self.verts[id.0].alive=false;self.lookup_dirty=true;Ok(())
    }
    pub fn edge_remove(&mut self,id:EdgeId)->Result<(),BmError>{
        self.edge(id)?;
        let faces:Vec<FaceId>=self.loops.iter().filter(|l|l.alive&&l.edge==id).map(|l|l.face).collect::<BTreeSet<_>>().into_iter().collect();
        for f in faces{self.face_remove(f)?;}
        self.edges[id.0].alive=false;self.lookup_dirty=true;Ok(())
    }
    pub fn face_remove(&mut self,id:FaceId)->Result<(),BmError>{
        let loops=self.face(id)?.loops.clone();
        for l in loops{self.loops[l.0].alive=false;}
        self.faces[id.0].alive=false;
        if self.active_face==Some(id){self.active_face=None;}
        self.rebuild_radial();self.lookup_dirty=true;Ok(())
    }
    // -- topology queries --
    pub fn vert_link_edges(&self,id:VertId)->Vec<EdgeId>{
        self.edges.iter().enumerate().filter(|(_,e)|e.alive&&e.verts.contains(&id)).map(|(i,_)|EdgeId(i)).collect()
    }
    pub fn vert_link_faces(&self,id:VertId)->Vec<FaceId>{
        self.faces.iter().enumerate().filter(|(_,f)|f.alive&&f.verts.contains(&id)).map(|(i,_)|FaceId(i)).collect()
    }
    pub fn vert_link_loops(&self,id:VertId)->Vec<LoopId>{
        self.loops.iter().enumerate().filter(|(_,l)|l.alive&&l.vert==id).map(|(i,_)|LoopId(i)).collect()
    }
    pub fn edge_link_faces(&self,id:EdgeId)->Vec<FaceId>{
        self.loops.iter().filter(|l|l.alive&&l.edge==id).map(|l|l.face).collect::<BTreeSet<_>>().into_iter().collect()
    }
    pub fn edge_link_loops(&self,id:EdgeId)->Vec<LoopId>{
        self.loops.iter().enumerate().filter(|(_,l)|l.alive&&l.edge==id).map(|(i,_)|LoopId(i)).collect()
    }
    pub fn vert_is_manifold(&self,id:VertId)->bool{
        // Manifold: link faces form a single fan (edge-face counts <= 2 and
        // no wire edges mixed with faces).
        let edges=self.vert_link_edges(id);
        if edges.iter().any(|e|self.edge_link_faces(*e).len()>2){return false;}
        let has_face=edges.iter().any(|e|!self.edge_link_faces(*e).is_empty());
        let has_wire=edges.iter().any(|e|self.edge_link_faces(*e).is_empty());
        !(has_face&&has_wire)
    }
    pub fn vert_is_wire(&self,id:VertId)->bool{
        let edges=self.vert_link_edges(id);
        !edges.is_empty()&&edges.iter().all(|e|self.edge_link_faces(*e).is_empty())
    }
    pub fn vert_is_boundary(&self,id:VertId)->bool{
        self.vert_link_edges(id).iter().any(|e|self.edge_link_faces(*e).len()==1)
    }
    pub fn edge_is_manifold(&self,id:EdgeId)->bool{self.edge_link_faces(id).len()==2}
    pub fn edge_is_boundary(&self,id:EdgeId)->bool{self.edge_link_faces(id).len()==1}
    pub fn edge_is_wire(&self,id:EdgeId)->bool{self.edge_link_faces(id).is_empty()}
    pub fn edge_is_contiguous(&self,id:EdgeId)->bool{
        // Contiguous when the two face loops traverse the edge oppositely.
        let loops=self.edge_link_loops(id);
        if loops.len()!=2{return false;}
        let e=self.edges[id.0].verts;
        let dir=|l:LoopId|self.loops[l.0].vert;
        dir(loops[0])!=dir(loops[1])&&(dir(loops[0])==e[0]||dir(loops[0])==e[1])
    }
    pub fn edge_is_convex(&self,id:EdgeId)->bool{
        let faces=self.edge_link_faces(id);
        if faces.len()!=2{return false;}
        self.edge_calc_face_angle(id).map(|a|a<std::f32::consts::PI).unwrap_or(false)
    }
    pub fn loop_is_convex(&self,id:LoopId)->bool{
        let l=match self.loop_(id){Ok(l)=>l.clone(),Err(_)=>return false};
        let face=match self.face(l.face){Ok(f)=>f.clone(),Err(_)=>return false};
        let prev=self.loops[l.prev.0].vert;let next=self.loops[l.next.0].vert;
        let a=v_sub(self.verts[prev.0].co,self.verts[l.vert.0].co);
        let b=v_sub(self.verts[next.0].co,self.verts[l.vert.0].co);
        v_dot(v_cross(a,b),face.normal)>=0.0
    }
    pub fn edge_other_vert(&self,id:EdgeId,v:VertId)->Result<VertId,BmError>{
        let e=self.edge(id)?;
        if e.verts[0]==v{Ok(e.verts[1])}else if e.verts[1]==v{Ok(e.verts[0])}else{Err(BmError::NotFound)}
    }
    // -- geometry calculations --
    pub fn edge_calc_length(&self,id:EdgeId)->Result<f32,BmError>{
        let e=self.edge(id)?;
        Ok(v_len(v_sub(self.verts[e.verts[1].0].co,self.verts[e.verts[0].0].co)))
    }
    pub fn face_calc_area(&self,id:FaceId)->Result<f32,BmError>{
        let f=self.face(id)?.clone();
        let mut area_vec=[0.0;3];
        for i in 0..f.verts.len(){
            let a=self.verts[f.verts[i].0].co;
            let b=self.verts[f.verts[(i+1)%f.verts.len()].0].co;
            area_vec=v_add(area_vec,v_cross(a,b));
        }
        Ok(v_len(area_vec)*0.5)
    }
    pub fn face_calc_perimeter(&self,id:FaceId)->Result<f32,BmError>{
        let f=self.face(id)?.clone();
        let mut total=0.0;
        for i in 0..f.verts.len(){
            total+=v_len(v_sub(self.verts[f.verts[(i+1)%f.verts.len()].0].co,self.verts[f.verts[i].0].co));
        }
        Ok(total)
    }
    pub fn face_calc_center_median(&self,id:FaceId)->Result<Vec3,BmError>{
        let f=self.face(id)?.clone();
        let mut c=[0.0;3];
        for v in &f.verts{c=v_add(c,self.verts[v.0].co);}
        Ok(v_scale(c,1.0/f.verts.len() as f32))
    }
    pub fn face_calc_center_median_weighted(&self,id:FaceId)->Result<Vec3,BmError>{
        // Weighted by adjacent edge lengths.
        let f=self.face(id)?.clone();
        let n=f.verts.len();let mut c=[0.0;3];let mut wsum=0.0;
        for i in 0..n{
            let prev=self.verts[f.verts[(i+n-1)%n].0].co;
            let cur=self.verts[f.verts[i].0].co;
            let next=self.verts[f.verts[(i+1)%n].0].co;
            let w=v_len(v_sub(cur,prev))+v_len(v_sub(next,cur));
            c=v_add(c,v_scale(cur,w));wsum+=w;
        }
        Ok(if wsum==0.0{c}else{v_scale(c,1.0/wsum)})
    }
    pub fn face_calc_center_bounds(&self,id:FaceId)->Result<Vec3,BmError>{
        let f=self.face(id)?.clone();
        let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];
        for v in &f.verts{for i in 0..3{lo[i]=lo[i].min(self.verts[v.0].co[i]);hi[i]=hi[i].max(self.verts[v.0].co[i]);}}
        Ok([(lo[0]+hi[0])*0.5,(lo[1]+hi[1])*0.5,(lo[2]+hi[2])*0.5])
    }
    fn face_normal_update(&mut self,id:FaceId){
        if let Ok(f)=self.face(id).cloned(){
            // Newell normal.
            let mut n=[0.0;3];
            for i in 0..f.verts.len(){
                let a=self.verts[f.verts[i].0].co;
                let b=self.verts[f.verts[(i+1)%f.verts.len()].0].co;
                n[0]+=(a[1]-b[1])*(a[2]+b[2]);
                n[1]+=(a[2]-b[2])*(a[0]+b[0]);
                n[2]+=(a[0]-b[0])*(a[1]+b[1]);
            }
            self.faces[id.0].normal=v_norm(n);
        }
    }
    pub fn face_normal_flip(&mut self,id:FaceId)->Result<(),BmError>{
        let f=self.face_mut(id)?;
        f.verts.reverse();f.loops.reverse();f.normal=v_scale(f.normal,-1.0);
        let loops=f.loops.clone();let n=loops.len();
        for i in 0..n{
            self.loops[loops[i].0].next=loops[(i+1)%n];
            self.loops[loops[i].0].prev=loops[(i+n-1)%n];
        }
        Ok(())
    }
    pub fn edge_calc_face_angle(&self,id:EdgeId)->Result<f32,BmError>{
        let faces=self.edge_link_faces(id);
        if faces.len()!=2{return Err(BmError::InvalidArgument("edge must have two faces"));}
        Ok(v_angle(self.faces[faces[0].0].normal,self.faces[faces[1].0].normal))
    }
    pub fn edge_calc_face_angle_signed(&self,id:EdgeId)->Result<f32,BmError>{
        let faces=self.edge_link_faces(id);
        if faces.len()!=2{return Err(BmError::InvalidArgument("edge must have two faces"));}
        let e=self.edge(id)?;
        let dir=v_norm(v_sub(self.verts[e.verts[1].0].co,self.verts[e.verts[0].0].co));
        let n1=self.faces[faces[0].0].normal;let n2=self.faces[faces[1].0].normal;
        Ok(v_dot(v_cross(n1,n2),dir).atan2(v_dot(n1,n2)))
    }
    pub fn edge_calc_tangent(&self,id:EdgeId)->Result<Vec3,BmError>{
        let faces=self.edge_link_faces(id);
        if faces.is_empty(){return Err(BmError::InvalidArgument("edge has no faces"));}
        let e=self.edge(id)?;
        let dir=v_norm(v_sub(self.verts[e.verts[1].0].co,self.verts[e.verts[0].0].co));
        let n=self.faces[faces[0].0].normal;
        Ok(v_norm(v_cross(n,dir)))
    }
    pub fn vert_calc_edge_angle(&self,id:VertId)->Result<f32,BmError>{
        self.vert(id)?;
        let edges=self.vert_link_edges(id);
        if edges.len()<2{return Err(BmError::InvalidArgument("vert needs two edges"));}
        let dir=|e:EdgeId|{let other=self.edge_other_vert(e,id).unwrap_or(id);v_sub(self.verts[other.0].co,self.verts[id.0].co)};
        Ok(v_angle(dir(edges[0]),dir(edges[1])))
    }
    pub fn vert_calc_shell_factor(&self,id:VertId)->Result<f32,BmError>{
        // Mean face-angle deviation around the vert, as a shell factor proxy.
        let faces=self.vert_link_faces(id);
        if faces.is_empty(){return Ok(0.0);}
        let mut sum=0.0;
        for f in &faces{sum+=v_angle(self.faces[f.0].normal,self.verts[id.0].normal);}
        Ok(sum/faces.len() as f32)
    }
    pub fn loop_calc_angle(&self,id:LoopId)->Result<f32,BmError>{
        let l=self.loop_(id)?.clone();
        let prev=self.loops[l.prev.0].vert;let next=self.loops[l.next.0].vert;
        let a=v_sub(self.verts[prev.0].co,self.verts[l.vert.0].co);
        let b=v_sub(self.verts[next.0].co,self.verts[l.vert.0].co);
        Ok(v_angle(a,b))
    }
    pub fn loop_calc_normal(&self,id:LoopId)->Result<Vec3,BmError>{
        let l=self.loop_(id)?;
        Ok(self.faces[l.face.0].normal)
    }
    pub fn loop_calc_tangent(&self,id:LoopId)->Result<Vec3,BmError>{
        let l=self.loop_(id)?.clone();
        let next=self.loops[l.next.0].vert;
        Ok(v_norm(v_sub(self.verts[next.0].co,self.verts[l.vert.0].co)))
    }
    pub fn face_calc_tangent_edge(&self,id:FaceId)->Result<Vec3,BmError>{
        let f=self.face(id)?.clone();
        Ok(v_norm(v_sub(self.verts[f.verts[1].0].co,self.verts[f.verts[0].0].co)))
    }
    pub fn face_calc_tangent_edge_pair(&self,id:FaceId)->Result<Vec3,BmError>{
        let f=self.face(id)?.clone();
        let a=self.face_calc_tangent_edge(id)?;
        let n=f.verts.len();
        let b=v_norm(v_sub(self.verts[f.verts[n-1].0].co,self.verts[f.verts[0].0].co)));
        Ok(v_norm(v_add(a,b)))
    }
    pub fn face_calc_tangent_edge_diagonal(&self,id:FaceId)->Result<Vec3,BmError>{
        let f=self.face(id)?.clone();
        if f.verts.len()<4{return Err(BmError::Degenerate);}
        Ok(v_norm(v_sub(self.verts[f.verts[2].0].co,self.verts[f.verts[0].0].co)))
    }
    pub fn face_calc_tangent_vert_diagonal(&self,id:FaceId)->Result<Vec3,BmError>{self.face_calc_tangent_edge_diagonal(id)}
    // -- whole-mesh operations --
    pub fn normal_update(&mut self){
        let faces:Vec<FaceId>=self.faces.iter().enumerate().filter(|(_,f)|f.alive).map(|(i,_)|FaceId(i)).collect();
        for f in faces{self.face_normal_update(f);}
        for i in 0..self.verts.len(){
            if !self.verts[i].alive{continue;}
            let mut n=[0.0;3];
            for f in self.vert_link_faces(VertId(i)){n=v_add(n,self.faces[f.0].normal);}
            self.verts[i].normal=v_norm(n);
        }
    }
    pub fn vert_normal_update(&mut self,id:VertId)->Result<(),BmError>{
        self.vert(id)?;
        let mut n=[0.0;3];
        for f in self.vert_link_faces(id){n=v_add(n,self.faces[f.0].normal);}
        self.verts[id.0].normal=v_norm(n);Ok(())
    }
    pub fn transform(&mut self,matrix:&Mat4,verts:Option<&[VertId]>){
        let targets:Vec<VertId>=match verts{
            Some(v)=>v.to_vec(),
            None=>self.verts.iter().enumerate().filter(|(_,v)|v.alive).map(|(i,_)|VertId(i)).collect(),
        };
        for id in targets{
            if id.0<self.verts.len()&&self.verts[id.0].alive{
                self.verts[id.0].co=mat_apply(matrix,self.verts[id.0].co);
                self.verts[id.0].normal=v_norm(mat_apply_dir(matrix,self.verts[id.0].normal));
            }
        }
        self.normal_update();
    }
    /// Signed volume via divergence theorem over fan triangles.
    pub fn calc_volume(&self,signed:bool)->f32{
        let mut volume=0.0;
        for f in self.faces.iter().filter(|f|f.alive){
            for i in 1..f.verts.len()-1{
                let a=self.verts[f.verts[0].0].co;
                let b=self.verts[f.verts[i].0].co;
                let c=self.verts[f.verts[i+1].0].co;
                volume+=v_dot(a,v_cross(b,c))/6.0;
            }
        }
        if signed{volume}else{volume.abs()}
    }
    /// Fan triangulation: `(loop, loop, loop)` triples per face.
    pub fn calc_loop_triangles(&self)->Vec<[LoopId;3]>{
        let mut out=Vec::new();
        for f in self.faces.iter().filter(|f|f.alive){
            for i in 1..f.loops.len()-1{out.push([f.loops[0],f.loops[i],f.loops[i+1]]);}
        }
        out
    }
    // -- selection --
    pub fn select_mode_get(&self)->BTreeSet<&'static str>{
        let mut out=BTreeSet::new();
        if self.select_mode&select_mode::VERT!=0{out.insert("VERT");}
        if self.select_mode&select_mode::EDGE!=0{out.insert("EDGE");}
        if self.select_mode&select_mode::FACE!=0{out.insert("FACE");}
        out
    }
    pub fn select_mode_set(&mut self,modes:&BTreeSet<&str>){
        self.select_mode=0;
        for m in modes{self.select_mode|=match *m{"VERT"=>select_mode::VERT,"EDGE"=>select_mode::EDGE,"FACE"=>select_mode::FACE,_=>0};}
    }
    fn flag_mut(&mut self,ele:ElemRef)->Option<&mut HFlag>{
        match ele{
            ElemRef::Vert(id)=>self.verts.get_mut(id.0).filter(|v|v.alive).map(|v|&mut v.flag),
            ElemRef::Edge(id)=>self.edges.get_mut(id.0).filter(|e|e.alive).map(|e|&mut e.flag),
            ElemRef::Face(id)=>self.faces.get_mut(id.0).filter(|f|f.alive).map(|f|&mut f.flag),
            ElemRef::Loop(id)=>self.loops.get_mut(id.0).filter(|l|l.alive).map(|l|&mut l.flag),
        }
    }
    pub fn elem_select_set(&mut self,ele:ElemRef,select:bool)->Result<(),BmError>{
        if let Some(flag)=self.flag_mut(ele){flag.select=select;}else{return Err(BmError::NotFound);}
        if select{
            self.select_history.retain(|e|*e!=ele);
            self.select_history.push(ele);
        }else{
            self.select_history.retain(|e|*e!=ele);
        }
        Ok(())
    }
    pub fn elem_hide_set(&mut self,ele:ElemRef,hide:bool)->Result<(),BmError>{
        match self.flag_mut(ele){Some(flag)=>{flag.hide=hide;if hide{flag.select=false;}Ok(())}None=>Err(BmError::NotFound)}
    }
    /// Flush selection between element kinds (vert->edge->face or reverse).
    pub fn select_flush(&mut self,mode:FlushMode){
        match mode{
            FlushMode::Vert=>{
                for e in self.edges.iter_mut().filter(|e|e.alive){
                    e.flag.select=self.verts[e.verts[0].0].flag.select&&self.verts[e.verts[1].0].flag.select;
                }
                for f in self.faces.iter_mut().filter(|f|f.alive){
                    f.flag.select=f.verts.iter().all(|v|self.verts[v.0].flag.select);
                }
            }
            FlushMode::Edge=>{
                for i in 0..self.verts.len(){
                    if self.verts[i].alive{
                        self.verts[i].flag.select=self.vert_link_edges(VertId(i)).iter().any(|e|self.edges[e.0].flag.select);
                    }
                }
                for f in self.faces.iter_mut().filter(|f|f.alive){
                    let loops=f.loops.clone();
                    f.flag.select=loops.iter().all(|l|self.edges[self.loops[l.0].edge.0].flag.select);
                }
            }
            FlushMode::Face=>{
                for e in self.edges.iter_mut().filter(|e|e.alive){e.flag.select=false;}
                for v in self.verts.iter_mut().filter(|v|v.alive){v.flag.select=false;}
                let faces:Vec<Face>=self.faces.iter().filter(|f|f.alive&&f.flag.select).cloned().collect();
                for f in faces{
                    for v in &f.verts{self.verts[v.0].flag.select=true;}
                    for l in &f.loops{let e=self.loops[l.0].edge;self.edges[e.0].flag.select=true;}
                }
            }
        }
    }
    pub fn select_flush_mode(&mut self){
        let mode=if self.select_mode&select_mode::FACE!=0{FlushMode::Face}
            else if self.select_mode&select_mode::EDGE!=0{FlushMode::Edge}
            else{FlushMode::Vert};
        self.select_flush(mode);
    }
    // -- UV selection (loop flags) --
    pub fn uv_select_flush(&mut self){
        for l in self.loops.iter_mut().filter(|l|l.alive){
            l.uv_select_vert=l.uv_select;
            l.uv_select_edge=l.uv_select;
        }
    }
    pub fn uv_select_flush_mode(&mut self){self.uv_select_flush();}
    pub fn uv_select_flush_shared(&mut self){
        // Shared verts/edges take the OR of their loops' UV selection.
        let mut vert_sel:BTreeSet<VertId>=BTreeSet::new();
        let mut edge_sel:BTreeSet<EdgeId>=BTreeSet::new();
        for l in self.loops.iter().filter(|l|l.alive&&l.uv_select){vert_sel.insert(l.vert);edge_sel.insert(l.edge);}
        for l in self.loops.iter_mut().filter(|l|l.alive){
            l.uv_select_vert=vert_sel.contains(&l.vert);
            l.uv_select_edge=edge_sel.contains(&l.edge);
        }
    }
    pub fn uv_select_sync_from_mesh(&mut self){self.uv_select_flush_shared();self.uv_select_sync_valid=true;}
    pub fn uv_select_sync_to_mesh(&mut self){self.uv_select_sync_valid=true;}
    pub fn uv_select_foreach_set(&mut self,select:bool){
        for l in self.loops.iter_mut().filter(|l|l.alive){l.uv_select=select;}
        self.uv_select_flush();
    }
    pub fn uv_select_foreach_set_from_mesh(&mut self,values:&[bool]){
        for (l,v) in self.loops.iter_mut().filter(|l|l.alive).zip(values){l.uv_select=*v;}
        self.uv_select_flush_shared();
    }
    pub fn loop_uv_select_set(&mut self,id:LoopId,select:bool)->Result<(),BmError>{
        self.loop_mut(id)?.uv_select=select;Ok(())
    }
    // -- index / lookup table --
    pub fn index_update(&mut self){
        let mut i=0;for v in self.verts.iter_mut(){v.index=if v.alive{let x=i;i+=1;x}else{-1};}
        let mut i=0;for e in self.edges.iter_mut(){e.index=if e.alive{let x=i;i+=1;x}else{-1};}
        let mut i=0;for f in self.faces.iter_mut(){f.index=if f.alive{let x=i;i+=1;x}else{-1};}
        let mut i=0;for l in self.loops.iter_mut(){l.index=if l.alive{let x=i;i+=1;x}else{-1};}
        self.lookup_dirty=false;
    }
    pub fn ensure_lookup_table(&mut self){if self.lookup_dirty{self.index_update();}}
    pub fn elem_index_get(&self,ele:ElemRef)->Result<i32,BmError>{
        Ok(match ele{
            ElemRef::Vert(id)=>self.vert(id)?.index,
            ElemRef::Edge(id)=>self.edge(id)?.index,
            ElemRef::Face(id)=>self.face(id)?.index,
            ElemRef::Loop(id)=>self.loop_(id)?.index,
        })
    }
    pub fn elem_index_set(&mut self,ele:ElemRef,index:i32)->Result<(),BmError>{
        match ele{
            ElemRef::Vert(id)=>self.vert_mut(id)?.index=index,
            ElemRef::Edge(id)=>self.edge_mut(id)?.index=index,
            ElemRef::Face(id)=>self.face_mut(id)?.index=index,
            ElemRef::Loop(id)=>self.loop_mut(id)?.index=index,
        }
        Ok(())
    }
    /// Sort elements by index (stable), remapping ids in dependent records.
    pub fn sort_by_index(&mut self){
        // Stand-in: normalize indices to current order; physical reorder of
        // the kernel arrays is omitted (ids here are positional).
        self.index_update();
    }
    // -- copy_from / interpolation --
    pub fn vert_copy_from(&mut self,dst:VertId,src:&Vert)->Result<(),BmError>{
        let v=self.vert_mut(dst)?;v.co=src.co;v.normal=src.normal;Ok(())
    }
    pub fn vert_copy_from_vert_interp(&mut self,dst:VertId,a:&Vert,b:&Vert,factor:f32)->Result<(),BmError>{
        let co=v_add(v_scale(a.co,1.0-factor),v_scale(b.co,factor));
        let normal=v_norm(v_add(v_scale(a.normal,1.0-factor),v_scale(b.normal,factor)));
        let v=self.vert_mut(dst)?;v.co=co;v.normal=normal;Ok(())
    }
    pub fn vert_copy_from_face_interp(&mut self,dst:VertId,face:&Face,weights:&[f32],src:&BMesh)->Result<(),BmError>{
        if weights.len()!=face.verts.len(){return Err(BmError::InvalidArgument("weights must match face verts"));}
        let mut co=[0.0;3];
        for (v,w) in face.verts.iter().zip(weights){co=v_add(co,v_scale(src.verts[v.0].co,*w));}
        self.vert_mut(dst)?.co=co;Ok(())
    }
    pub fn elem_copy_from(&mut self,dst:ElemRef,src:&BMesh,src_ele:ElemRef)->Result<(),BmError>{
        if dst.kind()!=src_ele.kind(){return Err(BmError::InvalidArgument("element kinds must match"));}
        match (dst,src_ele){
            (ElemRef::Vert(d),ElemRef::Vert(s))=>{let v=src.vert(s)?.clone();self.vert_copy_from(d,&v)}
            (ElemRef::Edge(d),ElemRef::Edge(s))=>{let e=src.edge(s)?.clone();let dst_e=self.edge_mut(d)?;dst_e.smooth=e.smooth;dst_e.seam=e.seam;Ok(())}
            (ElemRef::Face(d),ElemRef::Face(s))=>{let f=src.face(s)?.clone();let dst_f=self.face_mut(d)?;dst_f.material_index=f.material_index;dst_f.smooth=f.smooth;Ok(())}
            (ElemRef::Loop(d),ElemRef::Loop(s))=>{let l=src.loop_(s)?.clone();let dst_l=self.loop_mut(d)?;dst_l.uv_select=l.uv_select;Ok(())}
            _=>Err(BmError::InvalidArgument("element kinds must match")),
        }
    }
    // -- sequences --
    pub fn vert_seq(&self)->Vec<VertId>{self.verts.iter().enumerate().filter(|(_,v)|v.alive).map(|(i,_)|VertId(i)).collect()}
    pub fn edge_seq(&self)->Vec<EdgeId>{self.edges.iter().enumerate().filter(|(_,e)|e.alive).map(|(i,_)|EdgeId(i)).collect()}
    pub fn face_seq(&self)->Vec<FaceId>{self.faces.iter().enumerate().filter(|(_,f)|f.alive).map(|(i,_)|FaceId(i)).collect()}
    pub fn loop_seq(&self)->Vec<LoopId>{self.loops.iter().enumerate().filter(|(_,l)|l.alive).map(|(i,_)|LoopId(i)).collect()}
    pub fn active_face_get(&self)->Option<FaceId>{self.active_face}
    pub fn active_face_set(&mut self,face:Option<FaceId>)->Result<(),BmError>{
        if let Some(f)=face{self.face(f)?;}
        self.active_face=face;Ok(())
    }
    pub fn repr(&self)->String{
        format!("<BMesh object, verts={}, edges={}, faces={}, loops={}>",
            self.vert_seq().len(),self.edge_seq().len(),self.face_seq().len(),self.loop_seq().len())
    }
}
/// Generic element sequence with Python indexing/slicing/iteration.
#[derive(Clone,Debug,PartialEq)]
pub struct ElemSeq{pub bm:u64,pub elems:Vec<ElemRef>}
impl ElemSeq{
    pub fn len(&self)->usize{self.elems.len()}
    pub fn is_empty(&self)->bool{self.elems.is_empty()}
    pub fn get(&self,index:isize)->Result<ElemRef,BmError>{
        let n=self.elems.len() as isize;
        let i=if index<0{index+n}else{index};
        if i<0||i>=n{Err(BmError::IndexOutOfRange)}else{Ok(self.elems[i as usize])}
    }
    pub fn slice(&self,start:Option<isize>,stop:Option<isize>)->Vec<ElemRef>{
        let n=self.elems.len() as isize;
        let norm=|v:Option<isize>,d:isize|{let mut x=v.unwrap_or(d);if x<0{x+=n;}x.clamp(0,n)};
        let (a,b)=(norm(start,0),norm(stop,n));
        if a>=b{Vec::new()}else{self.elems[a as usize..b as usize].to_vec()}
    }
    pub fn contains(&self,ele:ElemRef)->bool{self.elems.contains(&ele)}
    pub fn iter(&self)->ElemIter{ElemIter{elems:self.elems.clone(),pos:0}}
}
#[derive(Clone,Debug,PartialEq)]
pub struct ElemIter{pub elems:Vec<ElemRef>,pub pos:usize}
impl Iterator for ElemIter{type Item=ElemRef;fn next(&mut self)->Option<ElemRef>{let v=self.elems.get(self.pos).copied();if v.is_some(){self.pos+=1;}v}}
pub const TYPE_NAMES:[&str;11]=["BMesh","BMVert","BMEdge","BMFace","BMLoop","BMElemSeq","BMVertSeq","BMEdgeSeq","BMFaceSeq","BMLoopSeq","BMIter"];
pub const BMESH_ATTRIBUTES:[&str;9]=["verts","edges","faces","loops","select_mode","select_history","uv_select_sync_valid","is_wrapped","is_valid"];
pub const BMESH_METHODS:[&str;22]=["copy","clear","free","from_object","from_mesh","to_mesh","select_flush_mode","select_flush","uv_select_flush_mode","uv_select_flush","uv_select_flush_shared","uv_select_sync_from_mesh","uv_select_sync_to_mesh","uv_select_foreach_set","uv_select_foreach_set_from_mesh","normal_update","transform","calc_volume","calc_loop_triangles","index_update","ensure_lookup_table","sort"];
pub fn bpy_bm_init_types()->Vec<&'static str>{TYPE_NAMES.to_vec()}
#[cfg(test)] mod tests{use super::*;
fn cube()->BMesh{
    let mut bm=BMesh::new(1);
    let v:Vec<VertId>=[[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0],
        [0.0,0.0,1.0],[1.0,0.0,1.0],[1.0,1.0,1.0],[0.0,1.0,1.0]]
        .iter().map(|c|bm.vert_new(*c).unwrap()).collect();
    for f in [[0,3,2,1],[4,5,6,7],[0,1,5,4],[1,2,6,5],[2,3,7,6],[3,0,4,7]]{
        bm.face_new(&f.map(|i|v[i])).unwrap();
    }
    bm.normal_update();bm
}
#[test]fn cube_geometry(){let bm=cube();
assert_eq!(bm.vert_seq().len(),8);assert_eq!(bm.face_seq().len(),6);
assert!((bm.calc_volume(false)-1.0).abs()<1e-5);
assert_eq!(bm.calc_loop_triangles().len(),12);
assert!(bm.edge_is_manifold(bm.edge_seq()[0]));
assert!((bm.face_calc_area(bm.face_seq()[0]).unwrap()-1.0).abs()<1e-5);}
#[test]fn selection_and_index(){let mut bm=cube();
bm.elem_select_set(ElemRef::Face(bm.face_seq()[0]),true).unwrap();
bm.select_flush(FlushMode::Face);
assert_eq!(bm.verts.iter().filter(|v|v.flag.select).count(),4);
bm.ensure_lookup_table();
assert_eq!(bm.elem_index_get(ElemRef::Vert(bm.vert_seq()[0])).unwrap(),0);}
#[test]fn transform_and_remove(){let mut bm=cube();
let mut m=mat_identity();m[0][3]=2.0;
bm.transform(&m,None);
assert!((bm.calc_volume(false)-1.0).abs()<1e-5);
let f=bm.face_seq()[0];bm.face_remove(f).unwrap();
assert_eq!(bm.face_seq().len(),5);
assert!(bm.face_new(&[bm.vert_seq()[0],bm.vert_seq()[0],bm.vert_seq()[1]]).is_err());}}
