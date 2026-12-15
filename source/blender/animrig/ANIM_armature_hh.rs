//! Rust port of upstream Blender file `source/blender/animrig/ANIM_armature.hh` (self-contained stand-ins; no module wiring).
pub const ORIGINAL_PATH: &str = "source/blender/animrig/ANIM_armature.hh";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written";

pub const BONE_SELECTED:i32=1<<0; pub const BONE_ROOTSEL:i32=1<<1; pub const BONE_TIPSEL:i32=1<<2;
pub const BONE_HIDDEN_P:i32=1<<6; pub const BONE_HIDDEN_A:i32=1<<10;
pub const BONE_UNSELECTABLE:i32=1<<21;
pub const POSE_SELECTED:i32=1<<0; pub const POSE_SELECTED_ALL:i32=(1<<0)|(1<<1)|(1<<2);
pub const PCHAN_DRAW_HIDDEN:i32=1<<0;
pub const BONE_COLLECTION_VISIBLE:i32=1<<0; pub const BONE_COLLECTION_SOLO:i32=1<<4;
pub const BONE_COLLECTION_EXPANDED:i32=1<<5; pub const BONE_COLLECTION_ANCESTORS_VISIBLE:i32=1<<3;
pub const ARM_BCOLL_SOLO_ACTIVE:i32=1<<6;
#[derive(Clone,Debug,PartialEq)]
pub struct BoneCollection{pub name:String,pub flags:i32,pub child_count:usize,
    pub parent_index:i32,pub bone_names:Vec<String>}
impl BoneCollection{pub fn new(name:&str)->Self{Self{name:name.into(),
    flags:BONE_COLLECTION_VISIBLE|BONE_COLLECTION_EXPANDED|BONE_COLLECTION_ANCESTORS_VISIBLE,
    child_count:0,parent_index:-1,bone_names:Vec::new()}}
    pub fn is_visible(&self)->bool{self.flags&BONE_COLLECTION_VISIBLE!=0}
    pub fn is_solo(&self)->bool{self.flags&BONE_COLLECTION_SOLO!=0}
    pub fn is_expanded(&self)->bool{self.flags&BONE_COLLECTION_EXPANDED!=0} }
#[derive(Clone,Debug,PartialEq)]
pub struct Bone{pub name:String,pub flag:i32,pub collections:Vec<String>,pub children:Vec<Bone>,
    pub parent:Option<String>}
impl Bone{pub fn new(name:&str)->Self{Self{name:name.into(),flag:0,collections:Vec::new(),
    children:Vec::new(),parent:None}} }
#[derive(Clone,Debug,PartialEq)]
pub struct EditBone{pub name:String,pub flag:i32,pub collections:Vec<String>}
#[derive(Clone,Debug,PartialEq)]
pub struct PoseChannel{pub name:String,pub flag:i32,pub drawflag:i32,pub bone_name:String,
    pub loc:[f32;3],pub rot_euler:[f32;3],pub rot_quat:[f32;4],pub scale:[f32;3],
    pub rotation_mode:i32}
impl PoseChannel{pub fn new(name:&str)->Self{Self{name:name.into(),flag:0,drawflag:0,
    bone_name:name.into(),loc:[0.0;3],rot_euler:[0.0;3],rot_quat:[1.0,0.0,0.0,0.0],
    scale:[1.0;3],rotation_mode:1}} }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Armature{pub name:String,pub flag:i32,pub collections:Vec<BoneCollection>,
    pub active_collection_index:i32,pub bones:Vec<Bone>,pub active_bone:Option<String>}
impl Armature{
    pub fn collection(&self,name:&str)->Option<&BoneCollection>{
        self.collections.iter().find(|c|c.name==name)}
    pub fn solo_active(&self)->bool{self.flag&ARM_BCOLL_SOLO_ACTIVE!=0
        ||self.collections.iter().any(|c|c.is_solo())}
    pub fn collection_effectively_visible(&self,c:&BoneCollection)->bool{
        if self.solo_active(){return c.is_solo()||self.is_ancestor_of_solo(c);}
        c.is_visible()&&c.flags&BONE_COLLECTION_ANCESTORS_VISIBLE!=0 }
    fn is_ancestor_of_solo(&self,c:&BoneCollection)->bool{
        // Ancestor of a solo collection stays visible so the tree can be shown.
        let Some(ci)=self.collections.iter().position(|x|x.name==c.name)else{return false};
        self.collections.iter().enumerate().any(|(i,s)|s.is_solo()&&{
            let mut p=s.parent_index; let mut found=false;
            while p>=0{ if p as usize==ci{found=true;break;}
                p=self.collections[p as usize].parent_index; }
            let _=i; found }) }
    pub fn bone_in_visible_collection(&self,bone:&Bone)->bool{
        if bone.collections.is_empty(){return true;}
        bone.collections.iter().filter_map(|n|self.collection(n))
            .any(|c|self.collection_effectively_visible(c)) }
    pub fn editbone_in_visible_collection(&self,ebone:&EditBone)->bool{
        if ebone.collections.is_empty(){return true;}
        ebone.collections.iter().filter_map(|n|self.collection(n))
            .any(|c|self.collection_effectively_visible(c)) }
    pub fn find_bone<'a>(&'a self,name:&str)->Option<&'a Bone>{
        fn walk<'a>(bones:&'a [Bone],name:&str)->Option<&'a Bone>{
            for b in bones{ if b.name==name{return Some(b);}
                if let Some(f)=walk(&b.children,name){return Some(f);} } None }
        walk(&self.bones,name) }
}

