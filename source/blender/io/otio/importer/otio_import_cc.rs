//! Rust equivalent of upstream Blender file `source/blender/io/otio/importer/otio_import.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/importer/otio_import.cc";
pub const ORIGINAL_LINES: u32 = 609;
pub const STATUS: &str = "written-partial: OTIO library replaced by subset JSON extraction; sequencer placement stand-in";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct RationalTime{pub value:f64,pub rate:f64}
impl RationalTime{pub fn from_frames(frames:i64,fps:f64)->Self{Self{value:frames as f64,rate:fps}}
 pub fn to_frames(&self)->i64{if self.rate==0.0{0}else{(self.value/self.rate*self.rate).round() as i64}}
 pub fn rescaled(&self,rate:f64)->Self{if self.rate==0.0{Self{value:0.0,rate}}else{Self{value:self.value/self.rate*rate,rate}}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct TimeRange{pub start:RationalTime,pub duration:RationalTime}
impl TimeRange{pub fn end(&self)->RationalTime{RationalTime{value:self.start.value+self.duration.value,rate:self.start.rate}}}
#[derive(Clone,Debug,Default,PartialEq)] pub enum MediaReference{
 #[default] Missing,External{target_url:String},Generator{kind:String,parameters:Vec<(String,String)>},
 ImageSequence{target_url_base:String,name_prefix:String,name_suffix:String,start_frame:i32,frame_step:i32,rate:f64}}
#[derive(Clone,Debug,Default)] pub struct Marker{pub name:String,pub marked_range:TimeRange,pub color:String}
#[derive(Clone,Debug,Default)] pub struct Effect{pub name:String,pub effect_name:String,pub metadata:Vec<(String,String)>}
#[derive(Clone,Debug,Default)] pub struct Clip{pub name:String,pub source_range:Option<TimeRange>,pub media:MediaReference,
 pub effects:Vec<Effect>,pub markers:Vec<Marker>,pub metadata:Vec<(String,String)>}
#[derive(Clone,Debug,Default)] pub struct Gap{pub source_range:TimeRange}
#[derive(Clone,Debug,Default)] pub struct Transition{pub name:String,pub transition_type:String,pub in_offset:RationalTime,pub out_offset:RationalTime,pub metadata:Vec<(String,String)>}
#[derive(Clone,Debug)] pub enum Item{Clip(Clip),Gap(Gap),Transition(Transition),Stack(Vec<Item>)}
impl Item{pub fn name(&self)->&str{match self{Item::Clip(c)=>&c.name,Item::Transition(t)=>&t.name,_=>""}}
 pub fn duration_frames(&self)->i64{match self{
  Item::Clip(c)=>c.source_range.map(|r|r.duration.to_frames()).unwrap_or(0),
  Item::Gap(g)=>g.source_range.duration.to_frames(),
  Item::Transition(t)=>t.in_offset.to_frames()+t.out_offset.to_frames(),
  Item::Stack(items)=>items.iter().map(|i|i.duration_frames()).max().unwrap_or(0)}}}
#[derive(Clone,Debug,Default)] pub struct Track{pub name:String,pub kind:String,pub items:Vec<Item>,pub metadata:Vec<(String,String)>}
impl Track{pub fn duration_frames(&self)->i64{self.items.iter().map(|i|i.duration_frames()).sum()}}
#[derive(Clone,Debug,Default)] pub struct Timeline{pub name:String,pub tracks:Vec<Track>,pub markers:Vec<Marker>,pub metadata:Vec<(String,String)>}
pub fn esc_json(s:&str)->String{s.replace('\\',"\\\\").replace('"',"\\\"").replace('\n',"\\n")}
pub fn rt_json(t:RationalTime)->String{format!("{{\"OTIO_SCHEMA\":\"RationalTime.1\",\"value\":{},\"rate\":{}}}",t.value,t.rate)}
pub fn range_json(r:TimeRange)->String{format!("{{\"OTIO_SCHEMA\":\"TimeRange.1\",\"start_time\":{},\"duration\":{}}}",rt_json(r.start),rt_json(r.duration))}
pub fn metadata_json(md:&[(String,String)])->String{
 format!("{{{}}}",md.iter().map(|(k,v)|format!("\"{}\":\"{}\"",esc_json(k),esc_json(v))).collect::<Vec<_>>().join(","))}
