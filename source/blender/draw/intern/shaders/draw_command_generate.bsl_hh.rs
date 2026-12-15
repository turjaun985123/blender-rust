//! Rust equivalent of upstream `source/blender/draw/intern/shaders/draw_command_generate.bsl.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_command_generate.bsl.hh";
pub const ORIGINAL_LINES: u32 = 196;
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

pub const DRW_RESOURCE_ID_SLOT:i32=11;
pub const DRW_COMMAND_GROUP_SIZE:u32=64;
pub const STAGE:ShaderStage=ShaderStage::Compute;
pub const BINDINGS:&[Binding]=&[
    Binding{slot:0,kind:"storage",name:"group_buf",access:Access::ReadWrite},
    Binding{slot:1,kind:"storage",name:"visibility_buf",access:Access::Read},
    Binding{slot:2,kind:"storage",name:"prototype_buf",access:Access::Read},
    Binding{slot:3,kind:"storage",name:"command_buf",access:Access::Write},
    Binding{slot:DRW_RESOURCE_ID_SLOT,kind:"storage",name:"resource_id_buf",
            access:Access::Write},
];
pub const PUSH_CONSTANTS:&[&str]=&[
    "prototype_len","visibility_word_per_draw","view_shift","view_len",
    "use_custom_ids"];
pub const PIPELINE:Pipeline=Pipeline{name:"command_generate",
    stages:&[ShaderStage::Compute],local_size:Some([DRW_COMMAND_GROUP_SIZE,1,1])};
pub const SHADER_SOURCE:&str=r#"
// One thread per draw prototype. Visibility bits decide how many instances
// each prototype contributes; inverted draws fill the back-facing range,
// others the front-facing range. The last thread of a group writes the
// two indirect commands and resets the group counters.
"#;

