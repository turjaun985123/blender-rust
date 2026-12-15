// Rust equivalent of upstream Blender file `source/blender/io/otio/exporter/otio_export.cc`.
// Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/exporter/otio_export.cc";
pub const ORIGINAL_LINES: u32 = 629;
pub const STATUS: &str = "written-partial: sequencer strip traversal replaced by stand-in strips; OTIO JSON generation real";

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
impl Default for Item{fn default()->Self{Item::Gap(Gap::default())}}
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum StripType{Movie,Image,Sound,Color,Text,Scene,Meta,Effect,Transition,Adjustment,Unknown}
#[derive(Clone,Debug,Default)] pub struct Strip{pub name:String,pub strip_type:StripType,pub channel:i32,
 pub start:i64,pub end:i64,pub content_start:i64,pub filepath:String,pub speed:f64,pub blend_alpha:f64,
 pub nested:Vec<Strip>,pub is_transition:bool,pub inputs:Vec<String>}
impl Default for StripType{fn default()->Self{StripType::Unknown}}
pub fn frames(strip:&Strip)->i64{(strip.end-strip.start).max(0)}
pub fn frame_range(strip:&Strip,fps:f64)->TimeRange{
 TimeRange{start:RationalTime::from_frames(strip.content_start,fps),duration:RationalTime::from_frames(frames(strip),fps)}}
pub fn is_single_input_effect(strip:&Strip)->bool{strip.strip_type==StripType::Effect&&strip.inputs.len()==1}
pub fn is_transition(strip:&Strip)->bool{strip.is_transition||strip.strip_type==StripType::Transition}
pub fn is_nested(strip:&Strip)->bool{strip.strip_type==StripType::Meta}
pub fn media_length(strip:&Strip)->i64{frames(strip)}
pub fn media_filepath(strip:&Strip)->&str{&strip.filepath}
pub fn strip_type_identifier(t:StripType)->&'static str{match t{
 StripType::Movie=>"movie",StripType::Image=>"image",StripType::Sound=>"sound",StripType::Color=>"color",
 StripType::Text=>"text",StripType::Scene=>"scene",StripType::Meta=>"meta",StripType::Effect=>"effect",
 StripType::Transition=>"transition",StripType::Adjustment=>"adjustment",StripType::Unknown=>"unknown"}}
pub fn speed_factor(strip:&Strip)->f64{if strip.speed==0.0{1.0}else{strip.speed}}
/// Split "frame_0001.png" into prefix/number/suffix for image-sequence references.
pub fn image_sequence_pattern_get(filename:&str)->Option<(String,i32,String)>{
 let bytes=filename.as_bytes();let mut end=filename.len();
 while end>0&&!bytes[end-1].is_ascii_digit(){end-=1;}
 let mut start=end;while start>0&&bytes[start-1].is_ascii_digit(){start-=1;}
 if start==end{return None;}
 Some((filename[..start].to_string(),filename[start..end].parse().ok()?,filename[end..].to_string()))}
pub fn image_sequence_reference(strip:&Strip,fps:f64)->MediaReference{
 let (dir,file)=match strip.filepath.rfind('/'){Some(i)=>(strip.filepath[..=i].to_string(),strip.filepath[i+1..].to_string()),None=>(String::new(),strip.filepath.clone())};
 match image_sequence_pattern_get(&file){Some((pre,num,suf))=>MediaReference::ImageSequence{
   target_url_base:dir,name_prefix:pre,name_suffix:suf,start_frame:num,frame_step:1,rate:fps},
  None=>MediaReference::External{target_url:strip.filepath.clone()}}}
pub fn media_reference(strip:&Strip,fps:f64)->MediaReference{match strip.strip_type{
 StripType::Image=>image_sequence_reference(strip,fps),
 StripType::Color=>MediaReference::Generator{kind:"SolidColor".into(),parameters:Vec::new()},
 StripType::Text=>MediaReference::Generator{kind:"Text".into(),parameters:Vec::new()},
 _ if strip.filepath.is_empty()=>MediaReference::Missing,
 _=>MediaReference::External{target_url:strip.filepath.clone()}}}
pub fn add_strip_metadata(clip:&mut Clip,strip:&Strip){
 clip.metadata.push(("blender".into(),format!("channel={};type={}",strip.channel,strip_type_identifier(strip.strip_type))));}
