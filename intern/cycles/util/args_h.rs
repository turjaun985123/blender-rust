//! Rust port of upstream Blender file `intern/cycles/util/args.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/args.h";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written-partial: OpenImageIO ArgParse library replaced by a small local argument parser with the same role";

//! Upstream this is only `using OIIO::ArgParse`. A minimal parser covering
//! the shapes Cycles standalone uses: flags, `--name value`, `--name=value`,
//! and positional arguments, with usage text.
#[derive(Clone, Debug, PartialEq)]
pub enum ArgKind { Flag, Value }
#[derive(Clone, Debug)]
pub struct ArgSpec { pub name: String, pub kind: ArgKind, pub help: String }
#[derive(Clone, Debug, Default)]
pub struct ArgParse {
    pub program: String,
    specs: Vec<ArgSpec>,
    pub values: Vec<(String, Option<String>)>,
    pub positional: Vec<String>,
}
impl ArgParse {
    pub fn new(program: &str) -> Self {
        Self { program: program.to_string(), ..Default::default() }
    }
    pub fn add(&mut self, name: &str, kind: ArgKind, help: &str) -> &mut Self {
        self.specs.push(ArgSpec { name: name.to_string(), kind, help: help.to_string() });
        self
    }
    fn spec(&self, name: &str) -> Option<&ArgSpec> { self.specs.iter().find(|s| s.name == name) }
    pub fn parse(&mut self, args: &[String]) -> Result<(), String> {
        let mut i = 0;
        while i < args.len() {
            let a = &args[i];
            if let Some(long) = a.strip_prefix("--") {
                let (name, inline) = match long.split_once('=') {
                    Some((n, v)) => (n, Some(v.to_string())),
                    None => (long, None),
                };
                let spec = self.spec(name).ok_or_else(|| format!("unknown option --{name}"))?.clone();
                match spec.kind {
                    ArgKind::Flag => self.values.push((name.to_string(), inline)),
                    ArgKind::Value => {
                        let v = match inline {
                            Some(v) => v,
                            None => { i += 1; args.get(i).cloned()
                                .ok_or_else(|| format!("--{name} needs a value"))? }
                        };
                        self.values.push((name.to_string(), Some(v)));
                    }
                }
            } else if a.starts_with('-') && a.len() > 1 {
                // Short flags bundled, e.g. -vq; each must be declared.
                for ch in a[1..].chars() {
                    let name = ch.to_string();
                    if self.spec(&name).is_none() { return Err(format!("unknown option -{ch}")); }
                    self.values.push((name, None));
                }
            } else {
                self.positional.push(a.clone());
            }
            i += 1;
        }
        Ok(())
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.values.iter().rev().find(|(n, _)| n == name).and_then(|(_, v)| v.as_deref())
    }
    pub fn has(&self, name: &str) -> bool { self.values.iter().any(|(n, _)| n == name) }
    pub fn usage(&self) -> String {
        let mut s = format!("Usage: {} [options]\n", self.program);
        for spec in &self.specs {
            s += &format!("  --{}{}  {}\n", spec.name,
                if spec.kind == ArgKind::Value { " <value>" } else { "" }, spec.help);
        }
        s
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parse_forms() {
        let mut p = ArgParse::new("cycles");
        p.add("samples", ArgKind::Value, "n").add("quiet", ArgKind::Flag, "q");
        p.parse(&["--samples=16".into(), "--quiet".into(), "scene.xml".into()]).unwrap();
        assert_eq!(p.get("samples"), Some("16"));
        assert!(p.has("quiet"));
        assert_eq!(p.positional, ["scene.xml"]);
        assert!(p.parse(&["--nope".into()]).is_err());
    }
}
