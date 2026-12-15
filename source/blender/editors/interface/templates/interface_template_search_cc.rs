//! Interface template: `interface_template_search.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_search.cc";
pub const ORIGINAL_LINES: u32 = 329;
pub const STATUS: &str = "written-partial: search-menu block/button construction omitted; template setup validation, button composition and exec logic implemented over stand-ins";

//! Generic search template (`template_search`, preview variant).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchButtonKind { SearchMenu, Name, Operator }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateSearch {
    pub target_name: String, pub search_prop: String, pub name_prop: Option<String>,
    pub operator: Option<String>, pub use_previews: bool, pub editable: bool,
    pub current_value: String,
}
impl TemplateSearch {
    pub fn new(target: &str, search_prop: &str) -> Self { Self { target_name: target.into(),
        search_prop: search_prop.into(), name_prop: None, operator: None,
        use_previews: false, editable: true, current_value: String::new() } }
}
/// template_search_setup validation: search property must exist on target.
pub fn template_search_setup(t: &TemplateSearch, available_props: &[&str]) -> Result<(), String> {
    if !available_props.contains(&t.search_prop.as_str()) {
        return Err(format!("Search property not found: {}.{}", t.target_name, t.search_prop)); }
    if let Some(name) = &t.name_prop {
        if !available_props.contains(&name.as_str()) {
            return Err(format!("Name property not found: {}.{}", t.target_name, name)); } }
    Ok(()) }
/// Button composition: search-menu button always; name text button when a
/// name property is given; operator button when an operator is given.
pub fn search_buttons(t: &TemplateSearch) -> Vec<SearchButtonKind> {
    let mut v = vec![SearchButtonKind::SearchMenu];
    if t.name_prop.is_some() { v.push(SearchButtonKind::Name); }
    if t.operator.is_some() { v.push(SearchButtonKind::Operator); }
    v }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchCandidate { pub name: String, pub icon: &'static str, pub preview_ready: bool }
pub fn filter_candidates(candidates: &[SearchCandidate], query: &str, use_previews: bool) -> Vec<SearchCandidate> {
    let lower_q = query.to_lowercase();
    candidates.iter().filter(|c| query.split_whitespace()
            .all(|w| c.name.to_lowercase().contains(&w.to_lowercase())))
        .filter(|c| !use_previews || c.preview_ready || lower_q.is_empty())
        .cloned().collect() }
/// template_search_exec_fn: picking an item writes it to the search prop.
pub fn search_exec(t: &mut TemplateSearch, picked: Option<&str>) -> bool {
    match picked { Some(name) => { t.current_value = name.to_string(); true } None => false } }
pub fn template_search(t: &TemplateSearch, available_props: &[&str]) -> Result<Vec<SearchButtonKind>, String> {
    template_search_setup(t, available_props)?;
    Ok(search_buttons(t)) }
pub fn template_search_preview(t: &TemplateSearch, available_props: &[&str]) -> Result<Vec<SearchButtonKind>, String> {
    let mut t = t.clone(); t.use_previews = true;
    template_search(&t, available_props) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn setup_and_buttons() {
        let mut t = TemplateSearch::new("Object", "material");
        t.name_prop = Some("name".into()); t.operator = Some("object.material_slot_add".into());
        assert_eq!(template_search(&t, &["material", "name"]).unwrap().len(), 3);
        assert!(template_search(&t, &["name"]).is_err());
    }
    #[test] fn exec_and_filter() {
        let mut t = TemplateSearch::new("Object", "material");
        assert!(search_exec(&mut t, Some("Red"))); assert_eq!(t.current_value, "Red");
        assert!(!search_exec(&mut t, None));
        let cands = vec![SearchCandidate { name: "Red Metal".into(), icon: "MATERIAL", preview_ready: true }];
        assert_eq!(filter_candidates(&cands, "red met", true).len(), 1);
    }
}
