//! Rust equivalent of upstream `source/blender/draw/intern/shaders/draw_curves_interpolation.bsl.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_curves_interpolation.bsl.hh";
pub const ORIGINAL_LINES: u32 = 568;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderStage{Vertex,Fragment,Compute,Library}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Access{Read,Write,ReadWrite}
#[derive(Clone,Debug)]
pub struct Binding{pub slot:i32,pub kind:&'static str,pub name:&'static str,
                   pub access:Access}
#[derive(Clone,Debug)]
pub struct Pipeline{pub name:&'static str,pub stages:&'static [ShaderStage],
                    pub local_size:Option<[u32;3]>}

pub const CURVES_PER_THREADGROUP:u32=64;
pub const POINTS_BY_CURVES_SLOT:i32=0;
pub const CURVE_TYPE_SLOT:i32=1;
pub const CURVE_RESOLUTION_SLOT:i32=2;
pub const EVALUATED_POINT_SLOT:i32=3;
pub const CURVE_CYCLIC_SLOT:i32=4;
pub const HANDLES_POS_LEFT_SLOT:i32=5;
pub const HANDLES_POS_RIGHT_SLOT:i32=6;
pub const BEZIER_OFFSETS_SLOT:i32=7;
pub const POINT_POSITIONS_SLOT:i32=8;
pub const POINT_RADII_SLOT:i32=9;
pub const EVALUATED_POS_RAD_SLOT:i32=10;
pub const POINT_ATTR_SLOT:i32=8;
pub const EVALUATED_ATTR_SLOT:i32=9;
pub const CURVE_TYPE_CATMULL_ROM:i32=0;
pub const CURVE_TYPE_POLY:i32=1;
pub const CURVE_TYPE_BEZIER:i32=2;
pub const CURVE_TYPE_NURBS:i32=3;
pub const STAGE:ShaderStage=ShaderStage::Compute;
pub const BINDINGS:&[Binding]=&[
    Binding{slot:EVALUATED_POINT_SLOT,kind:"storage",
            name:"evaluated_points_by_curve_buf",access:Access::Read},
    Binding{slot:POINTS_BY_CURVES_SLOT,kind:"storage",
            name:"points_by_curve_buf",access:Access::Read},
    Binding{slot:CURVE_RESOLUTION_SLOT,kind:"storage",
            name:"curves_resolution_buf",access:Access::Read},
    Binding{slot:CURVE_TYPE_SLOT,kind:"storage",
            name:"curves_type_buf",access:Access::Read},
    Binding{slot:CURVE_CYCLIC_SLOT,kind:"storage",
            name:"curves_cyclic_buf",access:Access::Read},
    Binding{slot:HANDLES_POS_LEFT_SLOT,kind:"storage",
            name:"handles_positions_left_buf",access:Access::Read},
    Binding{slot:HANDLES_POS_RIGHT_SLOT,kind:"storage",
            name:"handles_positions_right_buf",access:Access::Read},
    Binding{slot:BEZIER_OFFSETS_SLOT,kind:"storage",
            name:"bezier_offsets_buf",access:Access::Read},
    Binding{slot:POINT_ATTR_SLOT,kind:"storage",
            name:"attribute_buf",access:Access::Read},
    Binding{slot:EVALUATED_ATTR_SLOT,kind:"storage",
            name:"evaluated_buf",access:Access::ReadWrite},
];
pub const PUSH_CONSTANTS:&[&str]=&[
    "curves_start","curves_count","use_point_weight","use_cyclic","transform"];
