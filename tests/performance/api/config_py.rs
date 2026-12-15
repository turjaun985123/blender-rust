//! Benchmark configuration, queue entries and results file.
//! Rust conversion of upstream Blender `tests/performance/api/config.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/api/config.py";
pub const ORIGINAL_LINES: u32 = 350;
pub const STATUS: &str = "written-partial: JSON via manual codec, config-module loading and queue generation from live tests simplified";


use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
pub fn get_build_hash(build_hash: &str) -> String {
    if build_hash == "Unknown" { String::new() } else { build_hash.to_string() }
}
pub fn normalize_device_id(device_id: &str) -> String {
    device_id.split('+').map(|id| match id.rsplit_once('_') {
        Some((_, s)) if !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) => id.to_string(),
        _ => format!("{id}_0"),
    }).collect::<Vec<_>>().join("+")
}
#[derive(Clone, Debug, PartialEq)]
pub struct TestEntry {
    pub test: String, pub category: String, pub revision: String, pub git_hash: String,
    pub environment: BTreeMap<String,String>, pub executable: String, pub date: i64,
    pub device_type: String, pub device_id: String, pub device_name: String, pub device_cpu: String,
    pub status: String, pub error_msg: String, pub exception_msg: String,
    pub output: BTreeMap<String,f64>, pub output_all_runs: BTreeMap<String,Vec<f64>>,
    pub benchmark_type: String,
}
impl Default for TestEntry {
    fn default() -> Self { Self {
        test: String::new(), category: String::new(), revision: String::new(), git_hash: String::new(),
        environment: BTreeMap::new(), executable: String::new(), date: 0,
        device_type: "CPU".into(), device_id: "CPU".into(), device_name: "Unknown CPU".into(), device_cpu: String::new(),
        status: "queued".into(), error_msg: String::new(), exception_msg: String::new(),
        output: BTreeMap::new(), output_all_runs: BTreeMap::new(), benchmark_type: "comparison".into(),
    } }
}
fn esc(s: &str) -> String { s.replace('\\',"\\\\").replace('"',"\\\"").replace('\n',"\\n") }
impl TestEntry {
    pub fn to_json(&self) -> String {
        let env: Vec<String> = self.environment.iter().map(|(k,v)| format!("\"{}\":\"{}\"",esc(k),esc(v))).collect();
        let out: Vec<String> = self.output.iter().map(|(k,v)| format!("\"{}\":{}",esc(k),v)).collect();
        let all: Vec<String> = self.output_all_runs.iter().map(|(k,v)|
            format!("\"{}\":[{}]",esc(k),v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","))).collect();
        format!("{{\"test\":\"{}\",\"category\":\"{}\",\"revision\":\"{}\",\"git_hash\":\"{}\",\"environment\":{{{}}},\"executable\":\"{}\",\"date\":{},\"device_type\":\"{}\",\"device_id\":\"{}\",\"device_name\":\"{}\",\"device_cpu\":\"{}\",\"status\":\"{}\",\"error_msg\":\"{}\",\"exception_msg\":\"{}\",\"output\":{{{}}},\"output_all_runs\":{{{}}},\"benchmark_type\":\"{}\"}}",
            esc(&self.test),esc(&self.category),esc(&self.revision),esc(&self.git_hash),env.join(","),
            esc(&self.executable),self.date,esc(&self.device_type),esc(&self.device_id),esc(&self.device_name),
            esc(&self.device_cpu),esc(&self.status),esc(&self.error_msg),esc(&self.exception_msg),
            out.join(","),all.join(","),esc(&self.benchmark_type))
    }
    /// Minimal field extraction for entries written by `to_json`/upstream.
    pub fn from_json(&mut self, json: &str) {
        let get_str = |key: &str| -> Option<String> {
            let pat = format!("\"{key}\":\""); let start = json.find(&pat)? + pat.len();
            let mut out = String::new(); let mut chars = json[start..].chars();
            while let Some(c) = chars.next() {
                match c { '\\' => { if let Some(n) = chars.next() { out.push(if n=='n' {'\n'} else {n}); } }
                          '"' => break, _ => out.push(c) }
            }
            Some(out)
        };
        for (key, field) in [("test",&mut self.test),("category",&mut self.category),("revision",&mut self.revision),
            ("git_hash",&mut self.git_hash),("executable",&mut self.executable),("device_type",&mut self.device_type),
            ("device_id",&mut self.device_id),("device_name",&mut self.device_name),("device_cpu",&mut self.device_cpu),
            ("status",&mut self.status),("error_msg",&mut self.error_msg),("exception_msg",&mut self.exception_msg),
            ("benchmark_type",&mut self.benchmark_type)] {
            if let Some(v) = get_str(key) { *field = v; }
        }
        if let Some(pos) = json.find("\"date\":") {
            let rest = &json[pos+7..];
            let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c=='-').collect();
            if let Ok(v) = num.parse() { self.date = v; }
        }
    }
    pub fn migrate(&mut self) {
        for (k, v) in &self.output {
            self.output_all_runs.entry(k.clone()).or_insert_with(|| vec![*v]);
        }
    }
}
#[derive(Clone, Debug)]
pub struct TestQueue {
    pub filepath: PathBuf, pub has_multiple_categories: bool,
    pub has_multiple_devices: bool, pub entries: Vec<TestEntry>,
}
impl TestQueue {
    pub fn new(filepath: PathBuf, entries: Vec<TestEntry>) -> Self {
        let cats: std::collections::HashSet<_> = entries.iter().map(|e| &e.category).collect();
        let devs: std::collections::HashSet<_> = entries.iter().map(|e| normalize_device_id(&e.device_id)).collect();
        Self { filepath, has_multiple_categories: cats.len()>1, has_multiple_devices: devs.len()>1, entries }
    }
    /// Group entries into display rows: by revision columns or by test.
    pub fn rows(&self, use_revision_columns: bool) -> Vec<Vec<Option<TestEntry>>> {
        let mut groups: BTreeMap<String, Vec<Option<TestEntry>>> = BTreeMap::new();
        if use_revision_columns {
            let revisions: Vec<String> = {
                let mut r: Vec<String> = self.entries.iter().map(|e| e.revision.clone()).collect();
                r.sort(); r.dedup(); r
            };
            for e in &self.entries {
                let key = format!("{}|{}|{}", e.category, normalize_device_id(&e.device_id), e.test);
                let row = groups.entry(key).or_insert_with(|| vec![None; revisions.len()]);
                if let Some(i) = revisions.iter().position(|r| r == &e.revision) { row[i] = Some(e.clone()); }
            }
        } else {
            for e in &self.entries { groups.entry(format!("{}|{}", e.revision, e.test)).or_default().push(Some(e.clone())); }
        }
        groups.into_values().collect()
    }
    pub fn find(&self, revision: &str, test: &str, category: &str, device_id: &str) -> Option<&TestEntry> {
        self.entries.iter().find(|e| e.revision==revision && e.test==test && e.category==category
            && normalize_device_id(&e.device_id)==normalize_device_id(device_id))
    }
    pub fn write(&self) -> std::io::Result<()> {
        let body = format!("[\n{}\n]\n", self.entries.iter().map(|e| e.to_json()).collect::<Vec<_>>().join(",\n"));
        std::fs::write(&self.filepath, body)
    }
}
#[derive(Clone, Debug)]
pub struct TestConfig {
    pub name: String, pub base_dir: PathBuf, pub logs_dir: PathBuf, pub builds_dir: PathBuf,
    pub revisions: BTreeMap<String,String>, pub builds: BTreeMap<String,String>,
    pub queue: TestQueue, pub benchmark_type: String,
    pub devices: Vec<(String,String)>, // (id, name)
    pub test_names: Vec<(String,String)>, // (name, category)
}
impl TestConfig {
    pub fn new(env_base_dir: &Path, name: &str) -> Self {
        let base_dir = env_base_dir.join(name);
        Self { name: name.into(), logs_dir: base_dir.join("logs"), builds_dir: base_dir.join("builds"),
            queue: TestQueue::new(base_dir.join("results.json"), Vec::new()),
            base_dir, revisions: BTreeMap::new(), builds: BTreeMap::new(),
            benchmark_type: "comparison".into(), devices: Vec::new(), test_names: Vec::new() }
    }
    pub fn revision_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.revisions.keys().chain(self.builds.keys()).cloned().collect();
        names.sort(); names
    }
    pub fn device_name(&self, device_id: &str) -> String {
        self.devices.iter().find(|(id,_)| normalize_device_id(id)==normalize_device_id(device_id))
            .map(|(_,n)| n.clone()).unwrap_or_else(|| "Unknown".into())
    }
    pub fn write_default_config(config_dir: &Path, build_dir: &str) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(config_dir)?;
        let path = config_dir.join("config.py");
        std::fs::write(&path, format!("# Benchmark configuration\nbuilds = {{'local': r'{build_dir}'}}\n"))?;
        Ok(path)
    }
    pub fn read_blender_executables(builds: &BTreeMap<String,String>) -> Vec<PathBuf> {
        builds.values().map(PathBuf::from).collect()
    }
    pub fn split_environment_variables(revision: &str, env: Option<BTreeMap<String,String>>)
        -> (String, BTreeMap<String,String>) {
        (revision.to_string(), env.unwrap_or_default())
    }
    /// Entries for every revision x test x device combination not yet queued.
    pub fn get_entries(&self, device_ids: &[String]) -> Vec<TestEntry> {
        let mut out = Vec::new();
        for revision in self.revision_names() {
            for (test, category) in &self.test_names {
                for device_id in device_ids {
                    if self.queue.find(&revision, test, category, device_id).is_none() {
                        out.push(TestEntry { test: test.clone(), category: category.clone(),
                            revision: revision.clone(), device_id: device_id.clone(),
                            device_name: self.device_name(device_id),
                            benchmark_type: self.benchmark_type.clone(), ..Default::default() });
                    }
                }
            }
        }
        out
    }
    pub fn update_queue(&mut self, device_ids: &[String]) {
        let new = self.get_entries(device_ids);
        self.queue.entries.extend(new);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn entry_json_roundtrip_fields() {
        let mut e = TestEntry { test:"cube".into(), category:"cycles".into(), revision:"main".into(), date: 42, ..Default::default() };
        e.output.insert("time".into(), 1.5); e.migrate();
        assert_eq!(e.output_all_runs["time"], vec![1.5]);
        let mut back = TestEntry::default(); back.from_json(&e.to_json());
        assert_eq!((back.test.as_str(), back.date), ("cube", 42));
    }
    #[test] fn queue_find_and_rows() {
        let e = TestEntry { test:"t".into(), category:"c".into(), revision:"r1".into(), device_id:"CUDA".into(), ..Default::default() };
        let q = TestQueue::new(PathBuf::from("results.json"), vec![e]);
        assert!(q.find("r1","t","c","CUDA_0").is_some());
        assert_eq!(q.rows(true).len(), 1);
    }
    #[test] fn config_entries() {
        let mut c = TestConfig::new(Path::new("/tmp/bench"), "cfg");
        c.revisions.insert("main".into(), "abc".into());
        c.test_names.push(("cube".into(), "cycles".into()));
        assert_eq!(c.revision_names(), vec!["main"]);
        assert_eq!(c.get_entries(&["CPU".into()]).len(), 1);
        assert_eq!(get_build_hash("Unknown"), "");
    }
}
