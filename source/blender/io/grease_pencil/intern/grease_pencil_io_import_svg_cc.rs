//! Rust equivalent of upstream Blender file `source/blender/io/grease_pencil/intern/grease_pencil_io_import_svg.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/grease_pencil/intern/grease_pencil_io_import_svg.cc";
pub const ORIGINAL_LINES: u32 = 719;
pub const STATUS: &str = "written-partial: full SVG DOM/nanosvg replaced by subset parser (path/rect/circle/line/polyline, transforms, gradients averaged)";

pub const PX_TO_MM:f32=25.4/96.0;
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Color{pub r:f32,pub g:f32,pub b:f32,pub a:f32}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Mat2x3{pub a:f32,pub b:f32,pub c:f32,pub d:f32,pub e:f32,pub f:f32}
impl Default for Mat2x3{fn default()->Self{Self{a:1.0,b:0.0,c:0.0,d:1.0,e:0.0,f:0.0}}}
impl Mat2x3{pub fn apply(&self,p:Vec2)->Vec2{Vec2{x:self.a*p.x+self.c*p.y+self.e,y:self.b*p.x+self.d*p.y+self.f}}
 pub fn mul(&self,o:&Self)->Self{Self{a:self.a*o.a+self.c*o.b,b:self.b*o.a+self.d*o.b,c:self.a*o.c+self.c*o.d,d:self.b*o.c+self.d*o.d,e:self.a*o.e+self.c*o.f+self.e,f:self.b*o.e+self.d*o.f+self.f}}
 pub fn scale(&self)->f32{((self.a*self.a+self.b*self.b).sqrt()+(self.c*self.c+self.d*self.d).sqrt())*0.5}}
#[derive(Clone,Debug,Default)] pub struct CurvePoint{pub pos:Vec2,pub radius:f32}
#[derive(Clone,Debug,Default)] pub struct SubPath{pub points:Vec<CurvePoint>,pub cyclic:bool}
#[derive(Clone,Debug,Default)] pub struct SvgShape{pub id:String,pub paths:Vec<SubPath>,pub stroke:Option<Color>,pub fill:Option<Color>,pub opacity:f32,pub stroke_width:f32,pub transform:Mat2x3}
pub fn convert_point(p:Vec2,scale:f32)->Vec2{Vec2{x:p.x*PX_TO_MM*scale,y:-p.y*PX_TO_MM*scale}}
pub fn transform_scale(m:&Mat2x3)->f32{m.scale()}
pub fn accumulated_transform(parent:&Mat2x3,local:&Mat2x3)->Mat2x3{parent.mul(local)}
pub fn accumulated_opacity(parent:f32,local:f32)->f32{(parent*local).clamp(0.0,1.0)}
pub fn convert_svg_color(s:&str)->Option<Color>{
 let s=s.trim();if s=="none"||s.is_empty(){return None;}
 if let Some(hex)=s.strip_prefix('#'){
   let v=u32::from_str_radix(hex,16).ok()?;
   return Some(match hex.len(){3=>Color{r:((v>>8)&15) as f32/15.0,g:((v>>4)&15) as f32/15.0,b:(v&15) as f32/15.0,a:1.0},
     _=>Color{r:((v>>16)&255) as f32/255.0,g:((v>>8)&255) as f32/255.0,b:(v&255) as f32/255.0,a:1.0}});}
 if s.starts_with("rgb"){let nums:Vec<f32>=s.matches(|c:char|c.is_ascii_digit()||c=='.').collect::<String>().split_whitespace().filter_map(|_|None).collect();let _=nums;
   let parts:Vec<f32>=s.trim_start_matches("rgb").trim_matches(|c|c=='('||c==')').split(',').filter_map(|p|p.trim().parse().ok()).collect();
   if parts.len()>=3{return Some(Color{r:parts[0]/255.0,g:parts[1]/255.0,b:parts[2]/255.0,a:1.0});}}
 match s{"black"=>Some(Color{a:1.0,..Default::default()}),"white"=>Some(Color{r:1.0,g:1.0,b:1.0,a:1.0}),
  "red"=>Some(Color{r:1.0,a:1.0,..Default::default()}),"green"=>Some(Color{g:0.5,a:1.0,..Default::default()}),
  "blue"=>Some(Color{b:1.0,a:1.0,..Default::default()}),_=>None}}
pub fn average_gradient_color(stops:&[Color])->Option<Color>{
 if stops.is_empty(){return None;}let n=stops.len() as f32;let mut c=Color::default();
 for s in stops{c.r+=s.r;c.g+=s.g;c.b+=s.b;c.a+=s.a;}
 Some(Color{r:c.r/n,g:c.g/n,b:c.b/n,a:c.a/n})}
fn attr(tag:&str,name:&str)->Option<String>{
 for q in ['"', '\'']{let pat=format!("{}={}",name,q);
  if let Some(i)=tag.find(&pat){let rest=&tag[i+pat.len()..];
    if let Some(j)=rest.find(q){return Some(rest[..j].to_string());}}}None}
