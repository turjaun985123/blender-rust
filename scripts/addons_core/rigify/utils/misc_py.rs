//! Math, color, iterators, lazy refs, RNA property conversion, text wrapping.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/misc.py";
pub const ORIGINAL_LINES: u32 = 533;
pub const STATUS: &str = "written-partial: bpy/mathutils/RNA objects, Bone axis-roll C functions";
use std::collections::BTreeMap;
pub type Vec3=[f64;3];
pub fn axis_vector(name:&str)->Option<Vec3>{ Some(match name{
 "x"=>[1.,0.,0.],"y"=>[0.,1.,0.],"z"=>[0.,0.,1.],
 "-x"=>[-1.,0.,0.],"-y"=>[0.,-1.,0.],"-z"=>[0.,0.,-1.],_=>return None }) }
/// All 48 shuffle matrices: key like "-xzy", rows = transposed axis vectors
/// (columns are the named axes, as Matrix((a,b,c)).transposed()).
pub fn shuffle_matrix(key:&str)->Option<[[f64;3];3]>{
    // parse three signed axis names
    let mut axes=vec![]; let mut rest=key;
    while !rest.is_empty(){
        let (sign,r)=if let Some(r)=rest.strip_prefix('-'){("-",r)}else{("",rest)};
        let (axis,r2)=r.split_at(1.min(r.len()));
        axes.push(axis_vector(&format!("{}{}",sign,axis))?); rest=r2;
    }
    if axes.len()!=3{return None;}
    // transposed: result[row][col]=axes[col][row]
    Some([[axes[0][0],axes[1][0],axes[2][0]],
          [axes[0][1],axes[1][1],axes[2][1]],
          [axes[0][2],axes[1][2],axes[2][2]]])
}
pub fn shuffle_keys()->Vec<String>{
    let mut out=vec![];
    for perm in [["x","y","z"],["x","z","y"],["y","x","z"],["y","z","x"],["z","x","y"],["z","y","x"]]{
        for sx in ["","-"]{ for sy in ["","-"]{ for sz in ["","-"]{
            out.push(format!("{}{}{}{}{}{}",sx,perm[0],sy,perm[1],sz,perm[2])); } } }
    } out
}
fn dot(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn scale(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
fn norm(a:Vec3)->Vec3{let l=dot(a,a).sqrt(); if l==0.0{a}else{scale(a,1.0/l)}}
pub fn angle_on_plane(plane:Vec3,vec1:Vec3,vec2:Vec3)->f64{
    let plane=norm(plane);
    let v1=norm(sub(vec1,scale(plane,dot(vec1,plane))));
    let v2=norm(sub(vec2,scale(plane,dot(vec2,plane))));
    let angle=dot(v1,v2).clamp(-1.0,1.0).acos();
    if angle<0.00001{return angle;}
    let sign=if dot(norm(cross(v2,v1)),plane)>=0.0{1.0}else{-1.0};
    angle*sign
}
/// Columns x,y,z as rows-of-transpose, matching Matrix((x,y,z)).transposed().
pub fn matrix_from_axis_pair(y_axis:Vec3,other_axis:Vec3,axis_name:char)->Result<[[f64;3];3],String>{
    if axis_name!='x'&&axis_name!='z'{return Err("axis_name must be x or z".into());}
    let y=norm(y_axis);
    let (x,z)=if axis_name=='x'{ let z=norm(cross(other_axis,y)); (cross(y,z),z) }
        else{ let x=norm(cross(y,other_axis)); let z=cross(x,y); (x,z) };
    Ok([[x[0],y[0],z[0]],[x[1],y[1],z[1]],[x[2],y[2],z[2]]])
}
pub fn linsrgb_to_srgb(v:f64)->f64{
    if v>0.0031308{ 1.055*v.powf(1.0/2.4)-0.055 } else { v*12.92 }
}
pub fn gamma_correct(color:[f64;3])->[f64;3]{
    [linsrgb_to_srgb(color[0]),linsrgb_to_srgb(color[1]),linsrgb_to_srgb(color[2])] }
pub fn pairwise<T:Clone>(items:&[T])->Vec<(T,T)>{
    items.windows(2).map(|w|(w[0].clone(),w[1].clone())).collect() }
pub fn map_list<A,B>(items:&[A],f:impl Fn(&A)->B)->Vec<B>{ items.iter().map(f).collect() }
pub fn skip<T:Clone>(n:usize,items:&[T])->Vec<T>{ items.iter().skip(n).cloned().collect() }
pub fn find_index<T:PartialEq>(seq:&[T],item:&T)->Option<usize>{ seq.iter().position(|e|e==item) }
#[derive(Debug,Clone,PartialEq)] pub struct TreeNode<T>{pub value:T,pub children:Vec<TreeNode<T>>}
pub fn flatten_children<T:Clone>(nodes:&[TreeNode<T>])->Vec<T>{
    let mut out=vec![]; for n in nodes{ out.push(n.value.clone());
        out.extend(flatten_children(&n.children)); } out }
/// Parent chain from node up: caller supplies parent links by index.
pub fn flatten_parents(start:Option<usize>,parent:&[Option<usize>])->Vec<usize>{
    let mut out=vec![]; let mut cur=start;
    while let Some(i)=cur{ out.push(i); cur=parent.get(i).copied().flatten(); } out }
#[derive(Debug,Clone,PartialEq)]
pub enum Lazy<T>{ Value(T), Callable(String) }
pub fn force_lazy<T:Clone>(v:&Lazy<T>,resolve:&dyn Fn(&str)->T)->T{
    match v{ Lazy::Value(x)=>x.clone(), Lazy::Callable(id)=>resolve(id) } }
/// Hashable lazy reference: first + path args; equality by first+args.
#[derive(Debug,Clone,PartialEq,Eq,Hash)]
pub struct LazyRef{ pub first:String, pub args:Vec<String>, pub first_hashable:bool }
impl LazyRef{
    pub fn new(first:&str,args:Vec<String>)->Self{Self{first:first.into(),args,first_hashable:true}}
    pub fn repr(&self)->String{ format!("LazyRef({:?})",std::iter::once(&self.first).chain(&self.args).collect::<Vec<_>>()) }
}
/// copy_attributes filter: skip _*, error_*, group/is_valid/bl_rna.
pub fn copyable_attribute(key:&str)->bool{
    !(key.starts_with('_')||key.starts_with("error_")||matches!(key,"group"|"is_valid"|"bl_rna")) }
#[derive(Debug,Clone,PartialEq)]
pub enum PropValue{ Bool(bool),Int(i64),Float(f64),Str(String),Enum(String),
    List(Vec<PropValue>), Dict(BTreeMap<String,PropValue>), Pointer(Option<Box<PropValue>>) }
pub fn property_to_python(v:&PropValue)->PropValue{ v.clone() } // recursive identity over owned model
pub fn clone_parameters(params:&BTreeMap<String,PropValue>)->BTreeMap<String,PropValue>{
    params.iter().map(|(k,v)|(k.clone(),property_to_python(v))).collect() }
#[derive(Debug,Clone,PartialEq)]
pub struct RnaProp{ pub identifier:String, pub prop_type:String, pub is_set:bool,
    pub readonly:bool, pub value:PropValue }
pub fn propgroup_to_dict(props:&[RnaProp])->Result<BTreeMap<String,PropValue>,String>{
    let mut out=BTreeMap::new();
    for p in props{
        if matches!(p.identifier.as_str(),"rna_type"|"bl_rna")||!p.is_set{continue;}
        match p.prop_type.as_str(){
            "BOOLEAN"|"INT"|"FLOAT"|"ENUM"|"STRING"=>{out.insert(p.identifier.clone(),p.value.clone());}
            "COLLECTION"=>{out.insert(p.identifier.clone(),p.value.clone());}
            "POINTER"=>{out.insert(p.identifier.clone(),p.value.clone());}
            other=>return Err(format!("no implementation for RNA property {:?} type {:?}",p.identifier,other)),
        }
    } Ok(out)
}
/// assign_rna_properties plan: (identifier, action) where action in
/// unset/set/clear-and-rebuild/recurse/skip-readonly.
pub fn assign_rna_plan(target:&[RnaProp],source:&BTreeMap<String,PropValue>)->Result<Vec<(String,String)>,String>{
    let mut out=vec![];
    for p in target{
        if matches!(p.identifier.as_str(),"rna_type"|"bl_rna"){continue;}
        if !source.contains_key(&p.identifier){ out.push((p.identifier.clone(),"unset".into())); continue; }
        match p.prop_type.as_str(){
            "BOOLEAN"|"INT"|"FLOAT"|"ENUM"|"STRING"=>{
                out.push((p.identifier.clone(),if p.readonly{"skip-readonly".into()}else{"set".into()}));}
            "COLLECTION"=>out.push((p.identifier.clone(),"clear-and-rebuild".into())),
            "POINTER"=>out.push((p.identifier.clone(),
                if matches!(source.get(&p.identifier),Some(PropValue::Dict(_))){"recurse".into()}
                else if p.readonly{"skip-readonly".into()}else{"set".into()})),
            other=>return Err(format!("no implementation for RNA property {:?} type {:?}",p.identifier,other)),
        }
    } Ok(out)
}
pub fn assign_parameters(target:&mut BTreeMap<String,PropValue>,
    val_dict:Option<BTreeMap<String,PropValue>>,params:BTreeMap<String,PropValue>){
    let data=match val_dict{ Some(mut d)=>{ target.clear(); d.extend(params); d }, None=>params };
    for (k,v) in data{ target.insert(k,v); }
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct SelectPlan{ pub deselect:Vec<String>, pub select:String, pub active:String }
pub fn select_object_plan(objects:&[String],obj:&str,deselect_all:bool)->SelectPlan{
    SelectPlan{deselect:if deselect_all{objects.to_vec()}else{vec![]},
        select:obj.into(),active:obj.into()} }
pub fn choose_next_uid(values:&[i64],min_value:i64)->i64{
    1+values.iter().copied().max().unwrap_or(min_value-1) }
pub fn wrap_list_to_lines(prefix:&str,delimiters:(char,char),items:&[String],
    limit:usize,indent:usize)->Vec<String>{
    let (start,end)=delimiters;
    let simple=format!("{}{}{}{}",prefix,start,items.join(", "),end);
    if items.is_empty()||simple.len()<=limit{ return vec![simple]; }
    let prefix_indent=&prefix[..prefix.len()-prefix.trim_start().len()];
    let inner_indent=format!("{}{}",prefix_indent," ".repeat(indent));
    let mut result=vec![]; let mut line=format!("{}{}",prefix,start);
    for item in items{
        let repr=format!("{},",item);
        if result.is_empty()||line.len()+repr.len()+1>limit{
            result.push(line); line=format!("{}{}",inner_indent,repr);
        } else { line.push(' '); line.push_str(&repr); }
    }
    result.push(format!("{}{}",&line[..line.len()-1],end));
    result
}
pub fn verify_armature_obj(obj_type:Option<&str>)->bool{ obj_type==Some("ARMATURE") }
pub fn verify_mesh_obj(obj_type:Option<&str>)->bool{ obj_type==Some("MESH") }
/// IdPropSequence operations vocabulary.
pub const ID_PROP_SEQUENCE_OPS:&[&str]=&["getitem","setitem","iter","add","clear","move","remove"];
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn misc(){
  assert_eq!(shuffle_keys().len(),48);
  assert!((linsrgb_to_srgb(1.0)-1.0).abs()<1e-9);
  assert_eq!(pairwise(&[1,2,3]),vec![(1,2),(2,3)]);
  assert_eq!(choose_next_uid(&[],0),0); assert_eq!(choose_next_uid(&[2,5],0),6);
  let lines=wrap_list_to_lines("x = ",('(',')'),&["aaaa".into(),"bbbb".into(),"cccc".into()],12,4);
  assert!(lines.len()>1);
  assert!((angle_on_plane([0.,0.,1.],[1.,0.,0.],[0.,1.,0.]).abs()-std::f64::consts::FRAC_PI_2).abs()<1e-9);
 } }