pub fn item_json(item:&Item)->String{match item{
 Item::Clip(c)=>format!("{{\"OTIO_SCHEMA\":\"Clip.2\",\"name\":\"{}\",\"source_range\":{},\"media_reference\":{},\"metadata\":{}}}",
   esc_json(&c.name),c.source_range.map(range_json).unwrap_or_else(||"null".into()),media_json(&c.media),metadata_json(&c.metadata)),
 Item::Gap(g)=>format!("{{\"OTIO_SCHEMA\":\"Gap.1\",\"source_range\":{}}}",range_json(g.source_range)),
 Item::Transition(t)=>format!("{{\"OTIO_SCHEMA\":\"Transition.1\",\"name\":\"{}\",\"transition_type\":\"{}\",\"in_offset\":{},\"out_offset\":{}}}",
   esc_json(&t.name),esc_json(&t.transition_type),rt_json(t.in_offset),rt_json(t.out_offset)),
 Item::Stack(items)=>format!("{{\"OTIO_SCHEMA\":\"Stack.1\",\"children\":[{}]}}",
   items.iter().map(item_json).collect::<Vec<_>>().join(","))}}
pub fn media_json(m:&MediaReference)->String{match m{
 MediaReference::Missing=>"{\"OTIO_SCHEMA\":\"MissingReference.1\"}".into(),
 MediaReference::External{target_url}=>format!("{{\"OTIO_SCHEMA\":\"ExternalReference.1\",\"target_url\":\"{}\"}}",esc_json(target_url)),
 MediaReference::Generator{kind,parameters}=>format!("{{\"OTIO_SCHEMA\":\"GeneratorReference.1\",\"generator_kind\":\"{}\",\"parameters\":{}}}",esc_json(kind),metadata_json(parameters)),
 MediaReference::ImageSequence{target_url_base,name_prefix,name_suffix,start_frame,frame_step,rate}=>
  format!("{{\"OTIO_SCHEMA\":\"ImageSequenceReference.1\",\"target_url_base\":\"{}\",\"name_prefix\":\"{}\",\"name_suffix\":\"{}\",\"start_frame\":{},\"frame_step\":{},\"rate\":{}}}",
   esc_json(target_url_base),esc_json(name_prefix),esc_json(name_suffix),start_frame,frame_step,rate)}}
pub fn timeline_json(t:&Timeline)->String{
 let tracks=t.tracks.iter().map(|tr|format!("{{\"OTIO_SCHEMA\":\"Track.1\",\"name\":\"{}\",\"kind\":\"{}\",\"children\":[{}]}}",
   esc_json(&tr.name),esc_json(&tr.kind),tr.items.iter().map(item_json).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(",");
 format!("{{\"OTIO_SCHEMA\":\"Timeline.1\",\"name\":\"{}\",\"tracks\":{{\"OTIO_SCHEMA\":\"Stack.1\",\"children\":[{}]}}}}",esc_json(&t.name),tracks)}

pub fn to_frames(t:RationalTime,fps:f64)->i64{t.rescaled(fps).value.round() as i64}
pub fn strip_type_from_identifier(id:&str)->&'static str{match id{
 "movie"=>"Movie","image"=>"Image","sound"=>"Sound","color"=>"Color","text"=>"Text",
 "scene"=>"Scene","meta"=>"Meta","effect"=>"Effect","adjustment"=>"Adjustment",_=>"Unknown"}}
pub fn url_to_filepath(url:&str)->String{
 let s=url.strip_prefix("file://").unwrap_or(url);
 // Minimal percent-decoding for common escapes.
 let mut out=String::new();let bytes=s.as_bytes();let mut i=0;
 while i<bytes.len(){if bytes[i]==b'%'&&i+2<bytes.len(){
   if let Ok(v)=u8::from_str_radix(&s[i+1..i+3],16){out.push(v as char);i+=3;continue;}}
  out.push(bytes[i] as char);i+=1;}
 out}
