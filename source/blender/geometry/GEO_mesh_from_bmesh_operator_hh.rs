//! Create a mesh by applying a BMesh-style operator.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_from_bmesh_operator.hh";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written-partial: BMesh operator execution replaced by declarative operator application on stand-in mesh";

pub type Vec2 = [f32; 2]; pub type Vec3 = [f32; 3];
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn length(a: Vec3) -> f32 { dot(a,a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 { let l=length(a); if l>1e-12 { scale(a,1.0/l) } else { [0.0,0.0,1.0] } }
pub fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(a, scale(sub(b,a), t)) }
/// Stand-in curves: flat points plus per-curve offsets (len = curves+1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curves { pub positions: Vec<Vec3>, pub offsets: Vec<usize>, pub cyclic: Vec<bool>, pub radius: Vec<f32> }
impl Curves {
    pub fn new(curves: Vec<Vec<Vec3>>) -> Self { let mut c=Curves::default(); c.offsets.push(0);
        for pts in curves { c.radius.extend(std::iter::repeat(0.01).take(pts.len())); c.positions.extend(pts); c.offsets.push(c.positions.len()); c.cyclic.push(false); } c }
    pub fn curves_num(&self) -> usize { self.cyclic.len() }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn range(&self, i: usize) -> std::ops::Range<usize> { self.offsets[i]..self.offsets[i+1] }
    pub fn curve(&self, i: usize) -> &[Vec3] { &self.positions[self.range(i)] }
}

#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh { pub positions:Vec<Vec3>, pub edges:Vec<[usize;2]>, pub faces:Vec<Vec<usize>> }
impl Mesh { pub fn verts_num(&self)->usize{self.positions.len()} pub fn edges_num(&self)->usize{self.edges.len()} pub fn faces_num(&self)->usize{self.faces.len()} }

#[derive(Clone,Debug,PartialEq)]
pub enum BMeshOperator {
    CreateCube { size:f32 }, CreateGrid { x_segments:usize, y_segments:usize, size:f32 },
    CreateCircle { segments:usize, radius:f32 }, CreateIcosphere { subdivisions:usize, radius:f32 },
    Translate { offset:Vec3 }, Scale { factor:Vec3 },
}
pub fn apply_transform(mesh:&mut Mesh, m:&[f32;16]) {
    for p in &mut mesh.positions { *p=[m[0]*p[0]+m[4]*p[1]+m[8]*p[2]+m[12],
        m[1]*p[0]+m[5]*p[1]+m[9]*p[2]+m[13], m[2]*p[0]+m[6]*p[1]+m[10]*p[2]+m[14]]; }
}
pub fn create_mesh_from_bmesh_operator(op:&BMeshOperator, transform:&[f32;16]) -> Mesh {
    let mut mesh=match op {
        BMeshOperator::CreateCube{size}=>{ let s=size/2.0;
            let v=[[-s,-s,-s],[s,-s,-s],[s,s,-s],[-s,s,-s],[-s,-s,s],[s,-s,s],[s,s,s],[-s,s,s]];
            Mesh{positions:v.to_vec(),edges:vec![[0,1],[1,2],[2,3],[3,0],[4,5],[5,6],[6,7],[7,4],[0,4],[1,5],[2,6],[3,7]],
                faces:vec![vec![0,3,2,1],vec![4,5,6,7],vec![0,1,5,4],vec![1,2,6,5],vec![2,3,7,6],vec![3,0,4,7]]} }
        BMeshOperator::CreateGrid{x_segments,y_segments,size}=>{
            let (xs,ys)=((*x_segments).max(1),(*y_segments).max(1)); let mut m=Mesh::default();
            for y in 0..=ys { for x in 0..=xs {
                m.positions.push([(x as f32/xs as f32-0.5)*size,(y as f32/ys as f32-0.5)*size,0.0]); } }
            for y in 0..ys { for x in 0..xs { let a=y*(xs+1)+x;
                m.faces.push(vec![a,a+1,a+xs+2,a+xs+1]); } } m }
        BMeshOperator::CreateCircle{segments,radius}=>{ let n=(*segments).max(3);
            Mesh{positions:(0..n).map(|i| { let a=i as f32/n as f32*std::f32::consts::TAU;
                    [radius*a.cos(),radius*a.sin(),0.0] }).collect(),
                edges:(0..n).map(|i| [i,(i+1)%n]).collect(),faces:vec![(0..n).collect()]} }
        BMeshOperator::CreateIcosphere{subdivisions,radius}=>{
            // Icosahedron, subdivided by midpoint splitting.
            let t=(1.0+5.0f32.sqrt())/2.0;
            let mut pos:Vec<Vec3>=[[-1.,t,0.],[1.,t,0.],[-1.,-t,0.],[1.,-t,0.],[0.,-1.,t],[0.,1.,t],
                [0.,-1.,-t],[0.,1.,-t],[t,0.,-1.],[t,0.,1.],[-t,0.,-1.],[-t,0.,1.]]
                .iter().map(|p| scale(normalize(*p),*radius)).collect();
            let mut faces:Vec<Vec<usize>>=vec![vec![0,11,5],vec![0,5,1],vec![0,1,7],vec![0,7,10],vec![0,10,11],
                vec![1,5,9],vec![5,11,4],vec![11,10,2],vec![10,7,6],vec![7,1,8],vec![3,9,4],vec![3,4,2],
                vec![3,2,6],vec![3,6,8],vec![3,8,9],vec![4,9,5],vec![2,4,11],vec![6,2,10],vec![8,6,7],vec![9,8,1]];
            for _ in 0..*subdivisions { let mut cache=std::collections::HashMap::new(); let mut new_faces=Vec::new();
                let mut mid=|a:usize,b:usize,pos:&mut Vec<Vec3>,cache:&mut std::collections::HashMap<(usize,usize),usize>| {
                    let key=(a.min(b),a.max(b)); *cache.entry(key).or_insert_with(|| {
                        pos.push(scale(normalize(lerp(pos[a],pos[b],0.5)),*radius)); pos.len()-1 }) };
                for f in &faces { let ab=mid(f[0],f[1],&mut pos,&mut cache);
                    let bc=mid(f[1],f[2],&mut pos,&mut cache); let ca=mid(f[2],f[0],&mut pos,&mut cache);
                    new_faces.extend([vec![f[0],ab,ca],vec![f[1],bc,ab],vec![f[2],ca,bc],vec![ab,bc,ca]]); }
                faces=new_faces; }
            Mesh{positions:pos,edges:vec![],faces} }
        BMeshOperator::Translate{..}|BMeshOperator::Scale{..}=>Mesh::default(),
    };
    apply_transform(&mut mesh,transform); mesh
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn cube() { let mut id=[0.0;16]; id[0]=1.;id[5]=1.;id[10]=1.;id[15]=1.;
        let m=create_mesh_from_bmesh_operator(&BMeshOperator::CreateCube{size:2.0},&id);
        assert_eq!(m.positions.len(),8); assert_eq!(m.faces.len(),6); }
}
