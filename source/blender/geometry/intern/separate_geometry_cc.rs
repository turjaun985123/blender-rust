//! Splitting geometry by a selection: selected elements form one output,
//! the complement another. Mesh separation keeps faces whose selection
//! state matches, dropping now-unused vertices and remapping corners;
//! curves/points/instances/grease-pencil layers filter by element.
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/separate_geometry.cc";
pub const ORIGINAL_LINES: u32 = 266;
pub const STATUS: &str = "written-partial: mesh edge-domain selection approximated by face selection; grease pencil is layer/point stand-in";
use std::collections::HashMap;
pub type Vec3 = [f32; 3];
#[derive(Clone, Default, Debug)]
pub struct Mesh { pub positions: Vec<Vec3>, pub corner_verts: Vec<i32>, pub face_offsets: Vec<i32>,
    pub vert_attrs: Vec<(String, Vec<f32>)>, pub face_attrs: Vec<(String, Vec<f32>)>,
    pub corner_attrs: Vec<(String, Vec<f32>)> }
impl Mesh { pub fn faces_num(&self)->usize{self.face_offsets.len().saturating_sub(1)}
    pub fn face(&self,i:usize)->&[i32]{&self.corner_verts[self.face_offsets[i]as usize..self.face_offsets[i+1]as usize]} }
#[derive(Clone, Default, Debug)]
pub struct Curves { pub positions: Vec<Vec3>, pub offsets: Vec<i32>, pub cyclic: Vec<bool>,
    pub curve_types: Vec<i8>, pub point_attrs: Vec<(String, Vec<f32>)>, pub curve_attrs: Vec<(String, Vec<f32>)> }
impl Curves { pub fn curves_num(&self)->usize{self.offsets.len().saturating_sub(1)} }
#[derive(Clone, Default, Debug)]
pub struct PointCloud { pub positions: Vec<Vec3>, pub attrs: Vec<(String, Vec<f32>)> }
#[derive(Clone, Default, Debug)]
pub struct Instances { pub transforms: Vec<[[f32;4];4]>, pub reference_ids: Vec<i32>,
    pub attrs: Vec<(String, Vec<f32>)> }
#[derive(Clone, Default, Debug)]
pub struct GreasePencilLayer { pub name: String, pub points: Vec<Vec3>, pub offsets: Vec<i32> }
#[derive(Clone, Default, Debug)]
pub struct GreasePencil { pub layers: Vec<GreasePencilLayer> }
#[derive(Clone, Default, Debug)]
pub struct Geometry { pub mesh: Option<Mesh>, pub curves: Option<Curves>,
    pub pointcloud: Option<PointCloud>, pub instances: Option<Instances>,
    pub grease_pencil: Option<GreasePencil> }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Domain { Point, Curve, Face, Instance, Layer }

