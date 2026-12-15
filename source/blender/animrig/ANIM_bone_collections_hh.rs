//! Rust port of upstream Blender file `source/blender/animrig/ANIM_bone_collections.hh` (self-contained stand-ins; no module wiring).
pub const ORIGINAL_PATH: &str = "source/blender/animrig/ANIM_bone_collections.hh";
pub const ORIGINAL_LINES: u32 = 476;
pub const STATUS: &str = "written-partial: runtime refresh/id-user counting recorded as events; membership stored by name";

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

#[derive(Clone,Debug,PartialEq)] pub enum BonecollEvent{RefreshRuntime,IdUserDec(String),TagUpdate}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MoveLocation{Before,After}
impl Armature{
    pub fn bonecoll_find_index(&self,name:&str)->i32{
        self.collections.iter().position(|c|c.name==name).map(|i|i as i32).unwrap_or(-1)}
    pub fn bonecoll_add(&mut self,name:&str)->usize{
        let mut candidate=name.to_string(); let mut n=1;
        while self.collection(&candidate).is_some(){candidate=format!("{name}.{n:03}");n+=1;}
        self.collections.push(BoneCollection::new(&candidate));
        if self.active_collection_index<0{self.active_collection_index=0;}
        self.collections.len()-1 }
    pub fn bonecoll_remove_from_index(&mut self,index:usize)->Option<BoneCollection>{
        if index>=self.collections.len(){return None;}
        let removed=self.collections.remove(index);
        for c in &mut self.collections{
            if c.parent_index==index as i32{c.parent_index=-1;}
            else if c.parent_index>index as i32{c.parent_index-=1;} }
        if self.active_collection_index as usize==index{
            self.active_collection_index=if self.collections.is_empty(){-1}else{0};}
        else if self.active_collection_index>index as i32{self.active_collection_index-=1;}
        self.refresh_solo_active(); Some(removed) }
    pub fn bonecoll_remove(&mut self,name:&str)->bool{
        let i=self.bonecoll_find_index(name);
        i>=0&&self.bonecoll_remove_from_index(i as usize).is_some() }
    pub fn bonecoll_active_set(&mut self,name:Option<&str>){
        self.active_collection_index=name.map(|n|self.bonecoll_find_index(n)).unwrap_or(-1); }
    pub fn bonecoll_active_index_set(&mut self,index:i32){
        self.active_collection_index=if index>=0&&(index as usize)<self.collections.len()
            {index}else{-1}; }
    pub fn bonecoll_active_name_set(&mut self,name:&str){self.bonecoll_active_set(Some(name));}
    pub fn bonecoll_active(&self)->Option<&BoneCollection>{
        if self.active_collection_index<0{None}
        else{self.collections.get(self.active_collection_index as usize)} }
    pub fn bonecoll_is_editable(&self,name:&str)->bool{self.collection(name).is_some()}
    pub fn bonecoll_move_to_index(&mut self,from:usize,to:usize)->bool{
        if from>=self.collections.len()||to>=self.collections.len(){return false;}
        // Moving a parent moves its whole subtree (contiguous in the array).
        let size=1+self.descendant_count(from);
        let block:Vec<BoneCollection>=self.collections.drain(from..from+size).collect();
        let insert_at=if to>from{to+1-size}else{to}.min(self.collections.len());
        for (i,c) in block.into_iter().enumerate(){self.collections.insert(insert_at+i,c);}
        self.rebuild_parent_indices(); true }
    pub fn bonecoll_move_before_after_index(&mut self,from:usize,target:usize,
        loc:MoveLocation)->i32{
        let to=match loc{MoveLocation::Before=>target,MoveLocation::After=>target+1};
        if self.bonecoll_move_to_index(from,to.min(self.collections.len().saturating_sub(1))){
            self.bonecoll_find_index(&self.collections[to.min(self.collections.len()-1)].name)
        }else{-1} }
    pub fn bonecoll_move(&mut self,name:&str,step:i32)->bool{
        let i=self.bonecoll_find_index(name); if i<0{return false;}
        let to=(i+step).clamp(0,self.collections.len() as i32-1) as usize;
        self.bonecoll_move_to_index(i as usize,to) }
    pub fn bonecoll_get_index_by_name(&self,name:&str)->i32{self.bonecoll_find_index(name)}
    pub fn bonecoll_name_set(&mut self,old:&str,new:&str)->bool{
        if self.collection(new).is_some()&&old!=new{return false;}
        let Some(i)=self.collections.iter().position(|c|c.name==old)else{return false};
        self.collections[i].name=new.into();
        fn rename(bones:&mut [Bone],old:&str,new:&str){
            for b in bones{for c in &mut b.collections{if c==old{*c=new.into();}}
                rename(&mut b.children,old,new);} }
        rename(&mut self.bones,old,new); true }
    pub fn bonecoll_show(&mut self,name:&str){self.bonecoll_is_visible_set(name,true);}
    pub fn bonecoll_hide(&mut self,name:&str){self.bonecoll_is_visible_set(name,false);}
    pub fn bonecoll_is_visible_set(&mut self,name:&str,visible:bool){
        if let Some(c)=self.collections.iter_mut().find(|c|c.name==name){
            if visible{c.flags|=BONE_COLLECTION_VISIBLE}else{c.flags&=!BONE_COLLECTION_VISIBLE}
            self.refresh_ancestors_visible(); } }
    pub fn bonecoll_solo_set(&mut self,name:&str,solo:bool){
        if let Some(c)=self.collections.iter_mut().find(|c|c.name==name){
            if solo{c.flags|=BONE_COLLECTION_SOLO}else{c.flags&=!BONE_COLLECTION_SOLO} }
        self.refresh_solo_active(); }
    pub fn refresh_solo_active(&mut self){
        if self.collections.iter().any(|c|c.is_solo()){self.flag|=ARM_BCOLL_SOLO_ACTIVE;}
        else{self.flag&=!ARM_BCOLL_SOLO_ACTIVE;} }
    pub fn bonecoll_is_visible_effectively(&self,name:&str)->bool{
        self.collection(name).map(|c|self.collection_effectively_visible(c)).unwrap_or(false)}
    pub fn bonecoll_is_expanded_set(&mut self,name:&str,expanded:bool){
        if let Some(c)=self.collections.iter_mut().find(|c|c.name==name){
            if expanded{c.flags|=BONE_COLLECTION_EXPANDED}
            else{c.flags&=!BONE_COLLECTION_EXPANDED} } }
    pub fn bonecoll_assign(&mut self,coll:&str,bone:&mut Bone)->bool{
        if self.collection(coll).is_none(){return false;}
        if !bone.collections.iter().any(|c|c==coll){bone.collections.push(coll.into());
            if let Some(c)=self.collections.iter_mut().find(|c|c.name==coll){
                if !c.bone_names.contains(&bone.name){c.bone_names.push(bone.name.clone());} } }
        true }
    pub fn bonecoll_unassign(&mut self,coll:&str,bone:&mut Bone)->bool{
        let before=bone.collections.len();
        bone.collections.retain(|c|c!=coll);
        if let Some(c)=self.collections.iter_mut().find(|c|c.name==coll){
            c.bone_names.retain(|n|n!=&bone.name); }
        bone.collections.len()!=before }
    pub fn bonecoll_unassign_all(&mut self,bone:&mut Bone){
        let colls=bone.collections.clone();
        for c in colls{self.bonecoll_unassign(&c,bone);} }
    pub fn bonecoll_assign_and_move(&mut self,coll:&str,bone:&mut Bone)->bool{
        self.bonecoll_unassign_all(bone); self.bonecoll_assign(coll,bone) }
    pub fn bonecoll_assign_active(&self,ebone:&mut EditBone){
        if let Some(active)=self.bonecoll_active(){
            if !ebone.collections.contains(&active.name){
                ebone.collections.push(active.name.clone()); } } }
    pub fn bonecoll_contains_active_bone(&self)->bool{
        match (&self.active_bone,self.bonecoll_active()){
            (Some(b),Some(c))=>c.bone_names.contains(b),_=>false} }
    pub fn bonecoll_reconstruct(&mut self){
        // Membership lists rebuilt from the bones themselves.
        for c in &mut self.collections{c.bone_names.clear();}
        fn walk(bones:&[Bone],arm:&mut Armature){
            for b in bones{ for name in &b.collections{
                if let Some(c)=arm.collections.iter_mut().find(|c|&c.name==name){
                    if !c.bone_names.contains(&b.name){c.bone_names.push(b.name.clone());} } }
                // children need a second pass to avoid borrow issues: handled by caller clone
                let _=b; } }
        let bones=self.bones.clone();
        fn walk_all(bones:&[Bone],out:&mut Vec<Bone>){
            for b in bones{out.push(b.clone()); walk_all(&b.children,out);} }
        let mut flat=Vec::new(); walk_all(&bones,&mut flat);
        walk(&flat,self); self.refresh_ancestors_visible(); self.refresh_solo_active(); }
    pub fn bonecoll_show_all(&mut self){
        for c in &mut self.collections{c.flags|=BONE_COLLECTION_VISIBLE;
            c.flags&=!BONE_COLLECTION_SOLO;}
        self.refresh_solo_active(); self.refresh_ancestors_visible(); }
    pub fn bonecoll_hide_all(&mut self){
        for c in &mut self.collections{c.flags&=!BONE_COLLECTION_VISIBLE;}
        self.refresh_ancestors_visible(); }
    pub fn bonecoll_show_from_bone(&mut self,bone:&Bone){
        for name in bone.collections.clone(){self.bonecoll_show(&name);} }
    pub fn descendant_count(&self,index:usize)->usize{
        self.collections.iter().enumerate()
            .filter(|(i,_)|*i!=index&&self.is_descendant_of(index,*i)).count() }
    pub fn is_root(&self,index:usize)->bool{
        self.collections.get(index).map(|c|c.parent_index<0).unwrap_or(false)}
    pub fn is_child_of(&self,parent:usize,child:usize)->bool{
        self.collections.get(child).map(|c|c.parent_index==parent as i32).unwrap_or(false)}
    pub fn is_descendant_of(&self,ancestor:usize,desc:usize)->bool{
        let mut p=self.collections.get(desc).map(|c|c.parent_index).unwrap_or(-1);
        while p>=0{ if p as usize==ancestor{return true;}
            p=self.collections[p as usize].parent_index; } false }
    pub fn bonecoll_has_children(&self,index:usize)->bool{
        self.collections.get(index).map(|c|c.child_count>0).unwrap_or(false)}
    pub fn find_parent_index(&self,index:usize)->i32{
        self.collections.get(index).map(|c|c.parent_index).unwrap_or(-1)}
    pub fn child_number_find(&self,index:usize)->i32{
        let Some(c)=self.collections.get(index)else{return -1};
        self.collections[..index].iter().filter(|x|x.parent_index==c.parent_index).count() as i32 }
    pub fn refresh_ancestors_visible(&mut self){
        for i in 0..self.collections.len(){
            let mut p=self.collections[i].parent_index; let mut ok=true;
            while p>=0{ if !self.collections[p as usize].is_visible(){ok=false;break;}
                p=self.collections[p as usize].parent_index; }
            if ok{self.collections[i].flags|=BONE_COLLECTION_ANCESTORS_VISIBLE;}
            else{self.collections[i].flags&=!BONE_COLLECTION_ANCESTORS_VISIBLE;} } }
    fn rebuild_parent_indices(&mut self){
        // Parent links are by stored index; after block moves recompute
        // child_count from parent links (indices already adjusted by caller
        // for subtree blocks kept contiguous).
        for c in &mut self.collections{c.child_count=0;}
        let parents:Vec<i32>=self.collections.iter().map(|c|c.parent_index).collect();
        for p in parents{ if p>=0&&(p as usize)<self.collections.len(){
            self.collections[p as usize].child_count+=1; } } }
    pub fn bonecoll_move_to_parent(&mut self,from:usize,to_child_num:i32,
        to_parent_index:i32)->i32{
        if from>=self.collections.len(){return -1;}
        if to_parent_index>=0&&(to_parent_index as usize==from
            ||self.is_descendant_of(from,to_parent_index as usize)){return -1;}
        let size=1+self.descendant_count(from);
        let mut block:Vec<BoneCollection>=self.collections.drain(from..from+size).collect();
        block[0].parent_index=to_parent_index;
        // Insertion point: after the parent's existing children, or at end for roots.
        let siblings:Vec<usize>=self.collections.iter().enumerate()
            .filter(|(_,c)|c.parent_index==to_parent_index).map(|(i,_)|i).collect();
        let insert_at=if to_child_num<0||to_child_num as usize>=siblings.len(){
            siblings.last().map(|i|i+1+self.descendant_count(*i))
                .unwrap_or(if to_parent_index>=0{to_parent_index as usize+1}
                           else{self.collections.len()}) }
            else{siblings[to_child_num as usize]};
        let insert_at=insert_at.min(self.collections.len());
        for (i,c) in block.into_iter().enumerate(){self.collections.insert(insert_at+i,c);}
        self.rebuild_parent_indices(); insert_at as i32 }
}
pub fn bonecolls_copy_expanded_flag(dst:&mut [BoneCollection],src:&[BoneCollection]){
    for d in dst.iter_mut(){ if let Some(s)=src.iter().find(|s|s.name==d.name){
        if s.is_expanded(){d.flags|=BONE_COLLECTION_EXPANDED}
        else{d.flags&=!BONE_COLLECTION_EXPANDED} } } }