pub const PIPELINES:&[Pipeline]=&[
    Pipeline{name:"draw_curves_interpolate_position",
        stages:&[ShaderStage::Compute],local_size:Some([CURVES_PER_THREADGROUP,1,1])},
    Pipeline{name:"draw_curves_interpolate_float4_attribute",
        stages:&[ShaderStage::Compute],local_size:Some([CURVES_PER_THREADGROUP,1,1])},
    Pipeline{name:"draw_curves_interpolate_float3_attribute",
        stages:&[ShaderStage::Compute],local_size:Some([CURVES_PER_THREADGROUP,1,1])},
    Pipeline{name:"draw_curves_interpolate_float2_attribute",
        stages:&[ShaderStage::Compute],local_size:Some([CURVES_PER_THREADGROUP,1,1])},
    Pipeline{name:"draw_curves_interpolate_float_attribute",
        stages:&[ShaderStage::Compute],local_size:Some([CURVES_PER_THREADGROUP,1,1])},
];
pub const SHADER_SOURCE:&str=r#"
// One thread per curve evaluates Catmull-Rom, Bezier, NURBS or poly
// interpolation of positions+radii or a generic attribute, dispatching on
// the specialization-constant curve type. Cyclic curves get a padded
// closing point copied from the first evaluated point.
"#;
pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub type Float4x4=[[f32;4];4];
pub fn identity()->Float4x4{[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                             [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]}

/// Generic attribute buffer (float..float4 stored widened to float4).
#[derive(Clone,Debug,Default)]
pub struct AttribBuf{
    pub attribute_buf:Vec<Float4>,
    pub evaluated_buf:Vec<Float4>,
    pub component_len:usize,
}
impl AttribBuf{
    pub fn input_load(&self,point_index:usize)->Float4{self.attribute_buf[point_index]}
    pub fn output_load(&self,index:usize)->Float4{self.evaluated_buf[index]}
    pub fn output_write(&mut self,index:usize,data:Float4){
        self.evaluated_buf[index]=data;}
    pub fn output_weighted_add(&mut self,index:usize,w:f32,src:Float4){
        for i in 0..4{self.evaluated_buf[index][i]+=src[i]*w;}}
    pub fn output_mul(&mut self,index:usize,w:f32){
        for i in 0..4{self.evaluated_buf[index][i]*=w;}}
    pub fn output_set_zero(&mut self,index:usize){
        self.evaluated_buf[index]=[0.0;4];}
}
/// Position+radius specialization with baked object transform.
#[derive(Clone,Debug)]
pub struct InterpPositionBuf{
    pub positions_buf:Vec<f32>,
    pub radii_buf:Vec<f32>,
    pub evaluated_positions_radii_buf:Vec<Float4>,
    pub transform:Float4x4,
}
impl Default for InterpPositionBuf{
    fn default()->Self{Self{positions_buf:Vec::new(),radii_buf:Vec::new(),
        evaluated_positions_radii_buf:Vec::new(),transform:identity()}}
}
impl InterpPositionBuf{
    pub fn input_load(&self,point_index:usize)->Float4{
        let base=point_index*3;
        let p=[self.positions_buf[base],self.positions_buf[base+1],
               self.positions_buf[base+2]];
        let m=&self.transform;
        [m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],
         m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],
         m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2],
         self.radii_buf[point_index]]
    }
    pub fn output_load(&self,index:usize)->Float4{
        self.evaluated_positions_radii_buf[index]}
    pub fn output_write(&mut self,index:usize,mut data:Float4){
        data[3]=data[3].max(0.0);
        self.evaluated_positions_radii_buf[index]=data;
    }
    pub fn output_weighted_add(&mut self,index:usize,w:f32,src:Float4){
        for i in 0..4{self.evaluated_positions_radii_buf[index][i]+=src[i]*w;}}
    pub fn output_mul(&mut self,index:usize,w:f32){
        for i in 0..4{self.evaluated_positions_radii_buf[index][i]*=w;}}
    pub fn output_set_zero(&mut self,index:usize){
        self.evaluated_positions_radii_buf[index]=[0.0;4];}
}
pub fn mix4(v0:Float4,v1:Float4,v2:Float4,v3:Float4,w:Float4)->Float4{
    [0,1,2,3].map(|i|v0[i]*w[0]+v1[i]*w[1]+v2[i]*w[2]+v3[i]*w[3])}
pub fn mix(a:Float4,b:Float4,t:f32)->Float4{
    [0,1,2,3].map(|i|a[i]+(b[i]-a[i])*t)}

#[derive(Clone,Debug,Default)]
pub struct CurvesData{
    pub evaluated_points_by_curve_buf:Vec<i32>,
    pub points_by_curve_buf:Vec<i32>,
    pub curves_resolution_buf:Vec<u32>,
    pub curves_type_buf:Vec<u32>,
    pub curves_cyclic_buf:Vec<u32>,
    pub handles_positions_left_buf:Vec<f32>,
    pub handles_positions_right_buf:Vec<f32>,
    pub bezier_offsets_buf:Vec<i32>,
    pub curves_start:i32,pub curves_count:i32,
    pub use_point_weight:bool,pub use_cyclic:bool,
    pub evaluated_type:i32,
}
pub fn load_bool(buf:&[u32],index:usize)->bool{
    (buf[index/4]>>((index%4)*8))&0xff!=0}
pub fn load_uchar(buf:&[u32],index:usize)->u32{
    (buf[index/4]>>((index%4)*8))&0xff}
impl CurvesData{
    pub fn curve_cyclic_get(&self,curve_index:usize)->bool{
        self.use_cyclic && load_bool(&self.curves_cyclic_buf,curve_index)}
}
fn load_range(buf:&[i32],index:usize)->std::ops::Range<usize>{
    buf[index] as usize..buf[index+1] as usize}

