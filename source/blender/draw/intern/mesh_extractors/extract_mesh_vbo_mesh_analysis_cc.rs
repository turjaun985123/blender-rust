// Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_mesh_analysis.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_mesh_analysis.cc";
pub const ORIGINAL_LINES: u32 = 594;
pub const STATUS: &str = "written-partial: BVH raycast/overlap queries are caller-supplied stand-ins";

use std::collections::HashMap;
pub type Float3=[f32;3];
pub type Float4x4=[[f32;4];4];
pub const SCE_STATVIS_OVERHANG:i32=0;
pub const SCE_STATVIS_THICKNESS:i32=1;
pub const SCE_STATVIS_INTERSECT:i32=2;
pub const SCE_STATVIS_DISTORT:i32=3;
pub const SCE_STATVIS_SHARP:i32=4;
pub const OB_POSX:i32=0; pub const OB_POSY:i32=1; pub const OB_POSZ:i32=2;
pub const OB_NEGX:i32=3; pub const OB_NEGY:i32=4; pub const OB_NEGZ:i32=5;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct MeshStatVis{
    pub statvis_type:i32,
    pub overhang_min:f32,pub overhang_max:f32,pub overhang_axis:i32,
    pub thickness_min:f32,pub thickness_max:f32,pub thickness_samples:i32,
    pub distort_min:f32,pub distort_max:f32,
    pub sharp_min:f32,pub sharp_max:f32,
}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub values:Vec<f32>}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub corners_num:usize,pub faces_num:usize,pub verts_num:usize,
    pub corner_tris_num:usize,
    pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,
    pub vert_positions:Vec<Float3>,pub face_normals:Vec<Float3>,
    pub statvis:MeshStatVis,
    pub bm_faces:Vec<BmFace>,
    /// Caller-supplied BVH results.
    pub thickness_face_dists:Vec<f32>,
    pub intersect_faces:Vec<usize>,
}
#[derive(Clone,Debug,Default)]
pub struct BmFace{pub corners:Vec<usize>,pub normal:Float3,
    pub corner_positions:Vec<Float3>,pub corner_verts:Vec<usize>}

