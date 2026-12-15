//! Clay matcap override evaluation, case i: mom=02 -> extra=01, object=02.
//! Upstream test is skipped (clay engine removed); kept ignored here too.
pub const ORIGINAL_PATH: &str = "tests/python/view_layer/test_evaluation_render_settings_i.py";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";
pub const SKIP_REASON: &str = "Uses the clay engine, that is removed #55454";

/// Stand-in for the Clay fixture: Grandma > Mom > Kid > guinea-pig object, plus a direct extra Kid layer link.
/// A set override wins over ancestors; the direct extra Kid link, when set,
/// wins over the nested chain but otherwise only inherits from the scene.
#[derive(Default, Clone, Debug)]
pub struct Clay {
    pub extra_kid_layer: bool,
    scene: Option<&'static str>, grandma: Option<&'static str>,
    mom: Option<&'static str>, kid: Option<&'static str>, extra: Option<&'static str>,
}
impl Clay {
    pub fn new(extra_kid_layer: bool) -> Self { Self { extra_kid_layer, ..Default::default() } }
    pub fn set(&mut self, name: &str, _path: &str, value: &'static str) {
        match name { "scene" => self.scene = Some(value), "grandma" => self.grandma = Some(value),
            "mom" => self.mom = Some(value), "kid" => self.kid = Some(value),
            "extra" => self.extra = Some(value), other => panic!("unknown {other}") }
    }
    pub fn get(&self, name: &str, _path: &str) -> &'static str {
        match name {
            "object" => self.extra.or(self.kid).or(self.mom).or(self.grandma).or(self.scene).unwrap_or("01"),
            "extra" => self.extra.or(self.scene).unwrap_or("01"),
            "scene" => self.scene.unwrap_or("01"),
            other => panic!("unknown {other}"),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] #[ignore = "clay engine removed upstream"]
    fn test_render_settings() {
        let mut clay = Clay::new(true);
        assert_eq!(clay.get("object", "matcap_icon"), "01");
        clay.set("mom", "matcap_icon", "02");
        assert_eq!(clay.get("extra", "matcap_icon"), "01");
        assert_eq!(clay.get("object", "matcap_icon"), "02");
    }
}