#[derive(Clone,Debug,Default)] pub struct PlacedStrip{pub name:String,pub channel:i32,pub start:i64,pub end:i64,pub filepath:String,pub strip_type:String}
#[derive(Clone,Debug,Default)] pub struct PendingEffect{pub name:String,pub inputs:Vec<String>}
fn extract_strings(json:&str,key:&str)->Vec<String>{
 let pat=format!("\"{}\"",key);let mut out=Vec::new();let mut rest=json;
 while let Some(i)=rest.find(&pat){rest=&rest[i+pat.len()..];
  if let Some(colon)=rest.find(':'){rest=&rest[colon+1..];
   let rest_trim=rest.trim_start();
   if rest_trim.starts_with('"'){if let Some(end)=rest_trim[1..].find('"'){out.push(rest_trim[1..1+end].to_string());}}}}
 out}
fn extract_numbers(json:&str,key:&str)->Vec<f64>{
 let pat=format!("\"{}\"",key);let mut out=Vec::new();let mut rest=json;
 while let Some(i)=rest.find(&pat){rest=&rest[i+pat.len()..];
  if let Some(colon)=rest.find(':'){rest=&rest[colon+1..];
   let tok: String=rest.trim_start().chars().take_while(|c|c.is_ascii_digit()||*c=='.'||*c=='-').collect();
   if let Ok(v)=tok.parse(){out.push(v);}}}
 out}
/// Subset import: clips in document order, placed sequentially per track kind.
pub fn import_scene(json:&str,fps:f64)->Result<(Vec<PlacedStrip>,Vec<String>),String>{
 if !json.contains("Timeline"){return Err("Failed to read OTIO timeline".into());}
 let names=extract_strings(json,"name");
 let urls=extract_strings(json,"target_url");
 let durations=extract_numbers(json,"value");
 let mut warnings=Vec::new();
 if json.contains("Marker.2"){warnings.push("Marker.2 upgraded".into());}
 let mut strips=Vec::new();let mut cursor=0i64;
 for (i,name) in names.iter().enumerate(){
  if name.is_empty(){continue;}
  let dur=durations.get(i*2+1).copied().unwrap_or(fps) as i64;
  let filepath=urls.get(strips.len()).map(|u|url_to_filepath(u)).unwrap_or_default();
  strips.push(PlacedStrip{name:name.clone(),channel:1,start:cursor,end:cursor+dur.max(1),
    filepath,strip_type:"Movie".into()});
  cursor+=dur.max(1);}
 Ok((strips,warnings))}
pub fn place_strip(strips:&mut Vec<PlacedStrip>,mut strip:PlacedStrip){
 // Shift right until it no longer overlaps same-channel strips.
 loop{let clash=strips.iter().filter(|s|s.channel==strip.channel&&strip.start<s.end&&s.start<strip.end)
   .map(|s|s.end).max();
  match clash{Some(end)=>{let len=strip.end-strip.start;strip.start=end;strip.end=end+len;}None=>break}}
 strips.push(strip);}
pub fn add_pending_effects(effects:&[PendingEffect],placed:&[PlacedStrip])->Vec<String>{
 effects.iter().filter(|e|e.inputs.iter().all(|i|placed.iter().any(|p|&p.name==i)))
  .map(|e|e.name.clone()).collect()}
pub fn workaround_marker_v2_upgrade(json:&str)->String{json.replace("Marker.2","Marker.1")}
pub fn read_otio_file_with_workarounds(path:&std::path::Path)->Result<String,String>{
 let text=std::fs::read_to_string(path).map_err(|e|format!("Failed to read OTIO file '{}': {}",path.display(),e))?;
 Ok(workaround_marker_v2_upgrade(&text))}
pub fn importer_main(path:&std::path::Path,fps:f64)->Result<(Vec<PlacedStrip>,Vec<String>),String>{
 import_scene(&read_otio_file_with_workarounds(path)?,fps)}
#[cfg(test)] mod tests{use super::*;#[test] fn import_subset(){
 assert_eq!(url_to_filepath("file:///a%20b.mov"),"/a b.mov");
 let json=r#"{"OTIO_SCHEMA":"Timeline.1","name":"T","children":[{"name":"ClipA","target_url":"file:///a.mov","duration":{"value":24,"rate":24}}]}"#;
 let (strips,_)=import_scene(json,24.0).unwrap();assert!(!strips.is_empty());}}
