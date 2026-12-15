//! Rust port of `extern/gtest/include/gtest/internal/gtest-param-util.h`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause.
//! Value-parameterized test machinery: parameter generators (Range,
//! ValuesIn, Cartesian product), instantiation registry, name generation.
pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/internal/gtest-param-util.h";
pub const ORIGINAL_LINES: u32 = 1030;
pub const STATUS: &str = "written-partial: INSTANTIATE_TEST_SUITE_P macro registration and typed-test template instantiation unported";

use std::collections::HashMap;
use std::fmt::Debug;

/// `TestParamInfo<T>`: a parameter plus its index within the instantiation.
#[derive(Clone, Debug)]
pub struct TestParamInfo<T> {
    pub param: T,
    pub index: usize,
}

/// `PrintToStringParamName`: names an instantiation from the printed value.
pub fn print_to_string_param_name<T: Debug>(info: &TestParamInfo<T>) -> String {
    format!("{:?}", info.param)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect()
}

/// `ParamGeneratorInterface<T>` / `ParamGenerator<T>`: a lazily-iterable
/// sequence of parameter values. Materialised here as a boxed iterator
/// factory so generators can be re-iterated (original `begin()`).
pub struct ParamGenerator<T> {
    factory: Box<dyn Fn() -> Box<dyn Iterator<Item = T>> + Send + Sync>,
}
impl<T: 'static> ParamGenerator<T> {
    pub fn new<I, F>(factory: F) -> Self
    where
        I: Iterator<Item = T> + 'static,
        F: Fn() -> I + Send + Sync + 'static,
    {
        Self { factory: Box::new(move || Box::new(factory())) }
    }
    pub fn iter(&self) -> Box<dyn Iterator<Item = T> + '_> { (self.factory)() }
    pub fn collect_vec(&self) -> Vec<T> { self.iter().collect() }
    pub fn len(&self) -> usize { self.iter().count() }
    pub fn is_empty(&self) -> bool { self.iter().next().is_none() }
    /// `ParamGeneratorConverter`: map each parameter to another type.
    pub fn convert<U: 'static>(self, f: impl Fn(T) -> U + Clone + Send + Sync + 'static)
        -> ParamGenerator<U>
    {
        let inner = self.factory;
        ParamGenerator {
            factory: Box::new(move || {
                let f = f.clone();
                Box::new(inner().map(move |v| f(v)))
            }),
        }
    }
}

/// `RangeGenerator<T>`: arithmetic progression `begin, begin+step, ...`
/// stopping before `end` (exclusive, direction-aware).
pub fn range_generator(begin: i64, end: i64, step: i64) -> ParamGenerator<i64> {
    assert!(step != 0, "Range step must be non-zero");
    ParamGenerator::new(move || {
        let mut cur = begin;
        std::iter::from_fn(move || {
            let in_range = if step > 0 { cur < end } else { cur > end };
            if !in_range { return None; }
            let v = cur;
            cur += step;
            Some(v)
        })
    })
}

/// `ValuesInIteratorRangeGenerator` / `ValuesIn(container)`.
pub fn values_in<T: Clone + Send + Sync + 'static>(values: Vec<T>) -> ParamGenerator<T> {
    ParamGenerator::new(move || values.clone().into_iter())
}

/// `ValueArray`: fixed list from `Values(...)`.
pub fn values<T: Clone + Send + Sync + 'static>(values: &[T]) -> ParamGenerator<T> {
    values_in(values.to_vec())
}

/// Boolean generator (`Bool()`).
pub fn bool_generator() -> ParamGenerator<bool> { values(&[false, true]) }

/// `CartesianProductGenerator`: all combinations, last generator varying
/// fastest (original iteration order).
pub fn cartesian_product<T: Clone + Send + Sync + 'static>(
    generators: Vec<ParamGenerator<T>>,
) -> ParamGenerator<Vec<T>> {
    ParamGenerator::new(move || {
        let pools: Vec<Vec<T>> = generators.iter().map(|g| g.collect_vec()).collect();
        let total: usize = pools.iter().map(|p| p.len()).product();
        (0..total).map(move |mut n| {
            let mut combo = vec![None; pools.len()];
            for i in (0..pools.len()).rev() {
                combo[i] = Some(pools[i][n % pools[i].len()].clone());
                n /= pools[i].len();
            }
            combo.into_iter().map(Option::unwrap).collect::<Vec<T>>()
        })
    })
}