pub fn axis_from_enum_v3(axis:i32)->Float3{
    let mut v=[0.0;3];
    if axis<3{v[axis as usize]=1.0;}else{v[(axis-3) as usize]=-1.0;}
    v
}
pub fn overhang_remap(mut fac:f32,min:f32,max:f32,minmax_irange:f32)->f32{
    if fac<min{fac=1.0;}
    else if fac>max{fac=-1.0;}
    else{
        fac=(fac-min)*minmax_irange;
        fac=(1.0-fac).clamp(0.0,1.0);
    }
    fac
}
fn normalize(v:Float3)->Float3{
    let l=(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();
    if l==0.0{[0.0;3]}else{[v[0]/l,v[1]/l,v[2]/l]}}
fn angle_normalized(a:Float3,b:Float3)->f32{
    (a[0]*b[0]+a[1]*b[1]+a[2]*b[2]).clamp(-1.0,1.0).acos()}
fn mul_transposed_mat3_m4_v3(m:&Float4x4,v:Float3)->Float3{
    [m[0][0]*v[0]+m[0][1]*v[1]+m[0][2]*v[2],
     m[1][0]*v[0]+m[1][1]*v[1]+m[1][2]*v[2],
     m[2][0]*v[0]+m[2][1]*v[1]+m[2][2]*v[2]]
}
pub fn statvis_calc_overhang(mr:&MeshRenderData,object_to_world:&Float4x4,out:&mut [f32]){
    let statvis=&mr.statvis;
    let min=statvis.overhang_min/std::f32::consts::PI;
    let max=statvis.overhang_max/std::f32::consts::PI;
    assert!(min<=max);
    let dir=normalize(mul_transposed_mat3_m4_v3(object_to_world,
        axis_from_enum_v3(statvis.overhang_axis)));
    let irange=1.0/(max-min);
    if mr.extract_type==Some(MeshExtractType::BMesh){
        for face in &mr.bm_faces{
            let fac=overhang_remap(
                angle_normalized(face.normal,dir)/std::f32::consts::PI,min,max,irange);
            for &corner in &face.corners{out[corner]=fac;}
        }
    } else {
        for face in 0..mr.faces_num{
            let fac=overhang_remap(
                angle_normalized(mr.face_normals[face],dir)/std::f32::consts::PI,
                min,max,irange);
            let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
            for corner in range{out[corner]=fac;}
        }
    }
}
pub fn uv_from_jitter_v2(uv:&mut [f32;2]){
    uv[0]+=0.5; uv[1]+=0.5;
    if uv[0]+uv[1]>1.0{uv[0]=1.0-uv[0];uv[1]=1.0-uv[1];}
    uv[0]=uv[0].clamp(0.0,1.0); uv[1]=uv[1].clamp(0.0,1.0);
}
pub fn thickness_remap(mut fac:f32,min:f32,max:f32,minmax_irange:f32)->f32{
    if fac<max{
        fac=(fac-min)*minmax_irange;
        fac=(1.0-fac).clamp(0.0,1.0);
    } else {fac=-1.0;}
    fac
}
pub fn mat4_to_scale(m:&Float4x4)->f32{
    let s=|c:usize|(m[c][0]*m[c][0]+m[c][1]*m[c][1]+m[c][2]*m[c][2]).sqrt();
    (s(0)+s(1)+s(2))/3.0
}
pub fn statvis_calc_thickness(mr:&MeshRenderData,object_to_world:&Float4x4,out:&mut [f32]){
    let statvis=&mr.statvis;
    assert!(statvis.thickness_samples<=32);
    let scale=1.0/mat4_to_scale(object_to_world);
    let min=statvis.thickness_min*scale;
    let max=statvis.thickness_max*scale;
    assert!(min<=max);
    let irange=1.0/(max-min);
    if mr.extract_type!=Some(MeshExtractType::BMesh) && mr.faces_num==0{return;}
    // Face distances come from the caller's BVH raycasts (samples, epsilon
    // offset and angle correction applied there).
    for face in 0..mr.faces_num{
        let dist=mr.thickness_face_dists.get(face).copied().unwrap_or(max);
        let fac=thickness_remap(dist,min,max,irange);
        if mr.extract_type==Some(MeshExtractType::BMesh){
            if let Some(bm_face)=mr.bm_faces.get(face){
                for &corner in &bm_face.corners{out[corner]=fac;}
            }
        } else {
            let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
            for corner in range{out[corner]=fac;}
        }
    }
}
pub fn statvis_calc_intersect(mr:&MeshRenderData,out:&mut [f32]){
    for v in out.iter_mut(){*v=-1.0;}
    for &face in &mr.intersect_faces{
        if mr.extract_type==Some(MeshExtractType::BMesh){
            if let Some(bm_face)=mr.bm_faces.get(face){
                for &corner in &bm_face.corners{out[corner]=1.0;}
            }
        } else if face<mr.faces_num{
            let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
            for corner in range{out[corner]=1.0;}
        }
    }
}
/// Triangle-triangle overlap test predicate inputs, mirroring the BVH
/// callback's shared-vertex rules.
pub fn bvh_overlap_accept(verts_shared:usize,intersects:bool,
                          segment_len_squared:f32,epsilon:f32)->bool{
    if verts_shared>=2{return false;}
    intersects && (verts_shared==0 || segment_len_squared>epsilon)
}
pub fn distort_remap(mut fac:f32,min:f32,_max:f32,minmax_irange:f32)->f32{
    if fac>=min{
        fac=((fac-min)*minmax_irange).clamp(0.0,1.0);
    } else {fac=-1.0;}
    fac
}
fn normal_tri(a:Float3,b:Float3,c:Float3)->Float3{
    let u=[b[0]-a[0],b[1]-a[1],b[2]-a[2]];
    let v=[c[0]-a[0],c[1]-a[1],c[2]-a[2]];
    normalize([u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]])
}
pub fn statvis_calc_distort(mr:&MeshRenderData,out:&mut [f32]){
    let statvis=&mr.statvis;
    let irange=1.0/(statvis.distort_max-statvis.distort_min);
    if mr.extract_type==Some(MeshExtractType::BMesh){
        for face in &mr.bm_faces{
            let mut fac:f32=-1.0;
            if face.corners.len()>3{
                fac=0.0;
                let n=face.corners.len();
                for i in 0..n{
                    let prev=face.corner_positions[(i+n-1)%n];
                    let curr=face.corner_positions[i];
                    let next=face.corner_positions[(i+1)%n];
                    let mut no_corner=normal_tri(prev,curr,next);
                    if face.normal[0]*no_corner[0]+face.normal[1]*no_corner[1]
                        +face.normal[2]*no_corner[2]<0.0{
                        no_corner=[-no_corner[0],-no_corner[1],-no_corner[2]];
                    }
                    fac=fac.max(angle_normalized(face.normal,no_corner));
                }
                fac*=2.0;
            }
            let fac=distort_remap(fac,statvis.distort_min,statvis.distort_max,irange);
            for &corner in &face.corners{out[corner]=fac;}
        }
    } else {
        for face in 0..mr.faces_num{
            let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
            let mut fac:f32=-1.0;
            if range.len()>3{
                fac=0.0;
                let f_no=mr.face_normals[face];
                for corner in range.clone().skip(1){
                    let prev=if corner==range.start{range.end-1}else{corner-1};
                    let next=if corner+1>=range.end{range.start}else{corner+1};
                    let mut no_corner=normal_tri(
                        mr.vert_positions[mr.corner_verts[prev] as usize],
                        mr.vert_positions[mr.corner_verts[corner] as usize],
                        mr.vert_positions[mr.corner_verts[next] as usize]);
                    if f_no[0]*no_corner[0]+f_no[1]*no_corner[1]
                        +f_no[2]*no_corner[2]<0.0{
                        no_corner=[-no_corner[0],-no_corner[1],-no_corner[2]];
                    }
                    fac=fac.max(angle_normalized(f_no,no_corner));
                }
                fac*=2.0;
            }
            let fac=distort_remap(fac,statvis.distort_min,statvis.distort_max,irange);
            for corner in range{out[corner]=fac;}
        }
    }
}
pub fn sharp_remap(mut fac:f32,min:f32,_max:f32,minmax_irange:f32)->f32{
    if fac>min{
        fac=((fac-min)*minmax_irange).clamp(0.0,1.0);
    } else {fac=-1.0;}
    fac
}
fn is_edge_convex(p1:Float3,p2:Float3,n1:Float3,n2:Float3)->bool{
    // Convex when the second face normal points away from the first face.
    let edge=[p2[0]-p1[0],p2[1]-p1[1],p2[2]-p1[2]];
    let cross=[n1[1]*edge[2]-n1[2]*edge[1],
               n1[2]*edge[0]-n1[0]*edge[2],
               n1[0]*edge[1]-n1[1]*edge[0]];
    cross[0]*n2[0]+cross[1]*n2[1]+cross[2]*n2[2]>=0.0
}
pub fn statvis_calc_sharp(mr:&MeshRenderData,out:&mut [f32]){
    let statvis=&mr.statvis;
    let irange=1.0/(statvis.sharp_max-statvis.sharp_min);
    let mut vert_angles=vec![-std::f32::consts::PI;mr.verts_num];
    if mr.extract_type==Some(MeshExtractType::BMesh){
        // Edge face angles derived from adjacent BMesh faces.
        let mut edge_faces:HashMap<(usize,usize),Vec<usize>>=HashMap::new();
        for (fi,face) in mr.bm_faces.iter().enumerate(){
            let n=face.corner_verts.len();
            for i in 0..n{
                let a=face.corner_verts[i]; let b=face.corner_verts[(i+1)%n];
                edge_faces.entry((a.min(b),a.max(b))).or_default().push(fi);
            }
        }
        for ((a,b),faces) in &edge_faces{
            let angle=if faces.len()==2{
                angle_normalized(mr.bm_faces[faces[0]].normal,
                                 mr.bm_faces[faces[1]].normal)
            } else {std::f32::consts::FRAC_PI_2};
            vert_angles[*a]=vert_angles[*a].max(angle);
            vert_angles[*b]=vert_angles[*b].max(angle);
        }
        for face in &mr.bm_faces{
            for (i,&corner) in face.corners.iter().enumerate(){
                out[corner]=sharp_remap(vert_angles[face.corner_verts[i]],
                    statvis.sharp_min,statvis.sharp_max,irange);
            }
        }
    } else {
        let mut eh:HashMap<(i32,i32),i32>=HashMap::new();
        for face in 0..mr.faces_num{
            let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
            for corner in range.clone(){
                let vert_curr=mr.corner_verts[corner];
                let next=if corner+1>=range.end{range.start}else{corner+1};
                let vert_next=mr.corner_verts[next];
                let key=(vert_curr.min(vert_next),vert_curr.max(vert_next));
                let mut angle=0.0;
                match eh.get(&key).copied(){
                    None=>{eh.insert(key,face as i32);}
                    Some(-1)=>{angle=std::f32::consts::FRAC_PI_2;}
                    Some(other)=>{
                        let f1=mr.face_normals[face];
                        let f2=mr.face_normals[other as usize];
                        angle=angle_normalized(f1,f2);
                        if !is_edge_convex(mr.vert_positions[vert_curr as usize],
                                           mr.vert_positions[vert_next as usize],f1,f2){
                            angle=-angle;
                        }
                        eh.insert(key,-1);
                    }
                }
                vert_angles[vert_curr as usize]=
                    vert_angles[vert_curr as usize].max(angle);
                vert_angles[vert_next as usize]=
                    vert_angles[vert_next as usize].max(angle);
            }
        }
        for (a,b) in eh.keys(){
            let angle=std::f32::consts::FRAC_PI_2;
            vert_angles[*a as usize]=vert_angles[*a as usize].max(angle);
            vert_angles[*b as usize]=vert_angles[*b as usize].max(angle);
        }
        for corner in 0..mr.corners_num{
            let vert=mr.corner_verts[corner] as usize;
            out[corner]=sharp_remap(vert_angles[vert],
                statvis.sharp_min,statvis.sharp_max,irange);
        }
    }
}
pub fn extract_mesh_analysis(mr:&MeshRenderData,object_to_world:&Float4x4)->VertBuf{
    let mut vbo=VertBuf{name:"weight".into(),values:vec![0.0;mr.corners_num]};
    match mr.statvis.statvis_type{
        SCE_STATVIS_OVERHANG=>statvis_calc_overhang(mr,object_to_world,&mut vbo.values),
        SCE_STATVIS_THICKNESS=>statvis_calc_thickness(mr,object_to_world,&mut vbo.values),
        SCE_STATVIS_INTERSECT=>statvis_calc_intersect(mr,&mut vbo.values),
        SCE_STATVIS_DISTORT=>statvis_calc_distort(mr,&mut vbo.values),
        SCE_STATVIS_SHARP=>statvis_calc_sharp(mr,&mut vbo.values),
        _=>{}
    }
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    fn identity()->Float4x4{[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                            [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]}
    #[test] fn overhang_up_face(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            corners_num:3,faces_num:1,face_offsets:vec![0,3],
            face_normals:vec![[0.0,0.0,1.0]],
            statvis:MeshStatVis{statvis_type:SCE_STATVIS_OVERHANG,
                overhang_min:0.0,overhang_max:std::f32::consts::PI,
                overhang_axis:OB_POSZ,..Default::default()},
            ..Default::default()};
        let vbo=extract_mesh_analysis(&mr,&identity());
        assert!((vbo.values[0]-1.0).abs()<1e-6);
    }
    #[test] fn intersect_marks_face(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            corners_num:6,faces_num:2,face_offsets:vec![0,3,6],
            intersect_faces:vec![1],
            statvis:MeshStatVis{statvis_type:SCE_STATVIS_INTERSECT,..Default::default()},
            ..Default::default()};
        let vbo=extract_mesh_analysis(&mr,&identity());
        assert_eq!(vbo.values,vec![-1.0,-1.0,-1.0,1.0,1.0,1.0]);
    }
    #[test] fn remaps(){
        assert_eq!(thickness_remap(2.0,0.0,1.0,1.0),-1.0);
        assert_eq!(distort_remap(-1.0,0.0,1.0,1.0),-1.0);
        assert_eq!(sharp_remap(0.0,0.0,1.0,1.0),-1.0);
    }
}
