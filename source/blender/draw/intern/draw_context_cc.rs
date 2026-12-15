//! Draw context: scene iteration, engine enablement, draw loops, selection/depth, module lifecycle.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_context.cc` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_context.cc";
pub const ORIGINAL_LINES: u32 = 2636;
pub const STATUS: &str = "written-partial: engine/GPU/depsgraph execution recorded as plan; DNA/editor state as stand-ins";


use std::collections::{HashMap,HashSet};
// Object types / modes (DNA stand-in values; only equality/bit tests matter).
pub const OB_MESH:i32=1; pub const OB_CURVES:i32=2; pub const OB_POINTCLOUD:i32=3;
pub const OB_GREASE_PENCIL:i32=4; pub const OB_EMPTY:i32=5;
pub const OB_MODE_OBJECT:i32=0; pub const OB_MODE_EDIT:i32=1<<0; pub const OB_MODE_POSE:i32=1<<1;
pub const OB_MODE_SCULPT:i32=1<<2; pub const OB_MODE_TEXTURE_PAINT:i32=1<<3;
pub const OB_MODE_VERTEX_PAINT:i32=1<<4; pub const OB_MODE_WEIGHT_PAINT:i32=1<<5;
pub const OB_MODE_PARTICLE_EDIT:i32=1<<6;
pub const OB_WIRE:i32=1; pub const OB_SOLID:i32=2; pub const OB_MATERIAL:i32=3; pub const OB_RENDER:i32=4;
pub const OB_VISIBLE_SELF:i32=1<<0; pub const OB_VISIBLE_PARTICLES:i32=1<<1; pub const OB_VISIBLE_INSTANCES:i32=1<<2;
pub const BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT:u32=1<<0;
pub const BASE_SELECTABLE:u32=1<<1; pub const BASE_SELECTED:u32=1<<2;
pub const OB_DUPLI:u32=1<<0; pub const OB_NEG_SCALE:u32=1<<1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Mode{ Viewport, ImageRender, SceneRender, Custom,
    SelectObject, SelectObjectMaterial, SelectEditMesh, Depth, DepthActiveObject }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SpaceType{ View3d, Image, Node, Other }
#[derive(Clone,Debug,Default)]
pub struct ObjectData{ pub id:u64, pub data_id:u64, pub object_type:i32, pub mode:i32,
    pub base_flag:u32, pub transflag:u32, pub visibility_viewport:i32, pub visibility_render:i32,
    pub in_editmode:bool, pub has_geometry_set_instances:bool, pub has_fluid_modifier:bool,
    pub pose_armature:Option<u64>, pub is_grease_pencil_geometry:bool }
#[derive(Clone,Debug,Default)]
pub struct View3d{ pub shading_type:i32, pub hide_overlays:bool, pub show_annotation:bool,
    pub retopology_enabled:bool, pub use_xray:bool, pub object_type_exclude_viewport:u32,
    pub show_viewer:bool, pub freeze_culling:bool, pub is_xr_surface:bool }
#[derive(Clone,Debug,Default)]
pub struct ModuleState{ pub initialized:bool, pub sync_count:u64 }
#[derive(Clone,Debug,Default)]
pub struct ViewData{ pub engines:HashMap<String,bool>, pub default_framebuffer:u64,
    pub texture_list_size:[i32;2], pub compositor_passes:HashMap<String,u64> }