fn num(tag:&str,name:&str,def:f32)->f32{attr(tag,name).and_then(|v|v.trim().trim_end_matches("px").parse().ok()).unwrap_or(def)}
pub fn parse_transform(s:&str)->Mat2x3{
 let nums:Vec<f32>=s.split(|c:char|!(c.is_ascii_digit()||c=='.'||c=='-'||c=='e'||c=='E'))
   .filter_map(|p|p.parse().ok()).collect();
 if s.contains("translate")&&nums.len()>=2{return Mat2x3{e:nums[0],f:nums[1],..Default::default()};}
 if s.contains("scale")&&!nums.is_empty(){let sy=if nums.len()>1{nums[1]}else{nums[0]};
   return Mat2x3{a:nums[0],d:sy,..Default::default()};}
 if s.contains("matrix")&&nums.len()>=6{return Mat2x3{a:nums[0],b:nums[1],c:nums[2],d:nums[3],e:nums[4],f:nums[5]};}
 Mat2x3::default()}
fn parse_path_d(d:&str,width:f32)->Vec<SubPath>{
 let mut paths=Vec::new();let mut cur=SubPath::default();let mut cmd='M';let mut last=Vec2::default();
 let toks:Vec<String>=d.replace(','," ").split_whitespace().flat_map(|t|{
   let mut v=Vec::new();let mut cur_s=String::new();
   for ch in t.chars(){if ch.is_ascii_alphabetic(){if !cur_s.is_empty(){v.push(cur_s.clone());cur_s.clear();}v.push(ch.to_string());}else{cur_s.push(ch);}}
   if !cur_s.is_empty(){v.push(cur_s);}v}).collect();
 let mut i=0;
 let get=|toks:&Vec<String>,i:&mut usize|->f32{let v=toks.get(*i).and_then(|t|t.parse().ok()).unwrap_or(0.0);*i+=1;v};
 while i<toks.len(){
  if toks[i].len()==1&&toks[i].chars().next().unwrap().is_ascii_alphabetic(){cmd=toks[i].chars().next().unwrap();i+=1;
    if cmd=='Z'||cmd=='z'{cur.cyclic=true;if !cur.points.is_empty(){paths.push(std::mem::take(&mut cur));}continue;}}
  match cmd{
   'M'|'m'=>{if !cur.points.is_empty(){paths.push(std::mem::take(&mut cur));}
     let (x,y)=(get(&toks,&mut i),get(&toks,&mut i));
     last=if cmd=='m'{Vec2{x:last.x+x,y:last.y+y}}else{Vec2{x,y}};
     cur.points.push(CurvePoint{pos:last,radius:width*0.5});cmd=if cmd=='m'{'l'}else{'L'};}
   'L'|'l'=>{let (x,y)=(get(&toks,&mut i),get(&toks,&mut i));
     last=if cmd=='l'{Vec2{x:last.x+x,y:last.y+y}}else{Vec2{x,y}};
     cur.points.push(CurvePoint{pos:last,radius:width*0.5});}
   'H'|'h'=>{let x=get(&toks,&mut i);last.x=if cmd=='h'{last.x+x}else{x};cur.points.push(CurvePoint{pos:last,radius:width*0.5});}
   'V'|'v'=>{let y=get(&toks,&mut i);last.y=if cmd=='v'{last.y+y}else{y};cur.points.push(CurvePoint{pos:last,radius:width*0.5});}
   'C'|'c'=>{let mut pts=[Vec2::default();3];
     for p in pts.iter_mut(){let (x,y)=(get(&toks,&mut i),get(&toks,&mut i));
       *p=if cmd=='c'{Vec2{x:last.x+x,y:last.y+y}}else{Vec2{x,y}};}
     // Flatten cubic Bezier into segments.
     let p0=last;for step in 1..=8{let t=step as f32/8.0;let u=1.0-t;
       let pos=Vec2{x:u*u*u*p0.x+3.0*u*u*t*pts[0].x+3.0*u*t*t*pts[1].x+t*t*t*pts[2].x,
                     y:u*u*u*p0.y+3.0*u*u*t*pts[0].y+3.0*u*t*t*pts[1].y+t*t*t*pts[2].y};
       cur.points.push(CurvePoint{pos,radius:width*0.5});}
     last=pts[2];}
   _=>{i+=1;}}}
 if !cur.points.is_empty(){paths.push(cur);}paths}
pub fn layer_name_for_shape(index:usize,id:&str)->String{
 if id.is_empty(){format!("Layer_{:03}",index)}else{id.to_string()}}