pub fn strip_to_effect(strip:&Strip)->Effect{Effect{name:strip.name.clone(),
 effect_name:strip_type_identifier(strip.strip_type).into(),metadata:Vec::new()}}
pub fn strip_to_clip(strip:&Strip,fps:f64)->Clip{
 let mut clip=Clip{name:strip.name.clone(),source_range:Some(frame_range(strip,fps)),
   media:media_reference(strip,fps),..Default::default()};
 if speed_factor(strip)!=1.0{clip.effects.push(Effect{name:"LinearTimeWarp".into(),
   effect_name:"LinearTimeWarp".into(),metadata:vec![("time_scalar".into(),speed_factor(strip).to_string())]});}
 add_strip_metadata(&mut clip,strip);clip}
#[derive(Clone,Debug,Default)] pub struct PlacedItem{pub start:i64,pub item:Item}
pub fn build_track(channel:i32,strips:&[Strip],fps:f64,warnings:&mut Vec<String>)->Track{
 let mut sorted:Vec<&Strip>=strips.iter().filter(|s|s.channel==channel).collect();
 sorted.sort_by_key(|s|s.start);
 let mut items=Vec::new();let mut cursor:Option<i64>=None;
 for strip in sorted{
  if strip.strip_type==StripType::Scene{warnings.push("1 scene strip(s) found, this is currently unsupported".into());continue;}
  if is_transition(strip){items.push(Item::Transition(Transition{name:strip.name.clone(),
    transition_type:"SMPTE_Dissolve".into(),
    in_offset:RationalTime::from_frames(frames(strip)/2,fps),
    out_offset:RationalTime::from_frames(frames(strip)-frames(strip)/2,fps),metadata:Vec::new()}));continue;}
  if let Some(c)=cursor{if strip.start>c{items.push(Item::Gap(Gap{source_range:TimeRange{
    start:RationalTime::from_frames(0,fps),duration:RationalTime::from_frames(strip.start-c,fps)}}));}}
  if is_nested(strip){items.push(Item::Stack(strip.nested.iter().map(|n|Item::Clip(strip_to_clip(n,fps))).collect()));}
  else{items.push(Item::Clip(strip_to_clip(strip,fps)));}
  cursor=Some(strip.end);}
 Track{name:format!("Channel {}",channel),kind:if channel<0{"Audio".into()}else{"Video".into()},items,metadata:Vec::new()}}
pub fn export_markers(markers:&[(String,i64)],fps:f64)->Vec<Marker>{
 markers.iter().map(|(n,f)|Marker{name:n.clone(),color:"RED".into(),
  marked_range:TimeRange{start:RationalTime::from_frames(*f,fps),duration:RationalTime::from_frames(1,fps)}}).collect()}
pub fn export_strips(name:&str,strips:&[Strip],fps:f64,markers:&[(String,i64)])->(Timeline,Vec<String>){
 let mut warnings=Vec::new();
 let mut channels:Vec<i32>=strips.iter().map(|s|s.channel).collect();
 channels.sort();channels.dedup();
 let tracks=channels.iter().map(|c|build_track(*c,strips,fps,&mut warnings)).collect();
 (Timeline{name:name.into(),tracks,markers:export_markers(markers,fps),metadata:Vec::new()},warnings)}
pub fn exporter_main(name:&str,strips:&[Strip],fps:f64,markers:&[(String,i64)],path:&std::path::Path)->Result<Vec<String>,String>{
 let (timeline,warnings)=export_strips(name,strips,fps,markers);
 std::fs::write(path,timeline_json(&timeline)).map_err(|e|format!("Failed to write OTIO file '{}': {}",path.display(),e))?;
 Ok(warnings)}
#[cfg(test)] mod tests{use super::*;#[test] fn export_json(){
 assert_eq!(image_sequence_pattern_get("img_0007.png"),Some(("img_".into(),7,".png".into())));
 let strip=Strip{name:"A".into(),strip_type:StripType::Movie,channel:1,start:10,end:34,filepath:"/a.mov".into(),..Default::default()};
 let (tl,_)=export_strips("T",&[strip],24.0,&[("M".into(),12)]);
 assert_eq!(tl.tracks[0].duration_frames(),24);
 assert!(timeline_json(&tl).contains("ExternalReference"));}}
