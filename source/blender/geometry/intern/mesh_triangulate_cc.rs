//! Mesh triangulation: quads by chosen diagonal, n-gons by ear clipping
//! with an optional beauty edge-flip pass, over a local mesh stand-in.
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/mesh_triangulate.cc";
pub const ORIGINAL_LINES: u32 = 727;
pub const STATUS: &str = "written-partial: beauty ngon uses edge-flip approximation instead of upstream polyfill beauty kernel; attributes are generic corner/face f32 vectors only";
use std::collections::HashSet;
pub type Vec3 = [f32; 3];
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn cross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn dist2(a: Vec3, b: Vec3) -> f32 { dot(sub(a,b), sub(a,b)) }
fn len(a: Vec3) -> f32 { dot(a,a).sqrt() }
/// Values match GEO_mesh_triangulate.hh (saved in files).
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(i32)]
pub enum TriangulateNGonMode { Beauty = 0, EarClip = 1 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(i32)]
pub enum TriangulateQuadMode { Beauty = 0, Fixed = 1, Alternate = 2, ShortEdge = 3, LongEdge = 4 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(i8)]
pub enum QuadDirection { Edge02 = 0, Edge13 = 1 }
#[derive(Clone, Default, Debug)]
pub struct Mesh {
    pub positions: Vec<Vec3>, pub corner_verts: Vec<i32>, pub face_offsets: Vec<i32>,
    pub corner_attrs: Vec<(String, Vec<f32>)>, pub face_attrs: Vec<(String, Vec<f32>)>,
    pub loose_vert_hint: Option<Vec<bool>>,
}
impl Mesh {
    pub fn faces_num(&self) -> usize { self.face_offsets.len().saturating_sub(1) }
    pub fn face(&self, i: usize) -> &[i32] { &self.corner_verts[self.face_offsets[i] as usize..self.face_offsets[i+1] as usize] }
}
pub fn gather<T: Copy>(src: &[T], indices: &[i32], dst: &mut [T]) {
    for (d, &i) in dst.iter_mut().zip(indices) { *d = src[i as usize]; }
}
pub fn gather_or_reference<'a>(src: &'a [i32], indices: &[i32], buffer: &'a mut Vec<i32>) -> &'a [i32] {
    if !indices.is_empty() && indices.iter().enumerate().all(|(k,&v)| v == indices[0]+k as i32) {
        &src[indices[0] as usize..indices[0] as usize+indices.len()]
    } else { buffer.clear(); buffer.extend(indices.iter().map(|&i| src[i as usize])); buffer }
}
pub fn face_normal(positions: &[Vec3], verts: &[i32]) -> Vec3 {
    let mut n = [0.0;3]; // Newell
    for i in 0..verts.len() {
        let a = positions[verts[i] as usize]; let b = positions[verts[(i+1)%verts.len()] as usize];
        n[0]+=(a[1]-b[1])*(a[2]+b[2]); n[1]+=(a[2]-b[2])*(a[0]+b[0]); n[2]+=(a[0]-b[0])*(a[1]+b[1]);
    }
    let l=len(n); if l>0.0 {[n[0]/l,n[1]/l,n[2]/l]} else {n}
}
pub fn face_normals_if_worthwhile(mesh:&Mesh, selection_size:usize)->Option<Vec<Vec3>>{
    if selection_size*4<mesh.faces_num(){None}else{Some((0..mesh.faces_num()).map(|i|face_normal(&mesh.positions,mesh.face(i))).collect())}
}
pub fn copy_loose_vert_hint(src:&Mesh,dst:&mut Mesh){dst.loose_vert_hint=src.loose_vert_hint.clone();}
fn tri_area2(a:Vec3,b:Vec3,c:Vec3)->f32{len(cross(sub(b,a),sub(c,a)))}
fn quad_flip_flags(v:[Vec3;4])->i32{
    let n=face_normal(&v,&[0,1,2,3]); let mut flags=0;
    for (bit,tris) in [(0,[(0,1,2),(0,2,3)]),(1,[(1,2,3),(1,3,0)])]{
        for (a,b,c) in tris{ if dot(cross(sub(v[b],v[a]),sub(v[c],v[a])),n)<=0.0{flags|=1<<bit;} }
    } flags
}
pub fn calc_quad_direction_beauty(v0:Vec3,v1:Vec3,v2:Vec3,v3:Vec3)->QuadDirection{
    let flags=quad_flip_flags([v1,v2,v3,v0]); // upstream argument rotation
    if flags&1!=0{return QuadDirection::Edge02;}
    if flags&2!=0{return QuadDirection::Edge13;}
    let score=|tris:[(Vec3,Vec3,Vec3);2]|tris.iter().map(|&(a,b,c)|{
        let e=dist2(a,b)+dist2(b,c)+dist2(c,a); if e>0.0{tri_area2(a,b,c)/e}else{0.0}
    }).fold(f32::INFINITY,f32::min);
    if score([(v0,v1,v2),(v0,v2,v3)])>=score([(v1,v2,v3),(v1,v3,v0)]){QuadDirection::Edge02}else{QuadDirection::Edge13}
}
pub fn calc_quad_directions(positions:&[Vec3],face_offsets:&[i32],corner_verts:&[i32],mode:TriangulateQuadMode)->Vec<QuadDirection>{
    face_offsets.iter().map(|&off|{
        let v=&corner_verts[off as usize..off as usize+4]; let p=|i:usize|positions[v[i] as usize];
        match mode{
            TriangulateQuadMode::Fixed=>QuadDirection::Edge02,
            TriangulateQuadMode::Alternate=>QuadDirection::Edge13,
            TriangulateQuadMode::ShortEdge=>if dist2(p(0),p(2))<dist2(p(1),p(3)){QuadDirection::Edge02}else{QuadDirection::Edge13},
            TriangulateQuadMode::LongEdge=>if dist2(p(0),p(2))>dist2(p(1),p(3)){QuadDirection::Edge02}else{QuadDirection::Edge13},
            TriangulateQuadMode::Beauty=>calc_quad_direction_beauty(p(0),p(1),p(2),p(3)),
        }}).collect()
}
pub fn quad_corner_tris(face_offsets:&[i32],directions:&[QuadDirection])->Vec<[i32;3]>{
    let mut out=Vec::with_capacity(directions.len()*2);
    for (&off,&dir) in face_offsets.iter().zip(directions){
        let local:[[i32;3];2]=match dir{QuadDirection::Edge02=>[[2,0,1],[0,2,3]],QuadDirection::Edge13=>[[1,3,0],[3,1,2]]};
        for t in local{out.push([t[0]+off,t[1]+off,t[2]+off]);}
    } out
}
pub fn gather_selected_offsets(src_offsets:&[i32],selection:&[i32])->Vec<i32>{
    let mut out=vec![0]; for &f in selection{let s=src_offsets[f as usize+1]-src_offsets[f as usize];out.push(out.last().unwrap()+s);} out
}
pub fn face_triangles_num(corners:usize)->usize{corners.saturating_sub(2)}
pub fn calc_tris_by_ngon(src_faces:&[i32],ngons:&[i32])->Vec<i32>{
    let mut out=vec![0]; for &f in ngons{let n=(src_faces[f as usize+1]-src_faces[f as usize])as usize;out.push(out.last().unwrap()+face_triangles_num(n)as i32);} out
}
fn project(p:Vec3,drop:usize)->[f32;2]{match drop{0=>[p[1],p[2]],1=>[p[0],p[2]],_=>[p[0],p[1]]}}
fn signed_area2(pts:&[[f32;2]])->f32{pts.iter().zip(pts.iter().cycle().skip(1)).map(|(a,b)|a[0]*b[1]-b[0]*a[1]).sum()}
fn point_in_tri(p:[f32;2],a:[f32;2],b:[f32;2],c:[f32;2])->bool{
    let s=|u:[f32;2],v:[f32;2],w:[f32;2]|(v[0]-u[0])*(w[1]-u[1])-(v[1]-u[1])*(w[0]-u[0]);
    let(d1,d2,d3)=(s(a,b,p),s(b,c,p),s(c,a,p));
    (d1>=0.0&&d2>=0.0&&d3>=0.0)||(d1<=0.0&&d2<=0.0&&d3<=0.0)
}
pub fn ngon_corner_tris(positions:&[Vec3],corner_start:i32,verts:&[i32],beauty:bool)->Vec<[i32;3]>{
    let n=verts.len(); if n<3{return Vec::new();}
    if n==3{return vec![[corner_start,corner_start+1,corner_start+2]];}
    let normal=face_normal(positions,verts);
    let drop=(0..3).max_by(|&a,&b|normal[a].abs().partial_cmp(&normal[b].abs()).unwrap()).unwrap();
    let pts:Vec<[f32;2]>=verts.iter().map(|&v|project(positions[v as usize],drop)).collect();
    let orient=if signed_area2(&pts)>=0.0{1.0}else{-1.0};
    let mut idx:Vec<usize>=(0..n).collect(); let mut tris:Vec<[usize;3]>=Vec::with_capacity(n-2);
    let mut guard=0;
    while idx.len()>3{
        guard+=1; if guard>n*n*4{break;}
        let m=idx.len(); let mut clipped=false;
        for k in 0..m{
            let(a,b,c)=(idx[(k+m-1)%m],idx[k],idx[(k+1)%m]);
            let cr=(pts[b][0]-pts[a][0])*(pts[c][1]-pts[b][1])-(pts[b][1]-pts[a][1])*(pts[c][0]-pts[b][0]);
            if cr*orient<=0.0{continue;}
            if idx.iter().any(|&i|i!=a&&i!=b&&i!=c&&point_in_tri(pts[i],pts[a],pts[b],pts[c])){continue;}
            tris.push([a,b,c]); idx.remove(k); clipped=true; break;
        }
        if !clipped{break;}
    }
    if idx.len()==3{tris.push([idx[0],idx[1],idx[2]]);}
    else{tris.clear(); for k in 1..n-1{tris.push([0,k,k+1]);}}
    if beauty{beauty_flip(positions,verts,&mut tris);}
    tris.iter().map(|t|[corner_start+t[0]as i32,corner_start+t[1]as i32,corner_start+t[2]as i32]).collect()
}
fn beauty_flip(positions:&[Vec3],verts:&[i32],tris:&mut Vec<[usize;3]>){
    let quality=|t:[usize;3]|{let(a,b,c)=(positions[verts[t[0]]as usize],positions[verts[t[1]]as usize],positions[verts[t[2]]as usize]);
        let e=dist2(a,b)+dist2(b,c)+dist2(c,a); if e>0.0{tri_area2(a,b,c)/e}else{0.0}};
    let area=|t:[usize;3]|tri_area2(positions[verts[t[0]]as usize],positions[verts[t[1]]as usize],positions[verts[t[2]]as usize]);
    for _ in 0..tris.len()*2{
        let mut flipped=false;
        'outer:for i in 0..tris.len(){for j in i+1..tris.len(){
            let shared:Vec<usize>=tris[i].iter().cloned().filter(|v|tris[j].contains(v)).collect();
            if shared.len()!=2{continue;}
            let a=*tris[i].iter().find(|v|!shared.contains(v)).unwrap();
            let b=*tris[j].iter().find(|v|!shared.contains(v)).unwrap();
            let cand=[[a,shared[0],b],[b,shared[1],a]];
            if quality(cand[0]).min(quality(cand[1]))>quality(tris[i]).min(quality(tris[j]))+1e-6
                &&(area(cand[0])+area(cand[1])-area(tris[i])-area(tris[j])).abs()<1e-5{
                tris[i]=cand[0];tris[j]=cand[1];flipped=true;break'outer;}
        }}
        if !flipped{break;}
    }
}
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)] pub struct TriKey(pub [i32;3]);
pub fn tri_to_ordered(tri:[i32;3])->[i32;3]{let mut t=tri;t.sort();t}
pub fn tri_to_ordered_tris(tris:&mut[[i32;3]]){for t in tris{*t=tri_to_ordered(*t);}}
pub fn face_tris_mask(mesh:&Mesh,selection:&[i32])->Vec<bool>{
    let sel:HashSet<i32>=selection.iter().cloned().collect();
    (0..mesh.faces_num()).map(|i|sel.contains(&(i as i32))&&mesh.face(i).len()==3).collect()
}
pub fn tris_in_set(mesh:&Mesh,tri_faces:&[i32],set:&HashSet<TriKey>)->Vec<i32>{
    tri_faces.iter().cloned().filter(|&f|{let v=mesh.face(f as usize);v.len()==3&&set.contains(&TriKey(tri_to_ordered([v[0],v[1],v[2]])))}).collect()
}
pub fn face_keys_to_face_indices(mesh:&Mesh,keys:&[TriKey])->Vec<Option<i32>>{
    keys.iter().map(|k|(0..mesh.faces_num()).find(|&i|{let v=mesh.face(i);v.len()==3&&tri_to_ordered([v[0],v[1],v[2]])==k.0}).map(|i|i as i32)).collect()
}
/// `None` when every selected face is already a triangle (upstream contract).
pub fn mesh_triangulate(src:&Mesh,selection:&[i32],ngon_mode:TriangulateNGonMode,quad_mode:TriangulateQuadMode)->Option<Mesh>{
    let sel:HashSet<i32>=selection.iter().cloned().collect();
    if selection.iter().all(|&f|src.face(f as usize).len()==3){return None;}
    let mut dst=Mesh{positions:src.positions.clone(),face_offsets:vec![0],..Default::default()};
    copy_loose_vert_hint(src,&mut dst);
    let(mut corner_src,mut face_src)=(Vec::new(),Vec::new());
    for f in 0..src.faces_num(){
        let verts=src.face(f); let start=src.face_offsets[f];
        let emit=|dst:&mut Mesh,corner_src:&mut Vec<i32>,face_src:&mut Vec<i32>,tris:Vec<[i32;3]>|{
            for t in tris{for c in t{dst.corner_verts.push(src.corner_verts[c as usize]);corner_src.push(c);}
                dst.face_offsets.push(dst.corner_verts.len()as i32);face_src.push(f as i32);}
        };
        if !sel.contains(&(f as i32))||verts.len()==3{
            dst.corner_verts.extend_from_slice(verts);corner_src.extend(start..start+verts.len()as i32);
            dst.face_offsets.push(dst.corner_verts.len()as i32);face_src.push(f as i32);
        }else if verts.len()==4{
            let dirs=calc_quad_directions(&src.positions,&[start],&src.corner_verts,quad_mode);
            emit(&mut dst,&mut corner_src,&mut face_src,quad_corner_tris(&[start],&dirs));
        }else{
            emit(&mut dst,&mut corner_src,&mut face_src,
                 ngon_corner_tris(&src.positions,start,verts,ngon_mode==TriangulateNGonMode::Beauty));
        }
    }
    for(name,data)in&src.corner_attrs{dst.corner_attrs.push((name.clone(),corner_src.iter().map(|&c|data[c as usize]).collect()));}
    for(name,data)in&src.face_attrs{dst.face_attrs.push((name.clone(),face_src.iter().map(|&f|data[f as usize]).collect()));}
    Some(dst)
}
#[cfg(test)] mod tests{use super::*;
    fn quad()->Mesh{Mesh{positions:vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]],corner_verts:vec![0,1,2,3],face_offsets:vec![0,4],..Default::default()}}
    #[test]fn fixed_quad(){let o=mesh_triangulate(&quad(),&[0],TriangulateNGonMode::EarClip,TriangulateQuadMode::Fixed).unwrap();
        assert_eq!(o.faces_num(),2);assert_eq!(o.face(0),&[2,0,1]);}
    #[test]fn pentagon_noop_concave(){
        let mut m=quad();m.positions.push([0.5,1.5,0.]);m.corner_verts=vec![0,1,2,4,3];m.face_offsets=vec![0,5];
        assert_eq!(mesh_triangulate(&m,&[0],TriangulateNGonMode::Beauty,TriangulateQuadMode::Beauty).unwrap().faces_num(),3);
        let pos=vec![[0.,0.,0.],[2.,0.,0.],[3.,1.,0.],[2.,2.,0.],[0.,2.,0.],[1.,1.,0.]];
        assert_eq!(ngon_corner_tris(&pos,0,&[0,1,2,3,4,5],false).len(),4);}
}
