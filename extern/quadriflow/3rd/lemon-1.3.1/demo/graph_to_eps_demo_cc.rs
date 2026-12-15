//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/demo/graph_to_eps_demo.cc` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/demo/graph_to_eps_demo.cc";
pub const ORIGINAL_LINES: u32 = 206;
pub const STATUS: &str = "written-partial: full GraphToEps styling (palettes, parallel-arc curvature) simplified";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Point{pub x:f64,pub y:f64}
impl Point{pub fn new(x:f64,y:f64)->Self{Self{x,y}}}
#[derive(Clone,Debug,Default)]
pub struct ListDigraph{pub nodes:Vec<usize>,pub arcs:Vec<(usize,usize)>}
impl ListDigraph{
 pub fn add_node(&mut self)->usize{let id=self.nodes.len();self.nodes.push(id);id}
 pub fn add_arc(&mut self,u:usize,v:usize)->usize{self.arcs.push((u,v));self.arcs.len()-1}
 pub fn count_nodes(&self)->usize{self.nodes.len()}
 pub fn count_arcs(&self)->usize{self.arcs.len()}
}
pub fn palette(color:i32)->(f64,f64,f64){
 match color.rem_euclid(8){
  0=>(0.0,0.0,0.0),1=>(1.0,0.0,0.0),2=>(0.0,0.7,0.0),3=>(0.0,0.0,1.0),
  4=>(1.0,0.8,0.0),5=>(0.8,0.0,0.8),6=>(0.0,0.8,0.8),_=>(0.5,0.5,0.5)}}
#[derive(Clone,Debug)]
pub struct GraphToEps{
 pub title:String,pub coords:Vec<Point>,pub node_sizes:Vec<f64>,
 pub node_colors:Vec<i32>,pub node_shapes:Vec<i32>,
 pub arc_colors:Vec<i32>,pub arc_widths:Vec<f64>,
 pub node_scale:f64,pub arc_width_scale:f64,
 pub draw_arrows:bool,pub arrow_width:f64,pub arrow_length:f64,pub scale:f64,
}
impl Default for GraphToEps{
 fn default()->Self{Self{title:String::new(),coords:Vec::new(),node_sizes:Vec::new(),
  node_colors:Vec::new(),node_shapes:Vec::new(),arc_colors:Vec::new(),arc_widths:Vec::new(),
  node_scale:1.0,arc_width_scale:1.0,draw_arrows:false,arrow_width:1.0,arrow_length:1.0,scale:1.0}}}
