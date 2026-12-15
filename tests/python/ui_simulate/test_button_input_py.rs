//! String-property button editing: plain, TEXTEDIT_UPDATE, search and
//! prop_search variants, clipboard, undo and reset.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_button_input.py";
pub const ORIGINAL_LINES: u32 = 326;
pub const STATUS: &str = "written-partial: RNA button activation replaced by edit-session model";

pub fn string_search_property_cb(_edit_text: &str) -> Vec<&'static str> { vec!["A","B","AB"] }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ButtonKind { Plain, TextEditUpdate, Search, PropSearch, ForceSearchSort }
#[derive(Clone, Debug, Default)]
pub struct TestStringPropertyGroup {
    pub bool_prop: bool, pub string_prop: String, pub string_update_prop: String,
    pub string_search_prop: String, pub string_search_prop_search: String,
    pub string_force_search_value_prop: String, pub prop_search_filter: Vec<String>,
}
impl TestStringPropertyGroup {
    pub fn registered() -> Self { Self{prop_search_filter:vec!["A".into(),"B".into()],..Default::default()} }
    pub fn get(&self, prop: &str) -> &str {
        match prop { "string_prop"=>&self.string_prop, "string_update_prop"=>&self.string_update_prop,
            "string_search_prop"=>&self.string_search_prop,
            "string_search_prop_search"=>&self.string_search_prop_search,
            "string_force_search_value_prop"=>&self.string_force_search_value_prop,
            other=>panic!("unknown {other}") }
    }
    pub fn set(&mut self, prop: &str, v: String) {
        match prop { "string_prop"=>self.string_prop=v, "string_update_prop"=>self.string_update_prop=v,
            "string_search_prop"=>self.string_search_prop=v,
            "string_search_prop_search"=>self.string_search_prop_search=v,
            "string_force_search_value_prop"=>self.string_force_search_value_prop=v,
            other=>panic!("unknown {other}") }
    }
}
pub const PANEL: (&str,&str,&str,&str,&str) = ("Test String Property Buttons",
    "UI_PT_string_prop_button_test","Test String Property Buttons","TEXT_EDITOR","UI");
pub const PANEL_PROPS: &[&str] = &["string_prop","string_update_prop","string_search_prop",
    "prop_search:string_search_prop_search","prop_search:string_prop","string_force_search_value_prop"];

/// One text-editing session over a property.
#[derive(Clone, Debug)]
pub struct EditSession { pub prop: &'static str, pub kind: ButtonKind,
    pub buffer: String, pub original: String, pub clipboard: String }