pub const BONE_DEFAULT_NAME:&str="Bone";
pub fn bone_is_visible(arm:&Armature,bone:&Bone)->bool{
    bone.flag&BONE_HIDDEN_P==0&&arm.bone_in_visible_collection(bone) }
pub fn pchan_is_visible(arm:&Armature,pchan:&PoseChannel,bone:&Bone)->bool{
    pchan.drawflag&PCHAN_DRAW_HIDDEN==0&&arm.bone_in_visible_collection(bone) }
pub fn editbone_is_visible(arm:&Armature,ebone:&EditBone)->bool{
    ebone.flag&BONE_HIDDEN_A==0&&arm.editbone_in_visible_collection(ebone) }
pub fn bone_is_selected(arm:&Armature,bone:&Bone)->bool{
    bone.flag&BONE_SELECTED!=0&&bone_is_visible(arm,bone) }
pub fn pchan_is_selected(arm:&Armature,pchan:&PoseChannel,bone:&Bone)->bool{
    pchan.flag&POSE_SELECTED!=0&&pchan_is_visible(arm,pchan,bone) }
pub fn editbone_is_selected(arm:&Armature,ebone:&EditBone)->bool{
    ebone.flag&BONE_SELECTED!=0&&editbone_is_visible(arm,ebone) }
pub fn bone_is_selectable(arm:&Armature,bone:&Bone)->bool{
    bone_is_visible(arm,bone)&&bone.flag&BONE_UNSELECTABLE==0 }
pub fn pchan_is_selectable(arm:&Armature,pchan:&PoseChannel,bone:&Bone)->bool{
    pchan_is_visible(arm,pchan,bone)&&bone.flag&BONE_UNSELECTABLE==0 }
pub fn bone_select(pchan:&mut PoseChannel){pchan.flag|=POSE_SELECTED_ALL;}
pub fn bone_deselect(pchan:&mut PoseChannel){pchan.flag&=!POSE_SELECTED_ALL;}
/// Breadth-first over descendants including the root bone itself.
pub fn pose_bone_descendent_iterator(root:&Bone,mut cb:impl FnMut(&Bone)){
    let mut queue:Vec<&Bone>=vec![root];
    while !queue.is_empty(){ let b=queue.remove(0); cb(b);
        queue.extend(b.children.iter()); } }
/// Depth-first; callback returning false prunes that branch. Returns false
/// if any branch was pruned before visiting everything.
pub fn pose_bone_descendent_depth_iterator(root:&Bone,mut cb:impl FnMut(&Bone)->bool)->bool{
    fn walk(b:&Bone,cb:&mut impl FnMut(&Bone)->bool)->bool{
        if !cb(b){return false;}
        let mut complete=true;
        for c in &b.children{ if !walk(c,cb){complete=false;} }
        complete }
    walk(root,&mut cb) }
#[cfg(test)] mod tests{use super::*;
    #[test] fn visibility_and_selection(){let mut arm=Armature::default();
        arm.collections.push(BoneCollection::new("Col"));
        let mut bone=Bone::new("Root"); bone.flag=BONE_SELECTED;
        bone.collections.push("Col".into());
        assert!(bone_is_selected(&arm,&bone));
        arm.collections[0].flags&=!BONE_COLLECTION_VISIBLE;
        assert!(!bone_is_selected(&arm,&bone));}
    #[test] fn traversal_orders(){let mut root=Bone::new("A");
        let mut b=Bone::new("B"); b.children.push(Bone::new("D"));
        root.children.push(b); root.children.push(Bone::new("C"));
        let mut bfs=vec![]; pose_bone_descendent_iterator(&root,|x|bfs.push(x.name.clone()));
        assert_eq!(bfs,vec!["A","B","C","D"]);
        let mut dfs=vec![]; pose_bone_descendent_depth_iterator(&root,|x|{dfs.push(x.name.clone());true});
        assert_eq!(dfs,vec!["A","B","D","C"]);}
}

