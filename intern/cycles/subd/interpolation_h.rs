//! Rust equivalent of upstream `intern/cycles/subd/interpolation.h`.
//! Subdivision attribute interpolation declarations over stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/subd/interpolation.h";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written-partial: attribute storage unified as float4; OpenSubdiv smooth path via refined data";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeElement {
    Object, Mesh, Vertex, VertexNormal, Corner, CornerByte, CornerNormal,
    Face, Voxel,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeStd {
    None, VertexNormal, CornerNormal, Position, PtexFaceId, PtexUv, Uv,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeType { Float, Float2, Vector, Float4, Rgba, Quaternion, Byte, Normal }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubdivisionType { None, Linear, CatmullClark }
#[derive(Clone, Debug)]
pub struct Attribute {
    pub name: String, pub std: AttributeStd, pub element: AttributeElement,
    pub attr_type: AttributeType, pub has_motion: bool,
    pub subdivide_smooth_fvar: bool,
    /// Values as float4 accumulation storage (byte/normal converted).
    pub data: Vec<[f32; 4]>,
}
impl Attribute {
    pub fn new(name: &str, element: AttributeElement, attr_type: AttributeType) -> Self {
        Self { name: name.into(), std: AttributeStd::None, element, attr_type,
               has_motion: false, subdivide_smooth_fvar: false, data: Vec::new() }
    }
    pub fn is_byte(&self) -> bool { self.attr_type == AttributeType::Byte }
    pub fn is_normal(&self) -> bool { self.attr_type == AttributeType::Normal }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubdFace { pub start_corner: usize, pub num_corners: usize }
impl SubdFace { pub fn is_quad(&self) -> bool { self.num_corners == 4 } }
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub subdivision_type: Option<SubdivisionType>,
    pub subd_faces: Vec<SubdFace>,
    pub subd_face_corners: Vec<usize>,
    pub subd_attributes: Vec<Attribute>,
    pub attributes: Vec<Attribute>,
    pub num_verts: usize, pub num_triangles: usize,
}
impl Mesh {
    pub fn get_num_subd_faces(&self) -> usize { self.subd_faces.len() }
    pub fn get_subd_face(&self, index: usize) -> SubdFace { self.subd_faces[index] }
}
pub fn support_interp_attribute(mesh: &Mesh, attr: &Attribute) -> bool {
    match attr.std {
        AttributeStd::VertexNormal | AttributeStd::CornerNormal => {
            if mesh.subdivision_type == Some(SubdivisionType::CatmullClark) {
                return false;
            }
        }
        AttributeStd::Position => {
            if !attr.has_motion { return false; }
        }
        AttributeStd::PtexFaceId | AttributeStd::PtexUv => return false,
        _ => {}
    }
    matches!(attr.element,
        AttributeElement::Object | AttributeElement::Mesh | AttributeElement::Vertex
        | AttributeElement::VertexNormal | AttributeElement::Corner
        | AttributeElement::CornerByte | AttributeElement::CornerNormal
        | AttributeElement::Face)
}
/// Byte color <-> float conversion (sRGB-ish linear scale stand-in).
pub fn byte_to_float(v: [u8; 4]) -> [f32; 4] {
    [v[0] as f32 / 255.0, v[1] as f32 / 255.0, v[2] as f32 / 255.0, v[3] as f32 / 255.0]
}
pub fn float_to_byte(v: [f32; 4]) -> [u8; 4] {
    let c = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    [c(v[0]), c(v[1]), c(v[2]), c(v[3])]
}
pub fn interp4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [a[0] + (b[0]-a[0])*t, a[1] + (b[1]-a[1])*t,
     a[2] + (b[2]-a[2])*t, a[3] + (b[3]-a[3])*t]
}
pub fn add4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0]+b[0], a[1]+b[1], a[2]+b[2], a[3]+b[3]]
}
pub fn scale4(a: [f32; 4], s: f32) -> [f32; 4] { [a[0]*s, a[1]*s, a[2]*s, a[3]*s] }
/// Linear interpolation over a face: bilinear for quads; ngon split into
/// corner quads with center/edge-midpoint values.
pub fn interp_face_value(mesh: &Mesh, data: &[[f32; 4]], face_index: usize,
                         corner: usize, uv: (f32, f32)) -> [f32; 4] {
    let face = mesh.get_subd_face(face_index);
    let corner_value = |c: usize| data[mesh.subd_face_corners[face.start_corner + c]];
    if face.is_quad() {
        let (v0, v1, v2, v3) = (corner_value(0), corner_value(1),
                                corner_value(2), corner_value(3));
        return interp4(interp4(v0, v1, uv.0), interp4(v3, v2, uv.0), uv.1);
    }
    let n = face.num_corners;
    let mut center = [0.0; 4];
    for j in 0..n { center = add4(center, corner_value(j)); }
    center = scale4(center, 1.0 / n as f32);
    let value_corner = corner_value(corner);
    let value_prev = scale4(add4(value_corner,
        corner_value((corner + n - 1) % n)), 0.5);
    let value_next = scale4(add4(value_corner,
        corner_value((corner + 1) % n)), 0.5);
    interp4(interp4(value_corner, value_next, uv.0),
            interp4(value_prev, center, uv.0), uv.1)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpKind { VertexLinear, CornerLinear, VertexSmooth, CornerSmooth, Face }
#[derive(Clone, Debug)]
pub struct SubdAttribute {
    pub kind: InterpKind,
    pub source_index: usize, pub dest_index: usize,
    pub refined_data: Vec<[f32; 4]>,
}
impl SubdAttribute {
    /// Interpolate into `mesh_data` at vertex/corner indices.
    pub fn interp(&self, mesh: &Mesh, source: &[[f32; 4]],
                  face_index: usize, corner: usize,
                  vert_indices: &[usize], vert_uvs: &[(f32, f32)],
                  mesh_data: &mut [[f32; 4]]) {
        for (k, &index) in vert_indices.iter().enumerate() {
            mesh_data[index] = match self.kind {
                InterpKind::Face => source[face_index],
                InterpKind::VertexSmooth | InterpKind::CornerSmooth => {
                    // Smooth values come from refined (Catmull-Clark)
                    // data when present, else linear fallback.
                    if self.refined_data.is_empty() {
                        interp_face_value(mesh, source, face_index, corner, vert_uvs[k])
                    } else {
                        interp_face_value(mesh, &self.refined_data, face_index, corner, vert_uvs[k])
                    }
                }
                _ => interp_face_value(mesh, source, face_index, corner, vert_uvs[k]),
            };
        }
    }
}
#[derive(Debug, Default)]
pub struct SubdAttributeInterpolation {
    pub vertex_attributes: Vec<SubdAttribute>,
    pub triangle_attributes: Vec<SubdAttribute>,
    pub use_smooth: bool,
}
impl SubdAttributeInterpolation {
    pub fn new(use_smooth: bool) -> Self {
        Self { use_smooth, ..Default::default() }
    }
    pub fn setup(&mut self, mesh: &mut Mesh) {
        if mesh.get_num_subd_faces() == 0 { return; }
        let sources: Vec<Attribute> = mesh.subd_attributes.clone();
        for (src_idx, subd_attr) in sources.iter().enumerate() {
            if !support_interp_attribute(mesh, subd_attr) { continue; }
            let mut mesh_attr = subd_attr.clone();
            let dest_size = match subd_attr.element {
                AttributeElement::Face => mesh.num_triangles,
                AttributeElement::Corner | AttributeElement::CornerByte
                | AttributeElement::CornerNormal => mesh.num_triangles * 3,
                _ => mesh.num_verts,
            };
            mesh_attr.data = vec![[0.0; 4]; dest_size];
            mesh.attributes.push(mesh_attr);
            let dest_index = mesh.attributes.len() - 1;
            self.setup_attribute(subd_attr, src_idx, dest_index);
        }
    }
    fn setup_attribute(&mut self, attr: &Attribute, src: usize, dest: usize) {
        let smooth = self.use_smooth
            && attr.element == AttributeElement::Corner
            && (attr.std == AttributeStd::Uv || attr.subdivide_smooth_fvar);
        let (kind, vertex) = match attr.element {
            AttributeElement::Face => (InterpKind::Face, false),
            AttributeElement::Corner | AttributeElement::CornerByte
            | AttributeElement::CornerNormal => {
                (if smooth { InterpKind::CornerSmooth } else { InterpKind::CornerLinear }, false)
            }
            _ => (if self.use_smooth { InterpKind::VertexSmooth }
                  else { InterpKind::VertexLinear }, true),
        };
        let entry = SubdAttribute { kind, source_index: src, dest_index: dest,
                                    refined_data: Vec::new() };
        if vertex { self.vertex_attributes.push(entry); }
        else { self.triangle_attributes.push(entry); }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn support_rules() {
        let mut mesh = Mesh::default();
        mesh.subdivision_type = Some(SubdivisionType::CatmullClark);
        let mut normal = Attribute::new("N", AttributeElement::VertexNormal, AttributeType::Normal);
        normal.std = AttributeStd::VertexNormal;
        assert!(!support_interp_attribute(&mesh, &normal));
        let uv = Attribute::new("UV", AttributeElement::Corner, AttributeType::Float2);
        assert!(support_interp_attribute(&mesh, &uv));
        let voxel = Attribute::new("density", AttributeElement::Voxel, AttributeType::Float);
        assert!(!support_interp_attribute(&mesh, &voxel));
    }
}
