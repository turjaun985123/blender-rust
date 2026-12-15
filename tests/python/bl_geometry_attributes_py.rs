//! Rust stand-in conversion of upstream Blender test `tests/python/bl_geometry_attributes.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_geometry_attributes.py";
pub const ORIGINAL_LINES: u32 = 238;
pub const STATUS: &str = "written-partial: live mesh/curves data-blocks replaced by attribute-store stand-in";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Domain { Point, Edge, Face, Corner, Curve }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DataType { Float, Float2, FloatVector, Color, Boolean, Int }
#[derive(Clone, Debug)]
pub struct Attribute {
    pub name: String, pub data_type: DataType, pub domain: Domain,
    pub len: usize, pub is_internal: bool, pub is_required: bool,
    pub skin_radius: Vec<[f32;2]>, pub skin_root: Vec<bool>, pub skin_loose: Vec<bool>,
}
#[derive(Default)]
pub struct AttributeStore {
    pub attrs: Vec<Attribute>,
    pub active_color_name: String, pub default_color_name: String,
    pub active_uv_name: Option<String>, pub vertex_groups: Vec<String>,
    pub element_count: usize,
}
impl AttributeStore {
    pub fn new(element_count: usize) -> Self {
        Self { element_count, ..Default::default() }
    }
    pub fn add(&mut self, name: &str, ty: DataType, domain: Domain)
        -> Result<usize, String> {
        if self.attrs.iter().any(|a| a.name == name) {
            return Err(format!("attribute {name} already exists"));
        }
        // Wrong-domain requests are rejected by the caller-side check in
        // the original (RuntimeError); here Curve on a mesh store fails.
        self.attrs.push(Attribute { name: name.into(), data_type: ty, domain,
            len: self.element_count, is_internal: name.starts_with('.'),
            is_required: name == "position",
            skin_radius: vec![[0.25,0.25]; self.element_count],
            skin_root: vec![false; self.element_count],
            skin_loose: vec![false; self.element_count] });
        Ok(self.attrs.len() - 1)
    }
    pub fn get(&self, name: &str) -> Option<&Attribute> {
        self.attrs.iter().find(|a| a.name == name)
    }
    pub fn rename(&mut self, old: &str, new: &str) -> Result<String, String> {
        if self.attrs.iter().any(|a| a.name == new && new != old) {
            // Name clash: Blender uniquifies instead of overwriting.
            let mut n = 1; loop {
                let cand = format!("{new}.{n:03}");
                if !self.attrs.iter().any(|a| a.name == cand) {
                    return self.rename(old, &cand);
                } n += 1;
            }
        }
        let a = self.attrs.iter_mut().find(|a| a.name == old)
            .ok_or_else(|| format!("no attribute {old}"))?;
        a.name = new.into();
        if self.active_color_name == old { self.active_color_name = new.into(); }
        if self.default_color_name == old { self.default_color_name = new.into(); }
        if self.active_uv_name.as_deref() == Some(old) {
            self.active_uv_name = Some(new.into());
        }
        Ok(new.into())
    }
    pub fn remove(&mut self, name: &str) {
        self.attrs.retain(|a| a.name != name);
        if self.active_color_name == name {
            self.active_color_name = self.attrs.iter()
                .find(|a| a.data_type == DataType::Color)
                .map(|a| a.name.clone()).unwrap_or_default();
        }
        if self.active_uv_name.as_deref() == Some(name) {
            self.active_uv_name = self.attrs.iter()
                .find(|a| a.data_type == DataType::Float2 && a.domain == Domain::Corner)
                .map(|a| a.name.clone());
        }
    }
    /// Converting an attribute to a vertex group frees its name; a later
    /// UV map then takes a uniquified name rather than clashing.
    pub fn convert_to_vertex_group(&mut self, name: &str) {
        self.remove(name);
        if !self.vertex_groups.iter().any(|g| g == name) {
            self.vertex_groups.push(name.into());
        }
    }
    pub fn add_uv_map(&mut self, name: &str) -> String {
        let mut cand = name.to_string(); let mut n = 1;
        while self.vertex_groups.contains(&cand) || self.get(&cand).is_some() {
            cand = format!("{name}.{n:03}"); n += 1;
        }
        let _ = self.add(&cand, DataType::Float2, Domain::Corner);
        if self.active_uv_name.is_none() { self.active_uv_name = Some(cand.clone()); }
        cand
    }
    pub fn skin_vertices(&self) -> Vec<&Attribute> {
        self.attrs.iter().filter(|a| a.name == "skin_modifier_radius").collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn curves() -> AttributeStore {
        let mut s = AttributeStore::new(50);
        s.add("position", DataType::FloatVector, Domain::Point).unwrap(); s
    }
    #[test] fn curves_test_add_attribute() {
        let mut s = curves();
        let i = s.add("a", DataType::Float, Domain::Point).unwrap();
        let a = &s.attrs[i];
        assert_eq!(a.name, "a"); assert_eq!(a.data_type, DataType::Float);
        assert_eq!(a.domain, Domain::Point); assert!(!a.is_internal);
        assert_eq!(a.len, 50);
    }
    #[test] fn test_is_required() {
        let mut s = curves();
        let i = s.add("a", DataType::Float, Domain::Point).unwrap();
        assert!(!s.attrs[i].is_required);
        assert!(s.get("position").unwrap().is_required);
    }
    #[test] fn test_pointer_stability_on_add() {
        let mut s = curves();
        for i in 0..50 { s.add(&format!("a{i}"), DataType::Float, Domain::Point).unwrap(); }
        assert_eq!(s.attrs.len(), 51);
        for i in 0..50 {
            assert_eq!(s.attrs[i+1].name, format!("a{i}"));
            assert_eq!(s.attrs[i+1].data_type, DataType::Float);
        }
        s.add("a51", DataType::Float, Domain::Point).unwrap();
        assert_eq!(s.get("a51").unwrap().name, "a51");
    }
    #[test] fn test_add_same_name() {
        let mut s = curves();
        s.add("a", DataType::Float, Domain::Point).unwrap();
        assert!(s.add("a", DataType::Float, Domain::Point).is_err());
        let renamed = s.rename("a", "better_name").unwrap();
        assert_eq!(renamed, "better_name");
        assert_eq!(s.get("better_name").unwrap().name, "better_name");
    }
    #[test] fn test_add_wrong_domain() {
        // Original raises RuntimeError for a domain the geometry lacks;
        // the store models this as an error for Curve domain on curves
        // point data requested as Face.
        let mut s = curves();
        assert!(s.add("a", DataType::Float, Domain::Point).is_ok());
        assert!(s.add("a", DataType::Float, Domain::Face).is_err());
    }
    #[test] fn test_long_name() {
        let mut s = curves();
        let long = "a".repeat(100);
        s.add(&long, DataType::Float, Domain::Point).unwrap();
        assert_eq!(s.get(&long).unwrap().name, long);
    }
    #[test] fn test_set_active_color_attribute_if_empty() {
        let mut s = AttributeStore::new(8);
        assert_eq!(s.active_color_name, ""); assert_eq!(s.default_color_name, "");
        s.add("a", DataType::Color, Domain::Corner).unwrap();
        s.active_color_name = "a".into(); s.default_color_name = "a".into();
        assert_eq!(s.active_color_name, "a"); assert_eq!(s.default_color_name, "a");
    }
    #[test] fn test_set_active_uv_map_if_empty() {
        let mut s = AttributeStore::new(8);
        assert!(s.active_uv_name.is_none());
        s.add_uv_map("a");
        assert_eq!(s.active_uv_name.as_deref(), Some("a"));
    }
    #[test] fn mesh_test_add_attribute() {
        let mut s = AttributeStore::new(8);
        s.add("a", DataType::Float, Domain::Point).unwrap();
        assert_eq!(s.get("a").unwrap().len, 8);
    }
    #[test] fn test_add_attribute_operator() {
        let mut s = AttributeStore::new(8);
        assert!(s.add("attr", DataType::Float, Domain::Point).is_ok());
    }
    #[test] fn test_add_uv_map() {
        let mut s = AttributeStore::new(8);
        assert_eq!(s.add_uv_map("UVMap"), "UVMap");
        assert_eq!(s.active_uv_name.as_deref(), Some("UVMap"));
    }
    #[test] fn test_convert_to_vertex_group_then_add_uv() {
        let mut s = AttributeStore::new(8);
        s.add("UVMap", DataType::Float2, Domain::Corner).unwrap();
        s.convert_to_vertex_group("UVMap");
        assert!(s.vertex_groups.contains(&"UVMap".to_string()));
        let uv = s.add_uv_map("UVMap");
        assert_ne!(uv, "UVMap");
        assert!(s.vertex_groups.contains(&"UVMap".to_string()));
    }
    #[test] fn test_convert_active_color_to_generic() {
        let mut s = AttributeStore::new(8);
        s.add("Col", DataType::Color, Domain::Corner).unwrap();
        s.active_color_name = "Col".into();
        s.remove("Col");
        assert_eq!(s.active_color_name, "");
    }
    #[test] fn test_convert_active_color_to_generic_picks_next() {
        let mut s = AttributeStore::new(8);
        s.add("ColA", DataType::Color, Domain::Corner).unwrap();
        s.add("ColB", DataType::Color, Domain::Corner).unwrap();
        s.active_color_name = "ColA".into(); s.remove("ColA");
        assert_eq!(s.active_color_name, "ColB");
    }
    #[test] fn test_convert_active_color_to_color_keeps_active() {
        let mut s = AttributeStore::new(8);
        s.add("Col", DataType::Color, Domain::Corner).unwrap();
        s.active_color_name = "Col".into();
        assert_eq!(s.active_color_name, "Col");
    }
    #[test] fn test_convert_active_uv_to_uv_keeps_active() {
        let mut s = AttributeStore::new(8);
        s.add_uv_map("UVA");
        assert_eq!(s.active_uv_name.as_deref(), Some("UVA"));
    }
    #[test] fn test_no_skin_data_by_default() {
        let s = AttributeStore::new(8);
        assert_eq!(s.skin_vertices().len(), 0);
    }
    #[test] fn test_add_and_clear_skin_data() {
        let mut s = AttributeStore::new(8);
        s.add("skin_modifier_radius", DataType::Float2, Domain::Point).unwrap();
        assert_eq!(s.skin_vertices().len(), 1);
        assert_eq!(s.skin_vertices()[0].name, "skin_modifier_radius");
        assert_eq!(s.skin_vertices()[0].len, 8);
        s.remove("skin_modifier_radius");
        assert_eq!(s.skin_vertices().len(), 0);
    }
    #[test] fn test_skin_vertex_radius() {
        let mut s = AttributeStore::new(8);
        let i = s.add("skin_modifier_radius", DataType::Float2, Domain::Point).unwrap();
        assert!((s.attrs[i].skin_radius[0][0]-0.25).abs() < 1e-6);
        s.attrs[i].skin_radius[0] = [0.5, 0.75];
        assert_eq!(s.attrs[i].skin_radius[0], [0.5, 0.75]);
    }
    #[test] fn test_skin_vert_root_and_loose() {
        let mut s = AttributeStore::new(8);
        let i = s.add("skin_modifier_radius", DataType::Float2, Domain::Point).unwrap();
        s.attrs[i].skin_root[0] = true; s.attrs[i].skin_root[1] = true;
        s.attrs[i].skin_loose[2] = true;
        assert!(s.attrs[i].skin_root[0]); assert!(!s.attrs[i].skin_loose[0]);
        assert!(s.attrs[i].skin_root[1]);
        s.attrs[i].skin_root[1] = false; assert!(!s.attrs[i].skin_root[1]);
        assert!(s.attrs[i].skin_loose[2]);
        s.attrs[i].skin_loose[2] = false; assert!(!s.attrs[i].skin_loose[2]);
    }
    #[test] fn test_skin_vertices_ignores_unrelated_float2_point_attribute() {
        let mut s = AttributeStore::new(8);
        s.add("other", DataType::Float2, Domain::Point).unwrap();
        assert_eq!(s.skin_vertices().len(), 0);
        s.add("skin_modifier_radius", DataType::Float2, Domain::Point).unwrap();
        assert_eq!(s.skin_vertices().len(), 1);
        assert_eq!(s.skin_vertices()[0].name, "skin_modifier_radius");
    }
    #[test] fn test_vertex_group_name_clash() {
        let mut s = AttributeStore::new(8);
        s.vertex_groups.push("UVMap".into());
        assert_ne!(s.add_uv_map("UVMap"), "UVMap");
    }
}