/// Buffer abstraction so each evaluator works for attributes and positions.
pub trait AttrBuffer{
    fn input_load(&self,point_index:usize)->Float4;
    fn output_load(&self,index:usize)->Float4;
    fn output_write(&mut self,index:usize,data:Float4);
    fn output_weighted_add(&mut self,index:usize,w:f32,src:Float4);
    fn output_mul(&mut self,index:usize,w:f32);
    fn output_set_zero(&mut self,index:usize);
    fn is_position(&self)->bool{false}
}
impl AttrBuffer for AttribBuf{
    fn input_load(&self,i:usize)->Float4{AttribBuf::input_load(self,i)}
    fn output_load(&self,i:usize)->Float4{AttribBuf::output_load(self,i)}
    fn output_write(&mut self,i:usize,d:Float4){AttribBuf::output_write(self,i,d)}
    fn output_weighted_add(&mut self,i:usize,w:f32,s:Float4){
        AttribBuf::output_weighted_add(self,i,w,s)}
    fn output_mul(&mut self,i:usize,w:f32){AttribBuf::output_mul(self,i,w)}
    fn output_set_zero(&mut self,i:usize){AttribBuf::output_set_zero(self,i)}
}
impl AttrBuffer for InterpPositionBuf{
    fn input_load(&self,i:usize)->Float4{InterpPositionBuf::input_load(self,i)}
    fn output_load(&self,i:usize)->Float4{InterpPositionBuf::output_load(self,i)}
    fn output_write(&mut self,i:usize,d:Float4){
        InterpPositionBuf::output_write(self,i,d)}
    fn output_weighted_add(&mut self,i:usize,w:f32,s:Float4){
        InterpPositionBuf::output_weighted_add(self,i,w,s)}
    fn output_mul(&mut self,i:usize,w:f32){InterpPositionBuf::output_mul(self,i,w)}
    fn output_set_zero(&mut self,i:usize){InterpPositionBuf::output_set_zero(self,i)}
    fn is_position(&self)->bool{true}
}

pub mod catmull_rom{
    use super::*;
    pub fn calculate_basis(parameter:f32)->Float4{
        let t=parameter; let s=1.0-parameter;
        [0.5*(-t*s*s),
         0.5*(2.0+t*t*(3.0*t-5.0)),
         0.5*(2.0+s*s*(3.0*s-5.0)),
         0.5*(-s*t*t)]
    }
    pub fn get_points(point_id:usize,points:&std::ops::Range<usize>,cyclic:bool)
        -> [usize;4]{
        let size=points.len() as i32;
        [-1i32,0,1,2].map(|offset|{
            let mut id=point_id as i32+offset;
            if cyclic{id=(id+size)%size;}
            else{id=id.clamp(0,size-1);}
            points.start+id as usize
        })
    }
    pub fn evaluate_curve<A:AttrBuffer>(srt:&CurvesData,attr:&mut A,
        points:std::ops::Range<usize>,evaluated:std::ops::Range<usize>,
        curve_index:usize){
        let resolution=srt.curves_resolution_buf[curve_index] as usize;
        let cyclic=srt.curve_cyclic_get(curve_index);
        for i in 0..evaluated.len(){
            let point_id=i/resolution;
            let parameter=(i%resolution) as f32/resolution as f32;
            let weights=calculate_basis(parameter);
            let ids=get_points(point_id,&points,cyclic);
            attr.output_write(evaluated.start+i,mix4(
                attr.input_load(ids[0]),attr.input_load(ids[1]),
                attr.input_load(ids[2]),attr.input_load(ids[3]),weights));
        }
    }
}

