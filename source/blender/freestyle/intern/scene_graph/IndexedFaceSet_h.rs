//! Freestyle scene graph: IndexedFaceSet header.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/IndexedFaceSet.h";
pub const ORIGINAL_LINES: u32 = 298;
pub const STATUS: &str = "written";


pub type Vec3r = [f64; 3];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BBox { pub min: Vec3r, pub max: Vec3r }
impl Default for BBox { fn default() -> Self { Self { min: [f64::INFINITY;3], max: [f64::NEG_INFINITY;3] } } }
impl BBox {
    pub fn new(min: Vec3r, max: Vec3r) -> Self { Self { min, max } }
    pub fn is_empty(&self) -> bool { (0..3).any(|i| self.min[i] > self.max[i]) }
    pub fn add_point(&mut self, p: Vec3r) { for i in 0..3 { self.min[i]=self.min[i].min(p[i]); self.max[i]=self.max[i].max(p[i]); } }
    pub fn add_box(&mut self, o: &BBox) { if !o.is_empty() { self.add_point(o.min); self.add_point(o.max); } }
    pub fn center(&self) -> Vec3r { std::array::from_fn(|i| (self.min[i]+self.max[i])*0.5) }
    pub fn size(&self) -> Vec3r { std::array::from_fn(|i| (self.max[i]-self.min[i]).max(0.0)) }
}
pub fn bbox_of(points: &[Vec3r]) -> BBox { let mut b=BBox::default(); for p in points { b.add_point(*p); } b }

pub trait SceneVisitor { fn visit(&mut self, kind: &str) { let _ = kind; } }
#[derive(Default)] pub struct RecordingVisitor { pub visited: Vec<String> }
impl SceneVisitor for RecordingVisitor { fn visit(&mut self, kind: &str) { self.visited.push(kind.to_string()); } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrsMaterial { pub line:[f32;4], pub diffuse:[f32;4], pub specular:[f32;4], pub ambient:[f32;4], pub emission:[f32;4], pub shininess:f32, pub priority:i32 }
impl Default for FrsMaterial { fn default()->Self{ Self{line:[0.0,0.0,0.0,1.0],diffuse:[0.8,0.8,0.8,1.0],specular:[0.0,0.0,0.0,1.0],ambient:[0.2,0.2,0.2,1.0],emission:[0.0,0.0,0.0,1.0],shininess:0.0,priority:0} } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrianglesStyle { #[default] TriangleStrip, TriangleFan, Triangles }
pub type FaceEdgeMark = u8;
pub const FACE_MARK: FaceEdgeMark = 1<<0;
pub const EDGE_MARK_V1V2: FaceEdgeMark = 1<<1;
pub const EDGE_MARK_V2V3: FaceEdgeMark = 1<<2;
pub const EDGE_MARK_V3V1: FaceEdgeMark = 1<<3;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IndexedFaceSet {
    pub vertices: Vec<Vec3r>, pub normals: Vec<Vec3r>, pub tex_coords: Vec<[f32;2]>,
    pub materials: Vec<FrsMaterial>, pub vertex_indices: Vec<u32>, pub normal_indices: Vec<u32>,
    pub material_indices: Vec<u32>, pub tex_coord_indices: Vec<u32>,
    pub num_vertex_per_face: Vec<u32>, pub face_styles: Vec<TrianglesStyle>, pub face_edge_marks: Vec<FaceEdgeMark>,
    pub bbox: BBox, pub id: u64, pub name: String,
}
impl IndexedFaceSet {
    pub fn new() -> Self { Self::default() }
    #[allow(clippy::too_many_arguments)]
    pub fn from_arrays(vertices:Vec<Vec3r>,normals:Vec<Vec3r>,tex_coords:Vec<[f32;2]>,materials:Vec<FrsMaterial>,vertex_indices:Vec<u32>,normal_indices:Vec<u32>,material_indices:Vec<u32>,tex_coord_indices:Vec<u32>,num_vertex_per_face:Vec<u32>,face_styles:Vec<TrianglesStyle>,face_edge_marks:Vec<FaceEdgeMark>)->Self{
        let mut s=Self{vertices,normals,tex_coords,materials,vertex_indices,normal_indices,material_indices,tex_coord_indices,num_vertex_per_face,face_styles,face_edge_marks,..Default::default()}; s.compute_bbox(); s }
    pub fn vsize(&self)->usize{self.vertices.len()*3} pub fn vertices_flat(&self)->Vec<f32>{self.vertices.iter().flat_map(|v|v.iter().map(|x|*x as f32)).collect()}
    pub fn num_faces(&self)->usize{self.num_vertex_per_face.len()}
    pub fn compute_bbox(&mut self){ self.bbox=bbox_of(&self.vertices); }
    pub fn accept<V:SceneVisitor>(&self,v:&mut V){ v.visit("IndexedFaceSet"); }
    /// Expand indexed faces (strip/fan/plain) into triangles of vertex indices.
    pub fn triangles(&self)->Vec<[u32;3]>{
        let mut out=Vec::new(); let mut off=0usize;
        for (f,&n) in self.num_vertex_per_face.iter().enumerate(){
            let idx=&self.vertex_indices[off..(off+n as usize).min(self.vertex_indices.len())]; off+=n as usize;
            if idx.len()<3 { continue; }
            match self.face_styles.get(f).copied().unwrap_or_default() {
                TrianglesStyle::Triangles=>{ for t in idx.chunks_exact(3){out.push([t[0],t[1],t[2]]);} }
                TrianglesStyle::TriangleFan=>{ for i in 1..idx.len()-1{out.push([idx[0],idx[i],idx[i+1]]);} }
                TrianglesStyle::TriangleStrip=>{ for i in 0..idx.len()-2{ if i%2==0{out.push([idx[i],idx[i+1],idx[i+2]]);}else{out.push([idx[i+1],idx[i],idx[i+2]]);} } }
            }
        } out }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut s=IndexedFaceSet::new(); s.vertices=vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]]; s.vertex_indices=vec![0,1,2]; s.num_vertex_per_face=vec![3]; s.face_styles=vec![TrianglesStyle::Triangles]; s.compute_bbox(); assert_eq!(s.triangles(),vec![[0,1,2]]); assert_eq!(s.bbox.max,[1.0,1.0,0.0]); assert_eq!(FACE_MARK,1); }
}
