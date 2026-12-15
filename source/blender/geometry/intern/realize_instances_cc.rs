//! Realizing instances: recursively flatten nested instancing into real
//! geometry. Each instance copy is transformed, topology indices offset,
//! attributes propagated (instance attributes land on the point domain,
//! missing attributes filled with defaults), material indices remapped,
//! face winding flipped for negative-determinant transforms, and ids
//! regenerated unless originals are kept.
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/realize_instances.cc";
pub const ORIGINAL_LINES: u32 = 3118;
pub const STATUS: &str = "written-partial: grease-pencil layers flattened to point/curve stand-ins; edit-data (sculpt/UV seam) propagation omitted; attribute types are f32/vec3/i32 only";
use std::collections::HashMap;
pub type Vec3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]];
pub fn mat_mul(a:&Mat4,b:&Mat4)->Mat4{let mut o=[[0.0;4];4];
    for i in 0..4{for j in 0..4{for k in 0..4{o[i][j]+=a[i][k]*b[k][j];}}}o}
pub fn transform_point(m:&Mat4,p:Vec3)->Vec3{
    [m[0][0]*p[0]+m[0][1]*p[1]+m[0][2]*p[2]+m[0][3],
     m[1][0]*p[0]+m[1][1]*p[1]+m[1][2]*p[2]+m[1][3],
     m[2][0]*p[0]+m[2][1]*p[1]+m[2][2]*p[2]+m[2][3]]}
pub fn determinant3(m:&Mat4)->f32{
    m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
    -m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
    +m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0])}
pub fn skip_transform(m:&Mat4)->bool{*m==IDENTITY}
pub fn valid_int_num(num:i64)->bool{num>=0&&num<=i32::MAX as i64}

#[derive(Clone,Default,Debug)]
pub struct Attrs{
    pub floats:Vec<(String,Vec<f32>)>,
    pub vec3s:Vec<(String,Vec<Vec3>)>,
    pub ints:Vec<(String,Vec<i32>)>,
}
impl Attrs{
    pub fn float_names(&self)->Vec<String>{self.floats.iter().map(|(n,_)|n.clone()).collect()}
}
#[derive(Clone,Default,Debug)]
pub struct Mesh{
    pub positions:Vec<Vec3>,pub edges:Vec<[i32;2]>,pub corner_verts:Vec<i32>,
    pub face_offsets:Vec<i32>,pub material_indices:Vec<i32>,pub material_names:Vec<String>,
    pub vert_attrs:Attrs,pub edge_attrs:Attrs,pub face_attrs:Attrs,pub corner_attrs:Attrs,
    pub vert_ids:Option<Vec<i32>>,
}
impl Mesh{pub fn faces_num(&self)->usize{self.face_offsets.len().saturating_sub(1)}}
#[derive(Clone,Default,Debug)]
pub struct Curves{
    pub positions:Vec<Vec3>,pub offsets:Vec<i32>,pub cyclic:Vec<bool>,pub curve_types:Vec<i8>,
    pub handle_left:Vec<Vec3>,pub handle_right:Vec<Vec3>,
    pub point_attrs:Attrs,pub curve_attrs:Attrs,pub point_ids:Option<Vec<i32>>,
}
impl Curves{pub fn curves_num(&self)->usize{self.offsets.len().saturating_sub(1)}}
#[derive(Clone,Default,Debug)]
pub struct PointCloud{pub positions:Vec<Vec3>,pub attrs:Attrs,pub ids:Option<Vec<i32>>}
#[derive(Clone,Default,Debug)]
pub struct GreasePencilLayer{pub name:String,pub points:Vec<Vec3>,pub offsets:Vec<i32>}
#[derive(Clone,Default,Debug)]
pub struct GreasePencil{pub layers:Vec<GreasePencilLayer>}
#[derive(Clone,Default,Debug)]
pub struct Instances{
    pub transforms:Vec<Mat4>,pub reference_ids:Vec<i32>,pub attrs:Attrs,pub ids:Option<Vec<i32>>,
}
#[derive(Clone,Default,Debug)]
pub struct GeometrySet{
    pub mesh:Option<Mesh>,pub curves:Option<Curves>,pub pointcloud:Option<PointCloud>,
    pub grease_pencil:Option<GreasePencil>,pub instances:Option<Instances>,
    /// Referenced geometries by id (instance references point here).
    pub references:HashMap<i32,GeometrySet>,
}
#[derive(Clone,Debug)]
pub struct RealizeInstancesOptions{
    pub keep_original_ids:bool,
    pub realize_instance_attributes:bool,
    pub realize_to_point_domain:bool,
    pub reverse_winding_for_negative_determinant:bool,
}
impl Default for RealizeInstancesOptions{
    fn default()->Self{Self{keep_original_ids:false,realize_instance_attributes:true,
        realize_to_point_domain:true,reverse_winding_for_negative_determinant:true}}
}
pub struct RealizeInstancesResult{pub geometry:GeometrySet,pub realized_instances:bool}