pub mod bezier{
    use super::*;
    pub fn per_curve_point_offsets_range(points:&std::ops::Range<usize>,
                                         curve_index:usize)
        -> std::ops::Range<usize>{
        curve_index+points.start..curve_index+points.start+points.len()+1
    }
    pub fn get_points(point_id:usize,points:&std::ops::Range<usize>,cyclic:bool)
        -> [usize;2]{
        let size=points.len() as i32;
        [0i32,1].map(|offset|{
            let mut id=point_id as i32+offset;
            if cyclic{id=(id+size)%size;}
            else{id=id.clamp(0,size-1);}
            points.start+id as usize
        })
    }
    fn load_float3(buf:&[f32],index:usize)->Float3{
        [buf[index*3],buf[index*3+1],buf[index*3+2]]}
    pub fn evaluate_segment<A:AttrBuffer>(srt:&CurvesData,attr:&mut A,
        points:[usize;2],result:std::ops::Range<usize>){
        if attr.is_position(){
            let p0=attr.input_load(points[0]);
            let p1=attr.input_load(points[1]);
            let point_0=[p0[0],p0[1],p0[2]];
            let point_1=load_float3(&srt.handles_positions_right_buf,points[0]);
            let point_2=load_float3(&srt.handles_positions_left_buf,points[1]);
            let point_3=[p1[0],p1[1],p1[2]];
            assert!(!result.is_empty());
            let inv_len=1.0/result.len() as f32;
            let inv2=inv_len*inv_len;
            let inv3=inv2*inv_len;
            let rt1=[0,1,2].map(|i|3.0*(point_1[i]-point_0[i])*inv_len);
            let rt2=[0,1,2].map(|i|
                3.0*(point_0[i]-2.0*point_1[i]+point_2[i])*inv2);
            let rt3=[0,1,2].map(|i|
                (point_3[i]-point_0[i]+3.0*(point_1[i]-point_2[i]))*inv3);
            let mut q0=point_0;
            let mut q1=[0,1,2].map(|i|rt1[i]+rt2[i]+rt3[i]);
            let mut q2=[0,1,2].map(|i|2.0*rt2[i]+6.0*rt3[i]);
            let q3=[0,1,2].map(|i|6.0*rt3[i]);
            for i in 0..result.len(){
                let rad=p0[3]+(p1[3]-p0[3])*(i as f32*inv_len);
                attr.output_write(result.start+i,[q0[0],q0[1],q0[2],rad]);
                for k in 0..3{q0[k]+=q1[k];q1[k]+=q2[k];q2[k]+=q3[k];}
            }
        } else {
            let p0=attr.input_load(points[0]);
            let p1=attr.input_load(points[1]);
            let step=1.0/result.len() as f32;
            for i in 0..result.len(){
                attr.output_write(result.start+i,mix(p0,p1,i as f32*step));
            }
        }
    }
    pub fn evaluate_curve<A:AttrBuffer>(srt:&CurvesData,attr:&mut A,
        points:std::ops::Range<usize>,evaluated:std::ops::Range<usize>,
        curve_index:usize){
        let offsets=per_curve_point_offsets_range(&points,curve_index);
        let cyclic=srt.curve_cyclic_get(curve_index);
        for i in 0..points.len(){
            let segment=load_range(&srt.bezier_offsets_buf,offsets.start+i);
            let result=evaluated.start+segment.start
                ..evaluated.start+segment.end;
            let ids=get_points(i,&points,cyclic);
            evaluate_segment(srt,attr,ids,result);
        }
        if cyclic{
            let first=attr.output_load(evaluated.start);
            attr.output_write(evaluated.end-1,first);
        }
    }
}

pub fn copy_curve_data<A:AttrBuffer>(srt:&CurvesData,attr:&mut A,
    points:std::ops::Range<usize>,evaluated:std::ops::Range<usize>,
    curve_index:usize){
    assert_eq!(points.len()+srt.use_cyclic as usize,evaluated.len());
    let cyclic=srt.curve_cyclic_get(curve_index);
    for i in 0..points.len(){
        let value=attr.input_load(points.start+i);
        attr.output_write(evaluated.start+i,value);
    }
    if cyclic{
        let first=attr.output_load(evaluated.start);
        attr.output_write(evaluated.end-1,first);
    }
}

pub mod nurbs{
    use super::*;
    pub fn evaluate_curve<A:AttrBuffer>(srt:&CurvesData,attr:&mut A,
        points:std::ops::Range<usize>,evaluated_padded:std::ops::Range<usize>,
        curve_index:usize){
        // Aliased buffers, as upstream.
        let order=load_uchar(&srt.curves_resolution_buf,curve_index) as usize;
        let basis_cache_start=srt.bezier_offsets_buf[curve_index];
        if basis_cache_start<0{
            copy_curve_data(srt,attr,points,evaluated_padded,curve_index);
            return;
        }
        let cyclic=srt.curve_cyclic_get(curve_index);
        let evaluated=evaluated_padded.start
            ..evaluated_padded.end-srt.use_cyclic as usize;
        let start_indices_start=basis_cache_start as usize;
        let weights_start=start_indices_start+evaluated.len();
        for i in 0..evaluated.len(){
            let index=evaluated.start+i;
            attr.output_set_zero(index);
            let mut total_weight=0.0;
            let start_index=srt.handles_positions_left_buf[start_indices_start+i]
                .to_bits() as i32;
            for j in 0..order{
                let point_index=points.start
                    +((start_index as usize+j)%points.len());
                let point_weight=srt.handles_positions_left_buf
                    [weights_start+i*order+j];
                let control_weight=if srt.use_point_weight{
                    srt.handles_positions_right_buf[point_index]}else{1.0};
                let weight=point_weight*control_weight;
                let value=attr.input_load(point_index);
                attr.output_weighted_add(index,weight,value);
                total_weight+=weight;
            }
            let rcp=if total_weight==0.0{0.0}else{1.0/total_weight};
            attr.output_mul(index,rcp);
        }
        if cyclic{
            let first=attr.output_load(evaluated_padded.start);
            attr.output_write(evaluated_padded.end-1,first);
        }
    }
}

