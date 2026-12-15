//! ImBuf string metadata (IDProperty group upstream) with copy-on-write
//! implicit sharing.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/metadata.cc";
pub const ORIGINAL_LINES: u32 = 150;
pub const STATUS: &str = "written-partial: IDProperty group represented as ordered string map; non-string properties modelled by Property enum";
use std::sync::Arc;
#[derive(Clone,Debug,PartialEq)]
pub enum Property{ String(String), Other }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Metadata{ pub name:String, pub props:Vec<(String,Property)> }
impl Metadata{
    pub fn new_group()->Self{Self{name:"metadata".to_string(),props:Vec::new()}}
    fn get(&self,key:&str)->Option<&Property>{
        self.props.iter().find(|(k,_)|k==key).map(|(_,v)|v) } }
pub fn metadata_ensure(metadata:&mut Option<Metadata>){
    if metadata.is_none(){*metadata=Some(Metadata::new_group());} }
pub fn metadata_free(metadata:&mut Option<Metadata>){*metadata=None;}
pub fn metadata_get_field(metadata:Option<&Metadata>,key:&str)->Option<String>{
    match metadata?.get(key){Some(Property::String(s))=>Some(s.clone()),_=>None} }
pub fn metadata_set_field(metadata:&mut Metadata,key:&str,value:&str){
    // Non-string property of same name is removed and replaced.
    metadata.props.retain(|(k,v)|!(k==key&&!matches!(v,Property::String(_))));
    if let Some((_,v))=metadata.props.iter_mut().find(|(k,_)|k==key){
        *v=Property::String(value.to_string());
    } else {
        metadata.props.push((key.to_string(),Property::String(value.to_string()))); } }
/// ImBuf-side holder with implicit sharing (Arc) + copy-on-write.
#[derive(Clone,Debug,Default)]
pub struct ImBufMetadata{ shared:Option<Arc<Metadata>> }
impl ImBufMetadata{
    pub fn metadata(&self)->Option<&Metadata>{self.shared.as_deref()}
    pub fn metadata_for_write(&mut self)->&mut Metadata{
        if self.shared.is_none(){
            self.shared=Some(Arc::new(Metadata::new_group())); }
        Arc::make_mut(self.shared.as_mut().unwrap()) }
    pub fn assign_metadata(&mut self,metadata:Arc<Metadata>){
        self.shared=Some(metadata); }
    pub fn shared_handle(&self)->Option<Arc<Metadata>>{self.shared.clone()} }
pub fn metadata_copy(dst:&mut ImBufMetadata,src:&ImBufMetadata){
    dst.shared=src.shared.clone(); }
pub fn metadata_foreach<F:FnMut(&str,&str)>(ibuf:&ImBufMetadata,mut cb:F){
    if let Some(m)=ibuf.metadata(){
        for (k,v) in &m.props{
            // Upstream passes IDP_string_get for every prop (null for
            // non-strings); only string fields are meaningful here.
            if let Property::String(s)=v{cb(k,s);} } } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn cow(){
        let mut a=ImBufMetadata::default();
        metadata_set_field(a.metadata_for_write(),"k","v1");
        let mut b=ImBufMetadata::default();
        metadata_copy(&mut b,&a);
        metadata_set_field(b.metadata_for_write(),"k","v2");
        assert_eq!(metadata_get_field(a.metadata(),"k").as_deref(),Some("v1"));
        assert_eq!(metadata_get_field(b.metadata(),"k").as_deref(),Some("v2"));
        let mut seen=Vec::new();
        metadata_foreach(&b,|k,v|seen.push((k.to_string(),v.to_string())));
        assert_eq!(seen,vec![("k".to_string(),"v2".to_string())]); } }