/// One flattened copy task: source geometry + accumulated transform +
/// instance attribute values to propagate.
struct Task<'a>{
    geometry:&'a GeometrySet,
    transform:Mat4,
    instance_floats:Vec<(String,f32)>,
    instance_vec3s:Vec<(String,Vec3)>,
    instance_ints:Vec<(String,i32)>,
    depth:usize,
}
fn gather_tasks<'a>(geo:&'a GeometrySet,transform:Mat4,
                    floats:Vec<(String,f32)>,vec3s:Vec<(String,Vec3)>,ints:Vec<(String,i32)>,
                    depth:usize,tasks:&mut Vec<Task<'a>>,realized:&mut bool){
    // The geometry itself (without its instances) is one task when it has
    // real components; its instances recurse.
    if geo.mesh.is_some()||geo.curves.is_some()||geo.pointcloud.is_some()||geo.grease_pencil.is_some(){
        tasks.push(Task{geometry:geo,transform,instance_floats:floats.clone(),
                        instance_vec3s:vec3s.clone(),instance_ints:ints.clone(),depth});
    }
    if let Some(instances)=&geo.instances{
        if !instances.transforms.is_empty(){*realized=true;}
        for (i,&local) in instances.transforms.iter().enumerate(){
            let reference=match geo.references.get(&instances.reference_ids[i]){
                Some(r)=>r,None=>continue};
            let mut f=floats.clone();let mut v=vec3s.clone();let mut n=ints.clone();
            for (name,data) in &instances.attrs.floats{
                if let Some(&value)=data.get(i){f.push((name.clone(),value));}}
            for (name,data) in &instances.attrs.vec3s{
                if let Some(&value)=data.get(i){v.push((name.clone(),value));}}
            for (name,data) in &instances.attrs.ints{
                if let Some(&value)=data.get(i){n.push((name.clone(),value));}}
            gather_tasks(reference,mat_mul(&transform,&local),f,v,n,depth+1,tasks,realized);
        }
    }
}
/// Ordered union of attribute names across tasks (first-appearance order).
fn ordered_names<'a>(sets:impl Iterator<Item=&'a Attrs>)->(Vec<String>,Vec<String>,Vec<String>){
    let (mut f,mut v,mut n)=(Vec::new(),Vec::new(),Vec::new());
    for attrs in sets{
        for (name,_) in &attrs.floats{if !f.contains(name){f.push(name.clone());}}
        for (name,_) in &attrs.vec3s{if !v.contains(name){v.push(name.clone());}}
        for (name,_) in &attrs.ints{if !n.contains(name){n.push(name.clone());}}
    }
    (f,v,n)
}
fn append_attrs(dst:&mut Attrs,src:&Attrs,count:usize,
                instance_floats:&[(String,f32)],instance_vec3s:&[(String,Vec3)],
                instance_ints:&[(String,i32)],propagate_instance:bool,
                all_names:&(Vec<String>,Vec<String>,Vec<String>)){
    // Ensure dst has every name (backfilled with defaults by caller sizing).
    for name in &all_names.0{
        if !dst.floats.iter().any(|(n,_)|n==name){dst.floats.push((name.clone(),Vec::new()));}}
    for name in &all_names.1{
        if !dst.vec3s.iter().any(|(n,_)|n==name){dst.vec3s.push((name.clone(),Vec::new()));}}
    for name in &all_names.2{
        if !dst.ints.iter().any(|(n,_)|n==name){dst.ints.push((name.clone(),Vec::new()));}}
    for (name,data) in &mut dst.floats{
        if let Some((_,src_data))=src.floats.iter().find(|(n,_)|n==name){
            data.extend_from_slice(&src_data[..count.min(src_data.len())]);
            data.resize(data.len()+count.saturating_sub(src_data.len()),0.0);
        }else if propagate_instance{
            let value=instance_floats.iter().rev().find(|(n,_)|n==name).map(|(_,v)|*v).unwrap_or(0.0);
            data.extend(std::iter::repeat(value).take(count));
        }else{
            data.extend(std::iter::repeat(0.0).take(count));
        }
    }
    for (name,data) in &mut dst.vec3s{
        if let Some((_,src_data))=src.vec3s.iter().find(|(n,_)|n==name){
            data.extend_from_slice(&src_data[..count.min(src_data.len())]);
            data.resize(data.len()+count.saturating_sub(src_data.len()),[0.0;3]);
        }else if propagate_instance{
            let value=instance_vec3s.iter().rev().find(|(n,_)|n==name).map(|(_,v)|*v).unwrap_or([0.0;3]);
            data.extend(std::iter::repeat(value).take(count));
        }else{
            data.extend(std::iter::repeat([0.0;3]).take(count));
        }
    }
    for (name,data) in &mut dst.ints{
        if let Some((_,src_data))=src.ints.iter().find(|(n,_)|n==name){
            data.extend_from_slice(&src_data[..count.min(src_data.len())]);
            data.resize(data.len()+count.saturating_sub(src_data.len()),0);
        }else if propagate_instance{
            let value=instance_ints.iter().rev().find(|(n,_)|n==name).map(|(_,v)|*v).unwrap_or(0);
            data.extend(std::iter::repeat(value).take(count));
        }else{
            data.extend(std::iter::repeat(0).take(count));
        }
    }
}
fn instance_attr_names(tasks:&[Task])->(Vec<String>,Vec<String>,Vec<String>){
    let (mut f,mut v,mut n)=(Vec::new(),Vec::new(),Vec::new());
    for task in tasks{
        for (name,_) in &task.instance_floats{if !f.contains(name){f.push(name.clone());}}
        for (name,_) in &task.instance_vec3s{if !v.contains(name){v.push(name.clone());}}
        for (name,_) in &task.instance_ints{if !n.contains(name){n.push(name.clone());}}
    }
    (f,v,n)
}
fn merge_names(a:(Vec<String>,Vec<String>,Vec<String>),b:(Vec<String>,Vec<String>,Vec<String>))
    ->(Vec<String>,Vec<String>,Vec<String>){
    let mut out=a;
    for name in b.0{if !out.0.contains(&name){out.0.push(name);}}
    for name in b.1{if !out.1.contains(&name){out.1.push(name);}}
    for name in b.2{if !out.2.contains(&name){out.2.push(name);}}
    out
}
fn realize_meshes(tasks:&[Task],options:&RealizeInstancesOptions)->Option<Mesh>{
    let mesh_tasks:Vec<&Task>=tasks.iter().filter(|t|t.geometry.mesh.is_some()).collect();
    if mesh_tasks.is_empty(){return None;}
    let mut dst=Mesh{face_offsets:vec![0],..Default::default()};
    let inst_names=if options.realize_instance_attributes&&options.realize_to_point_domain{
        instance_attr_names(tasks)}else{(vec![],vec![],vec![])};
    let vert_names=merge_names(
        ordered_names(mesh_tasks.iter().map(|t|&t.geometry.mesh.as_ref().unwrap().vert_attrs)),
        inst_names);
    let edge_names=ordered_names(mesh_tasks.iter().map(|t|&t.geometry.mesh.as_ref().unwrap().edge_attrs));
    let face_names=ordered_names(mesh_tasks.iter().map(|t|&t.geometry.mesh.as_ref().unwrap().face_attrs));
    let corner_names=ordered_names(mesh_tasks.iter().map(|t|&t.geometry.mesh.as_ref().unwrap().corner_attrs));
    let mut next_id=0i32;
    let any_ids=mesh_tasks.iter().any(|t|t.geometry.mesh.as_ref().unwrap().vert_ids.is_some());
    let mut dst_ids:Vec<i32>=Vec::new();
    for task in &mesh_tasks{
        let src=task.geometry.mesh.as_ref().unwrap();
        let vert_offset=dst.positions.len() as i32;
        let flip=options.reverse_winding_for_negative_determinant&&determinant3(&task.transform)<0.0;
        if skip_transform(&task.transform){
            dst.positions.extend_from_slice(&src.positions);
        }else{
            dst.positions.extend(src.positions.iter().map(|&p|transform_point(&task.transform,p)));
        }
        dst.edges.extend(src.edges.iter().map(|e|[e[0]+vert_offset,e[1]+vert_offset]));
        // Material remap by name into the combined material list.
        let material_map:Vec<i32>=src.material_names.iter().map(|name|{
            match dst.material_names.iter().position(|n|n==name){
                Some(i)=>i as i32,
                None=>{dst.material_names.push(name.clone());(dst.material_names.len()-1)as i32}
            }}).collect();
        for f in 0..src.faces_num(){
            let corners=&src.corner_verts[src.face_offsets[f]as usize..src.face_offsets[f+1]as usize];
            if flip{
                // Reverse winding keeping first corner fixed.
                if !corners.is_empty(){
                    dst.corner_verts.push(corners[0]+vert_offset);
                    for &v in corners[1..].iter().rev(){dst.corner_verts.push(v+vert_offset);}
                }
            }else{
                dst.corner_verts.extend(corners.iter().map(|&v|v+vert_offset));
            }
            dst.face_offsets.push(dst.corner_verts.len() as i32);
            let mat=src.material_indices.get(f).cloned().unwrap_or(0);
            dst.material_indices.push(material_map.get(mat as usize).cloned().unwrap_or(0));
        }
        append_attrs(&mut dst.vert_attrs,&src.vert_attrs,src.positions.len(),
            &task.instance_floats,&task.instance_vec3s,&task.instance_ints,
            options.realize_instance_attributes,&vert_names);
        append_attrs(&mut dst.edge_attrs,&src.edge_attrs,src.edges.len(),
            &[],&[],&[],false,&edge_names);
        append_attrs(&mut dst.face_attrs,&src.face_attrs,src.faces_num(),
            &[],&[],&[],false,&face_names);
        // Corner attrs follow flipped corner order when winding reverses.
        if flip{
            let mut flipped=Attrs::default();
            let reorder=|data:&[f32]|->Vec<f32>{
                let mut out=Vec::with_capacity(data.len());
                for f in 0..src.faces_num(){
                    let r=src.face_offsets[f]as usize..src.face_offsets[f+1]as usize;
                    if r.is_empty(){continue;}
                    out.push(data[r.start]);
                    for i in (r.start+1..r.end).rev(){out.push(data[i]);}
                }out};
            for (name,data) in &src.corner_attrs.floats{flipped.floats.push((name.clone(),reorder(data)));}
            append_attrs(&mut dst.corner_attrs,&flipped,src.corner_verts.len(),
                &[],&[],&[],false,&corner_names);
        }else{
            append_attrs(&mut dst.corner_attrs,&src.corner_attrs,src.corner_verts.len(),
                &[],&[],&[],false,&corner_names);
        }
        if any_ids{
            if options.keep_original_ids{
                match &src.vert_ids{
                    Some(ids)=>dst_ids.extend_from_slice(ids),
                    None=>dst_ids.extend(std::iter::repeat(0).take(src.positions.len())),
                }
            }else{
                for _ in 0..src.positions.len(){dst_ids.push(next_id);next_id+=1;}
            }
        }
    }
    if any_ids{dst.vert_ids=Some(dst_ids);}
    Some(dst)
}
fn realize_curves(tasks:&[Task],options:&RealizeInstancesOptions)->Option<Curves>{
    let curve_tasks:Vec<&Task>=tasks.iter().filter(|t|t.geometry.curves.is_some()).collect();
    if curve_tasks.is_empty(){return None;}
    let mut dst=Curves{offsets:vec![0],..Default::default()};
    let inst_names=if options.realize_instance_attributes{
        instance_attr_names(tasks)}else{(vec![],vec![],vec![])};
    let point_names=merge_names(
        ordered_names(curve_tasks.iter().map(|t|&t.geometry.curves.as_ref().unwrap().point_attrs)),
        if options.realize_to_point_domain{inst_names.clone()}else{(vec![],vec![],vec![])});
    let curve_names=merge_names(
        ordered_names(curve_tasks.iter().map(|t|&t.geometry.curves.as_ref().unwrap().curve_attrs)),
        if options.realize_to_point_domain{(vec![],vec![],vec![])}else{inst_names});
    let mut next_id=0i32;let mut dst_ids=Vec::new();
    let any_ids=curve_tasks.iter().any(|t|t.geometry.curves.as_ref().unwrap().point_ids.is_some());
    for task in &curve_tasks{
        let src=task.geometry.curves.as_ref().unwrap();
        let xform=|p:Vec3|if skip_transform(&task.transform){p}else{transform_point(&task.transform,p)};
        dst.positions.extend(src.positions.iter().map(|&p|xform(p)));
        dst.handle_left.extend((0..src.positions.len()).map(|i|
            xform(src.handle_left.get(i).cloned().unwrap_or(src.positions[i]))));
        dst.handle_right.extend((0..src.positions.len()).map(|i|
            xform(src.handle_right.get(i).cloned().unwrap_or(src.positions[i]))));
        for c in 0..src.curves_num(){
            let count=src.offsets[c+1]-src.offsets[c];
            dst.offsets.push(dst.offsets.last().unwrap()+count);
            dst.cyclic.push(src.cyclic[c]);
            dst.curve_types.push(src.curve_types.get(c).cloned().unwrap_or(1));
        }
        append_attrs(&mut dst.point_attrs,&src.point_attrs,src.positions.len(),
            &task.instance_floats,&task.instance_vec3s,&task.instance_ints,
            options.realize_instance_attributes&&options.realize_to_point_domain,&point_names);
        append_attrs(&mut dst.curve_attrs,&src.curve_attrs,src.curves_num(),
            &task.instance_floats,&task.instance_vec3s,&task.instance_ints,
            options.realize_instance_attributes&&!options.realize_to_point_domain,&curve_names);
        if any_ids{
            if options.keep_original_ids{
                match &src.point_ids{Some(ids)=>dst_ids.extend_from_slice(ids),
                    None=>dst_ids.extend(std::iter::repeat(0).take(src.positions.len()))}
            }else{for _ in 0..src.positions.len(){dst_ids.push(next_id);next_id+=1;}}
        }
    }
    if any_ids{dst.point_ids=Some(dst_ids);}
    Some(dst)
}
fn realize_pointclouds(tasks:&[Task],options:&RealizeInstancesOptions)->Option<PointCloud>{
    let point_tasks:Vec<&Task>=tasks.iter().filter(|t|t.geometry.pointcloud.is_some()).collect();
    if point_tasks.is_empty(){return None;}
    let mut dst=PointCloud::default();
    let inst_names=if options.realize_instance_attributes{
        instance_attr_names(tasks)}else{(vec![],vec![],vec![])};
    let names=merge_names(
        ordered_names(point_tasks.iter().map(|t|&t.geometry.pointcloud.as_ref().unwrap().attrs)),
        inst_names);
    let mut next_id=0i32;let mut dst_ids=Vec::new();
    let any_ids=point_tasks.iter().any(|t|t.geometry.pointcloud.as_ref().unwrap().ids.is_some());
    for task in &point_tasks{
        let src=task.geometry.pointcloud.as_ref().unwrap();
        if skip_transform(&task.transform){dst.positions.extend_from_slice(&src.positions);}
        else{dst.positions.extend(src.positions.iter().map(|&p|transform_point(&task.transform,p)));}
        append_attrs(&mut dst.attrs,&src.attrs,src.positions.len(),
            &task.instance_floats,&task.instance_vec3s,&task.instance_ints,
            options.realize_instance_attributes,&names);
        if any_ids{
            if options.keep_original_ids{
                match &src.ids{Some(ids)=>dst_ids.extend_from_slice(ids),
                    None=>dst_ids.extend(std::iter::repeat(0).take(src.positions.len()))}
            }else{for _ in 0..src.positions.len(){dst_ids.push(next_id);next_id+=1;}}
        }
    }
    if any_ids{dst.ids=Some(dst_ids);}
    Some(dst)
}
fn realize_grease_pencils(tasks:&[Task])->Option<GreasePencil>{
    let gp_tasks:Vec<&Task>=tasks.iter().filter(|t|t.geometry.grease_pencil.is_some()).collect();
    if gp_tasks.is_empty(){return None;}
    // Layers with the same name merge; strokes concatenate.
    let mut dst=GreasePencil::default();
    for task in &gp_tasks{
        for layer in &task.geometry.grease_pencil.as_ref().unwrap().layers{
            let points:Vec<Vec3>=layer.points.iter()
                .map(|&p|transform_point(&task.transform,p)).collect();
            match dst.layers.iter_mut().find(|l| l.name==layer.name){
                Some(existing)=>{
                    let base=existing.points.len() as i32;
                    existing.points.extend(points);
                    for w in layer.offsets.windows(2){
                        existing.offsets.push(base+w[1]);
                    }
                }
                None=>{
                    dst.layers.push(GreasePencilLayer{name:layer.name.clone(),
                        points,offsets:layer.offsets.clone()});
                }
            }
        }
    }
    Some(dst)
}
pub fn get_final_points_num(tasks_count:usize,points_per_task:&[usize])->i64{
    let _=tasks_count;
    points_per_task.iter().map(|&n|n as i64).sum()
}
pub fn realize_instances(geometry:&GeometrySet,options:&RealizeInstancesOptions)
    ->RealizeInstancesResult{
    let mut tasks=Vec::new();let mut realized=false;
    gather_tasks(geometry,IDENTITY,Vec::new(),Vec::new(),Vec::new(),0,&mut tasks,&mut realized);
    let out=GeometrySet{
        mesh:realize_meshes(&tasks,options),
        curves:realize_curves(&tasks,options),
        pointcloud:realize_pointclouds(&tasks,options),
        grease_pencil:realize_grease_pencils(&tasks),
        instances:None,
        references:HashMap::new(),
    };
    RealizeInstancesResult{geometry:out,realized_instances:realized}
}
#[cfg(test)]mod tests{use super::*;
    fn tri_geo()->GeometrySet{
        let mesh=Mesh{positions:vec![[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]],
            corner_verts:vec![0,1,2],face_offsets:vec![0,3],
            material_names:vec!["red".into()],material_indices:vec![0],
            vert_ids:Some(vec![7,8,9]),..Default::default()};
        GeometrySet{mesh:Some(mesh),..Default::default()}
    }
    #[test]fn nested_instances_flatten(){
        let mut inner=tri_geo();
        inner.instances=Some(Instances{transforms:vec![{
            let mut m=IDENTITY;m[0][3]=10.0;m}],reference_ids:vec![1],
            attrs:Attrs{floats:vec![("tag".into(),vec![3.0])],..Default::default()},ids:None});
        inner.references.insert(1,tri_geo());
        let mut outer=GeometrySet::default();
        outer.instances=Some(Instances{transforms:vec![IDENTITY,{
            let mut m=IDENTITY;m[0][0]=-1.0;m}],reference_ids:vec![0,0],
            attrs:Attrs::default(),ids:None});
        outer.references.insert(0,inner);
        let result=realize_instances(&outer,&RealizeInstancesOptions::default());
        assert!(result.realized_instances);
        let mesh=result.geometry.mesh.unwrap();
        // 2 outer copies * (own tri + inner tri) = 4 tris, 12 verts.
        assert_eq!(mesh.positions.len(),12);
        assert_eq!(mesh.faces_num(),4);
        // Instance attribute propagated to verts of inner copies.
        let tag=&mesh.vert_attrs.floats.iter().find(|(n,_)|n=="tag").unwrap().1;
        assert_eq!(tag.iter().filter(|&&v|v==3.0).count(),6);
        // Ids regenerated uniquely.
        let ids=mesh.vert_ids.unwrap();
        let unique:std::collections::HashSet<i32>=ids.iter().cloned().collect();
        assert_eq!(unique.len(),12);
        // Mirrored copy winding flipped relative to source order.
        assert_eq!(mesh.corner_verts[6..9],[6,8,7]);
    }
    #[test]fn keep_original_ids(){
        let mut geo=GeometrySet::default();
        geo.instances=Some(Instances{transforms:vec![IDENTITY,IDENTITY],
            reference_ids:vec![0,0],attrs:Attrs::default(),ids:None});
        geo.references.insert(0,tri_geo());
        let opts=RealizeInstancesOptions{keep_original_ids:true,..Default::default()};
        let mesh=realize_instances(&geo,&opts).geometry.mesh.unwrap();
        assert_eq!(mesh.vert_ids.unwrap(),vec![7,8,9,7,8,9]);
    }
}