impl GraphToEps{
 pub fn title(mut self,t:&str)->Self{self.title=t.into();self}
 pub fn coords(mut self,c:Vec<Point>)->Self{self.coords=c;self}
 pub fn node_scale(mut self,s:f64)->Self{self.node_scale=s;self}
 pub fn arc_width_scale(mut self,s:f64)->Self{self.arc_width_scale=s;self}
 pub fn draw_arrows(mut self)->Self{self.draw_arrows=true;self}
 fn bbox(&self)->(f64,f64,f64,f64){
  let mut bb=(f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY);
  for p in &self.coords{bb.0=bb.0.min(p.x);bb.1=bb.1.min(p.y);
   bb.2=bb.2.max(p.x);bb.3=bb.3.max(p.y);}
  if !bb.0.is_finite(){(0.0,0.0,100.0,100.0)}else{bb}}
 pub fn run(&self,g:&ListDigraph)->String{
  let (x0,y0,x1,y1)=self.bbox();let margin=10.0;
  let mut out=String::from("%!PS-Adobe-3.0 EPSF-3.0\n");
  out+=&format!("%%Title: {}\n",self.title);
  out+=&format!("%%BoundingBox: {} {} {} {}\n",
   (x0-margin) as i64,(y0-margin) as i64,(x1+margin) as i64,(y1+margin) as i64);
  out+="%%EndComments\n";
  // parallel arc offsets
  let mut seen:std::collections::HashMap<(usize,usize),usize>=Default::default();
  for (ai,(u,v)) in g.arcs.iter().enumerate(){
   let key=(*u.min(v),*u.max(v));let k=*seen.get(&key).unwrap_or(&0);seen.insert(key,k+1);
   let a=self.coords[*u];let b=self.coords[*v];
   let (r,gg,bb)=palette(self.arc_colors.get(ai).copied().unwrap_or(0));
   let width=self.arc_widths.get(ai).copied().unwrap_or(1.0)*self.arc_width_scale;
   out+=&format!("{r} {gg} {bb} setrgbcolor {width} setlinewidth\n");
   let mx=(a.x+b.x)/2.0;let my=(a.y+b.y)/2.0;
   let dx=b.x-a.x;let dy=b.y-a.y;let len=(dx*dx+dy*dy).sqrt().max(1e-9);
   let off=(k as f64)*4.0;let cx=mx-dy/len*off;let cy=my+dx/len*off;
   if k==0{out+=&format!("newpath {} {} moveto {} {} lineto stroke\n",a.x,a.y,b.x,b.y);}
   else{out+=&format!("newpath {} {} moveto {} {} {} {} {} {} curveto stroke\n",
     a.x,a.y,cx,cy,cx,cy,b.x,b.y);}
   if self.draw_arrows{
    let ang=dy.atan2(dx);let al=self.arrow_length*4.0;let aw=self.arrow_width*2.0;
    let tipx=b.x-dx/len*3.0;let tipy=b.y-dy/len*3.0;
    out+=&format!("newpath {tipx} {tipy} moveto {} {} lineto {} {} lineto closepath fill\n",
     tipx-al*(ang-0.4).cos()-aw*(ang-0.4).sin(),tipy-al*(ang-0.4).sin()+aw*(ang-0.4).cos(),
     tipx-al*(ang+0.4).cos()+aw*(ang+0.4).sin(),tipy-al*(ang+0.4).sin()-aw*(ang+0.4).cos());}}
  for (ni,p) in self.coords.iter().enumerate().take(g.count_nodes()){
   let (r,gg,bb)=palette(self.node_colors.get(ni).copied().unwrap_or(0));
   let size=self.node_sizes.get(ni).copied().unwrap_or(1.0)*self.node_scale*2.0;
   let shape=self.node_shapes.get(ni).copied().unwrap_or(0);
   out+=&format!("{r} {gg} {bb} setrgbcolor\n");
   match shape{
    1=>out+=&format!("newpath {} {} {} {} rectfill\n",p.x-size,p.y-size,size*2.0,size*2.0),
    2=>out+=&format!("newpath {} {} moveto {} {} lineto {} {} lineto closepath fill\n",
      p.x,p.y+size,p.x-size,p.y-size,p.x+size,p.y-size),
    _=>out+=&format!("newpath {} {} {} 0 360 arc fill\n",p.x,p.y,size)}
   out+=&format!("0 0 0 setrgbcolor /Helvetica findfont 6 scalefont setfont {} {} moveto ({}) show\n",
    p.x+size,p.y,ni);}
  out+="showpage\n%%EOF\n";out}
}
/// The five-node sample graph from the demo.
pub fn sample_graph()->(ListDigraph,GraphToEps){
 let mut g=ListDigraph::default();
 let n:Vec<usize>=(0..5).map(|_|g.add_node()).collect();
 let coords=vec![Point::new(50.0,50.0),Point::new(50.0,70.0),Point::new(70.0,70.0),
  Point::new(70.0,50.0),Point::new(85.0,60.0)];
 for (u,v) in [(0,1),(1,2),(2,4),(4,3),(3,0),(1,3),(2,3)]{g.add_arc(n[u],n[v]);}
 let eps=GraphToEps::default().title("Sample .eps figure").coords(coords);
 let mut eps=eps;eps.node_sizes=vec![1.0,2.0,1.0,2.0,3.0];
 eps.node_colors=vec![1,2,3,4,5];eps.node_shapes=vec![0,2,0,1,2];
 eps.arc_colors=vec![0,0,0,0,0,1,2];eps.arc_widths=vec![1.0,1.0,3.0,1.0,1.0,2.0,1.0];
 (g,eps)}
pub fn main_like()->Vec<String>{
 let (g,eps)=sample_graph();
 vec![eps.clone().run(&g),
  eps.clone().node_scale(2.0).arc_width_scale(0.4).run(&g),
  eps.clone().node_scale(2.0).arc_width_scale(0.4).draw_arrows().run(&g)]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn eps_output(){let figs=main_like();assert_eq!(figs.len(),3);
  assert!(figs[0].starts_with("%!PS-Adobe"));assert!(figs[0].contains("%%BoundingBox"));
  assert!(figs[0].contains("Sample .eps figure"));}
 #[test] fn parallel_arcs_curve(){let mut g=ListDigraph::default();
  let a=g.add_node();let b=g.add_node();g.add_arc(a,b);g.add_arc(a,b);
  let eps=GraphToEps::default().coords(vec![Point::new(0.0,0.0),Point::new(10.0,0.0)]);
  assert!(eps.run(&g).contains("curveto"));}
}
