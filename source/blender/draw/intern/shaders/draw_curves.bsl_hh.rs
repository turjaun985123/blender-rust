// Rust equivalent of upstream `source/blender/draw/intern/shaders/draw_curves.bsl.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_curves.bsl.hh";
pub const ORIGINAL_LINES: u32 = 280;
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

pub const DRW_OBJ_DATA_INFO_UBO_SLOT:i32=9;
pub const STAGE:ShaderStage=ShaderStage::Library;
pub const BINDINGS:&[Binding]=&[
    Binding{slot:0,kind:"samplerBuffer",name:"curves_pos_rad_buf",access:Access::Read},
    Binding{slot:1,kind:"isamplerBuffer",name:"curves_indirection_buf",access:Access::Read},
    Binding{slot:DRW_OBJ_DATA_INFO_UBO_SLOT,kind:"uniform",name:"drw_curves",
            access:Access::Read},
];
pub const SHADER_SOURCE:&str=r#"
// Hair/curve expansion library: segment and indirection decoding from the
// indirection buffer, point/tangent reconstruction from position+radius
// texels, and ribbon/cylinder shape expansion around the curve tangent.
"#;
pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub type Float4x4=[[f32;4];4];

#[derive(Clone,Copy,Debug,Default)]
pub struct Segment{pub id:u32,pub v_idx:u32,pub is_end_of_segment:bool}
#[derive(Clone,Copy,Debug,Default)]
pub struct Indirection{pub curve_id:i32,pub curve_segment:i32,
    pub is_end_of_curve:bool,pub is_cyclic_point:bool}
#[derive(Clone,Copy,Debug,Default)]
pub struct Point{pub p:Float3,pub t:Float3,pub radius:f32,
    pub azimuthal_offset:f32,pub point_id:i32,pub curve_id:i32,pub curve_segment:i32}
#[derive(Clone,Copy,Debug,Default)]
pub struct ShapePoint{pub curve_n:Float3,pub curve_t:Float3,pub curve_b:Float3,
    pub p:Float3,pub n:Float3}
#[derive(Clone,Copy,Debug,Default)]
pub struct CurvesInfos{pub vertex_per_segment:u32,pub half_cylinder_face_count:u32}