/// One registered instantiation of a parameterized suite.
#[derive(Clone, Debug)]
pub struct InstantiationInfo {
    pub instantiation_name: String,
    pub test_names: Vec<String>,
}

/// `ParameterizedTestSuiteRegistry`: suites awaiting instantiation plus
/// the instantiations produced from them. Duplicate instantiation names
/// for one suite are an error, as in the original.
#[derive(Default, Debug)]
pub struct ParameterizedTestSuiteRegistry {
    suites: HashMap<String, Vec<String>>, // suite -> base test names
    instantiations: HashMap<String, Vec<InstantiationInfo>>,
}

impl ParameterizedTestSuiteRegistry {
    pub fn new() -> Self { Self::default() }
    pub fn register_suite(&mut self, suite: &str, test_names: Vec<String>) {
        self.suites.insert(suite.to_owned(), test_names);
    }
    /// Instantiate `suite` under `prefix` with `param_count` parameters;
    /// generated names are `prefix/suite.test/index`.
    pub fn instantiate(&mut self, suite: &str, prefix: &str, param_count: usize)
        -> Result<Vec<String>, String>
    {
        let tests = self.suites.get(suite)
            .ok_or_else(|| format!("parameterized suite {suite} not registered"))?;
        let entries = self.instantiations.entry(suite.to_owned()).or_default();
        if entries.iter().any(|e| e.instantiation_name == prefix) {
            return Err(format!("duplicate instantiation {prefix} for {suite}"));
        }
        let mut names = Vec::new();
        for test in tests {
            for i in 0..param_count {
                names.push(format!("{prefix}/{suite}.{test}/{i}"));
            }
        }
        entries.push(InstantiationInfo {
            instantiation_name: prefix.to_owned(),
            test_names: names.clone(),
        });
        Ok(names)
    }
    pub fn instantiation_count(&self, suite: &str) -> usize {
        self.instantiations.get(suite).map_or(0, Vec::len)
    }
    pub fn total_tests(&self) -> usize {
        self.instantiations.values()
            .flat_map(|v| v.iter())
            .map(|e| e.test_names.len())
            .sum()
    }
}

/// `TestNotEmpty`: a parameterized suite with no instantiations or no
/// parameters is a failure in the original; this is the check.
pub fn test_not_empty(suite: &str, param_count: usize) -> Result<(), String> {
    if param_count == 0 {
        Err(format!("parameterized test suite {suite} has no parameters"))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generators() {
        assert_eq!(range_generator(0, 10, 3).collect_vec(), vec![0, 3, 6, 9]);
        assert_eq!(range_generator(5, 0, -2).collect_vec(), vec![5, 3, 1]);
        assert_eq!(bool_generator().collect_vec(), vec![false, true]);
        let product = cartesian_product(vec![values(&[1, 2]), values(&[10, 20])]);
        assert_eq!(product.collect_vec(),
                   vec![vec![1, 10], vec![1, 20], vec![2, 10], vec![2, 20]]);
        let doubled = values(&[1, 2]).convert(|v| v * 2);
        assert_eq!(doubled.collect_vec(), vec![2, 4]);
    }
    #[test]
    fn registry_instantiation() {
        let mut reg = ParameterizedTestSuiteRegistry::new();
        reg.register_suite("Suite", vec!["Works".into()]);
        let names = reg.instantiate("Suite", "Inst", 2).unwrap();
        assert_eq!(names, vec!["Inst/Suite.Works/0", "Inst/Suite.Works/1"]);
        assert!(reg.instantiate("Suite", "Inst", 1).is_err());
        assert!(test_not_empty("Suite", 0).is_err());
    }
}
