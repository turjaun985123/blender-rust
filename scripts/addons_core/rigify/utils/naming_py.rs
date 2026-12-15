//! Bone naming: split/combine, sides, prefixes, mirroring, random ids.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/naming.py";
pub const ORIGINAL_LINES: u32 = 366;
pub const STATUS: &str = "written-partial: choose_derived_bone bpy pose-bone/owner lookup";
pub const ORG_PREFIX: &str = "ORG-";
pub const MCH_PREFIX: &str = "MCH-";
pub const DEF_PREFIX: &str = "DEF-";
pub const ROOT_NAME: &str = "root";
pub const PREFIX_TABLE: &[(&str,&str)] = &[("org","ORG"),("mch","MCH"),("def","DEF"),("ctrl","")];
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NameParts { pub prefix: Option<String>, pub base: String,
    pub side_z: Option<String>, pub side: Option<String>, pub number: Option<String> }
fn is_sep(c: char) -> bool { matches!(c,'.'|'_'|'-') }
/// Equivalent of regex ^(?:(ORG|MCH|DEF)-)?(.*?)([._-][tTbB])?([._-][lLrR])?(?:\.(\d+))?$
/// Non-greedy base: earliest side_z/side suffix that reaches end wins.
pub fn split_name(name: &str) -> NameParts {
    let (prefix, rest) = ["ORG","MCH","DEF"].iter()
        .find_map(|p| name.strip_prefix(&format!("{}-",p)).map(|r| (Some(p.to_string()), r)))
        .unwrap_or((None, name));
    // strip trailing .NNN
    let (mut body, number) = match rest.rfind('.') {
        Some(i) if i+1<rest.len() && rest[i+1..].chars().all(|c| c.is_ascii_digit()) =>
            (&rest[..i], Some(rest[i+1..].to_string())),
        _ => (rest, None),
    };
    let mut side = None; let mut side_z = None;
    // side suffix [._-][lLrR] at end (but only if something precedes: base may be empty in regex)
    let chars: Vec<(usize,char)> = body.char_indices().collect();
    if chars.len()>=2 {
        let (i2,c2)=chars[chars.len()-1]; let (i1,c1)=chars[chars.len()-2];
        if is_sep(c1) && matches!(c2,'l'|'L'|'r'|'R') {
            side=Some(body[i1..].to_string()); body=&body[..i1]; let _=i2;
        }
    }
    let chars: Vec<(usize,char)> = body.char_indices().collect();
    if chars.len()>=2 {
        let (_,c2)=chars[chars.len()-1]; let (i1,c1)=chars[chars.len()-2];
        if is_sep(c1) && matches!(c2,'t'|'T'|'b'|'B') {
            side_z=Some(body[i1..].to_string()); body=&body[..i1];
        }
    }
    NameParts{prefix, base:body.to_string(), side_z, side, number}
}
pub fn is_control_bone(name:&str)->bool{ split_name(name).prefix.is_none() }
#[derive(Default, Clone)]
pub struct CombineOverrides<'a>{ pub prefix:Option<&'a str>, pub base:Option<&'a str>,
    pub side_z:Option<&'a str>, pub side:Option<&'a str>, pub number:Option<Number<'a>> }