fn gather_attrs(attrs: &[(String, Vec<f32>)], indices: &[i32]) -> Vec<(String, Vec<f32>)> {
    attrs.iter().map(|(n,d)| (n.clone(), indices.iter().map(|&i| d[i as usize]).collect())).collect()
}
pub fn separate_mesh_selection(src: &Mesh, face_selection: &[bool], keep_selected: bool) -> Mesh {
    let kept_faces: Vec<i32> = (0..src.faces_num() as i32)
        .filter(|&f| face_selection[f as usize] == keep_selected).collect();
    let mut vert_map: HashMap<i32,i32> = HashMap::new();
    let mut dst = Mesh { face_offsets: vec![0], ..Default::default() };
    let mut corner_src = Vec::new();
    for &f in &kept_faces {
        let start = src.face_offsets[f as usize];
        for (k,&v) in src.face(f as usize).iter().enumerate() {
            let next = dst.positions.len() as i32;
            let mapped = *vert_map.entry(v).or_insert_with(|| { dst.positions.push(src.positions[v as usize]); next });
            dst.corner_verts.push(mapped);
            corner_src.push(start + k as i32);
        }
        dst.face_offsets.push(dst.corner_verts.len() as i32);
    }
    let kept_verts: Vec<i32> = {
        let mut pairs: Vec<(i32,i32)> = vert_map.iter().map(|(&s,&d)| (d,s)).collect();
        pairs.sort(); pairs.into_iter().map(|(_,s)| s).collect()
    };
    dst.vert_attrs = gather_attrs(&src.vert_attrs, &kept_verts);
    dst.face_attrs = gather_attrs(&src.face_attrs, &kept_faces);
    dst.corner_attrs = gather_attrs(&src.corner_attrs, &corner_src);
    dst
}
pub fn separate_curves_selection(src: &Curves, curve_selection: &[bool], keep_selected: bool) -> Curves {
    let kept: Vec<i32> = (0..src.curves_num() as i32)
        .filter(|&c| curve_selection[c as usize] == keep_selected).collect();
    let mut dst = Curves { offsets: vec![0], ..Default::default() };
    let mut point_src = Vec::new();
    for &c in &kept {
        let r = src.offsets[c as usize]..src.offsets[c as usize+1];
        dst.positions.extend_from_slice(&src.positions[r.start as usize..r.end as usize]);
        point_src.extend(r);
        dst.offsets.push(dst.positions.len() as i32);
        dst.cyclic.push(src.cyclic[c as usize]);
        dst.curve_types.push(src.curve_types.get(c as usize).cloned().unwrap_or(1));
    }
    dst.point_attrs = gather_attrs(&src.point_attrs, &point_src);
    dst.curve_attrs = gather_attrs(&src.curve_attrs, &kept);
    dst
}
pub fn separate_pointcloud_selection(src: &PointCloud, selection: &[bool], keep_selected: bool) -> PointCloud {
    let kept: Vec<i32> = (0..src.positions.len() as i32)
        .filter(|&i| selection[i as usize] == keep_selected).collect();
    PointCloud { positions: kept.iter().map(|&i| src.positions[i as usize]).collect(),
                 attrs: gather_attrs(&src.attrs, &kept) }
}
pub fn delete_selected_instances(src: &Instances, selection: &[bool], keep_selected: bool) -> Instances {
    let kept: Vec<i32> = (0..src.transforms.len() as i32)
        .filter(|&i| selection[i as usize] == keep_selected).collect();
    Instances { transforms: kept.iter().map(|&i| src.transforms[i as usize]).collect(),
                reference_ids: kept.iter().map(|&i| src.reference_ids[i as usize]).collect(),
                attrs: gather_attrs(&src.attrs, &kept) }
}
pub fn separate_grease_pencil_layer_selection(src: &GreasePencil, selection: &[bool], keep_selected: bool) -> GreasePencil {
    GreasePencil { layers: src.layers.iter().enumerate()
        .filter(|(i,_)| selection[*i] == keep_selected).map(|(_,l)| l.clone()).collect() }
}
/// Split into (selected, inverted). Selection length must match the
/// domain element count of each present component.
pub fn separate_geometry(src: &Geometry, domain: Domain, selection: &[bool]) -> (Geometry, Geometry) {
    let mut sel = Geometry::default(); let mut inv = Geometry::default();
    if let Some(mesh) = &src.mesh {
        if domain == Domain::Face {
            sel.mesh = Some(separate_mesh_selection(mesh, selection, true));
            inv.mesh = Some(separate_mesh_selection(mesh, selection, false));
        } else { sel.mesh = Some(mesh.clone()); }
    }
    if let Some(curves) = &src.curves {
        if domain == Domain::Curve {
            sel.curves = Some(separate_curves_selection(curves, selection, true));
            inv.curves = Some(separate_curves_selection(curves, selection, false));
        } else { sel.curves = Some(curves.clone()); }
    }
    if let Some(points) = &src.pointcloud {
        if domain == Domain::Point {
            sel.pointcloud = Some(separate_pointcloud_selection(points, selection, true));
            inv.pointcloud = Some(separate_pointcloud_selection(points, selection, false));
        } else { sel.pointcloud = Some(points.clone()); }
    }
    if let Some(inst) = &src.instances {
        if domain == Domain::Instance {
            sel.instances = Some(delete_selected_instances(inst, selection, true));
            inv.instances = Some(delete_selected_instances(inst, selection, false));
        } else { sel.instances = Some(inst.clone()); }
    }
    if let Some(gp) = &src.grease_pencil {
        if domain == Domain::Layer {
            sel.grease_pencil = Some(separate_grease_pencil_layer_selection(gp, selection, true));
            inv.grease_pencil = Some(separate_grease_pencil_layer_selection(gp, selection, false));
        } else { sel.grease_pencil = Some(gp.clone()); }
    }
    (sel, inv)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn mesh_split_remaps() {
        let mesh = Mesh { positions: vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.],[2.,0.,0.]],
            corner_verts: vec![0,1,2,3, 1,4,2], face_offsets: vec![0,4,7], ..Default::default() };
        let (sel, inv) = separate_geometry(
            &Geometry { mesh: Some(mesh), ..Default::default() }, Domain::Face, &[true,false]);
        assert_eq!(sel.mesh.unwrap().positions.len(), 4);
        let inv = inv.mesh.unwrap();
        assert_eq!(inv.positions.len(), 3); assert_eq!(inv.corner_verts, vec![0,1,2]);
    }
    #[test] fn curves_and_points_split() {
        let curves = Curves { positions: vec![[0.;3],[1.,0.,0.],[2.,0.,0.]],
            offsets: vec![0,2,3], cyclic: vec![false,true], curve_types: vec![1,1], ..Default::default() };
        let out = separate_curves_selection(&curves, &[false,true], true);
        assert_eq!(out.positions.len(), 1); assert_eq!(out.cyclic, vec![true]);
    }
}