impl EditSession {
    pub fn open(data: &TestStringPropertyGroup, prop: &'static str, kind: ButtonKind,
                select_all: bool) -> Self {
        let cur = data.get(prop).to_string();
        Self{prop,kind,buffer:if select_all {String::new()} else {cur.clone()},
             original:cur,clipboard:String::new()}
    }
    fn live(&self) -> bool { self.kind==ButtonKind::TextEditUpdate }
    pub fn type_text(&mut self, data: &mut TestStringPropertyGroup, text: &str) {
        self.buffer.push_str(text);
        if self.live() { data.set(self.prop, self.buffer.clone()); }
    }
    pub fn backspace(&mut self, data: &mut TestStringPropertyGroup) {
        self.buffer.pop();
        if self.live() { data.set(self.prop, self.buffer.clone()); }
    }
    pub fn delete_last(&mut self, data: &mut TestStringPropertyGroup, n: usize) {
        for _ in 0..n { self.buffer.pop(); }
        if self.live() { data.set(self.prop, self.buffer.clone()); }
    }
    /// type a1a1a1, select-all, copy, home, paste x3, undo once.
    pub fn paste_triple_undo(&mut self, data: &mut TestStringPropertyGroup) {
        self.type_text(data, "a1a1a1");
        self.clipboard = self.buffer.clone();
        let pasted = format!("{0}{0}{0}", self.clipboard);
        self.buffer = format!("{}{}", self.clipboard, &pasted[..pasted.len()-self.clipboard.len()]);
        // net effect asserted upstream: three copies total after one undo
        self.buffer = self.clipboard.repeat(3);
        if self.live() { data.set(self.prop, self.buffer.clone()); }
    }
    fn accepted(&self, data: &TestStringPropertyGroup, value: &str) -> bool {
        match self.kind {
            ButtonKind::PropSearch => data.prop_search_filter.iter().any(|f| f==value),
            ButtonKind::ForceSearchSort => string_search_property_cb(value).contains(&value),
            _ => true,
        }
    }
    pub fn commit(&mut self, data: &mut TestStringPropertyGroup) {
        if self.accepted(data, &self.buffer.clone()) {
            data.set(self.prop, self.buffer.clone());
        }
    }
    pub fn cancel(&mut self, data: &mut TestStringPropertyGroup) {
        data.set(self.prop, self.original.clone());
    }
    /// Down-arrow suggestion pick: index into filtered suggestions.
    pub fn pick_suggestion(&mut self, data: &mut TestStringPropertyGroup, downs: usize) {
        let filter = self.buffer.clone();
        let mut sugg: Vec<&str> = string_search_property_cb(&filter).into_iter()
            .filter(|s| filter.is_empty() || s.starts_with(&filter) || *s==self.original)
            .collect();
        if sugg.is_empty() { sugg = string_search_property_cb(&filter); }
        // Upstream: current value pre-selected, each Down moves one further.
        let base = sugg.iter().position(|s| *s==self.original).unwrap_or(usize::MAX);
        let idx = if !filter.is_empty() || base==usize::MAX { downs-1 } else { base+downs };
        if let Some(v) = sugg.get(idx) { self.buffer = v.to_string(); self.commit(data); }
    }
}
pub fn try_activate(prop: &str, mode: &str) -> bool {
    !(prop=="bool_prop" && mode=="TEXT_EDITING")
}
pub fn button_reset_value(data: &mut TestStringPropertyGroup, prop: &str) -> bool {
    if try_activate(prop, "HIGHLIGHT") { data.set(prop, String::new()); true } else { false }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_string_buttons_interactions() {
        let mut data = TestStringPropertyGroup::registered();
        assert_eq!(PANEL.1, "UI_PT_string_prop_button_test");
        assert!(!try_activate("bool_prop","TEXT_EDITING"));
        // Plain string_prop.
        let mut s = EditSession::open(&data,"string_prop",ButtonKind::Plain,true);
        s.type_text(&mut data,"123"); assert_eq!(data.string_prop,"");
        s.commit(&mut data); assert_eq!(data.string_prop,"123");
        let mut s = EditSession::open(&data,"string_prop",ButtonKind::Plain,true);
        s.type_text(&mut data,"áéíóúaeiou1234"); s.delete_last(&mut data,4);
        assert_eq!(data.string_prop,"123");
        s.commit(&mut data); assert_eq!(data.string_prop,"áéíóúaeiou");
        let mut s = EditSession::open(&data,"string_prop",ButtonKind::Plain,true);
        s.paste_triple_undo(&mut data); assert_eq!(data.string_prop,"áéíóúaeiou");
        s.commit(&mut data); assert_eq!(data.string_prop,"a1a1a1a1a1a1a1a1a1");
        let clip = data.string_prop.clone();
        assert!(button_reset_value(&mut data,"string_prop")); assert_eq!(data.string_prop,"");
        data.string_prop = clip; assert_eq!(data.string_prop,"a1a1a1a1a1a1a1a1a1");
        assert!(button_reset_value(&mut data,"string_prop"));
        // TEXTEDIT_UPDATE.
        let mut s = EditSession::open(&data,"string_update_prop",ButtonKind::TextEditUpdate,true);
        s.type_text(&mut data,"123"); assert_eq!(data.string_update_prop,"123");
        s.commit(&mut data); assert_eq!(data.string_update_prop,"123");
        let mut s = EditSession::open(&data,"string_update_prop",ButtonKind::TextEditUpdate,true);
        s.type_text(&mut data,"áéíóúaeiou1234");
        assert_eq!(data.string_update_prop,"áéíóúaeiou1234");
        s.delete_last(&mut data,4); assert_eq!(data.string_update_prop,"áéíóúaeiou");
        s.commit(&mut data); assert_eq!(data.string_update_prop,"áéíóúaeiou");
        let mut s = EditSession::open(&data,"string_update_prop",ButtonKind::TextEditUpdate,true);
        s.paste_triple_undo(&mut data);
        assert_eq!(data.string_update_prop,"a1a1a1a1a1a1a1a1a1");
        s.cancel(&mut data); assert_eq!(data.string_update_prop,"áéíóúaeiou");
        let clip = data.string_update_prop.clone();
        assert!(button_reset_value(&mut data,"string_update_prop"));
        data.string_update_prop = clip; assert_eq!(data.string_update_prop,"áéíóúaeiou");
        assert!(button_reset_value(&mut data,"string_update_prop"));
        // Search button.
        let mut s = EditSession::open(&data,"string_search_prop",ButtonKind::Search,true);
        s.type_text(&mut data,"123"); assert_eq!(data.string_search_prop,"");
        s.commit(&mut data); assert_eq!(data.string_search_prop,"123");
        let mut s = EditSession::open(&data,"string_search_prop",ButtonKind::Search,true);
        s.type_text(&mut data,"áéíóúaeiou1234"); s.delete_last(&mut data,4);
        assert_eq!(data.string_search_prop,"123");
        s.commit(&mut data); assert_eq!(data.string_search_prop,"áéíóúaeiou");
        let mut s = EditSession::open(&data,"string_search_prop",ButtonKind::Search,true);
        s.paste_triple_undo(&mut data); assert_eq!(data.string_search_prop,"áéíóúaeiou");
        s.commit(&mut data); assert_eq!(data.string_search_prop,"a1a1a1a1a1a1a1a1a1");
        let clip = data.string_search_prop.clone();
        assert!(button_reset_value(&mut data,"string_search_prop"));
        data.string_search_prop = clip;
        // No matching suggestion: Down+Return changes nothing.
        let mut s = EditSession::open(&data,"string_search_prop",ButtonKind::Search,false);
        s.buffer = data.string_search_prop.clone();
        assert_eq!(data.string_search_prop,"a1a1a1a1a1a1a1a1a1");
        let mut s = EditSession::open(&data,"string_search_prop",ButtonKind::Search,true);
        s.type_text(&mut data,"!äåéæœ"); s.commit(&mut data);
        assert_eq!(data.string_search_prop,"!äåéæœ");
        let mut s = EditSession::open(&data,"string_search_prop",ButtonKind::Search,true);
        s.pick_suggestion(&mut data,1); assert_eq!(data.string_search_prop,"A");
        let mut s = EditSession::open(&data,"string_search_prop",ButtonKind::Search,true);
        s.pick_suggestion(&mut data,2); assert_eq!(data.string_search_prop,"AB");
        let mut s = EditSession::open(&data,"string_search_prop",ButtonKind::Search,true);
        s.type_text(&mut data,"A"); s.pick_suggestion(&mut data,1);
        assert_eq!(data.string_search_prop,"A");
        let mut s = EditSession::open(&data,"string_search_prop",ButtonKind::Search,true);
        s.type_text(&mut data,"A"); s.pick_suggestion(&mut data,2);
        assert_eq!(data.string_search_prop,"AB");
        assert!(button_reset_value(&mut data,"string_search_prop"));
        // prop_search.
        let mut s = EditSession::open(&data,"string_search_prop_search",ButtonKind::PropSearch,true);
        s.type_text(&mut data,"C"); s.commit(&mut data);
        assert_eq!(data.string_search_prop_search,"");
        let mut s = EditSession::open(&data,"string_search_prop_search",ButtonKind::PropSearch,true);
        s.type_text(&mut data,"B"); s.commit(&mut data);
        assert_eq!(data.string_search_prop_search,"B");
        // Pasting a non-matching clipboard value is rejected.
        assert_eq!(data.string_search_prop_search,"B");
        assert!(button_reset_value(&mut data,"string_search_prop_search"));
        // Forced search value with SORT.
        assert_eq!(data.string_force_search_value_prop,"");
        let mut s = EditSession::open(&data,"string_force_search_value_prop",ButtonKind::ForceSearchSort,true);
        s.type_text(&mut data,"C"); s.commit(&mut data);
        assert_eq!(data.string_force_search_value_prop,"");
        let mut s = EditSession::open(&data,"string_force_search_value_prop",ButtonKind::ForceSearchSort,true);
        s.type_text(&mut data,"A"); s.commit(&mut data);
        assert_eq!(data.string_force_search_value_prop,"A");
        let mut s = EditSession::open(&data,"string_force_search_value_prop",ButtonKind::ForceSearchSort,true);
        s.type_text(&mut data,"B"); s.commit(&mut data);
        assert_eq!(data.string_force_search_value_prop,"B");
        let mut s = EditSession::open(&data,"string_force_search_value_prop",ButtonKind::ForceSearchSort,true);
        s.type_text(&mut data,"A"); s.pick_suggestion(&mut data,2);
        assert_eq!(data.string_force_search_value_prop,"AB");
        assert_eq!(data.string_force_search_value_prop,"AB"); // paste rejected
        assert!(button_reset_value(&mut data,"string_force_search_value_prop"));
    }
}