impl ViewData{
    pub fn set_used(&mut self,engine:&str,used:bool){ self.engines.insert(engine.to_string(),used); }
    pub fn is_used(&self,engine:&str)->bool{ self.engines.get(engine).copied().unwrap_or(false) }
    pub fn free_unused(&mut self){ self.engines.retain(|_,used|*used); }
}
#[derive(Clone,Debug,Default)]
pub struct DrwData{
    pub default_view:String, pub view_data:[ViewData;2],
    pub curves_module:Option<ModuleState>, pub volume_module:Option<ModuleState>,
    pub pointcloud_module:Option<ModuleState>, pub gsplat_module:Option<ModuleState>,
    pub smoke_textures:Vec<String>,
}
impl DrwData{
    pub fn modules_init(&mut self){
        for slot in [&mut self.pointcloud_module,&mut self.gsplat_module,&mut self.curves_module,&mut self.volume_module]{
            if slot.is_none(){ *slot=Some(ModuleState{initialized:true,..Default::default()}); }
        }
    }
    pub fn modules_begin_sync(&mut self){
        for slot in [&mut self.curves_module,&mut self.gsplat_module]{
            if let Some(m)=slot{ m.sync_count+=1; }
        }
        self.smoke_textures.clear(); // DRW_smoke_begin_sync
    }
    pub fn modules_exit(&mut self){ self.smoke_textures.clear(); }
}
pub fn viewport_data_create()->DrwData{
    DrwData{default_view:"DrawDefaultView".into(),..Default::default()}
}
pub fn viewport_data_free(data:&mut DrwData){
    data.volume_module=None; data.pointcloud_module=None;
    data.gsplat_module=None; data.curves_module=None;
    data.default_view.clear();
}
#[derive(Clone,Debug)]
pub struct DrwContext{
    pub mode:Mode, pub size:[f32;2], pub inv_size:[f32;2],
    pub scene_id:u64, pub view_layer_id:u64,
    pub has_region:bool, pub space_type:Option<SpaceType>,
    pub v3d:Option<View3d>, pub has_rv3d:bool,
    pub obact:Option<ObjectData>, pub object_mode:i32,
    pub object_edit:Option<u64>, pub object_pose:Option<u64>,
    pub viewport:Option<u64>, pub data:Option<DrwData>,
    pub view_data_active:usize, pub active_tool:Option<String>,
    pub animation_playing:bool, pub navigating:bool, pub painting:bool,
    pub transforming:bool, pub viewport_compositor_enabled:bool,
    pub space_image_show_gpencil:bool, pub space_node_backdraw:bool,
    pub plan:Vec<String>,
}
impl DrwContext{
    pub fn new(mode:Mode,size:[i32;2],has_region:bool,space_type:Option<SpaceType>,
               v3d:Option<View3d>,obact:Option<ObjectData>)->Self{
        debug_assert!(size[0]>0 && size[1]>0);
        let object_mode=obact.as_ref().map(|o|o.mode).unwrap_or(OB_MODE_OBJECT);
        let object_edit=if object_mode & OB_MODE_EDIT!=0{ obact.as_ref().map(|o|o.id) }else{None};
        let object_pose=if object_mode & OB_MODE_POSE!=0{ obact.as_ref().map(|o|o.id) }
            else if object_mode & OB_MODE_WEIGHT_PAINT!=0{ obact.as_ref().and_then(|o|o.pose_armature) }
            else{None};
        Self{mode,size:[size[0] as f32,size[1] as f32],
            inv_size:[1.0/size[0] as f32,1.0/size[1] as f32],
            scene_id:0,view_layer_id:0,has_region,space_type,
            has_rv3d:v3d.is_some()&&has_region,v3d,
            obact:if has_region{obact}else{None},object_mode,object_edit,object_pose,
            viewport:None,data:None,view_data_active:0,active_tool:None,
            animation_playing:false,navigating:false,painting:false,transforming:false,
            viewport_compositor_enabled:false,space_image_show_gpencil:false,
            space_node_backdraw:false,plan:Vec::new()}
    }
    pub fn is_scene_render(&self)->bool{ self.mode==Mode::SceneRender }
    pub fn is_image_render(&self)->bool{ self.mode==Mode::ImageRender }
    pub fn is_playback(&self)->bool{ self.animation_playing }
    pub fn is_navigating(&self)->bool{ self.has_rv3d && (self.navigating||self.painting) }
    pub fn is_painting(&self)->bool{ self.has_rv3d && self.painting }
    pub fn is_transforming(&self)->bool{ self.transforming }
    pub fn is_viewport_compositor_used(&self)->bool{
        self.v3d.is_some() && self.has_rv3d && self.viewport_compositor_enabled
    }
    pub fn default_framebuffer(&self)->u64{
        self.data.as_ref().map(|d|d.view_data[self.view_data_active].default_framebuffer).unwrap_or(0)
    }
    pub fn acquire_data(&mut self,viewport_active_view:usize){
        self.plan.push("texture_pool_reset".into());
        if self.viewport.is_none() && self.data.is_some(){
            // Keep old data (manager re-init without viewport).
        } else if self.viewport.is_some(){
            if self.data.is_none(){ self.data=Some(viewport_data_create()); }
        } else {
            self.data=Some(viewport_data_create());
        }
        self.view_data_active=if self.viewport.is_some(){viewport_active_view.min(1)}else{0};
        let size=[self.size[0] as i32,self.size[1] as i32];
        if let Some(data)=&mut self.data{
            data.view_data[self.view_data_active].texture_list_size=size;
            data.modules_init();
        }
        if self.has_rv3d{
            self.plan.push("default_view_set:rv3d_matrices".into());
        } else if self.has_region{
            self.plan.push("default_view_set:2d_region".into());
        } else {
            debug_assert!(self.is_image_render()||self.mode==Mode::Custom);
        }
    }
    pub fn release_data(&mut self){
        if let Some(data)=&mut self.data{ data.modules_exit(); }
        self.plan.push("state_set_default".into());
        self.plan.push("view_data_reset".into());
        if self.viewport.is_none(){
            if let Some(mut data)=self.data.take(){ viewport_data_free(&mut data); }
        } else {
            self.data=None;
        }
        self.viewport=None;
    }
    pub fn viewport_pass_texture_get(&mut self,pass_name:&str)->u64{
        let data=self.data.get_or_insert_with(viewport_data_create);
        let view=&mut data.view_data[self.view_data_active];
        let next=view.compositor_passes.len() as u64+1;
        *view.compositor_passes.entry(pass_name.to_string()).or_insert(next)
    }
    pub fn viewport_pass_texture_exists(&self,pass_name:&str)->bool{
        self.data.as_ref().map(|d|d.view_data[self.view_data_active].compositor_passes.contains_key(pass_name)).unwrap_or(false)
    }
    pub fn viewport_request_redraw(&mut self){
        if self.viewport.is_some(){ self.plan.push("viewport_tag_update".into()); }
    }
    pub fn show_annotation(&self)->bool{
        match self.space_type{
            Some(SpaceType::Image)=>return self.space_image_show_gpencil,
            Some(SpaceType::Node)=>return false,
            _=>{}
        }
        self.v3d.as_ref().map(|v|v.show_annotation && !v.hide_overlays).unwrap_or(false)
    }
    pub fn object_is_renderable(&self,ob:&ObjectData)->bool{
        if ob.object_type==OB_MESH{
            let edit_is_mesh=self.object_edit.map(|id|{
                self.obact.as_ref().map(|o|o.id==id && o.object_type==OB_MESH).unwrap_or(false)
            }).unwrap_or(false);
            if self.object_edit.is_some() && !edit_is_mesh{
                // Noop.
            } else if self.object_edit==Some(ob.id) || ob.mode==OB_MODE_EDIT{
                if let Some(v3d)=&self.v3d{
                    if !v3d.hide_overlays && v3d.retopology_enabled{ return false; }
                }
            }
        }
        true
    }
    pub fn object_visibility_in_active_context(&self,ob:&ObjectData)->i32{
        if self.is_scene_render(){ob.visibility_render}else{ob.visibility_viewport}
    }
    pub fn enable_engines(&mut self,gpencil_engine_needed:bool,render_engine:&str,external_for_image:bool,debug_value:i32){
        let mut used:Vec<(&str,bool)>=Vec::new();
        match self.space_type{
            Some(SpaceType::Image)=>{
                if external_for_image{ used.push(("external",true)); } else { used.push(("image",true)); }
                used.push(("overlay",true));
            }
            Some(SpaceType::Node)=>{
                if self.space_node_backdraw{ used.push(("image",true)); used.push(("overlay",true)); }
            }
            _=>{
                match self.mode{
                    Mode::SelectObject|Mode::SelectObjectMaterial=>{
                        used.push(("grease_pencil",gpencil_engine_needed));
                        used.push(("object_select",true));
                    }
                    Mode::SelectEditMesh=>used.push(("edit_select",true)),
                    Mode::Depth|Mode::DepthActiveObject=>{
                        used.push(("grease_pencil",gpencil_engine_needed));
                        used.push(("overlay",true));
                    }
                    _=>{
                        let drawtype=self.v3d.as_ref().map(|v|v.shading_type).unwrap_or(OB_SOLID);
                        let use_xray=self.v3d.as_ref().map(|v|v.use_xray).unwrap_or(false);
                        match drawtype{
                            OB_WIRE|OB_SOLID=>used.push(("workbench",true)),
                            _=>{
                                match render_engine{
                                    "eevee"=>used.push(("eevee",true)),
                                    "workbench"=>used.push(("workbench",true)),
                                    _=>used.push(("external",true)),
                                }
                            }
                        }
                        if drawtype>=OB_SOLID || !use_xray{
                            used.push(("grease_pencil",gpencil_engine_needed));
                        }
                        used.push(("compositor",self.is_viewport_compositor_used()));
                        used.push(("overlay",true));
                        if debug_value==31{ used.push(("edit_select_debug",true)); }
                    }
                }
            }
        }
        if let Some(data)=&mut self.data{
            let view=&mut data.view_data[self.view_data_active];
            for (engine,flag) in used{ view.set_used(engine,flag); }
        }
    }
    pub fn engines_data_validate(&mut self){
        if let Some(data)=&mut self.data{
            data.view_data[self.view_data_active].free_unused();
        }
    }
    pub fn engines_draw_scene(&mut self){
        self.plan.push("engines_draw_scene".into());
        if self.show_annotation(){ self.plan.push("draw_annotation".into()); }
    }
    pub fn sync(&mut self,objects:&[ObjectData],mut iter_callback:impl FnMut(&ObjectRefPlan)){
        if let Some(data)=&mut self.data{ data.modules_begin_sync(); }
        let refs=foreach_obref_in_scene(self,objects,|ob,_dupli|{
            if self.object_is_renderable(ob){DrawFilter::Draw}else{DrawFilter::Skip}
        });
        for r in &refs{ iter_callback(r); }
        self.plan.push(format!("sync:{} object refs",refs.len()));
    }
    pub fn engines_init_and_sync(&mut self,objects:&[ObjectData]){
        self.plan.push("engines_init".into());
        self.sync(objects,|_|{});
    }
}
pub fn object_is_in_edit_mode(ob:&ObjectData)->bool{
    if ob.in_editmode{
        if ob.object_type==OB_MESH || ob.object_type==OB_CURVES{
            if ob.mode & OB_MODE_EDIT==0{ return false; }
        }
        return true;
    }
    false
}
pub fn object_use_hide_faces(ob:&ObjectData)->bool{
    ob.object_type==OB_MESH && matches!(ob.mode,OB_MODE_SCULPT|OB_MODE_TEXTURE_PAINT|OB_MODE_VERTEX_PAINT|OB_MODE_WEIGHT_PAINT)
}
#[derive(Clone,Debug,Default)]
pub struct ParticleSystemPlan{ pub enabled:bool, pub in_edit_mode:bool, pub child_type:i32,
    pub hair_dynamics_baked:bool, pub draw_particles:bool }
