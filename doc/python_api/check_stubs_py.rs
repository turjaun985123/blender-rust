//! Type-check examples/templates against generated stubs with mypy.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/check_stubs.py";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written-partial: mypy subprocess, multiprocessing pool and filesystem glob (selection/filter/summary logic)";
pub const SKIP:[&str;3]=["doc/python_api/examples/aud.0.py",
    "doc/python_api/examples/bpy.types.HydraRenderEngine.py",
    "scripts/templates_py/ui_list_generic.py"];
pub const PATTERNS:[&str;6]=["doc/python_api/examples/*.py","scripts/templates_py/*.py",
    "tests/python/*.py","scripts/modules/**/*.py","scripts/startup/**/*.py",
    "scripts/addons_core/**/*.py"];
pub fn stub_dir(source_dir:&str)->String{ format!("{source_dir}/doc/python_api/stubs") }
pub fn mypy_command(python:&str,filepath:&str)->Vec<String>{
    [python,"-m","mypy",filepath,"--no-error-summary","--explicit-package-bases"]
        .iter().map(|s|s.to_string()).collect() }
/// Keep only this file's lines; drop the known mypy diamond-inheritance noise.
pub fn filter_output(filepath:&str,stdout:&str)->String{
    let prefix=format!("{filepath}:");
    stdout.split('\n').filter(|line|line.starts_with(&prefix)
        && !line.contains("incompatible with definition in base class"))
        .collect::<Vec<_>>().join("\n") }
pub fn select_files(all:&[String])->Vec<String>{
    let mut files:Vec<String>=all.iter().map(|f|f.replace('\\',"/"))
        .filter(|f|!SKIP.contains(&f.as_str())).collect();
    files.sort(); files }
pub fn jobs(requested:i64,cpu_count:usize)->usize{
    if requested<=0{cpu_count}else{requested as usize} }
#[derive(Clone,Debug,PartialEq)] pub struct Report{ pub checked:usize, pub with_errors:usize,
    pub ordered:Vec<(String,String)> }
/// Results may arrive unordered (pool); print in file order, count non-empty.
pub fn report(files:&[String],results:&[(String,String)])->Report{
    let ordered:Vec<(String,String)>=files.iter().map(|f|{
        let out=results.iter().find(|(p,_)|p==f).map(|(_,o)|o.clone()).unwrap_or_default();
        (f.clone(),out) }).collect();
    let with_errors=ordered.iter().filter(|(_,o)|!o.is_empty()).count();
    Report{checked:files.len(),with_errors,ordered} }
impl Report{ pub fn summary(&self)->String{
    format!("Checked {} files, {} with errors.",self.checked,self.with_errors) } }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn select_filter_report(){
        let files=select_files(&["b.py".into(),SKIP[0].into(),"a.py".into()]);
        assert_eq!(files,vec!["a.py".to_string(),"b.py".to_string()]);
        assert_eq!(filter_output("a.py","a.py:1: err\nother.py:2: x\na.py:3: incompatible with definition in base class"),
            "a.py:1: err");
        assert_eq!(jobs(0,8),8); assert_eq!(jobs(1,8),1);
        let r=report(&files,&[("b.py".into(),"e".into()),("a.py".into(),"".into())]);
        assert_eq!(r.summary(),"Checked 2 files, 1 with errors."); } }