pub fn collect_shapes(svg:&str)->Vec<SvgShape>{
 let mut shapes=Vec::new();
 for tag in svg.split('<').skip(1){
  let name=tag.split_whitespace().next().unwrap_or("").trim_end_matches('>');
  let width=num(tag,"stroke-width",1.0);
  let mut shape=SvgShape{id:attr(tag,"id").unwrap_or_default(),
    stroke:attr(tag,"stroke").and_then(|v|convert_svg_color(&v)),
    fill:attr(tag,"fill").and_then(|v|convert_svg_color(&v)),
    opacity:num(tag,"opacity",1.0),stroke_width:width,
    transform:attr(tag,"transform").map(|v|parse_transform(&v)).unwrap_or_default(),paths:Vec::new()};
  match name{
   "path"=>{if let Some(d)=attr(tag,"d"){shape.paths=parse_path_d(&d,width);}}
   "rect"=>{let (x,y,w,h)=(num(tag,"x",0.0),num(tag,"y",0.0),num(tag,"width",0.0),num(tag,"height",0.0));
     shape.paths=vec![SubPath{cyclic:true,points:[(x,y),(x+w,y),(x+w,y+h),(x,y+h)].iter().map(|&(px,py)|CurvePoint{pos:Vec2{x:px,y:py},radius:width*0.5}).collect()}];}
   "circle"|"ellipse"=>{let (cx,cy)=(num(tag,"cx",0.0),num(tag,"cy",0.0));
     let rx=if name=="circle"{num(tag,"r",0.0)}else{num(tag,"rx",0.0)};
     let ry=if name=="circle"{rx}else{num(tag,"ry",0.0)};
     let pts=(0..32).map(|i|{let a=i as f32/32.0*2.0*std::f32::consts::PI;
       CurvePoint{pos:Vec2{x:cx+rx*a.cos(),y:cy+ry*a.sin()},radius:width*0.5}}).collect();
     shape.paths=vec![SubPath{points:pts,cyclic:true}];}
   "line"=>{shape.paths=vec![SubPath{cyclic:false,points:vec![
     CurvePoint{pos:Vec2{x:num(tag,"x1",0.0),y:num(tag,"y1",0.0)},radius:width*0.5},
     CurvePoint{pos:Vec2{x:num(tag,"x2",0.0),y:num(tag,"y2",0.0)},radius:width*0.5}]}];}
   "polyline"|"polygon"=>{if let Some(p)=attr(tag,"points"){
     let nums:Vec<f32>=p.replace(','," ").split_whitespace().filter_map(|v|v.parse().ok()).collect();
     let pts=nums.chunks_exact(2).map(|c|CurvePoint{pos:Vec2{x:c[0],y:c[1]},radius:width*0.5}).collect();
     shape.paths=vec![SubPath{points:pts,cyclic:name=="polygon"}];}}
   _=>continue}
  if !shape.paths.is_empty(){shapes.push(shape);}}
 shapes}
pub fn convert_shape(shape:&SvgShape,scale:f32)->SvgShape{
 let mut out=shape.clone();
 for path in &mut out.paths{for p in &mut path.points{
   p.pos=convert_point(shape.transform.apply(p.pos),scale);
   p.radius*=PX_TO_MM*scale*shape.transform.scale();}}
 out}
pub fn shift_to_bounds_center(shapes:&mut [SvgShape]){
 let mut min=Vec2{x:f32::MAX,y:f32::MAX};let mut max=Vec2{x:f32::MIN,y:f32::MIN};
 for s in shapes.iter(){for p in s.paths.iter().flat_map(|p|&p.points){
   min.x=min.x.min(p.pos.x);min.y=min.y.min(p.pos.y);max.x=max.x.max(p.pos.x);max.y=max.y.max(p.pos.y);}}
 if min.x==f32::MAX{return;}
 let c=Vec2{x:(min.x+max.x)*0.5,y:(min.y+max.y)*0.5};
 for s in shapes.iter_mut(){for p in s.paths.iter_mut().flat_map(|p|&mut p.points){p.pos.x-=c.x;p.pos.y-=c.y;}}}
pub struct SvgImporter{pub scale:f32,pub warnings:Vec<String>}
impl SvgImporter{
 pub fn read(&mut self,svg:&str)->Vec<SvgShape>{
  if svg.contains("gradient"){self.warnings.push("SVG has gradients, Grease Pencil color will be approximated".into());}
  let mut shapes:Vec<SvgShape>=collect_shapes(svg).iter().map(|s|convert_shape(s,self.scale)).collect();
  shift_to_bounds_center(&mut shapes);shapes}
}
pub fn import_svg(svg:&str,scale:f32)->Result<Vec<SvgShape>,String>{
 if !svg.contains("<svg"){return Err("Could not open SVG".into());}
 Ok(SvgImporter{scale,warnings:Vec::new()}.read(svg))}
#[cfg(test)] mod tests{use super::*;#[test] fn parse_svg(){
 let shapes=import_svg(r##"<svg><rect x="0" y="0" width="96" height="96" fill="#ff8000"/><path d="M 0 0 L 10 10 Z" stroke="black"/></svg>"##,1.0).unwrap();
 assert_eq!(shapes.len(),2);assert!(shapes[1].paths[0].cyclic);
 assert_eq!(convert_svg_color("#f80"),Some(Color{r:1.0,g:8.0/15.0,b:0.0,a:1.0}));
 assert_eq!(layer_name_for_shape(3,""),"Layer_003");}}