pub fn object_is_visible_psys(ctx:&DrwContext,object:&ObjectData,psys:&ParticleSystemPlan)->bool{
    if !psys.enabled{ return false; }
    if ctx.object_edit==Some(object.id){ return false; }
    if object.mode==OB_MODE_PARTICLE_EDIT && psys.in_edit_mode{
        if !psys.draw_particles{ return false; }
        if psys.child_type==0 && !psys.hair_dynamics_baked{ return false; }
    }
    true
}
pub fn editmesh_cage_for_drawing(has_cage:bool,has_gpu_subdiv:bool)->Option<&'static str>{
    if !has_cage{ return None; }
    if has_gpu_subdiv{ Some("cage_mesh") } else { Some("subdivision_wrapper") }
}
#[derive(Clone,Debug,Default)]
pub struct ExtractionGraph{ pub tasks:Vec<String>, pub submitted:bool }
impl ExtractionGraph{
    pub fn add(&mut self,task:String){ self.tasks.push(task); }
    pub fn work_and_wait(&mut self){
        debug_assert!(!self.submitted,"Trying to submit more than once");
        self.submitted=true;
        self.tasks.clear();
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct DupliKey{ pub ob:u64, pub ob_data:u64 }
#[derive(Clone,Debug,Default)]
pub struct DupliCacheManager{
    pub last_key:Option<DupliKey>,
    pub dupli_set:Option<HashSet<DupliKey>>,
    pub validated:Vec<u64>,
}
impl DupliCacheManager{
    pub fn try_add(&mut self,is_dupli:bool,key:DupliKey,object_id:u64){
        if !is_dupli{ return; }
        if self.last_key==Some(key){ return; }
        self.last_key=Some(key);
        let set=self.dupli_set.get_or_insert_with(HashSet::new);
        if set.insert(key){ self.validated.push(object_id); }
    }
    pub fn extract_all(&mut self,extraction:&mut ExtractionGraph){
        self.last_key=None;
        let Some(set)=self.dupli_set.take() else{return};
        let mut keys:Vec<DupliKey>=set.into_iter().collect();
        keys.sort_by_key(|k|(k.ob,k.ob_data));
        for key in keys{
            extraction.add(format!("batch_cache_generate:{}:{}",key.ob,key.ob_data));
        }
    }
}
#[derive(Clone,Debug,Default)]
pub struct DupliPlan{ pub object:ObjectData, pub parent_id:u64, pub negative_scale:bool,
    pub preview_instance_index:i32, pub is_preview:bool }
#[derive(Clone,Debug,Default)]
pub struct ObjectRefPlan{ pub object_id:u64, pub dupli_parent:Option<u64>,
    pub instance_count:usize, pub negative_scale:bool }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DrawFilter{ Draw, DrawNonRecursive, Skip, SkipRecursive }
pub fn is_object_instancer(ob:&ObjectData)->bool{
    ob.transflag & OB_DUPLI!=0 || ob.has_geometry_set_instances
}
pub fn supports_handle_ranges(dupli:&DupliPlan,parent:&ObjectData)->bool{
    if dupli.is_preview{ return false; }
    if parent.has_fluid_modifier{ return false; }
    true
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct InstancesFlags(pub u8);
impl InstancesFlags{ pub const IS_NEGATIVE_SCALE:u8=1<<0; }
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct InstancesKey{ pub object_id:u64, pub data_id:u64, pub flags:InstancesFlags }
pub fn draw_filter_impl(ctx:&DrwContext,ob:&ObjectData,check_select:bool,
                        visible_in_viewport:bool,selectable:bool)->DrawFilter{
    let _=ctx;
    if check_select{
        if !selectable{ return DrawFilter::SkipRecursive; }
        if !visible_in_viewport{ return DrawFilter::Skip; }
    } else if ob.base_flag & BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT==0{
        return DrawFilter::Skip;
    }
    DrawFilter::Draw
}
pub fn foreach_obref_in_scene(ctx:&DrwContext,objects:&[ObjectData],
                              should_draw:impl Fn(&ObjectData,Option<&DupliPlan>)->DrawFilter)->Vec<ObjectRefPlan>{
    let mut out=Vec::new();
    for ob in objects{
        let visibility=ctx.object_visibility_in_active_context(ob);
        let ob_visible=visibility & (OB_VISIBLE_SELF|OB_VISIBLE_PARTICLES)!=0;
        let filter=should_draw(ob,None);
        if matches!(filter,DrawFilter::Draw|DrawFilter::DrawNonRecursive) && ob_visible{
            out.push(ObjectRefPlan{object_id:ob.id,dupli_parent:None,instance_count:1,
                negative_scale:ob.transflag & OB_NEG_SCALE!=0});
        }
        let _instances_visible=visibility & OB_VISIBLE_INSTANCES!=0 && is_object_instancer(ob);
    }
    out
}
pub fn cache_free_old_batches(object_ids:&[u64],plan:&mut Vec<String>){
    for id in object_ids{ plan.push(format!("free_old_batches:{id}")); }
}
pub fn render_border_mask(size:[f32;2],border:[f32;4],plan:&mut Vec<String>){
    // Border rect in normalized coords -> viewport pixels, darkened outside.
    let rect=[border[0]*size[0],border[1]*size[1],border[2]*size[0],border[3]*size[1]];
    plan.push(format!("render_border_mask:{rect:?}"));
}
pub fn gpencil_object_is_excluded(v3d:Option<&View3d>)->bool{
    v3d.map(|v|v.object_type_exclude_viewport & (1<<OB_GREASE_PENCIL)!=0).unwrap_or(false)
}
pub fn render_check_grease_pencil(has_gpencil_id:bool,has_visible_gpencil_geometry:bool,v3d:Option<&View3d>)->bool{
    if gpencil_object_is_excluded(v3d){ return false; }
    has_gpencil_id && has_visible_gpencil_geometry
}
pub fn draw_render_loop_3d(ctx:&mut DrwContext,objects:&[ObjectData],engine_type:&str,
                           engine_is_internal:bool,gpencil_needed:bool){
    let overlays_on=ctx.v3d.as_ref().map(|v|!v.hide_overlays).unwrap_or(true);
    let draw_type_render=ctx.v3d.as_ref().map(|v|v.shading_type==OB_RENDER).unwrap_or(false);
    let do_populate=engine_is_internal||overlays_on||!draw_type_render||gpencil_needed;
    ctx.enable_engines(gpencil_needed,engine_type,false,0);
    ctx.engines_data_validate();
    if do_populate{ ctx.engines_init_and_sync(objects); }
    ctx.engines_draw_scene();
}
pub fn draw_render_loop_2d(ctx:&mut DrwContext,objects:&[ObjectData],show_overlays:bool,
                           mode_is_uv:bool,show_paint_uv_guide:bool){
    let do_populate=show_overlays && (mode_is_uv||show_paint_uv_guide);
    ctx.enable_engines(false,"image",false,0);
    ctx.engines_data_validate();
    if do_populate{
        let selected:Vec<ObjectData>=objects.iter().filter(|o|o.base_flag & BASE_SELECTED!=0).cloned().collect();
        ctx.engines_init_and_sync(&selected);
    }
    ctx.engines_draw_scene();
}
pub fn draw_view(ctx:&mut DrwContext,objects:&[ObjectData],engine_type:&str){
    match ctx.space_type{
        Some(SpaceType::Image)=>draw_render_loop_2d(ctx,objects,true,true,false),
        _=>draw_render_loop_3d(ctx,objects,engine_type,true,false),
    }
}
pub fn draw_render_loop_offscreen(ctx:&mut DrwContext,objects:&[ObjectData],engine_type:&str,
                                  do_color_management:bool){
    let do_overlays=ctx.v3d.as_ref().map(|v|!v.hide_overlays).unwrap_or(true);
    draw_render_loop_3d(ctx,objects,engine_type,true,false);
    ctx.plan.push(format!("viewport_unbind_offscreen:color_mgmt={do_color_management} overlays={do_overlays}"));
}
pub fn render_gpencil(ctx:&mut DrwContext,objects:&[ObjectData]){
    ctx.enable_engines(true,"gpencil",false,0);
    ctx.engines_init_and_sync(objects);
    ctx.engines_draw_scene();
}
pub fn render_to_image(ctx:&mut DrwContext,objects:&[ObjectData],size:[i32;2],plan:&mut Vec<String>){
    ctx.size=[size[0] as f32,size[1] as f32];
    ctx.acquire_data(0);
    draw_render_loop_3d(ctx,objects,"eevee",true,false);
    plan.push(format!("render_to_image:{}x{}",size[0],size[1]));
    ctx.release_data();
}
pub fn render_object_iter(ctx:&DrwContext,objects:&[ObjectData],mut callback:impl FnMut(&ObjectRefPlan)){
    for r in foreach_obref_in_scene(ctx,objects,|_,_|DrawFilter::Draw){ callback(&r); }
}
pub fn custom_pipeline_begin(ctx:&mut DrwContext){ ctx.acquire_data(0); ctx.plan.push("custom_pipeline_begin".into()); }
pub fn custom_pipeline_end(ctx:&mut DrwContext){ ctx.plan.push("custom_pipeline_end".into()); ctx.release_data(); }
pub fn cache_restart(plan:&mut Vec<String>){ plan.push("cache_restart".into()); }
pub fn render_set_time(frame:i32,subframe:f32,plan:&mut Vec<String>){
    plan.push(format!("render_set_time:frame={frame} subframe={subframe}"));
}
#[derive(Clone,Debug,Default)]
pub struct SelectBuffer{ pub texture_depth:Option<u64>, pub framebuffer_depth_only:Option<u64>, pub size:[i32;2] }
impl SelectBuffer{
    pub fn depth_only_setup(&mut self,size:[i32;2]){
        if self.size!=size{
            self.size=size;
            self.texture_depth=Some(1);
            self.framebuffer_depth_only=Some(2);
        }
    }
    pub fn free(&mut self){ self.texture_depth=None; self.framebuffer_depth_only=None; }
}
pub fn draw_select_loop(ctx:&mut DrwContext,objects:&[ObjectData],size:[i32;2],plan:&mut Vec<String>){
    ctx.mode=Mode::SelectObject;
    ctx.acquire_data(0);
    ctx.enable_engines(false,"select",false,0);
    ctx.engines_init_and_sync(objects);
    ctx.engines_draw_scene();
    plan.push(format!("select_loop:{}x{}",size[0],size[1]));
    ctx.release_data();
}
pub fn draw_depth_loop(ctx:&mut DrwContext,objects:&[ObjectData],size:[i32;2],plan:&mut Vec<String>){
    ctx.mode=Mode::Depth;
    ctx.acquire_data(0);
    ctx.enable_engines(false,"depth",false,0);
    ctx.engines_init_and_sync(objects);
    ctx.engines_draw_scene();
    plan.push(format!("depth_loop:{}x{}",size[0],size[1]));
    ctx.release_data();
}
pub fn draw_select_id(ctx:&mut DrwContext,objects:&[ObjectData],plan:&mut Vec<String>){
    draw_select_loop(ctx,objects,[ctx.size[0] as i32,ctx.size[1] as i32],plan);
    plan.push("select_id_readback".into());
}
pub fn engines_register(plan:&mut Vec<String>){
    plan.push("register_engine:eevee".into());
    plan.push("register_engine:workbench".into());
}
pub fn engines_free(plan:&mut Vec<String>){
    for engine in ["eevee","workbench","gpencil","image","overlay","edit_select"]{
        plan.push(format!("free_engine_static:{engine}"));
    }
}
pub fn module_init(plan:&mut Vec<String>){
    for kind in ["curve","mesh","lattice","particle","curves","pointcloud","gsplat","volume","grease_pencil"]{
        plan.push(format!("batch_cache_dirty_tag_cb:{kind}"));
        plan.push(format!("batch_cache_free_cb:{kind}"));
    }
    plan.push("subsurf_modifier_free_gpu_cache_cb".into());
}
pub fn module_exit(select_buffer:&mut SelectBuffer,plan:&mut Vec<String>){
    select_buffer.free();
    plan.push("shaders_free".into());
}
#[derive(Clone,Debug,Default)]
pub struct TextStore{ pub entries:Vec<String> }
pub fn text_cache_ensure(store:&mut Option<TextStore>)->&mut TextStore{
    store.get_or_insert_with(TextStore::default)
}
pub fn callbacks_pre_scene(ctx:&mut DrwContext){ ctx.plan.push("callbacks_pre_scene".into()); }
pub fn callbacks_post_scene(ctx:&mut DrwContext){
    if ctx.space_type==Some(SpaceType::View3d){ ctx.plan.push("callbacks_post_scene_view3d".into()); }
    ctx.plan.push("callbacks_post_scene".into());
}
pub fn callbacks_pre_scene_2d(ctx:&mut DrwContext){ ctx.plan.push("callbacks_pre_scene_2d".into()); }
pub fn callbacks_post_scene_2d(ctx:&mut DrwContext){ ctx.plan.push("callbacks_post_scene_2d".into()); }
#[cfg(test)] mod tests{ use super::*; #[test] fn context_flow(){
 let ob=ObjectData{id:1,object_type:OB_MESH,base_flag:BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT,
     visibility_viewport:OB_VISIBLE_SELF,..Default::default()};
 let v3d=View3d{shading_type:OB_SOLID,..Default::default()};
 let mut ctx=DrwContext::new(Mode::Viewport,[800,600],true,Some(SpaceType::View3d),Some(v3d),Some(ob.clone()));
 assert_eq!(ctx.inv_size[0],1.0/800.0);
 ctx.acquire_data(0);
 draw_render_loop_3d(&mut ctx,&[ob.clone()],"workbench",true,false);
 let data=ctx.data.as_ref().unwrap();
 assert!(data.view_data[0].is_used("workbench"));
 assert!(data.view_data[0].is_used("overlay"));
 assert!(object_use_hide_faces(&ObjectData{object_type:OB_MESH,mode:OB_MODE_SCULPT,..Default::default()}));
 let mut duplis=DupliCacheManager::default();
 duplis.try_add(true,DupliKey{ob:2,ob_data:3},2);
 duplis.try_add(true,DupliKey{ob:2,ob_data:3},2);
 assert_eq!(duplis.validated.len(),1);
 let mut extraction=ExtractionGraph::default();
 duplis.extract_all(&mut extraction);
 extraction.work_and_wait();
 let mut plan=Vec::new(); module_init(&mut plan);
 assert_eq!(plan.len(),19);} }

