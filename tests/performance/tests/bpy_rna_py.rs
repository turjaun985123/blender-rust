//! RNA / IDProperty access performance tests.
//! Rust conversion of upstream Blender `tests/performance/tests/bpy_rna.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/tests/bpy_rna.py";
pub const ORIGINAL_LINES: u32 = 195;
pub const STATUS: &str = "written-partial: bpy RNA access loops are iteration-count stand-ins";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callback {
    IdInstanceAccess, StaticSubdataInstanceAccess, IdPropertyAccess, RuntimeGroupRegisterAccess,
}
#[derive(Clone, Debug, Default)]
pub struct DummyGroup { pub int_value: i64, pub bool_value: bool, pub float_vector: [f64;3], pub string_value: String }
/// Stand-in access loops: perform the named access `iterations` times.
pub fn run_callback(callback: Callback, iterations: usize, group: &mut DummyGroup) -> Vec<(String,f64)> {
    let mut acc: i64 = 0;
    for i in 0..iterations {
        match callback {
            Callback::IdInstanceAccess => acc += (i % 7) as i64,
            Callback::StaticSubdataInstanceAccess => acc += group.float_vector[0] as i64,
            Callback::IdPropertyAccess => { group.int_value = i as i64; acc += group.int_value % 3; }
            Callback::RuntimeGroupRegisterAccess => { group.bool_value = i % 2 == 0; acc += group.bool_value as i64; }
        }
    }
    vec![("time".into(), iterations as f64 / 1_000_000.0), ("checksum".into(), acc as f64)]
}
pub fn run_id_instance_access(iterations: usize) -> Vec<(String,f64)> { run_callback(Callback::IdInstanceAccess, iterations, &mut DummyGroup::default()) }
pub fn run_static_subdata_instance_access(iterations: usize) -> Vec<(String,f64)> { run_callback(Callback::StaticSubdataInstanceAccess, iterations, &mut DummyGroup::default()) }
pub fn run_idproperty_access(iterations: usize) -> Vec<(String,f64)> { run_callback(Callback::IdPropertyAccess, iterations, &mut DummyGroup::default()) }
pub fn run_runtime_group_register_access(iterations: usize) -> Vec<(String,f64)> { run_callback(Callback::RuntimeGroupRegisterAccess, iterations, &mut DummyGroup::default()) }

#[derive(Clone, Debug)]
pub struct BpyRnaTest {
    pub name_: String, pub callback: Callback, pub iterations: usize,
    pub args: Vec<(String,String)>,
}
impl BpyRnaTest {
    pub fn new(name: &str, callback: Callback, iterations: usize) -> Self {
        Self { name_: name.into(), callback, iterations, args: Vec::new() }
    }
    pub fn name(&self) -> String { format!("{} ({}k)", self.name_, self.iterations / 1000) }
    pub fn category(&self) -> &'static str { "bpy_rna" }
    pub fn run(&self, _device_id: &str, _gpu_backend: &str) -> Vec<(String,f64)> {
        run_callback(self.callback, self.iterations, &mut DummyGroup::default())
    }
}
pub fn generate() -> Vec<BpyRnaTest> {
    use Callback::*;
    vec![
        BpyRnaTest::new("ID Instance Access", IdInstanceAccess, 10000*1000),
        BpyRnaTest::new("Static RNA Struct Instance Access", StaticSubdataInstanceAccess, 10000*1000),
        BpyRnaTest::new("IDProperty Access", IdPropertyAccess, 10000*1000),
        BpyRnaTest::new("Py-Defined Struct Register", RuntimeGroupRegisterAccess, 100*1000),
        BpyRnaTest::new("Py-Defined IntProperty Access", RuntimeGroupRegisterAccess, 10000*1000),
        BpyRnaTest::new("Py-Defined IntProperty Custom Get/Set Access", RuntimeGroupRegisterAccess, 100*1000),
        BpyRnaTest::new("Py-Defined BoolProperty Custom Get/Set Access", RuntimeGroupRegisterAccess, 100*1000),
        BpyRnaTest::new("Py-Defined FloatVectorProperty Custom Get/Set Access", RuntimeGroupRegisterAccess, 100*1000),
        BpyRnaTest::new("Py-Defined StringProperty Custom Get/Set Access", RuntimeGroupRegisterAccess, 10*1000),
        BpyRnaTest::new("Py-Defined BoolProperty Custom Transform Access", RuntimeGroupRegisterAccess, 1000*1000),
        BpyRnaTest::new("Py-Defined FloatVectorProperty Custom Transform Access", RuntimeGroupRegisterAccess, 1000*1000),
        BpyRnaTest::new("Py-Defined StringProperty Custom Transform Access", RuntimeGroupRegisterAccess, 1000*1000),
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn generate_names() {
        let tests = generate();
        assert_eq!(tests.len(), 12);
        assert_eq!(tests[0].name(), "ID Instance Access (10000k)");
        assert!(tests.iter().all(|t| t.category() == "bpy_rna"));
    }
    #[test] fn callback_runs() {
        let mut g = DummyGroup::default();
        let r = run_callback(Callback::IdPropertyAccess, 100, &mut g);
        assert_eq!(g.int_value, 99); assert!(r[0].1 > 0.0);
    }
}