pub fn evaluate_curve<A:AttrBuffer>(srt:&CurvesData,attr:&mut A,global_id:u32){
    if global_id>=srt.curves_count as u32{return;}
    let curve_index=(global_id as i32+srt.curves_start) as usize;
    let curve_type=load_uchar(&srt.curves_type_buf,curve_index) as i32;
    if curve_type!=srt.evaluated_type{return;}
    let points=load_range(&srt.points_by_curve_buf,curve_index);
    let mut evaluated=load_range(&srt.evaluated_points_by_curve_buf,curve_index);
    if srt.use_cyclic{
        evaluated=(evaluated.start+curve_index)
            ..(evaluated.start+curve_index+evaluated.len()+1);
    }
    match srt.evaluated_type{
        CURVE_TYPE_CATMULL_ROM=>
            catmull_rom::evaluate_curve(srt,attr,points,evaluated,curve_index),
        CURVE_TYPE_BEZIER=>
            bezier::evaluate_curve(srt,attr,points,evaluated,curve_index),
        CURVE_TYPE_NURBS=>
            nurbs::evaluate_curve(srt,attr,points,evaluated,curve_index),
        CURVE_TYPE_POLY=>
            copy_curve_data(srt,attr,points,evaluated,curve_index),
        _=>{}
    }
}
pub fn dispatch<A:AttrBuffer>(srt:&CurvesData,attr:&mut A){
    for id in 0..srt.curves_count as u32{evaluate_curve(srt,attr,id);}
}
#[cfg(test)]
mod tests{
    use super::*;
    fn data(curve_type:i32)->CurvesData{
        CurvesData{
            evaluated_points_by_curve_buf:vec![0,4],
            points_by_curve_buf:vec![0,4],
            curves_resolution_buf:vec![1],
            curves_type_buf:vec![curve_type as u32],
            curves_cyclic_buf:vec![0],
            handles_positions_left_buf:vec![0.0;12],
            handles_positions_right_buf:vec![0.0;12],
            bezier_offsets_buf:vec![0,1,2,3,4],
            curves_start:0,curves_count:1,use_point_weight:false,
            use_cyclic:false,evaluated_type:curve_type,
        }
    }
    #[test] fn poly_copy(){
        let srt=data(CURVE_TYPE_POLY);
        let mut attr=AttribBuf{attribute_buf:vec![
            [0.0;4],[1.0;4],[2.0;4],[3.0;4]],
            evaluated_buf:vec![[0.0;4];4],component_len:1};
        dispatch(&srt,&mut attr);
        assert_eq!(attr.evaluated_buf[2],[2.0;4]);
    }
    #[test] fn catmull_basis_sums_to_one(){
        let w=catmull_rom::calculate_basis(0.37);
        assert!((w.iter().sum::<f32>()-1.0).abs()<1e-6);
    }
    #[test] fn bezier_attribute_lerp(){
        let mut srt=data(CURVE_TYPE_BEZIER);
        srt.evaluated_points_by_curve_buf=vec![0,4];
        srt.bezier_offsets_buf=vec![0,1,2,3,4];
        let mut attr=AttribBuf{attribute_buf:vec![
            [0.0;4],[2.0;4],[4.0;4],[6.0;4]],
            evaluated_buf:vec![[0.0;4];4],component_len:1};
        dispatch(&srt,&mut attr);
        assert_eq!(attr.evaluated_buf[1],[2.0;4]);
    }
    #[test] fn type_mismatch_skips(){
        let mut srt=data(CURVE_TYPE_POLY);
        srt.evaluated_type=CURVE_TYPE_BEZIER;
        let mut attr=AttribBuf{attribute_buf:vec![[1.0;4];4],
            evaluated_buf:vec![[0.0;4];4],component_len:1};
        dispatch(&srt,&mut attr);
        assert!(attr.evaluated_buf.iter().all(|v|*v==[0.0;4]));
    }
}
