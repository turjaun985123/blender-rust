//! Bridge port of `source/blender/python/generic/idprop_py_api.cc`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/idprop_py_api.cc";
pub const ORIGINAL_LINES: u32 = 2929;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, buffer protocol, module init) and live IDProperty/DNA storage not implemented; bridge logic over stand-ins only";


use std::collections::BTreeMap;
/// Python value stand-in for conversion in both directions.
#[derive(Clone,Debug,PartialEq)]
pub enum PyValue{None,Bool(bool),Int(i64),Float(f64),Str(String),Bytes(Vec<u8>),List(Vec<PyValue>),Dict(Vec<(String,PyValue)>),Id(Option<u64>)}
impl PyValue{
    pub fn type_name(&self)->&'static str{match self{PyValue::None=>"NoneType",PyValue::Bool(_)=>"bool",PyValue::Int(_)=>"int",PyValue::Float(_)=>"float",PyValue::Str(_)=>"str",PyValue::Bytes(_)=>"bytes",PyValue::List(_)=>"list",PyValue::Dict(_)=>"dict",PyValue::Id(_)=>"ID"}}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum ArrayElem{Int(i32),Float(f32),Double(f64),Bool(bool)}
impl ArrayElem{
    pub fn typecode(&self)->char{match self{ArrayElem::Int(_)=>'i',ArrayElem::Float(_)=>'f',ArrayElem::Double(_)=>'d',ArrayElem::Bool(_)=>'b'}}
    pub fn to_py(&self)->PyValue{match self{ArrayElem::Int(v)=>PyValue::Int(*v as i64),ArrayElem::Float(v)=>PyValue::Float(*v as f64),ArrayElem::Double(v)=>PyValue::Float(*v),ArrayElem::Bool(v)=>PyValue::Bool(*v)}}
    pub fn as_f64(&self)->f64{match self{ArrayElem::Int(v)=>*v as f64,ArrayElem::Float(v)=>*v as f64,ArrayElem::Double(v)=>*v,ArrayElem::Bool(v)=>if *v{1.0}else{0.0}}}
}
#[derive(Clone,Debug,PartialEq)]
pub enum PropValue{String(String),Int(i32),Float(f32),Double(f64),Bool(bool),Group(BTreeMap<String,IdProperty>),Id(Option<u64>),Array(Vec<ArrayElem>),IdArray(Vec<Option<u64>>)}
impl PropValue{
    pub fn typecode(&self)->char{match self{PropValue::String(_)=>'S',PropValue::Int(_)=>'i',PropValue::Float(_)=>'f',PropValue::Double(_)=>'d',PropValue::Bool(_)=>'b',PropValue::Group(_)=>'G',PropValue::Id(_)=>'P',PropValue::Array(_)=>'A',PropValue::IdArray(_)=>'a'}}
}
#[derive(Clone,Debug,PartialEq)]
pub struct IdProperty{pub name:String,pub value:PropValue}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum IdPropError{UnsupportedType(&'static str),KeyNotFound(String),IndexOutOfRange,MixedArrayTypes,ChangedDuringIteration,InvalidName}
impl std::fmt::Display for IdPropError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{:?}",self)}}
impl std::error::Error for IdPropError{}
// ---- IDProperty -> Python -------------------------------------------------
pub fn idprop_py_from_idp(prop:&IdProperty)->PyValue{
    match &prop.value{
        PropValue::String(s)=>PyValue::Str(s.clone()),
        PropValue::Int(v)=>PyValue::Int(*v as i64),
        PropValue::Float(v)=>PyValue::Float(*v as f64),
        PropValue::Double(v)=>PyValue::Float(*v),
        PropValue::Bool(v)=>PyValue::Bool(*v),
        PropValue::Id(id)=>PyValue::Id(*id),
        PropValue::Array(items)=>PyValue::List(items.iter().map(|e|e.to_py()).collect()),
        PropValue::IdArray(items)=>PyValue::List(items.iter().map(|id|PyValue::Id(*id)).collect()),
        PropValue::Group(group)=>PyValue::Dict(group.values().map(|p|(p.name.clone(),idprop_py_from_idp(p))).collect()),
    }
}
/// Group values wrap as a group object rather than a plain dict upstream;
/// here `wrap_data` keeps the group, `map_data_to_py` unwraps scalars.
pub fn wrap_data(prop:&IdProperty)->PyValue{idprop_py_from_idp(prop)}
pub fn map_data_to_py(prop:&IdProperty)->PyValue{idprop_py_from_idp(prop)}
// ---- Python -> IDProperty -------------------------------------------------
fn array_elem(v:&PyValue)->Result<ArrayElem,IdPropError>{
    match v{
        // bool must be checked before int, as in Python.
        PyValue::Bool(b)=>Ok(ArrayElem::Bool(*b)),
        PyValue::Int(i)=>Ok(ArrayElem::Int(*i as i32)),
        PyValue::Float(f)=>Ok(ArrayElem::Float(*f as f32)),
        other=>Err(IdPropError::UnsupportedType(other.type_name())),
    }
}
/// Sequence conversion: homogeneous numeric/bool lists become arrays,
/// ID lists become ID arrays, nested dicts in lists are rejected.
pub fn idp_from_py_sequence(items:&[PyValue])->Result<PropValue,IdPropError>{
    if items.iter().all(|v|matches!(v,PyValue::Id(_))){
        return Ok(PropValue::IdArray(items.iter().map(|v|if let PyValue::Id(id)=v{*id}else{None}).collect()));
    }
    let mut out=Vec::with_capacity(items.len());
    let mut code:Option<char>=None;
    for v in items{
        let e=array_elem(v)?;
        match code{None=>code=Some(e.typecode()),Some(c) if c!=e.typecode()=>{
            // int/float mixes promote to float, matching sequence typing.
            if (c=='i'&&e.typecode()=='f')||(c=='f'&&e.typecode()=='i'){
                out=out.into_iter().map(|x:ArrayElem|ArrayElem::Float(x.as_f64() as f32)).collect();
                code=Some('f');
                out.push(ArrayElem::Float(e.as_f64() as f32));
                continue;
            }
            return Err(IdPropError::MixedArrayTypes);
        }_=>{}}
        out.push(e);
    }
    Ok(PropValue::Array(out))
}
pub fn idp_from_py_mapping(pairs:&[(String,PyValue)])->Result<PropValue,IdPropError>{
    let mut group=BTreeMap::new();
    for (name,value) in pairs{
        let prop=from_py_object(None,name,value,false,true)?.ok_or(IdPropError::UnsupportedType(value.type_name()))?;
        group.insert(name.clone(),prop);
    }
    Ok(PropValue::Group(group))
}
fn convert_to_existing(existing:&PropValue,value:&PyValue)->Result<PropValue,IdPropError>{
    // With conversion enabled the existing type wins where possible.
    Ok(match (existing,value){
        (PropValue::Int(_),PyValue::Float(f))=>PropValue::Int(*f as i32),
        (PropValue::Float(_),PyValue::Int(i))=>PropValue::Float(*i as f32),
        (PropValue::Double(_),PyValue::Int(i))=>PropValue::Double(*i as f64),
        (PropValue::Bool(_),PyValue::Int(i))=>PropValue::Bool(*i!=0),
        (PropValue::String(_),PyValue::Bytes(b))=>PropValue::String(String::from_utf8_lossy(b).into_owned()),
        _=>return from_py_object(None,"",value,false,true)?.map(|p|p.value).ok_or(IdPropError::UnsupportedType(value.type_name())),
    })
}
/// Core conversion. `can_create=false` with no existing property is a no-op.
pub fn from_py_object(existing:Option<&IdProperty>,name:&str,value:&PyValue,do_conversion:bool,can_create:bool)->Result<Option<IdProperty>,IdPropError>{
    if existing.is_none()&&!can_create{return Ok(None);}
    if let Some(prop)=existing{
        if do_conversion{
            return Ok(Some(IdProperty{name:prop.name.clone(),value:convert_to_existing(&prop.value,value)?}));
        }
    }
    let prop_value=match value{
        PyValue::Bool(b)=>PropValue::Bool(*b),
        PyValue::Int(i)=>PropValue::Int(*i as i32),
        PyValue::Float(f)=>PropValue::Float(*f as f32),
        PyValue::Str(s)=>PropValue::String(s.clone()),
        PyValue::Bytes(b)=>PropValue::String(String::from_utf8_lossy(b).into_owned()),
        PyValue::Id(id)=>PropValue::Id(*id),
        PyValue::List(items)=>idp_from_py_sequence(items)?,
        PyValue::Dict(pairs)=>idp_from_py_mapping(pairs)?,
        PyValue::None=>return Err(IdPropError::UnsupportedType("NoneType")),
    };
    let prop_name=existing.map(|p|p.name.clone()).unwrap_or_else(||name.to_string());
    Ok(Some(IdProperty{name:prop_name,value:prop_value}))
}
/// Validate a mapping assignment and create/replace the child property.
pub fn map_validate_and_create(group:&mut BTreeMap<String,IdProperty>,key:&str,value:&PyValue)->Result<bool,IdPropError>{
    if key.is_empty(){return Err(IdPropError::InvalidName);}
    let existing=group.get(key).cloned();
    match from_py_object(existing.as_ref(),key,value,true,true)?{
        Some(prop)=>{group.insert(key.to_string(),prop);Ok(true)}
        None=>Ok(false),
    }
}
pub fn wrap_set_map_item(group:&mut BTreeMap<String,IdProperty>,key:&str,value:&PyValue)->Result<(),IdPropError>{
    map_validate_and_create(group,key,value).map(|_|())
}
// ---- IDPropertyGroup mapping protocol -------------------------------------
#[derive(Clone,Debug,Default,PartialEq)]
pub struct IdGroup{pub name:String,pub props:BTreeMap<String,IdProperty>}
impl IdGroup{
    pub fn new(name:&str)->Self{Self{name:name.to_string(),props:BTreeMap::new()}}
    pub fn get_name(&self)->&str{&self.name}
    pub fn set_name(&mut self,name:&str){self.name=name.to_string();}
    pub fn len(&self)->usize{self.props.len()}
    pub fn is_empty(&self)->bool{self.props.is_empty()}
    pub fn contains(&self,key:&str)->bool{self.props.contains_key(key)}
    pub fn map_get_item(&self,key:&str)->Result<PyValue,IdPropError>{
        self.props.get(key).map(idprop_py_from_idp).ok_or_else(||IdPropError::KeyNotFound(key.to_string()))
    }
    pub fn map_set_item(&mut self,key:&str,value:Option<&PyValue>)->Result<(),IdPropError>{
        match value{
            // Assigning None / deleting removes the property.
            None|Some(PyValue::None)=>{self.props.remove(key);Ok(())}
            Some(v)=>wrap_set_map_item(&mut self.props,key,v),
        }
    }
    pub fn get(&self,key:&str,default:PyValue)->PyValue{self.map_get_item(key).unwrap_or(default)}
    pub fn pop(&mut self,key:&str,default:Option<PyValue>)->Result<PyValue,IdPropError>{
        match self.props.remove(key){
            Some(prop)=>Ok(idprop_py_from_idp(&prop)),
            None=>default.ok_or_else(||IdPropError::KeyNotFound(key.to_string())),
        }
    }
    pub fn keys(&self)->Vec<String>{self.props.keys().cloned().collect()}
    pub fn values(&self)->Vec<PyValue>{self.props.values().map(idprop_py_from_idp).collect()}
    pub fn items(&self)->Vec<(String,PyValue)>{self.props.values().map(|p|(p.name.clone(),idprop_py_from_idp(p))).collect()}
    pub fn update(&mut self,other:&[(String,PyValue)])->Result<(),IdPropError>{
        for (k,v) in other{self.map_set_item(k,Some(v))?;}
        Ok(())
    }
    pub fn clear(&mut self){self.props.clear();}
    pub fn to_dict(&self)->PyValue{PyValue::Dict(self.items())}
    pub fn repr(&self)->String{format!("<bpy id property group [{} properties]>",self.len())}
    pub fn iter_keys(&self)->GroupIter{GroupIter::new(self.keys(),IterKind::Keys,false)}
    pub fn view_keys(&self)->GroupView{GroupView{keys:self.keys(),kind:IterKind::Keys,reversed:false,group:self.clone()}}
    pub fn view_values(&self)->GroupView{GroupView{keys:self.keys(),kind:IterKind::Values,reversed:false,group:self.clone()}}
    pub fn view_items(&self)->GroupView{GroupView{keys:self.keys(),kind:IterKind::Items,reversed:false,group:self.clone()}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum IterKind{Keys,Values,Items}
#[derive(Clone,Debug,PartialEq)]
pub struct GroupIter{pub keys:Vec<String>,pub pos:usize,pub len_init:usize,pub kind:IterKind,pub reversed:bool}
impl GroupIter{
    pub fn new(mut keys:Vec<String>,kind:IterKind,reversed:bool)->Self{
        let len_init=keys.len();
        if reversed{keys.reverse();}
        Self{keys,pos:0,len_init,kind,reversed}
    }
    /// Mutation during iteration is an error upstream.
    pub fn next_key(&mut self,current_len:usize)->Result<Option<String>,IdPropError>{
        if current_len!=self.len_init{return Err(IdPropError::ChangedDuringIteration);}
        let v=self.keys.get(self.pos).cloned();
        if v.is_some(){self.pos+=1;}
        Ok(v)
    }
}
#[derive(Clone,Debug,PartialEq)]
pub struct GroupView{pub keys:Vec<String>,pub kind:IterKind,pub reversed:bool,pub group:IdGroup}
impl GroupView{
    pub fn len(&self)->usize{self.keys.len()}
    pub fn is_empty(&self)->bool{self.keys.is_empty()}
    pub fn contains_key(&self,key:&str)->bool{self.keys.iter().any(|k|k==key)}
    pub fn contains_value(&self,value:&PyValue)->bool{self.group.values().iter().any(|v|v==value)}
    pub fn contains_item(&self,key:&str,value:&PyValue)->bool{self.group.get(key,PyValue::None)==*value&&self.contains_key(key)}
    pub fn reversed_view(&self)->GroupView{let mut keys=self.keys.clone();keys.reverse();GroupView{keys,kind:self.kind,reversed:!self.reversed,group:self.group.clone()}}
    pub fn iter(&self)->GroupIter{GroupIter{keys:self.keys.clone(),pos:0,len_init:self.keys.len(),kind:self.kind,reversed:self.reversed}}
}
// ---- IDPropertyArray sequence protocol ------------------------------------
#[derive(Clone,Debug,PartialEq)]
pub struct IdArray{pub items:Vec<ArrayElem>}
impl IdArray{
    pub fn len(&self)->usize{self.items.len()}
    pub fn is_empty(&self)->bool{self.items.is_empty()}
    pub fn typecode(&self)->char{self.items.first().map(|e|e.typecode()).unwrap_or('f')}
    pub fn to_list(&self)->Vec<PyValue>{self.items.iter().map(|e|e.to_py()).collect()}
    fn norm(&self,index:isize)->Result<usize,IdPropError>{
        let n=self.items.len() as isize;
        let i=if index<0{index+n}else{index};
        if i<0||i>=n{Err(IdPropError::IndexOutOfRange)}else{Ok(i as usize)}
    }
    pub fn subscript(&self,index:isize)->Result<PyValue,IdPropError>{Ok(self.items[self.norm(index)?].to_py())}
    pub fn ass_subscript(&mut self,index:isize,value:&PyValue)->Result<(),IdPropError>{
        let i=self.norm(index)?;
        let elem=array_elem(value)?;
        // Element type is fixed by the array; convert numerically.
        self.items[i]=match self.items[i]{
            ArrayElem::Int(_)=>ArrayElem::Int(elem.as_f64() as i32),
            ArrayElem::Float(_)=>ArrayElem::Float(elem.as_f64() as f32),
            ArrayElem::Double(_)=>ArrayElem::Double(elem.as_f64()),
            ArrayElem::Bool(_)=>ArrayElem::Bool(elem.as_f64()!=0.0),
        };
        Ok(())
    }
    pub fn slice(&self,start:Option<isize>,stop:Option<isize>)->Vec<PyValue>{
        let n=self.items.len() as isize;
        let norm=|v:Option<isize>,d:isize|{let mut x=v.unwrap_or(d);if x<0{x+=n;}x.clamp(0,n)};
        let (a,b)=(norm(start,0),norm(stop,n));
        if a>=b{Vec::new()}else{self.items[a as usize..b as usize].iter().map(|e|e.to_py()).collect()}
    }
    pub fn ass_slice(&mut self,start:Option<isize>,stop:Option<isize>,values:&[PyValue])->Result<(),IdPropError>{
        let n=self.items.len() as isize;
        let norm=|v:Option<isize>,d:isize|{let mut x=v.unwrap_or(d);if x<0{x+=n;}x.clamp(0,n)};
        let (a,b)=(norm(start,0) as usize,norm(stop,n) as usize);
        let mut elems=Vec::new();
        for v in values{elems.push(array_elem(v)?);}
        if a<=b{self.items.splice(a..b,elems);}
        Ok(())
    }
    /// Buffer format character for the element type.
    pub fn buffer_format(&self)->char{match self.typecode(){'i'=>'i','f'=>'f','d'=>'d','b'=>'b',_=>'f'}}
    pub fn repr(&self)->String{format!("<bpy id property array [{}]>",self.len())}
}
/// Array subtype from a buffer format string + item size.
pub fn array_type_from_formatstr(format:&str,item_size:usize)->Option<char>{
    match (format,item_size){("i",4)=>Some('i'),("f",4)=>Some('f'),("d",8)=>Some('d'),("b",1)=>Some('b'),("l",8)=>Some('i'),_=>None}
}
pub const GROUP_METHODS:[&str;8]=["pop","keys","values","items","update","get","to_dict","clear"];
pub const ARRAY_METHODS:[&str;1]=["to_list"];
pub fn idprop_init_types()->Vec<&'static str>{vec!["IDPropertyGroup","IDPropertyArray"]}
#[cfg(test)] mod tests{use super::*;
#[test]fn group_ops(){let mut g=IdGroup::new("root");
g.map_set_item("hp",Some(&PyValue::Int(10))).unwrap();
g.map_set_item("tags",Some(&PyValue::List(vec![PyValue::Int(1),PyValue::Float(2.0)]))).unwrap();
assert_eq!(g.get("hp",PyValue::None),PyValue::Int(10));
assert_eq!(g.map_get_item("tags").unwrap(),PyValue::List(vec![PyValue::Float(1.0),PyValue::Float(2.0)]));
assert_eq!(g.pop("hp",None).unwrap(),PyValue::Int(10));
assert!(g.pop("hp",None).is_err());
g.map_set_item("tags",None).unwrap();assert!(g.is_empty());}
#[test]fn nested_and_array(){let v=PyValue::Dict(vec![("a".into(),PyValue::Dict(vec![("b".into(),PyValue::Bool(true))]))]);
let p=from_py_object(None,"root",&v,false,true).unwrap().unwrap();
assert_eq!(idprop_py_from_idp(&p),v);
let mut arr=IdArray{items:vec![ArrayElem::Int(1),ArrayElem::Int(2)]};
arr.ass_subscript(-1,&PyValue::Float(9.7)).unwrap();
assert_eq!(arr.to_list(),vec![PyValue::Int(1),PyValue::Int(9)]);
assert_eq!(arr.typecode(),'i');}
#[test]fn iter_guard(){let mut g=IdGroup::new("r");g.map_set_item("a",Some(&PyValue::Int(1))).unwrap();
let mut it=g.iter_keys();assert_eq!(it.next_key(1).unwrap(),Some("a".to_string()));
assert!(it.next_key(2).is_err());}}
