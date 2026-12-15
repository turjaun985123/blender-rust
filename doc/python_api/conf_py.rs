//! Sphinx configuration for the Blender Python API docs.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/conf.py";
pub const ORIGINAL_LINES: u32 = 190;
pub const STATUS: &str = "written-partial: Sphinx/docutils runtime and module probing (config tables and directive/xref logic)";
#[derive(Clone,Debug,PartialEq)] pub struct VersionInfo{ pub version_string:String,
    pub version_dots:String, pub revision:String, pub revision_timestamp:String }
impl VersionInfo{
    pub fn hash(&self)->String{ if self.revision!="Unknown"{self.revision.clone()}
        else{"Hash Unknown".into()} }
    pub fn hash_html_link(&self)->String{
        if self.revision!="Unknown"{
            format!("<a href=https://projects.blender.org/blender/blender/commit/{0}>{0}</a>",
                self.revision) } else { self.hash() } }
    pub fn project(&self)->String{ format!("Blender {} Python API",self.version_string) } }
pub fn extensions(offline_env:&str,has_copybutton:bool)->Vec<&'static str>{
    let mut ext=Vec::new();
    // Offline when env set to a non-"0" value (strip("0") non-empty).
    if offline_env.trim_matches('0').is_empty(){ ext.push("sphinx.ext.intersphinx"); }
    if has_copybutton{ ext.push("sphinx_copybutton"); }
    ext }
pub const INTERSPHINX_MANUAL:&str="https://docs.blender.org/manual/en/dev/";
pub const COPYBUTTON_EXCLUDE:&str=".linenos, .gp, .go";
pub const ROOT_DOC:&str="index"; pub const COPYRIGHT:&str="Blender Authors";
pub const HIGHLIGHT_LANGUAGE:&str="python3";
pub const EXCLUDE_PATTERNS:[&str;2]=["include__bmesh.rst","include__bpy_app_handlers.rst"];
pub const TOC_OBJECT_ENTRIES_SHOW_PARENTS:&str="hide";
pub const HTML_TITLE:&str="Blender Python API";
pub const HTML_BASEURL:&str="https://docs.blender.org/api/current/";
pub const HTML_OPENSEARCH:&str="https://docs.blender.org/api/current";
pub const HTML_STATIC_PATH:[&str;1]=["static"];
pub const TEMPLATES_PATH:[&str;1]=["templates"];
pub const HTML_EXTRA_PATH:[&str;1]=["static"];
pub const HTML_FAVICON:&str="static/favicon.png";
pub const HTML_LOGO:&str="static/blender_logo.svg";
pub const FURO_BRAND:&str="#265787";
pub const FURO_SIDEBARS:[&str;6]=["sidebar/brand.html","sidebar/search.html",
    "sidebar/scroll-start.html","sidebar/navigation.html","sidebar/scroll-end.html",
    "sidebar/variant-selector.html"];
pub const FURO_CSS:[&str;2]=["css/theme_overrides.css","css/version_switch.css"];
pub const FURO_JS:[&str;1]=["js/version_switch.js"];
pub fn html_theme(has_furo:bool)->&'static str{ if has_furo{"furo"}else{"default"} }
#[derive(Clone,Copy,Debug,PartialEq)] pub struct HtmlFlags{ pub copy_source:bool,
    pub show_sphinx:bool, pub show_search_summary:bool, pub split_index:bool }
pub const HTML_FLAGS:HtmlFlags=HtmlFlags{copy_source:false,show_sphinx:false,
    show_search_summary:true,split_index:true};
pub const LATEX_PAPERSIZE:&str="a4paper";
pub const LATEX_DOCUMENTS:[(&str,&str,&str,&str,&str);1]=
    [("contents","contents.tex","Blender Index","Blender Foundation","manual")];
/// PatchedPythonDomain.resolve_xref: drop refspecific, then delegate.
pub fn resolve_xref_attrs<'a>(attrs:&[&'a str])->Vec<&'a str>{
    attrs.iter().copied().filter(|a|*a!="refspecific").collect() }
#[derive(Clone,Debug,PartialEq)] pub enum DetailsNode{ RawHtml(String), Child(String) }
pub fn escape_html(s:&str)->String{
    s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;")
     .replace('"',"&quot;").replace('\'',"&#x27;") }
/// `.. details:: Title` -> raw <details> around parsed children (HTML only;
/// other builders render raw nodes inline/ignored, children still show).
pub fn details_directive(argument:Option<&str>,children:&[&str])->Vec<DetailsNode>{
    let summary=argument.unwrap_or("Details");
    let mut nodes=vec![DetailsNode::RawHtml(
        format!("<details><summary>{}</summary>",escape_html(summary)))];
    nodes.extend(children.iter().map(|c|DetailsNode::Child(c.to_string())));
    nodes.push(DetailsNode::RawHtml("</details>".into())); nodes }
pub fn setup_steps()->Vec<&'static str>{
    vec!["add_domain(PatchedPythonDomain, override=True)","add_directive(details)"] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn config_logic(){
        assert_eq!(extensions("",true),vec!["sphinx.ext.intersphinx","sphinx_copybutton"]);
        assert_eq!(extensions("1",false),Vec::<&str>::new());
        assert_eq!(html_theme(false),"default");
        assert_eq!(resolve_xref_attrs(&["refspecific","internal"]),vec!["internal"]);
        let nodes=details_directive(Some("A<B"),&["body"]);
        assert_eq!(nodes[0],DetailsNode::RawHtml(
            "<details><summary>A&lt;B</summary>".into()));
        assert_eq!(details_directive(None,&[]).len(),2); } }
