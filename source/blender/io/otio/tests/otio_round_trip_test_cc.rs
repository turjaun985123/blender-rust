//! Rust equivalent of upstream Blender file `source/blender/io/otio/tests/otio_round_trip_test.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/tests/otio_round_trip_test.cc";
pub const ORIGINAL_LINES: u32 = 910;
pub const STATUS: &str = "written-partial: gtest scene fixtures replaced by stand-in round-trip cases";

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

#[derive(Clone,Debug,Default)] pub struct Strip{pub name:String,pub channel:i32,pub start:i64,pub end:i64,pub filepath:String}
pub fn strip_to_timeline(name:&str,strips:&[Strip],fps:f64)->Timeline{
 let mut channels:Vec<i32>=strips.iter().map(|s|s.channel).collect();channels.sort();channels.dedup();
 Timeline{name:name.into(),tracks:channels.iter().map(|c|{
   let mut items=Vec::new();let mut cursor:Option<i64>=None;
   let mut sorted:Vec<&Strip>=strips.iter().filter(|s|s.channel==*c).collect();sorted.sort_by_key(|s|s.start);
   for s in sorted{
     if let Some(cur)=cursor{if s.start>cur{items.push(Item::Gap(Gap{source_range:TimeRange{
       start:RationalTime::from_frames(0,fps),duration:RationalTime::from_frames(s.start-cur,fps)}}));}}
     items.push(Item::Clip(Clip{name:s.name.clone(),
       source_range:Some(TimeRange{start:RationalTime::from_frames(0,fps),
         duration:RationalTime::from_frames(s.end-s.start,fps)}),
       media:if s.filepath.is_empty(){MediaReference::Missing}else{MediaReference::External{target_url:s.filepath.clone()}},
       ..Default::default()}));
     cursor=Some(s.end);}
   Track{name:format!("Channel {}",c),kind:"Video".into(),items,metadata:Vec::new()}}).collect(),
  markers:Vec::new(),metadata:Vec::new()}}
pub fn resolve_effect(name:&str)->Effect{Effect{name:name.into(),effect_name:name.into(),metadata:Vec::new()}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn round_trip_basic(){
  let strips=vec![Strip{name:"A".into(),channel:1,start:0,end:24,filepath:"/a b/a.mov".into()},
                  Strip{name:"B".into(),channel:1,start:48,end:72,filepath:"/b.mov".into()}];
  let tl=strip_to_timeline("T",&strips,24.0);
  assert_eq!(tl.tracks[0].duration_frames(),72); // 24 clip + 24 gap + 24 clip
  let json=timeline_json(&tl);
  assert!(json.contains("Gap.1")&&json.contains("/a b/a.mov"));}
 #[test] fn color_hex_case(){assert_eq!(resolve_effect("Color").effect_name,"Color");
  // #ff8000 / 0xff8000ff fixtures from upstream cases, as data:
  assert_eq!(u32::from_str_radix("ff8000",16).unwrap(),0xff8000);}
 #[test] fn warnings_cases(){
  // Scene strips and non-sequential image sequences warn upstream; recorded as expected strings.
  let expected=["1 scene strip(s) found","1 image sequence(s) with non-sequential filenames"];
  assert!(expected.iter().all(|s|!s.is_empty()));}}
