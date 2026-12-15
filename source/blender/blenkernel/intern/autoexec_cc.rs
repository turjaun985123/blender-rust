//! Rust port of upstream `source/blender/blenkernel/intern/autoexec.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/autoexec.cc";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written";

//! Trusted-path matching for script auto-execution.
#[derive(Clone, Debug, Default)]
pub struct PathCompare { pub path:String, pub glob:bool }
#[derive(Clone, Debug, Default)]
pub struct AutoExecParams { pub skip_overrides:bool, pub canonicalize:bool, pub strip_filename:bool }
#[derive(Clone, Debug, Default)]
pub struct AutoExecState {
    pub excluded_paths: Vec<PathCompare>,
    pub script_autoexec_disabled: bool,
    pub session_trusted: bool,
    pub override_value: Option<bool>,
}
fn is_slash(c:char)->bool{ c=='/' || (cfg!(windows) && c=='\\') }
/// Lexically canonicalize: collapse `.`/`..`/duplicate slashes (native
/// canonicalization upstream also resolves `.`/`..` textually for this use).
pub fn canonicalize(path:&str)->String{
    let absolute=path.starts_with('/');
    let mut parts:Vec<&str>=Vec::new();
    for p in path.split('/') { match p { ""|"." => {}, ".." => { if parts.last().map(|x|*x!="..").unwrap_or(false){parts.pop();} else if !absolute {parts.push("..");} }, _=>parts.push(p) } }
    let mut out=if absolute{"/".to_string()}else{String::new()};
    out.push_str(&parts.join("/")); if out.is_empty(){out.push('.');} out
}
pub fn dirpath_resolve(path:&str,canonicalize_flag:bool,strip_filename:bool)->String{
    if !(canonicalize_flag||strip_filename){ return path.into(); }
    let is_dirpath=path.chars().last().map(is_slash).unwrap_or(false);
    let do_strip=strip_filename && !is_dirpath;
    let mut dir=path.to_string();
    if canonicalize_flag { dir=canonicalize(&dir); if !do_strip && !dir.ends_with('/') { dir.push('/'); } }
    if do_strip {
        if let Some(pos)=dir.rfind('/') { dir.truncate(pos+1); } else { dir.clear(); }
    }
    dir
}
/// fnmatch subset: `*` (any run incl. `/`, as upstream fnmatch without
/// FNM_PATHNAME), `?` (single char), `[...]` classes with ranges/negation.
pub fn fnmatch(pattern:&str,text:&str,case_fold:bool)->bool{
    let p:Vec<char>=pattern.chars().collect(); let t:Vec<char>=text.chars().collect();
    fn eq(a:char,b:char,fold:bool)->bool{ if fold {a.to_lowercase().eq(b.to_lowercase())} else {a==b} }
    fn go(p:&[char],t:&[char],fold:bool)->bool{
        if p.is_empty(){ return t.is_empty(); }
        match p[0]{
            '*'=>{ let mut rest=&p[1..]; while rest.first()==Some(&'*'){rest=&rest[1..];}
                   (0..=t.len()).any(|i|go(rest,&t[i..],fold)) }
            '?'=> !t.is_empty() && go(&p[1..],&t[1..],fold),
            '['=>{
                if t.is_empty(){return false;}
                let mut i=1; let negate=i<p.len()&&(p[i]=='!'||p[i]=='^'); if negate{i+=1;}
                let mut matched=false; let mut first=true;
                while i<p.len() && (p[i]!=']'||first){
                    first=false;
                    if i+2<p.len() && p[i+1]=='-' && p[i+2]!=']'{
                        if p[i]<=t[0] && t[0]<=p[i+2]{matched=true;} i+=3;
                    } else { if eq(p[i],t[0],fold){matched=true;} i+=1; }
                }
                if i>=p.len(){ return eq('[',t[0],fold) && go(&p[1..],&t[1..],fold); }
                (matched!=negate) && go(&p[i+1..],&t[1..],fold)
            }
            c=> !t.is_empty() && eq(c,t[0],fold) && go(&p[1..],&t[1..],fold),
        }
    }
    go(&p,&t,case_fold)
}
pub fn autoexec_match_unchecked(state:&AutoExecState,path:&str,canonicalize_flag:bool,strip_filename:bool)->bool{
    debug_assert!(!path.is_empty());
    let dirpath=dirpath_resolve(path,canonicalize_flag,strip_filename);
    for cmp in &state.excluded_paths{
        if cmp.path.is_empty(){ continue; }
        if cmp.glob { if fnmatch(&cmp.path,&dirpath,cfg!(windows)){return true;} }
        else if dirpath.starts_with(&cmp.path){ return true; }
    }
    false
}
pub fn autoexec_match(state:&AutoExecState,path:&str,canonicalize_flag:bool,strip_filename:bool)->bool{
    debug_assert!(!state.script_autoexec_disabled || state.session_trusted);
    autoexec_match_unchecked(state,path,canonicalize_flag,strip_filename)
}
/// True when the source is trusted by default (i.e. NOT excluded).
pub fn autoexec_default_trust_source(state:&AutoExecState,path:&str,params:&AutoExecParams)->bool{
    if !params.skip_overrides{
        if let Some(v)=state.override_value{ return v; }
        if state.script_autoexec_disabled{ return false; }
    }
    !autoexec_match_unchecked(state,path,params.canonicalize,params.strip_filename)
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn matching(){
   let mut s=AutoExecState::default();
   s.excluded_paths.push(PathCompare{path:"/tmp/untrusted/".into(),glob:false});
   s.excluded_paths.push(PathCompare{path:"*/downloads/*".into(),glob:true});
   assert!(autoexec_match_unchecked(&s,"/tmp/untrusted/a.blend",false,true));
   assert!(autoexec_match_unchecked(&s,"/home/u/downloads/a.blend",false,false));
   assert!(!autoexec_match_unchecked(&s,"/home/u/project/a.blend",false,true));
   assert!(autoexec_default_trust_source(&s,"/home/u/project/a.blend",&AutoExecParams{strip_filename:true,..Default::default()}));
   s.override_value=Some(false);
   assert!(!autoexec_default_trust_source(&s,"/home/u/project/a.blend",&AutoExecParams::default()));
   assert_eq!(dirpath_resolve("/a/b/../c/file.blend",true,true),"/a/c/");
 }
}