#[derive(Clone,Copy,Debug,Default)]
pub struct DrawGroup{
    pub start:u32,pub len:u32,pub front_facing_len:u32,
    pub vertex_len:i32,pub vertex_first:i32,pub base_index:i32,
    pub front_facing_counter:u32,pub back_facing_counter:u32,
    pub total_counter:u32,
}
#[derive(Clone,Copy,Debug,Default)]
pub struct DrawPrototype{pub group_id:u32,pub res_id:u32,pub instance_len:u32,
                         pub custom_id:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DrawCommand{pub vertex_len:u32,pub instance_len:u32,
    pub vertex_first:u32,pub base_index:Option<u32>,pub instance_first:u32}
#[derive(Clone,Debug,Default)]
pub struct GenerateCommand{
    pub group_buf:Vec<DrawGroup>,
    pub visibility_buf:Vec<u32>,
    pub prototype_buf:Vec<DrawPrototype>,
    pub command_buf:Vec<DrawCommand>,
    pub resource_id_buf:Vec<u32>,
    pub prototype_len:i32,
    pub visibility_word_per_draw:i32,
    pub view_shift:i32,
    pub view_len:i32,
    pub use_custom_ids:bool,
}
impl GenerateCommand{
    fn write_draw_call(&mut self,group:DrawGroup,group_id:usize){
        let indexed=group.base_index!=-1;
        let back_len=self.group_buf[group_id].back_facing_counter;
        let back_start=group.start*self.view_len as u32;
        let front_len=self.group_buf[group_id].front_facing_counter;
        let front_start=(group.start+(group.len-group.front_facing_len))
            *self.view_len as u32;
        let make=|instance_len:u32,instance_first:u32|DrawCommand{
            vertex_len:group.vertex_len as u32,
            instance_len,
            vertex_first:group.vertex_first as u32,
            base_index:if indexed{Some(group.base_index as u32)}else{None},
            instance_first,
        };
        self.command_buf[group_id*2]=make(back_len,back_start);
        self.command_buf[group_id*2+1]=make(front_len,front_start);
        self.group_buf[group_id].front_facing_counter=0;
        self.group_buf[group_id].back_facing_counter=0;
        self.group_buf[group_id].total_counter=0;
    }
    pub fn command_gen(&mut self,proto_id:usize){
        if proto_id>=self.prototype_len as usize{return;}
        let proto=self.prototype_buf[proto_id];
        let group_id=proto.group_id as usize;
        let is_inverted=proto.res_id & 0x8000_0000!=0;
        let resource_id=proto.res_id & 0x7fff_ffff;
        let mut visible_instance_len=0u32;
        if self.visibility_word_per_draw>0{
            let start=resource_id as usize*self.visibility_word_per_draw as usize;
            for i in 0..self.visibility_word_per_draw as usize{
                visible_instance_len+=self.visibility_buf[start+i].count_ones();
            }
        } else if self.visibility_buf[(resource_id/32) as usize]
            & (1u32<<(resource_id%32))!=0{
            visible_instance_len=proto.instance_len;
        }
        let group=self.group_buf[group_id];
        if visible_instance_len==0{
            self.group_buf[group_id].total_counter+=proto.instance_len;
            if self.group_buf[group_id].total_counter==group.len{
                self.write_draw_call(group,group_id);
            }
            return;
        }
        let back_facing_len=(group.len-group.front_facing_len)*self.view_len as u32;
        let mut dst_index=group.start*self.view_len as u32;
        if is_inverted{
            let offset=self.group_buf[group_id].back_facing_counter;
            self.group_buf[group_id].back_facing_counter+=visible_instance_len;
            dst_index+=offset;
        } else {
            let offset=self.group_buf[group_id].front_facing_counter;
            self.group_buf[group_id].front_facing_counter+=visible_instance_len;
            dst_index+=back_facing_len+offset;
        }
        self.group_buf[group_id].total_counter+=proto.instance_len;
        let complete=self.group_buf[group_id].total_counter==group.len;
        if self.visibility_word_per_draw>0{
            let start=resource_id as usize*self.visibility_word_per_draw as usize;
            for i in 0..self.visibility_word_per_draw as usize{
                let mut word=self.visibility_buf[start+i];
                let mut view_index=(i*32) as u32;
                while word!=0{
                    if word&1!=0{
                        if self.use_custom_ids{
                            self.resource_id_buf[(dst_index*2) as usize]=
                                view_index|(resource_id<<self.view_shift);
                            self.resource_id_buf[(dst_index*2+1) as usize]=
                                proto.custom_id;
                        } else {
                            self.resource_id_buf[dst_index as usize]=
                                view_index|(resource_id<<self.view_shift);
                        }
                        dst_index+=1;
                    }
                    view_index+=1;
                    word>>=1;
                }
            }
        } else {
            for i in dst_index..dst_index+visible_instance_len{
                if self.use_custom_ids{
                    self.resource_id_buf[(i*2) as usize]=resource_id;
                    self.resource_id_buf[(i*2+1) as usize]=proto.custom_id;
                } else {
                    self.resource_id_buf[i as usize]=resource_id;
                }
            }
        }
        if complete{self.write_draw_call(group,group_id);}
    }
    pub fn dispatch(&mut self){
        for proto_id in 0..self.prototype_len as usize{self.command_gen(proto_id);}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn visible_and_inverted(){
        let mut gen=GenerateCommand{
            group_buf:vec![DrawGroup{start:0,len:2,front_facing_len:1,
                vertex_len:3,vertex_first:0,base_index:-1,..Default::default()}],
            visibility_buf:vec![0b11],
            prototype_buf:vec![
                DrawPrototype{group_id:0,res_id:0,instance_len:1,custom_id:0},
                DrawPrototype{group_id:0,res_id:0x8000_0001,instance_len:1,custom_id:0}],
            command_buf:vec![DrawCommand::default();2],
            resource_id_buf:vec![0;4],
            prototype_len:2,visibility_word_per_draw:0,view_shift:0,view_len:1,
            use_custom_ids:false,
        };
        gen.dispatch();
        assert_eq!(gen.command_buf[0].instance_len,1); // back
        assert_eq!(gen.command_buf[1].instance_len,1); // front
        assert_eq!(gen.group_buf[0].total_counter,0); // reset
    }
    #[test] fn invisible_still_completes_group(){
        let mut gen=GenerateCommand{
            group_buf:vec![DrawGroup{len:1,front_facing_len:1,vertex_len:3,
                base_index:0,..Default::default()}],
            visibility_buf:vec![0],
            prototype_buf:vec![DrawPrototype{group_id:0,res_id:0,instance_len:1,
                custom_id:0}],
            command_buf:vec![DrawCommand::default();2],
            resource_id_buf:vec![0;2],
            prototype_len:1,view_len:1,..Default::default(),
        };
        gen.dispatch();
        assert_eq!(gen.command_buf[1].instance_len,0);
        assert_eq!(gen.command_buf[1].base_index,Some(0));
    }
}
