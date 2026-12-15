//! Rust port of upstream `source/blender/blenkernel/intern/attribute_math.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/attribute_math.cc";
pub const ORIGINAL_LINES: u32 = 422;
pub const STATUS: &str = "written";

//! Mixing math for attribute interpolation (quaternions, matrices, colors).
pub type Quat=[f32;4]; // w,x,y,z
pub type Mat4=[f32;16]; // column-major
fn q_normalize(q:Quat)->Quat{let l=(q.iter().map(|x|x*x).sum::<f32>()).sqrt();if l>0.0{q.map(|x|x/l)}else{[1.0,0.0,0.0,0.0]}}
fn q_dot(a:Quat,b:Quat)->f32{a.iter().zip(b).map(|(x,y)|x*y).sum()}
/// Normalized lerp with shortest-path sign flip (upstream mix for quats).
pub fn mix2_quat(factor:f32,a:Quat,b:Quat)->Quat{
    let b=if q_dot(a,b)<0.0{b.map(|x|-x)}else{b};
    q_normalize(std::array::from_fn(|i|a[i]+(b[i]-a[i])*factor))
}
pub fn mix3_quat(weights:[f32;3],v:[Quat;3])->Quat{
    let base=v[0];
    let mut acc=[0.0;4];
    for (w,q) in weights.iter().zip(v){
        let q=if q_dot(base,q)<0.0{q.map(|x|-x)}else{q};
        for i in 0..4{acc[i]+=w*q[i];}
    }
    q_normalize(acc)
}
pub fn mix4_quat(weights:[f32;4],v:[Quat;4])->Quat{
    let base=v[0]; let mut acc=[0.0;4];
    for (w,q) in weights.iter().zip(v){
        let q=if q_dot(base,q)<0.0{q.map(|x|-x)}else{q};
        for i in 0..4{acc[i]+=w*q[i];}
    }
    q_normalize(acc)
}
pub fn mix2_mat4(factor:f32,a:Mat4,b:Mat4)->Mat4{std::array::from_fn(|i|a[i]+(b[i]-a[i])*factor)}
pub fn mix3_mat4(weights:[f32;3],v:[Mat4;3])->Mat4{
    std::array::from_fn(|i|weights[0]*v[0][i]+weights[1]*v[1][i]+weights[2]*v[2][i])
}
pub fn mix4_mat4(weights:[f32;4],v:[Mat4;4])->Mat4{
    std::array::from_fn(|i|weights[0]*v[0][i]+weights[1]*v[1][i]+weights[2]*v[2][i]+weights[3]*v[3][i])
}
/// Accumulating mixer: set/mix_in with weights, finalize divides by total
/// weight (zero-weight entries keep the set/default value).
pub struct Mixer<T:Copy>{buffer:Vec<T>,weights:Vec<f32>,add:fn(&mut T,&T,f32),scale:fn(&mut T,f32)}
impl<T:Copy> Mixer<T>{
    pub fn new(buffer:Vec<T>,add:fn(&mut T,&T,f32),scale:fn(&mut T,f32))->Self{
        let n=buffer.len();Self{buffer,weights:vec![0.0;n],add,scale}
    }
    pub fn set(&mut self,index:usize,value:T,weight:f32){
        if index<self.buffer.len(){self.buffer[index]=value;self.weights[index]=weight;
            let mut v=value;(self.scale)(&mut v,weight);self.buffer[index]=v;}
    }
    pub fn mix_in(&mut self,index:usize,value:&T,weight:f32){
        if index<self.buffer.len(){let add=self.add;add(&mut self.buffer[index],value,weight);self.weights[index]+=weight;}
    }
    pub fn finalize(&mut self){self.finalize_mask(None);}
    pub fn finalize_mask(&mut self,mask:Option<&[usize]>){
        let indices:Vec<usize>=match mask{Some(m)=>m.to_vec(),None=>(0..self.buffer.len()).collect()};
        for i in indices{
            if i<self.buffer.len()&&self.weights[i]!=0.0{
                let s=self.scale;let w=self.weights[i];s(&mut self.buffer[i],1.0/w);
            }
        }
    }
    pub fn into_buffer(self)->Vec<T>{self.buffer}
    pub fn buffer(&self)->&[T]{&self.buffer}
}
pub type ColorFloatMixer=Mixer<[f32;4]>;
pub fn color_float_mixer(buffer:Vec<[f32;4]>)->ColorFloatMixer{
    Mixer::new(buffer,|a,b,w|for i in 0..4{a[i]+=b[i]*w;},|a,s|for i in 0..4{a[i]*=s;})
}
/// Byte colors accumulate in float internally, rounded/clamped on finalize.
pub struct ColorByteMixer{inner:Mixer<[f32;4]>}
impl ColorByteMixer{
    pub fn new(size:usize)->Self{Self{inner:color_float_mixer(vec![[0.0;4];size])}}
    pub fn set(&mut self,i:usize,c:[u8;4],w:f32){self.inner.set(i,c.map(|x|x as f32/255.0),w);}
    pub fn mix_in(&mut self,i:usize,c:[u8;4],w:f32){self.inner.mix_in(i,&c.map(|x|x as f32/255.0),w);}
    pub fn finalize(self)->Vec<[u8;4]>{
        let mut inner=self.inner;inner.finalize();
        inner.into_buffer().into_iter().map(|c|c.map(|x|(x.clamp(0.0,1.0)*255.0).round() as u8)).collect()
    }
}
pub type Mat4Mixer=Mixer<Mat4>;
pub fn mat4_mixer(buffer:Vec<Mat4>)->Mat4Mixer{
    Mixer::new(buffer,|a,b,w|for i in 0..16{a[i]+=b[i]*w;},|a,s|for i in 0..16{a[i]*=s;})
}
pub fn mix_indices_mat4(src:&[Mat4],indices:&[usize])->Mat4{
    if indices.is_empty(){return [0.0;16];}
    let w=1.0/indices.len() as f32;
    mix_indices_weighted_mat4(src,indices,&vec![w;indices.len()])
}
pub fn mix_indices_weighted_mat4(src:&[Mat4],indices:&[usize],weights:&[f32])->Mat4{
    let mut acc=[0.0;16];
    for (k,&i) in indices.iter().enumerate(){
        if let Some(m)=src.get(i){let w=weights.get(k).copied().unwrap_or(0.0);
            for j in 0..16{acc[j]+=m[j]*w;}}
    }
    acc
}
pub fn mix_span_mat4(src:&[Mat4])->Mat4{
    if src.is_empty(){return [0.0;16];}
    let idx:Vec<usize>=(0..src.len()).collect();
    mix_indices_mat4(src,&idx)
}
/// Group mixing for scalar values: dst[g] = weighted mean of src in group.
pub fn mix_groups_f32(src:&[f32],group_ids:&[usize],weights:Option<&[f32]>,dst:&mut [f32]){
    let mut sums=vec![0.0f32;dst.len()];let mut ws=vec![0.0f32;dst.len()];
    for (i,&g) in group_ids.iter().enumerate(){
        if g<dst.len(){let w=weights.and_then(|w|w.get(i)).copied().unwrap_or(1.0);
            sums[g]+=src.get(i).copied().unwrap_or(0.0)*w;ws[g]+=w;}
    }
    for g in 0..dst.len(){ if ws[g]!=0.0{dst[g]=sums[g]/ws[g];} }
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn mixing(){
   let q=mix2_quat(0.5,[1.0,0.0,0.0,0.0],[-1.0,0.0,0.0,0.0]);
   assert!((q[0]-1.0).abs()<1e-6); // shortest path: same rotation
   let mut m=color_float_mixer(vec![[0.0;4]]);
   m.set(0,[1.0,0.0,0.0,1.0],1.0); m.mix_in(0,&[0.0,1.0,0.0,1.0],1.0); m.finalize();
   assert_eq!(m.buffer()[0],[0.5,0.5,0.0,1.0]);
   let mut b=ColorByteMixer::new(1); b.set(0,[255,0,0,255],1.0); b.mix_in(0,[0,0,255,255],1.0);
   assert_eq!(b.finalize()[0],[128,0,128,255]);
   let mut dst=[0.0;2]; mix_groups_f32(&[1.0,3.0,10.0],&[0,0,1],None,&mut dst);
   assert_eq!(dst,[2.0,10.0]);
 }
}