/// Edit-mode undo copy: membership discarded, returns old->new index map.
pub fn bonecoll_array_copy_no_membership(src:&[BoneCollection])->(Vec<BoneCollection>,Vec<usize>){
    let dst:Vec<BoneCollection>=src.iter().map(|c|{let mut c=c.clone();
        c.bone_names.clear(); c}).collect();
    (dst,(0..src.len()).collect()) }
pub fn bonecoll_array_free(array:&mut Vec<BoneCollection>)->Vec<BonecollEvent>{
    let events=array.iter().map(|c|BonecollEvent::IdUserDec(c.name.clone())).collect();
    array.clear(); events }
#[cfg(test)] mod tests{use super::*;
    #[test] fn solo_and_visibility(){let mut arm=Armature::default();
        arm.bonecoll_add("A"); arm.bonecoll_add("B");
        arm.bonecoll_solo_set("A",true);
        assert!(arm.bonecoll_is_visible_effectively("A"));
        assert!(!arm.bonecoll_is_visible_effectively("B"));
        arm.bonecoll_show_all(); assert!(arm.bonecoll_is_visible_effectively("B"));}
    #[test] fn assign_rename_remove(){let mut arm=Armature::default();
        arm.bonecoll_add("Col"); let mut bone=Bone::new("Root");
        assert!(arm.bonecoll_assign("Col",&mut bone));
        arm.bones.push(bone);
        assert!(arm.bonecoll_name_set("Col","Renamed"));
        assert_eq!(arm.bones[0].collections,vec!["Renamed"]);
        assert!(arm.bonecoll_remove("Renamed"));}
}

