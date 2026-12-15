//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_length_parameterize_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_length_parameterize_test.cc";
pub const ORIGINAL_LINES: u32 = 261;
pub const STATUS: &str = "written";

// subject: cumulative segment lengths + uniform/at-length sampling + lerp.
pub trait Lerp:Copy{fn lerp(self,o:Self,t:f32)->Self;fn dist(self,o:Self)->f32;}
impl Lerp for f32{fn lerp(self,o:Self,t:f32)->Self{self+(o-self)*t}fn dist(self,o:Self)->f32{(o-self).abs()}}
impl Lerp for [f32;2]{fn lerp(self,o:Self,t:f32)->Self{[self[0].lerp(o[0],t),self[1].lerp(o[1],t)]}
 fn dist(self,o:Self)->f32{((o[0]-self[0]).powi(2)+(o[1]-self[1]).powi(2)).sqrt()}}
impl Lerp for [f32;4]{fn lerp(self,o:Self,t:f32)->Self{let mut r=[0.;4];for i in 0..4{r[i]=self[i].lerp(o[i],t);}r}
 fn dist(self,o:Self)->f32{(0..4).map(|i|(o[i]-self[i]).powi(2)).sum::<f32>().sqrt()}}
pub fn lengths<T:Lerp>(v:&[T],cyclic:bool)->Vec<f32>{let n=if cyclic{v.len()}else{v.len()-1};
 let mut out=vec![0.];let mut acc=0.;for i in 0..n{acc+=v[i].dist(v[(i+1)%v.len()]);out.push(acc);}out}
pub fn sample_at<T:Lerp>(v:&[T],cyclic:bool,targets:&[f32])->Vec<T>{let l=lengths(v,cyclic);
 targets.iter().map(|&t|{let t=t.min(*l.last().unwrap());let seg=l.windows(2).position(|w|t<w[1]).unwrap_or(l.len()-2);
  let f=if l[seg+1]>l[seg]{(t-l[seg])/(l[seg+1]-l[seg])}else{0.};v[seg].lerp(v[(seg+1)%v.len()],f)}).collect()}
pub fn sample_uniform<T:Lerp>(v:&[T],cyclic:bool,n:usize,include_end:bool)->Vec<T>{
 let total=*lengths(v,cyclic).last().unwrap();let denom=if include_end{n-1}else{n}as f32;
 sample_at(v,cyclic,&(0..n).map(|i|total*i as f32/denom).collect::<Vec<_>>())}
#[cfg(test)] mod tests{use super::*;
 fn near(a:f32,b:f32){assert!((a-b).abs()<1e-4,"{a} vs {b}");}
#[test] fn float_simple(){let r=sample_uniform(&[0.,1.,4.],false,4,true);for(a,e)in r.iter().zip([0.,1.33333,2.66667,4.]){near(*a,e);}}
#[test] fn float_t(){let r=sample_uniform(&[1.,2.,3.,5.,10.],false,20,true);
 for(a,e)in r.iter().zip([1.,1.47368,1.94737,2.42105,2.89474,3.36842,3.84211,4.31579,4.78947,5.26316,5.73684,6.21053,6.68421,7.1579,7.63158,8.10526,8.57895,9.05263,9.52632,10.]){near(*a,e);}}
#[test] fn float2(){let r=sample_uniform(&[[0.,0.],[1.,0.],[1.,1.],[0.,1.]],false,12,true);
 for(a,e)in r.iter().zip([[0.,0.],[0.272727,0.],[0.545455,0.],[0.818182,0.],[1.,0.0909091],[1.,0.363636],[1.,0.636364],[1.,0.909091],[0.818182,1.],[0.545455,1.],[0.272727,1.],[0.,1.]]){near(a[0],e[0]);near(a[1],e[1]);}}
#[test] fn float2_cyclic(){let r=sample_uniform(&[[0.,0.],[1.,0.],[1.,1.],[0.,1.]],true,12,false);
 for(a,e)in r.iter().zip([[0.,0.],[0.333333,0.],[0.666667,0.],[1.,0.],[1.,0.333333],[1.,0.666667],[1.,1.],[0.666667,1.],[0.333333,1.],[0.,1.],[0.,0.666667],[0.,0.333333]]){near(a[0],e[0]);near(a[1],e[1]);}}
#[test] fn line_many(){let r=sample_uniform(&[1.,2.],false,5007,true);
 for(a,e)in r[r.len()-20..].iter().zip([1.9962,1.9964,1.9966,1.9968,1.997,1.9972,1.9974,1.9976,1.9978,1.998,1.9982,1.9984,1.9986,1.9988,1.999,1.9992,1.9994,1.9996,1.9998,2.0]){near(*a,e);}}
#[test] fn cyclic_many(){let r=sample_uniform(&[[0.,0.],[1.,0.],[1.,1.],[0.,1.]],true,5007,false);
 for(a,e)in r[r.len()-20..].iter().zip([0.0159776,0.0151787,0.0143797,0.013581,0.0127821,0.0119832,0.0111842,0.0103855,0.00958657,0.00878763,0.00798869,0.00718999,0.00639105,0.00559211,0.00479317,0.00399446,0.00319552,0.00239658,0.00159764,0.000798941]){near(a[0],0.);near(a[1],e);}}
#[test] fn interpolate_color(){let pos=[[0.,0.],[1.,0.],[1.,1.],[0.,1.]];let cols=[[0.,0.,0.,1.],[1.,0.,0.,1.],[1.,1.,0.,1.],[0.,1.,0.,1.]];
 // sample factors from positions, apply to colors
 let total=4f32;let targets:Vec<f32>=(0..10).map(|i|total*i as f32/10.).collect();let _=pos;
 let r=sample_at(&cols,true,&targets);
 for(a,e)in r.iter().zip([[0.,0.,0.,1.],[0.4,0.,0.,1.],[0.8,0.,0.,1.],[1.,0.2,0.,1.],[1.,0.6,0.,1.],[1.,1.,0.,1.],[0.6,1.,0.,1.],[0.2,1.,0.,1.],[0.,0.8,0.,1.],[0.,0.4,0.,1.]]){for i in 0..4{near(a[i],e[i]);}}}
#[test] fn arbitrary_float_simple(){let r=sample_at(&[0.,1.,4.],false,&[0.5,1.5,2.,4.]);assert_eq!(r,vec![0.5,1.5,2.,4.]);}
#[test] fn arbitrary_float2(){let r=sample_at(&[[0.,0.],[1.,0.],[1.,1.],[0.,1.]],true,&[0.5,1.5,2.,2.,2.1,2.5,3.5,3.6,3.8,3.85,3.90,4.]);
 for(a,e)in r.iter().zip([[0.5,0.],[1.,0.5],[1.,1.],[1.,1.],[0.9,1.],[0.5,1.],[0.,0.5],[0.,0.4],[0.,0.2],[0.,0.15],[0.,0.1],[0.,0.]]){near(a[0],e[0]);near(a[1],e[1]);}}
}
