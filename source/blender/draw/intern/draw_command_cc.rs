// Command execution, serialization, finalize and multi-draw command generation.
//
// Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_command.cc` (commit 7d892b4e).
// GPU submission is represented as recorded plans; no live GPU calls.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_command.cc";
pub const ORIGINAL_LINES: u32 = 901;
pub const STATUS: &str = "written-partial: GPU calls recorded as execution plan; serialization formats approximated";


pub const DRW_RESOURCE_ID_SLOT:u32=11;
pub const DRW_COMMAND_GROUP_SIZE:u32=64;
pub const GPU_PRIM_POINTS:u32=0; pub const GPU_PRIM_LINES:u32=1; pub const GPU_PRIM_TRIS:u32=2;
pub const GPU_PRIM_TRI_STRIP:u32=3; pub const GPU_PRIM_NONE:u32=255;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct BatchId(pub u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub struct ShaderId(pub u64);
pub fn procedural_batch_get(primitive:u32)->Option<BatchId>{
    match primitive{ GPU_PRIM_POINTS=>Some(BatchId(1)),GPU_PRIM_LINES=>Some(BatchId(2)),
        GPU_PRIM_TRIS=>Some(BatchId(3)),GPU_PRIM_TRI_STRIP=>Some(BatchId(4)),_=>None }
}
#[derive(Clone,Debug,Default)] pub struct RecordingState{
    pub shader:Option<ShaderId>, pub shader_use_specialization:bool,
    pub specialization_constants_in_use:bool, pub specialization:Vec<(i32,String)>,
    pub front_facing:bool, pub inverted_view:bool, pub pipeline_state:u64,
    pub clip_plane_count:i32, pub instance_offset:u32, pub plan:Vec<String>,
}
impl RecordingState{
    pub fn new()->Self{Self{front_facing:true,instance_offset:1,..Default::default()}}
    pub fn front_facing_set(&mut self,facing:bool){
        let facing=self.inverted_view==facing;
        if self.front_facing!=facing{ self.front_facing=facing; self.plan.push(format!("GPU_front_facing({})",!facing)); }
    }
}
#[derive(Clone,Debug,PartialEq)]
pub enum Command{
    ShaderBind{shader:ShaderId,has_specialization:bool},
    FramebufferBind{framebuffer:u64},
    SubPassTransition{depth_state:u8,color_states:[u8;8]},
    ResourceBind{slot:i32,kind:&'static str,resource:u64,is_reference:bool,sampler:u64},
    PushConstant{location:i32,comp_len:u8,array_len:u8,floats:Vec<f32>,ints:Vec<i32>},
    SpecializeConstant{shader:ShaderId,location:i32,value:String},
    Draw{batch:BatchId,instance_len:u32,vertex_len:u32,vertex_first:u32,expand_prim_type:u32,expand_prim_len:u32,res_raw:u32},
    DrawMulti{group_first:u32},
    DrawIndirect{batch:BatchId,indirect_buf:u64,res_raw:u32},
    Dispatch{size:[i32;3]}, DispatchIndirect{indirect_buf:u64},
    Barrier{ty:u32}, Clear{channels:u8,stencil:u8,depth:f32,color:[f32;4]},
    ClearMulti{colors:Vec<[f64;4]>}, StateSet{new_state:u64,clip_plane_count:i32},
    StencilSet{write_mask:u32,compare_mask:u32,reference:u32},
    TextureCopy{src:u64,dst:u64,src_is_view:bool,dst_is_view:bool,src_has_depth:bool},
    None,
}
pub const DRW_STATE_CLIP_CONTROL_UNIT_RANGE:u64=1<<0;
pub const DRW_STATE_PROGRAM_POINT_SIZE:u64=1<<1;
pub const DRW_STATE_DEFAULT:u64=0;
impl Command{
    pub fn execute(&self,state:&mut RecordingState,groups:&[DrawGroupPlan]){
        match self{
            Self::ShaderBind{shader,has_specialization}=>{
                state.shader_use_specialization=*has_specialization;
                if state.shader!=Some(*shader) || state.shader_use_specialization{
                    state.shader=Some(*shader);
                    state.plan.push(format!("bind_shader:{}",shader.0));
                }
                state.specialization_constants_in_use=false;
            }
            Self::FramebufferBind{framebuffer}=>state.plan.push(format!("bind_framebuffer:{framebuffer}")),
            Self::SubPassTransition{depth_state,color_states}=>{
                let mut states=[*depth_state;9]; states[1..].copy_from_slice(color_states);
                state.plan.push(format!("subpass_transition:{states:?}"));
            }
            Self::ResourceBind{slot,kind,resource,..}=>{
                if *slot==-1{ return; }
                state.plan.push(format!("bind_{kind}:{resource}@{slot}"));
            }
            Self::PushConstant{location,comp_len,array_len,floats,ints}=>{
                if *location==-1{ return; }
                if !floats.is_empty(){ state.plan.push(format!("uniform_float@{location}x{comp_len}x{array_len}:{floats:?}")); }
                else{ state.plan.push(format!("uniform_int@{location}x{comp_len}x{array_len}:{ints:?}")); }
            }
            Self::SpecializeConstant{location,value,..}=>{
                debug_assert_ne!(*location,-1);
                if !state.specialization_constants_in_use{
                    state.specialization.clear(); state.specialization_constants_in_use=true;
                }
                state.specialization.retain(|(l,_)|l!=location);
                state.specialization.push((*location,value.clone()));
            }
            Self::Draw{batch,instance_len,vertex_len,vertex_first,expand_prim_type,expand_prim_len,res_raw}=>{
                state.front_facing_set(res_raw & 0x8000_0000 != 0);
                let mut instance_first=0;
                if *res_raw>0{ instance_first=state.instance_offset; state.instance_offset+=instance_len; }
                if *expand_prim_type!=GPU_PRIM_NONE{
                    let expanded=expanded_range(*expand_prim_type,*vertex_len,*vertex_first,*expand_prim_len);
                    if expanded.1==0{ return; }
                    state.plan.push(format!("bind_batch_resources:{}",batch.0));
                    let expand=procedural_batch_get(*expand_prim_type).unwrap_or(BatchId(0));
                    state.plan.push(format!("draw_advanced:{} first={} len={} inst_first={instance_first} inst_len={instance_len}",expand.0,expanded.0,expanded.1));
                } else {
                    state.plan.push(format!("draw_advanced:{} first={vertex_first} len={vertex_len} inst_first={instance_first} inst_len={instance_len}",batch.0));
                }
            }
            Self::DrawMulti{group_first}=>{
                let mut idx=*group_first;
                while idx!=u32::MAX{
                    let Some(group)=groups.get(idx as usize) else{break};
                    if group.vertex_len>0{
                        let mut batch=group.batch;
                        if group.expand_prim_type!=GPU_PRIM_NONE{
                            state.plan.push(format!("bind_batch_resources:{}",batch.0));
                            batch=procedural_batch_get(group.expand_prim_type).unwrap_or(batch);
                        }
                        let stride=32u64; // sizeof(DrawCommand): 8 u32 words
                        let offset=stride*idx as u64*2;
                        if group.len>group.front_facing_len{
                            state.front_facing_set(true);
                            state.plan.push(format!("draw_indirect:{} offset={offset}",batch.0));
                        }
                        if group.front_facing_len>0{
                            state.front_facing_set(false);
                            state.plan.push(format!("draw_indirect:{} offset={}",batch.0,offset+stride));
                        }
                    }
                    idx=group.next;
                }
            }
            Self::DrawIndirect{batch,indirect_buf,res_raw}=>{
                state.front_facing_set(res_raw & 0x8000_0000 != 0);
                state.plan.push(format!("draw_indirect:{} buf={indirect_buf} offset=0",batch.0));
            }
            Self::Dispatch{size}=>state.plan.push(format!("dispatch:{size:?}")),
            Self::DispatchIndirect{indirect_buf}=>state.plan.push(format!("dispatch_indirect:{indirect_buf}")),
            Self::Barrier{ty}=>state.plan.push(format!("memory_barrier:{ty}")),
            Self::Clear{channels,stencil,depth,color}=>state.plan.push(format!("clear:ch={channels} depth={depth} stencil={stencil} color={color:?}")),
            Self::ClearMulti{colors}=>state.plan.push(format!("multi_clear:{} targets",colors.len())),
            Self::StateSet{new_state,clip_plane_count}=>{
                let changed=state.pipeline_state!=*new_state || state.clip_plane_count!=*clip_plane_count;
                state.pipeline_state=*new_state; state.clip_plane_count=*clip_plane_count;
                if !changed{ return; }
                state.plan.push(format!("state_set:{new_state:#x} clip={clip_plane_count}"));
                state.plan.push(format!("clip_control_unit_range:{}",new_state & DRW_STATE_CLIP_CONTROL_UNIT_RANGE!=0));
                state.plan.push(format!("program_point_size:{}",new_state & DRW_STATE_PROGRAM_POINT_SIZE!=0));
            }
            Self::StencilSet{write_mask,compare_mask,reference}=>
                state.plan.push(format!("stencil:write={write_mask:#x} compare={compare_mask:#x} ref={reference}")),
            Self::TextureCopy{src,dst,src_is_view,dst_is_view,src_has_depth}=>{
                if !src_is_view && !dst_is_view{
                    state.plan.push(format!("texture_copy:{src}->{dst}"));
                } else {
                    debug_assert!(src_has_depth);
                    state.plan.push(format!("texture_copy_blit_depth:{src}->{dst} (view workaround)"));
                }
            }
            Self::None=>{}
        }
    }
    pub fn serialize(&self)->String{
        match self{
            Self::ShaderBind{shader,..}=>format!("ShaderBind(shader={})",shader.0),
            Self::FramebufferBind{framebuffer}=>format!("FramebufferBind({framebuffer})"),
            Self::SubPassTransition{depth_state,color_states}=>format!("SubPassTransition(depth={depth_state},colors={color_states:?})"),
            Self::ResourceBind{slot,kind,resource,is_reference,..}=>format!("ResourceBind({kind} {resource} slot={slot} ref={is_reference})"),
            Self::PushConstant{location,comp_len,array_len,floats,ints}=>format!("PushConstant(loc={location} comp={comp_len} arr={array_len} f={floats:?} i={ints:?})"),
            Self::SpecializeConstant{shader,location,value}=>format!("SpecializeConstant(shader={} loc={location} value={value})",shader.0),
            Self::Draw{batch,instance_len,vertex_len,vertex_first,res_raw,..}=>format!("Draw(batch={} verts={vertex_first}+{vertex_len} instances={instance_len} res={res_raw})",batch.0),
            Self::DrawMulti{group_first}=>format!("DrawMulti(group_first={group_first})"),
            Self::DrawIndirect{batch,indirect_buf,res_raw}=>format!("DrawIndirect(batch={} buf={indirect_buf} res={res_raw})",batch.0),
            Self::Dispatch{size}=>format!("Dispatch({size:?})"),
            Self::DispatchIndirect{indirect_buf}=>format!("DispatchIndirect({indirect_buf})"),
            Self::Barrier{ty}=>format!("Barrier({ty})"),
            Self::Clear{channels,depth,stencil,color}=>format!("Clear(ch={channels} depth={depth} stencil={stencil} color={color:?})"),
            Self::ClearMulti{colors}=>format!("ClearMulti({} colors)",colors.len()),
            Self::StateSet{new_state,clip_plane_count}=>format!("StateSet({new_state:#x}, clip={clip_plane_count})"),
            Self::StencilSet{write_mask,compare_mask,reference}=>format!("StencilSet(write={write_mask:#x} compare={compare_mask:#x} ref={reference})"),
            Self::TextureCopy{src,dst,..}=>format!("TextureCopy({src}->{dst})"),
            Self::None=>"None".into(),
        }
    }
}
/// Primitive expansion range (stand-in for GPU_batch_draw_expanded_parameter_get).
pub fn expanded_range(expand_prim_type:u32,vertex_len:u32,vertex_first:u32,expand_prim_len:u32)->(u32,u32){
    if vertex_len==0{ return (vertex_first,0); }
    let per=expand_prim_len.max(1);
    let len=match expand_prim_type{ GPU_PRIM_LINES=>vertex_len*per, GPU_PRIM_TRIS=>vertex_len*per, _=>vertex_len*per };
    (vertex_first*per,len)
}
pub fn state_set_default(plan:&mut Vec<String>){
    let mut state=RecordingState::new();
    Command::StateSet{new_state:DRW_STATE_DEFAULT,clip_plane_count:0}.execute(&mut state,&[]);
    plan.extend(state.plan);
    plan.push("texture_unbind_all".into()); plan.push("texture_image_unbind_all".into());
    plan.push("uniformbuf_debug_unbind_all".into()); plan.push("storagebuf_debug_unbind_all".into());
    plan.push("point_size:5".into()); plan.push("line_smooth:false".into()); plan.push("line_width:0".into());
}
#[derive(Clone,Debug,Default)]
pub struct BatchParams{ pub vert_len:i32, pub vert_first:i32, pub base_index:i32, pub inst_len:i32 }
/// finalize_commands: resolve vertex_len, fill resource-id buffer.
pub fn finalize_commands(commands:&mut [Command],batch_params:&dyn Fn(BatchId)->BatchParams,
                         resource_id_count:&mut u32,resource_id_buf:&mut Vec<u32>){
    for cmd in commands.iter_mut(){
        if let Command::Draw{batch,instance_len,vertex_len,res_raw,..}=cmd{
            let params=batch_params(*batch);
            debug_assert_eq!(params.inst_len,1);
            if *vertex_len==u32::MAX{ *vertex_len=params.vert_len.max(0) as u32; }
            if *res_raw>0{
                let instance_first=*resource_id_count;
                *resource_id_count+=*instance_len;
                if resource_id_buf.len()<*resource_id_count as usize{ resource_id_buf.resize(*resource_id_count as usize,0); }
                let index=*res_raw & 0x7FFF_FFFF;
                for i in instance_first..instance_first+*instance_len{ resource_id_buf[i as usize]=index; }
            }
        }
    }
}
#[derive(Clone,Debug,Default)]
pub struct DrawCommandBufPlan{ pub resource_id_buf:Vec<u32>, pub resource_id_count:u32, pub plan:Vec<String> }
impl DrawCommandBufPlan{
    pub fn generate_commands(&mut self,commands:&mut [Command],batch_params:&dyn Fn(BatchId)->BatchParams){
        self.resource_id_buf=vec![0]; self.resource_id_count=1;
        finalize_commands(commands,batch_params,&mut self.resource_id_count,&mut self.resource_id_buf);
        self.plan.push("resource_id_buf.push_update".into());
    }
    pub fn bind(&mut self){ self.plan.push(format!("bind_storagebuf:resource_id@{DRW_RESOURCE_ID_SLOT}")); }
}
#[derive(Clone,Debug,Default)]
pub struct DrawGroupPlan{
    pub next:u32, pub start:u32, pub len:u32, pub front_facing_len:u32,
    pub vertex_len:i32, pub vertex_first:i32, pub base_index:i32,
    pub total_counter:u32, pub front_facing_counter:u32, pub back_facing_counter:u32,
    pub desc_vertex_len:u32, pub desc_vertex_first:i32, pub batch:BatchId,
    pub expand_prim_type:u32, pub expand_prim_len:u32,
}
#[derive(Clone,Debug,Default)]
pub struct DrawMultiBufPlan{ pub resource_id_count:u32, pub resource_id_capacity:usize, pub command_capacity:usize, pub plan:Vec<String> }
impl DrawMultiBufPlan{
    pub fn generate_commands(&mut self,groups:&mut [DrawGroupPlan],prototype_count:u32,
                             visibility_word_per_draw:i32,view_len:i32,use_custom_ids:bool,
                             batch_params:&dyn Fn(BatchId)->BatchParams){
        self.plan.push("debug_group_begin:DrawMultiBuf.bind".into());
        self.resource_id_count=0;
        for group in groups.iter_mut(){
            group.start=self.resource_id_count;
            self.resource_id_count+=group.len;
            let params=batch_params(group.batch);
            group.vertex_len=if group.desc_vertex_len==0{params.vert_len}else{group.desc_vertex_len as i32};
            group.vertex_first=if group.desc_vertex_first==-1{params.vert_first}else{group.desc_vertex_first};
            group.base_index=params.base_index;
            debug_assert_eq!(params.inst_len,1);
            if group.expand_prim_type!=GPU_PRIM_NONE{
                let (first,len)=expanded_range(group.expand_prim_type,group.vertex_len.max(0) as u32,group.vertex_first.max(0) as u32,group.expand_prim_len);
                group.vertex_first=first as i32; group.vertex_len=len as i32; group.base_index=-1;
            }
            group.total_counter=0; group.front_facing_counter=0; group.back_facing_counter=0;
        }
        self.plan.push("group_buf.push_update".into());
        self.plan.push("prototype_buf.push_update".into());
        self.resource_id_capacity=(self.resource_id_count as i64*view_len as i64*if use_custom_ids{2}else{1}).max(0) as usize;
        self.command_capacity=groups.len()*2;
        if prototype_count>0{
            let view_shift=if view_len<=1{0}else{(32-(view_len-1).leading_zeros()) as i32};
            self.plan.push(format!("bind_shader:draw_command_generate prototype_len={prototype_count} visibility_word_per_draw={visibility_word_per_draw} view_len={view_len} view_shift={view_shift} use_custom_ids={use_custom_ids}"));
            self.plan.push(format!("bind_storagebuf:resource_id@{DRW_RESOURCE_ID_SLOT}"));
            let dispatch=prototype_count.div_ceil(DRW_COMMAND_GROUP_SIZE);
            self.plan.push(format!("dispatch:[{dispatch},1,1]"));
            self.plan.push("memory_barrier:shader_storage".into());
            self.plan.push("sync_as_indirect_buffer:command_buf".into());
        }
        self.plan.push("debug_group_end".into());
    }
    pub fn bind(&mut self){ self.plan.push(format!("bind_storagebuf:resource_id@{DRW_RESOURCE_ID_SLOT}")); }
}
#[cfg(test)] mod tests{ use super::*; #[test] fn execute_and_generate(){
 let mut state=RecordingState::new();
 Command::Draw{batch:BatchId(1),instance_len:2,vertex_len:36,vertex_first:0,expand_prim_type:GPU_PRIM_NONE,expand_prim_len:0,res_raw:5}.execute(&mut state,&[]);
 assert_eq!(state.instance_offset,3);
 let mut cmds=vec![Command::Draw{batch:BatchId(1),instance_len:2,vertex_len:u32::MAX,vertex_first:0,expand_prim_type:GPU_PRIM_NONE,expand_prim_len:0,res_raw:7}];
 let mut buf=DrawCommandBufPlan::default();
 buf.generate_commands(&mut cmds,&|_|BatchParams{vert_len:36,vert_first:0,base_index:0,inst_len:1});
 assert_eq!(buf.resource_id_buf,vec![0,7,7]);
 let mut groups=vec![DrawGroupPlan{next:u32::MAX,len:4,front_facing_len:3,batch:BatchId(1),expand_prim_type:GPU_PRIM_NONE,desc_vertex_first:-1,..Default::default()}];
 let mut multi=DrawMultiBufPlan::default();
 multi.generate_commands(&mut groups,4,1,2,false,&|_|BatchParams{vert_len:36,vert_first:0,base_index:-1,inst_len:1});
 assert_eq!(multi.resource_id_capacity,8); assert_eq!(multi.command_capacity,2);} }