#[derive(Clone,Debug,Default)]
pub struct Curves{
    pub curves_pos_rad_buf:Vec<Float4>,
    pub curves_indirection_buf:Vec<i32>,
    pub drw_curves:CurvesInfos,
}
fn sub(a:Float3,b:Float3)->Float3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn cross(a:Float3,b:Float3)->Float3{
    [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn normalize(v:Float3)->Float3{
    let l=(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();
    if l==0.0{[0.0;3]}else{[v[0]/l,v[1]/l,v[2]/l]}}
impl Curves{
    fn is_cylinder(&self)->bool{self.drw_curves.half_cylinder_face_count>1}
    fn is_strand(&self)->bool{self.drw_curves.half_cylinder_face_count==0}
    pub fn segment_get(&self,vertex_id:u32)->Segment{
        let is_cylinder=self.is_cylinder();
        let mut segment=Segment{
            id:vertex_id/self.drw_curves.vertex_per_segment,
            v_idx:vertex_id%self.drw_curves.vertex_per_segment,
            is_end_of_segment:false,
        };
        segment.is_end_of_segment=is_cylinder
            && segment.v_idx==self.drw_curves.vertex_per_segment-1;
        if is_cylinder && !segment.is_end_of_segment && segment.id&1==0{
            segment.v_idx^=1;
        }
        segment
    }
    pub fn indirection_get(&self,segment:Segment)->Indirection{
        const CYCLIC_PIVOT:i32=i32::MAX/2;
        const END_OF_CURVE:i32=i32::MAX;
        let mut ind=Indirection::default();
        let value=self.curves_indirection_buf[segment.id as usize];
        if value==END_OF_CURVE{
            ind.curve_segment=0;
            ind.is_end_of_curve=true;
        } else if value>=0{
            ind.curve_segment=0;
            ind.curve_id=value;
        } else if value<=-CYCLIC_PIVOT{
            ind.curve_segment=-value-CYCLIC_PIVOT;
            ind.is_cyclic_point=true;
        } else {
            ind.curve_segment=-value;
        }
        if ind.curve_segment!=0{
            ind.curve_id=self.curves_indirection_buf
                [(segment.id as i32-ind.curve_segment) as usize];
        }
        if self.is_cylinder(){
            let is_end=segment.v_idx&1!=0;
            ind.curve_segment+=is_end as i32;
            if !is_end{ind.is_cyclic_point=false;}
        }
        ind
    }
    pub fn point_id_get(&self,segment:Segment,indirection:Indirection)->i32{
        if self.is_cylinder(){
            segment.id as i32+indirection.curve_id+(segment.v_idx&1) as i32
        } else {
            segment.id as i32-indirection.curve_id
        }
    }
    pub fn azimuthal_offset_get(&self,segment:Segment)->f32{
        let offset=if self.is_strand(){0.5}
            else if self.is_cylinder(){
                (segment.v_idx>>1) as f32
                    /self.drw_curves.half_cylinder_face_count as f32
            } else {segment.v_idx as f32};
        offset*2.0-1.0
    }
    // Upstream fetches via texelFetch, which yields zeroes for an
    // out-of-range texel instead of trapping; the end-of-curve restart
    // point relies on this (its tangent fetch is point_id + 1, past the
    // last point, and is discarded via the NaN position). Mirror that
    // rather than panicking on Vec indexing.
    pub fn point_position_and_radius_get(&self,point_id:u32)->Float4{
        self.curves_pos_rad_buf.get(point_id as usize).copied()
            .unwrap_or([0.0;4])}
    pub fn point_position_get(&self,point_id:u32)->Float3{
        let v=self.point_position_and_radius_get(point_id);
        [v[0],v[1],v[2]]
    }
    pub fn point_get(&self,vertex_id:u32)->Point{
        let segment=self.segment_get(vertex_id);
        let indirection=self.indirection_get(segment);
        let point_id=self.point_id_get(segment,indirection);
        let pos_rad=self.point_position_and_radius_get(point_id as u32);
        let restart=indirection.is_end_of_curve||segment.is_end_of_segment;
        let p=if restart{[f32::NAN;3]}else{[pos_rad[0],pos_rad[1],pos_rad[2]]};
        let t=if indirection.curve_segment==0{
            sub(self.point_position_get((point_id+1) as u32),p)
        } else if indirection.is_cyclic_point{
            sub(self.point_position_get(
                (point_id-indirection.curve_segment+1) as u32),p)
        } else {
            sub(p,self.point_position_get((point_id-1) as u32))
        };
        Point{p,t,radius:pos_rad[3],
            azimuthal_offset:self.azimuthal_offset_get(segment),
            point_id,curve_id:indirection.curve_id,
            curve_segment:indirection.curve_segment}
    }
    pub fn object_to_world(&self,mut pt:Point,m:&Float4x4)->Point{
        let transform_point=|p:Float3|[
            m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],
            m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],
            m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]];
        let transform_dir=|p:Float3|[
            m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],
            m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],
            m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]];
        pt.p=transform_point(pt.p);
        pt.t=normalize(transform_dir(pt.t));
        let scale=[0,1,2].map(|c|{
            (m[c][0]*m[c][0]+m[c][1]*m[c][1]+m[c][2]*m[c][2]).sqrt()});
        let scale_len=(scale[0]*scale[0]+scale[1]*scale[1]+scale[2]*scale[2]).sqrt();
        pt.radius*=scale_len*(1.0/3.0f32).sqrt();
        pt
    }
    pub fn shape_point_get(&self,pt:&Point,v:Float3)->ShapePoint{
        let curve_t=[-pt.t[0],-pt.t[1],-pt.t[2]];
        let curve_b=normalize(cross(pt.t,v));
        let curve_n=cross(curve_b,pt.t);
        let cos=pt.azimuthal_offset.abs();
        let sin=(1.0-cos*cos).max(0.0).sqrt();
        let lp:Float2=[pt.azimuthal_offset,sin];
        let n=[curve_b[0]*lp[0]+curve_n[0]*lp[1],
               curve_b[1]*lp[0]+curve_n[1]*lp[1],
               curve_b[2]*lp[0]+curve_n[2]*lp[1]];
        let radius=if self.is_strand(){0.0}else{pt.radius};
        ShapePoint{curve_n,curve_t,curve_b,
            p:[pt.p[0]+n[0]*radius,pt.p[1]+n[1]*radius,pt.p[2]+n[2]*radius],n}
    }
    pub fn get_curve_root_pos(&self,point_id:i32,curve_segment:i32)->Float3{
        self.point_position_get((point_id-curve_segment) as u32)}
}
pub fn get_customdata_float(curve_id:usize,buf:&[Float4])->f32{buf[curve_id][0]}
pub fn get_customdata_vec2(curve_id:usize,buf:&[Float4])->Float2{
    [buf[curve_id][0],buf[curve_id][1]]}
pub fn get_customdata_vec3(curve_id:usize,buf:&[Float4])->Float3{
    [buf[curve_id][0],buf[curve_id][1],buf[curve_id][2]]}
pub fn get_customdata_vec4(curve_id:usize,buf:&[Float4])->Float4{buf[curve_id]}
#[cfg(test)]
mod tests{
    use super::*;
    fn curves()->Curves{Curves{
        curves_pos_rad_buf:vec![[0.0,0.0,0.0,0.1],[0.0,0.0,1.0,0.05],
                                [0.0,0.0,2.0,0.01]],
        curves_indirection_buf:vec![0,-1,i32::MAX],
        drw_curves:CurvesInfos{vertex_per_segment:2,half_cylinder_face_count:1},
    }}
    #[test] fn point_decode(){
        let c=curves();
        let pt=c.point_get(2); // segment 1, ribbon side 0
        assert_eq!(pt.curve_id,0);
        assert_eq!(pt.curve_segment,1);
        assert_eq!(pt.p,[0.0,0.0,1.0]);
        assert_eq!(pt.azimuthal_offset,-1.0);
    }
    #[test] fn end_of_curve_nan(){
        let c=curves();
        let pt=c.point_get(4);
        assert!(pt.p[0].is_nan());
        // Tangent fetch is one past the last point; texelFetch-style
        // zero-fill minus the NaN position stays NaN, without panicking.
        assert!(pt.t[0].is_nan());
    }
    #[test] fn shape_point_strand(){
        let mut c=curves();
        c.drw_curves.half_cylinder_face_count=0;
        let pt=Point{p:[0.0;3],t:[0.0,0.0,1.0],radius:1.0,
            azimuthal_offset:0.0,..Default::default()};
        let shape=c.shape_point_get(&pt,[0.0,1.0,0.0]);
        assert_eq!(shape.p,[0.0;3]); // strand: no radius expansion
    }
}
