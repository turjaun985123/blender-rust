//! Mersenne Twister + RandomStream
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/util/randomstream.h` (442 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/util/randomstream.h";
pub const ORIGINAL_LINES: u32 = 442;
pub const STATUS: &str = "written-partial: MTRand stream-operator text format and time/clock default seeding unported; MT19937 core ported";

pub const MT_N:usize=624;pub const MT_M:usize=397;
#[derive(Clone,Debug)]
pub struct MtRand{state:[u32;MT_N],index:usize}
impl Default for MtRand{fn default()->Self{Self::new(5489)}}
impl MtRand{
 pub fn new(seed:u32)->Self{let mut r=Self{state:[0;MT_N],index:MT_N};r.seed(seed);r}
 pub fn seed(&mut self,seed:u32){self.state[0]=seed;for i in 1..MT_N{self.state[i]=1812433253u32.wrapping_mul(self.state[i-1]^(self.state[i-1]>>30)).wrapping_add(i as u32);}self.index=MT_N;}
 pub fn seed_slice(&mut self,seeds:&[u32]){self.seed(19650218);let mut i=1usize;let mut j=0usize;for _ in 0..MT_N.max(seeds.len()){self.state[i]=(self.state[i]^((self.state[i-1]^(self.state[i-1]>>30)).wrapping_mul(1664525))).wrapping_add(seeds[j]).wrapping_add(j as u32);i+=1;j+=1;if i>=MT_N{self.state[0]=self.state[MT_N-1];i=1;}if j>=seeds.len(){j=0;}}for _ in 0..MT_N-1{self.state[i]=(self.state[i]^((self.state[i-1]^(self.state[i-1]>>30)).wrapping_mul(1566083941))).wrapping_sub(i as u32);i+=1;if i>=MT_N{self.state[0]=self.state[MT_N-1];i=1;}}self.state[0]=0x80000000;self.index=MT_N;}
 fn reload(&mut self){for i in 0..MT_N{let y=(self.state[i]&0x80000000)|(self.state[(i+1)%MT_N]&0x7fffffff);self.state[i]=self.state[(i+MT_M)%MT_N]^(y>>1)^if y&1!=0{0x9908b0df}else{0};}self.index=0;}
 pub fn rand_int(&mut self)->u32{if self.index>=MT_N{self.reload();}let mut y=self.state[self.index];self.index+=1;y^=y>>11;y^=(y<<7)&0x9d2c5680;y^=(y<<15)&0xefc60000;y^=y>>18;y}
 pub fn rand_int_below(&mut self,n:u32)->u32{if n==0{0}else{self.rand_int()%n}}
 pub fn rand(&mut self)->f64{self.rand_int()as f64*(1.0/4294967296.0)}
 pub fn rand_scaled(&mut self,n:f64)->f64{self.rand()*n}
 pub fn rand_exc(&mut self)->f64{self.rand_int()as f64*(1.0/4294967295.0)}
 pub fn rand_dbl_exc(&mut self)->f64{((self.rand_int()>>5)as f64*67108864.0+(self.rand_int()>>6)as f64)*(1.0/9007199254740992.0)}
 pub fn rand53(&mut self)->f64{self.rand_dbl_exc()}
 pub fn rand_norm(&mut self,mean:f64,variance:f64)->f64{let u=self.rand_dbl_exc().max(1e-12);let v=self.rand();mean+variance.sqrt()*(-2.0*u.ln()).sqrt()*(2.0*std::f64::consts::PI*v).cos()}
 pub fn save(&self)->Vec<u32>{let mut v=self.state.to_vec();v.push(self.index as u32);v}
 pub fn load(&mut self,data:&[u32]){if data.len()>MT_N{self.state.copy_from_slice(&data[..MT_N]);self.index=data[MT_N]as usize;}}
 pub fn hash(t:u64,c:u64)->u32{(t^c.rotate_left(16))as u32}
}
#[derive(Clone,Debug)]
pub struct RandomStream{pub rng:MtRand,pub seed_value:u32}
impl RandomStream{
 pub fn new(seed:u32)->Self{Self{rng:MtRand::new(seed),seed_value:seed}}
 pub fn reset(&mut self){self.rng.seed(self.seed_value);}
 pub fn get(&mut self)->f32{self.rng.rand()as f32}
 pub fn get_int(&mut self,n:u32)->u32{self.rng.rand_int_below(n)}
}
#[cfg(test)]mod tests{use super::*;#[test]fn mt(){let mut r=MtRand::new(5489);assert_eq!(r.rand_int(),3499211612);let mut s=RandomStream::new(1);assert!(s.get()>=0.0);}}