#[derive(Clone)] pub enum Number<'a>{ Text(&'a str), Int(u32) }
pub fn combine_name(parts:&NameParts, ov:&CombineOverrides)->String{
    let prefix=ov.prefix.map(|s|s.to_string()).or_else(||parts.prefix.clone()).unwrap_or_default();
    let number=match &ov.number{ Some(Number::Text(t))=>t.to_string(),
        Some(Number::Int(n))=>format!("{:03}",n), None=>parts.number.clone().unwrap_or_default() };
    let mut s=String::new();
    if !prefix.is_empty(){ s.push_str(&prefix); s.push('-'); }
    s.push_str(ov.base.unwrap_or(&parts.base));
    s.push_str(ov.side_z.or(parts.side_z.as_deref()).unwrap_or(""));
    s.push_str(ov.side.or(parts.side.as_deref()).unwrap_or(""));
    if !number.is_empty(){ s.push('.'); s.push_str(&number); }
    s
}
pub fn insert_before_lr(name:&str,text:&str)->String{
    let p=split_name(name);
    if p.side.is_some(){ let b=format!("{}{}",p.base,text);
        combine_name(&p,&CombineOverrides{base:Some(&b),..Default::default()}) }
    else { format!("{}{}",name,text) }
}
pub fn make_derived_name(name:&str,subtype:&str,suffix:Option<&str>)->Result<String,String>{
    let prefix=PREFIX_TABLE.iter().find(|e|e.0==subtype).map(|e|e.1)
        .ok_or_else(||format!("unknown subtype {}",subtype))?;
    let p=split_name(name); let base=format!("{}{}",p.base,suffix.unwrap_or(""));
    Ok(combine_name(&p,&CombineOverrides{prefix:Some(prefix),base:Some(&base),..Default::default()}))
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub enum Side{ Left=-1, Middle=0, Right=1 }
impl Side{
    pub fn neg(self)->Self{ match self{Side::Left=>Side::Right,Side::Right=>Side::Left,Side::Middle=>Side::Middle} }
    pub fn from_parts(p:&NameParts)->Self{ match &p.side{
        Some(s) if s[1..].eq_ignore_ascii_case("l")=>Side::Left,
        Some(_)=>Side::Right, None=>Side::Middle } }
    pub fn to_string(p:&NameParts,side:Side)->String{
        if side==Side::Middle{ return String::new(); }
        let mut ch=if side==Side::Left{'L'}else{'R'};
        let existing=p.side.as_deref().or(p.side_z.as_deref());
        let sep=match existing{ Some(s)=>{ let c=s.chars().nth(1).unwrap_or('L');
            if c.is_lowercase(){ ch=ch.to_ascii_lowercase(); } s.chars().next().unwrap_or('.') },
            None=>'.' };
        format!("{}{}",sep,ch)
    }
    pub fn to_name(p:&NameParts,side:Side)->String{
        let s=Self::to_string(p,side);
        combine_name(p,&CombineOverrides{side:Some(&s),..Default::default()}) }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub enum SideZ{ Top=2, Middle=0, Bottom=-2 }
impl SideZ{
    pub fn neg(self)->Self{ match self{SideZ::Top=>SideZ::Bottom,SideZ::Bottom=>SideZ::Top,SideZ::Middle=>SideZ::Middle} }
    pub fn from_parts(p:&NameParts)->Self{ match &p.side_z{
        Some(s) if s[1..].eq_ignore_ascii_case("t")=>SideZ::Top,
        Some(_)=>SideZ::Bottom, None=>SideZ::Middle } }
    pub fn to_string(p:&NameParts,side:SideZ)->String{
        if side==SideZ::Middle{ return String::new(); }
        let mut ch=if side==SideZ::Top{'T'}else{'B'};
        let existing=p.side_z.as_deref().or(p.side.as_deref());
        let sep=match existing{ Some(s)=>{ let c=s.chars().nth(1).unwrap_or('T');
            if c.is_lowercase(){ ch=ch.to_ascii_lowercase(); } s.chars().next().unwrap_or('.') },
            None=>'.' };
        format!("{}{}",sep,ch)
    }
    pub fn to_name(p:&NameParts,side:SideZ)->String{
        let s=Self::to_string(p,side);
        combine_name(p,&CombineOverrides{side_z:Some(&s),..Default::default()}) }
}
#[derive(Debug,Clone,PartialEq,Eq)] pub struct NameSides{pub base:String,pub side:Side,pub side_z:SideZ}
pub fn get_name_side(name:&str)->Side{ Side::from_parts(&split_name(name)) }
pub fn get_name_side_z(name:&str)->SideZ{ SideZ::from_parts(&split_name(name)) }
pub fn get_name_base_and_sides(name:&str)->NameSides{ let p=split_name(name);
    NameSides{base:combine_name(&p,&CombineOverrides{side:Some(""),side_z:Some(""),..Default::default()}),
        side:Side::from_parts(&p), side_z:SideZ::from_parts(&p)} }
pub fn change_name_side(name:&str,side:Option<Side>,side_z:Option<SideZ>)->String{
    let p=split_name(name);
    let ns=side.map(|s|Side::to_string(&p,s)); let nz=side_z.map(|s|SideZ::to_string(&p,s));
    combine_name(&p,&CombineOverrides{side:ns.as_deref(),side_z:nz.as_deref(),..Default::default()})
}
pub fn mirror_name(name:&str)->String{ let p=split_name(name); let s=Side::from_parts(&p);
    if s!=Side::Middle{ Side::to_name(&p,s.neg()) } else { name.to_string() } }
pub fn mirror_name_z(name:&str)->String{ let p=split_name(name); let s=SideZ::from_parts(&p);
    if s!=SideZ::Middle{ SideZ::to_name(&p,s.neg()) } else { name.to_string() } }
pub fn get_name(bone:Option<&str>)->Option<String>{ bone.map(|s|s.to_string()) }
pub fn strip_trailing_number(name:&str)->String{
    combine_name(&split_name(name),&CombineOverrides{number:Some(Number::Text("")),..Default::default()}) }
pub fn strip_prefix(name:&str)->String{
    combine_name(&split_name(name),&CombineOverrides{prefix:Some(""),..Default::default()}) }
pub fn unique_name(collection:&[String],base_name:&str)->String{
    let p=split_name(base_name);
    let mut name=combine_name(&p,&CombineOverrides{number:Some(Number::Text("")),..Default::default()});
    let mut count=1u32;
    while collection.iter().any(|c|c==&name){
        name=combine_name(&p,&CombineOverrides{number:Some(Number::Int(count)),..Default::default()});
        count+=1;
    } name
}
pub fn strip_org(name:&str)->&str{ name.strip_prefix(ORG_PREFIX).unwrap_or(name) }
pub fn org_name(name:&str)->&str{ strip_org(name) }
pub fn strip_mch(name:&str)->&str{ name.strip_prefix(MCH_PREFIX).unwrap_or(name) }
pub fn strip_def(name:&str)->&str{ name.strip_prefix(DEF_PREFIX).unwrap_or(name) }
pub fn org(name:&str)->String{ if name.starts_with(ORG_PREFIX){name.into()}else{format!("{}{}",ORG_PREFIX,name)} }
pub fn make_original_name(name:&str)->String{ org(name) }
pub fn mch(name:&str)->String{ if name.starts_with(MCH_PREFIX){name.into()}else{format!("{}{}",MCH_PREFIX,name)} }
pub fn make_mechanism_name(name:&str)->String{ mch(name) }
pub fn deformer(name:&str)->String{ if name.starts_with(DEF_PREFIX){name.into()}else{format!("{}{}",DEF_PREFIX,name)} }
pub fn make_deformer_name(name:&str)->String{ deformer(name) }
pub const RANDOM_ID_CHARS:&[char]=&['0','1','2','3','4','5','6','7','8','9','0',
 'a','b','c','d','e','f','g','h','i','j','k','l','m','n','o','p','q','r','s','t','u','v','w','x','y','z'];
/// Deterministic core: caller supplies random choices + unix time (Python
/// used random.choice/time.time). Half random, half reversed hex time.
pub fn random_id_with(length:usize, choices:&[usize], unix_time:u64)->String{
    let t_length=length/2; let r_length=length/2+length%2;
    let mut text=String::new();
    for i in 0..r_length{ let idx=choices.get(i).copied().unwrap_or(0)%RANDOM_ID_CHARS.len();
        text.push(RANDOM_ID_CHARS[idx]); }
    let hex=format!("{:x}",unix_time);
    let tail=&hex[hex.len().saturating_sub(t_length)..];
    let padded=format!("{:0>width$}",tail,width=t_length);
    text.extend(padded.chars().rev()); text
}
/// Pure core of choose_derived_bone (legacy-owner fallback handled by caller flag).
pub fn choose_derived_bone(original:&str,subtype:&str,derived:&[String],pose_bones:&[String],
    legacy_direct:bool)->Option<String>{
    let direct=make_derived_name(original,subtype,None).ok()?;
    if derived.contains(&direct)&&pose_bones.contains(&direct){ return Some(direct); }
    let prefix=format!("{}-",PREFIX_TABLE.iter().find(|e|e.0==subtype)?.1);
    if let Some(m)=derived.iter().find(|n|n.starts_with(&prefix)&&pose_bones.contains(n)){
        return Some(m.clone()); }
    if legacy_direct&&pose_bones.contains(&direct){ return Some(direct); }
    None
}
pub const MIRROR_MAP_RAW:&[(&str,&str)]=&[("Left","Right"),("L","R")];
pub fn mirror_map_get(key:&str)->Option<&'static str>{
    for (a,b) in MIRROR_MAP_RAW{
        if key==*a{return Some(b);} if key==*b{return Some(a);}
        if key==a.to_lowercase(){return Some(match *a{"Left"=>"right",_=>"r"});}
        if key==b.to_lowercase(){return Some(match *b{"Right"=>"left",_=>"l"});}
    } None
}
/// Fuzzy mirror: word left/right/light(?) pattern then [._]l|r pattern.
/// Note original first regex also matches "light" but map has no entry, so unchanged.
pub fn mirror_name_fuzzy(name:&str)->String{
    let lower=name.to_lowercase();
    for word in ["left","right","light"]{
        if let Some(pos)=lower.find(word){
            let before_ok=pos==0||!lower.as_bytes()[pos-1].is_ascii_lowercase();
            let end=pos+word.len();
            let after_ok=end>=lower.len()||!lower.as_bytes()[end].is_ascii_lowercase();
            if before_ok&&after_ok{
                if let Some(rep)=mirror_map_get(&name[pos..end]){
                    return format!("{}{}{}",&name[..pos],rep,&name[end..]);
                }
                // matched but unmapped (light): regex sub leaves unchanged, try next pattern
                break;
            }
        }
    }
    let bytes=name.as_bytes();
    for i in 1..bytes.len(){
        if matches!(bytes[i-1],b'.'|b'_') && matches!(bytes[i],b'l'|b'r'|b'L'|b'R'){
            let after_ok=i+1>=bytes.len()||!bytes[i+1].is_ascii_lowercase();
            if after_ok{
                let rep=mirror_map_get(&name[i..i+1]).unwrap_or(&name[i..i+1]);
                return format!("{}{}{}",&name[..i],rep,&name[i+1..]);
            }
        }
    }
    name.to_string()
}
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn names(){
  let p=split_name("ORG-arm.T.L.001");
  assert_eq!(p.prefix.as_deref(),Some("ORG")); assert_eq!(p.base,"arm");
  assert_eq!(mirror_name("arm.L"),"arm.R"); assert_eq!(mirror_name_z("arm.T"),"arm.B");
  assert_eq!(make_derived_name("ORG-arm.L","mch",Some("_x")).unwrap(),"MCH-arm_x.L");
  assert_eq!(insert_before_lr("arm.L","_x"),"arm_x.L");
  assert_eq!(unique_name(&["arm".into()],"arm"),"arm.001");
  assert_eq!(mirror_name_fuzzy("LeftArm"),"LeftArm"); // no word boundary after
  assert_eq!(mirror_name_fuzzy("arm_left"),"arm_right");
  assert_eq!(random_id_with(8,&[0,1,2,3],0xabc).len(),8);
 } }
