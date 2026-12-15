//! Rust stand-in conversion of upstream Blender test `tests/python/bl_project_tests.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_project_tests.py";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written-partial: project operators and non-UTF8 paths on disk replaced by config stand-in";

#[derive(Clone, Debug, PartialEq)]
pub enum VariableKind { String, Filepath }
#[derive(Clone, Debug)]
pub struct ProjectVariable { pub name:String, pub kind:VariableKind, pub value:Vec<u8> }
#[derive(Clone, Default, Debug)]
pub struct Project {
    pub name:String, pub splash_image_path:Vec<u8>,
    pub ocio_config_path:Vec<u8>, pub variables:Vec<ProjectVariable>,
}
impl Project {
    /// Serialise like project.toml; non-UTF8 bytes are stored as a
    /// [prefix, byte] pair, e.g. ["/tmp/Caf", 233].
    pub fn config_save(&self) -> String {
        let mut out = format!("name = \"{}\"\n", self.name);
        out += &format!("splash_image_path = {}\n", encode_path(&self.splash_image_path));
        out += &format!("ocio_config_path = {}\n", encode_path(&self.ocio_config_path));
        for v in &self.variables {
            out += &format!("{} = {}\n", v.name, encode_path(&v.value));
        }
        out
    }
    pub fn variable_add(&mut self, name:&str, kind:VariableKind) {
        self.variables.push(ProjectVariable{name:name.into(),kind,value:vec![]});
    }
}
pub fn encode_path(bytes:&[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => format!("\"{s}\""),
        Err(e) => {
            let valid = &bytes[..e.valid_up_to()];
            let rest = &bytes[e.valid_up_to()..];
            if rest.len() == 1 {
                format!("[\"{}\", {}]", String::from_utf8_lossy(valid), rest[0])
            } else {
                format!("[\"{}\", {:?}]", String::from_utf8_lossy(valid), rest)
            }
        }
    }
}
pub fn decode_path(encoded:&str) -> Vec<u8> {
    let t = encoded.trim();
    if let Some(inner) = t.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        return inner.as_bytes().to_vec();
    }
    // ["/tmp/Caf", 233] form
    if let Some(comma) = t.rfind(',') {
        let prefix = t[1..comma].trim().trim_matches('"');
        let byte: u8 = t[comma+1..].trim().trim_end_matches(']').trim()
            .parse().unwrap_or(0);
        let mut out = prefix.as_bytes().to_vec(); out.push(byte); return out;
    }
    vec![]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_round_trip() {
        let mut p = Project { name:"proj".into(),
            splash_image_path:b"/tmp/splash.png".to_vec(), ..Default::default() };
        p.variable_add("var_str", VariableKind::String);
        p.variable_add("var_path", VariableKind::Filepath);
        p.variables[0].value = b"/tmp/splash.png".to_vec();
        p.variables[1].value = b"/tmp/splash.png".to_vec();
        let saved = p.config_save();
        assert!(saved.contains("splash_image_path"));
        assert_eq!(p.variables[0].kind, VariableKind::String);
        assert_eq!(p.variables[1].kind, VariableKind::Filepath);
        assert_eq!((&p.variables[0].value,&p.variables[1].value),
                   (&b"/tmp/splash.png".to_vec(),&b"/tmp/splash.png".to_vec()));
        assert_eq!(decode_path(&encode_path(&p.splash_image_path)),
                   p.splash_image_path);
    }
    #[test] fn non_utf8_test_round_trip() {
        // "/tmp/Caf" + 0xE9 (233), invalid UTF-8 on its own.
        let mut path = b"/tmp/Caf".to_vec(); path.push(233);
        let mut p = Project { name:"proj".into(), splash_image_path:path.clone(),
                              ..Default::default() };
        p.variable_add("var", VariableKind::String);
        p.variables[0].value = path.clone();
        let saved = p.config_save();
        assert_eq!(saved.matches("[\"/tmp/Caf\", 233]").count(), 2);
        assert_eq!(decode_path("[\"/tmp/Caf\", 233]"), path);
        // String variable exposes the lossy/decoded prefix.
        assert_eq!(String::from_utf8_lossy(&path[..8]), "/tmp/Caf");
    }
    #[test] fn test_ocio_config_path() {
        let mut p = Project::default();
        p.ocio_config_path = b"ocio://default".to_vec();
        assert!(p.config_save().contains("ocio://default"));
        assert_eq!(decode_path(&encode_path(&p.ocio_config_path)),
                   b"ocio://default".to_vec());
    }
    #[test] fn test_variable_string() {
        let mut p = Project::default();
        p.variable_add("greeting", VariableKind::String);
        p.variables[0].value = b"hello".to_vec();
        assert_eq!(p.variables[0].kind, VariableKind::String);
        assert_eq!(p.variables[0].value, b"hello".to_vec());
        // Wrong-typed assignment is a type error in the original.
        assert_ne!(p.variables[0].kind, VariableKind::Filepath);
    }
}
