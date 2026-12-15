//! RNA array properties: fixed/dynamic, 1-D and 3-D, access/assignment error rules.
pub const ORIGINAL_PATH: &str = "tests/python/rna_array.py";
pub const ORIGINAL_LINES: u32 = 297;
pub const STATUS: &str = "written-partial: bpy.data.test RNA arrays replaced by typed stand-in arrays with same error rules";
#[derive(Clone, Debug, PartialEq)]
pub enum Value { Float(f64), Int(i64), Bool(bool), Str(String) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Float, Int, Bool }
#[derive(Clone, Debug, PartialEq)]
pub enum RnaError { IndexError, ValueError, TypeError }

/// One RNA array property. Fixed arrays keep their size; dynamic arrays
/// may resize but never to empty.
#[derive(Clone, Debug)]
pub struct RnaArray { pub kind: Kind, pub dynamic: bool, pub items: Vec<Value> }
impl RnaArray {
    pub fn new(kind: Kind, dynamic: bool, items: Vec<Value>) -> Self {
        Self { kind, dynamic, items }
    }
    fn coerce(&self, value: &Value) -> Result<Value, RnaError> {
        match (self.kind, value) {
            (Kind::Float, Value::Float(f)) => Ok(Value::Float(*f)),
            (Kind::Float, Value::Int(i)) => Ok(Value::Float(*i as f64)), // int as float ok
            (Kind::Int, Value::Int(i)) => Ok(Value::Int(*i)),
            (Kind::Bool, Value::Bool(b)) => Ok(Value::Bool(*b)),
            // float as int, string items, float as bool: TypeError
            _ => Err(RnaError::TypeError),
        }
    }
    pub fn assign_array(&mut self, values: &[Value]) -> Result<(), RnaError> {
        if values.is_empty() { return Err(RnaError::ValueError); }
        if !self.dynamic && values.len() != self.items.len() {
            return Err(RnaError::ValueError);
        }
        let coerced: Result<Vec<Value>, _> =
            values.iter().map(|v| self.coerce(v)).collect();
        self.items = coerced?;
        Ok(())
    }
    pub fn get(&self, index: i64) -> Result<Value, RnaError> {
        let idx = if index < 0 { self.items.len() as i64 + index } else { index };
        if idx < 0 || idx as usize >= self.items.len() {
            return Err(RnaError::IndexError);
        }
        Ok(self.items[idx as usize].clone())
    }
    pub fn slice(&self, start: usize, end: usize) -> Vec<Value> {
        self.items[start..end].to_vec()
    }
    pub fn assign_item(&mut self, index: usize, value: Value)
        -> Result<(), RnaError> {
        if index >= self.items.len() { return Err(RnaError::IndexError); }
        self.items[index] = self.coerce(&value)?;
        Ok(())
    }
    pub fn to_list(&self) -> Vec<Value> { self.items.clone() }
}

/// 3-D array property ([3][4][5] in the original), nested RnaArrays.
#[derive(Clone, Debug)]
pub struct RnaMArray { pub kind: Kind, pub dynamic: bool,
    pub dims: [usize; 3], pub data: Vec<Value> } // flattened, row-major
impl RnaMArray {
    pub fn new(kind: Kind, dynamic: bool, dims: [usize; 3],
               fill: impl Fn(usize) -> Value) -> Self {
        let count = dims[0] * dims[1] * dims[2];
        Self { kind, dynamic, dims, data: (0..count).map(fill).collect() }
    }
    fn check_value(&self, value: &Value) -> Result<Value, RnaError> {
        RnaArray::new(self.kind, self.dynamic, vec![]).coerce(value)
    }
    /// Whole-array assignment from nested lists (flattened by caller with
    /// shape); wrong shape at any level is ValueError.
    pub fn assign_array(&mut self, shape: [usize; 3], values: &[Value])
        -> Result<(), RnaError> {
        if values.is_empty() { return Err(RnaError::ValueError); }
        if shape != self.dims { return Err(RnaError::ValueError); }
        let coerced: Result<Vec<Value>, _> =
            values.iter().map(|v| self.check_value(v)).collect();
        self.data = coerced?;
        Ok(())
    }
    pub fn assign_subarray(&mut self, i: usize, values: &[Value])
        -> Result<(), RnaError> {
        let sub = self.dims[1] * self.dims[2];
        if values.len() != sub { return Err(RnaError::ValueError); }
        for (offset, value) in values.iter().enumerate() {
            self.data[i * sub + offset] = self.check_value(value)?;
        }
        Ok(())
    }
    pub fn subarray(&self, i: usize) -> Vec<Value> {
        let sub = self.dims[1] * self.dims[2];
        self.data[i * sub..(i + 1) * sub].to_vec()
    }
    pub fn get(&self, i: usize, j: usize, k: usize) -> Value {
        self.data[(i * self.dims[1] + j) * self.dims[2] + k].clone()
    }
}

/// bpy.data.test stand-in: farr/iarr/barr, fdarr/idarr/bdarr,
/// fmarr/imarr/bmarr, fdmarr/idmarr/bdmarr.
pub struct TestData {
    pub farr: RnaArray, pub iarr: RnaArray, pub barr: RnaArray,
    pub fdarr: RnaArray, pub idarr: RnaArray, pub bdarr: RnaArray,
    pub fmarr: RnaMArray, pub imarr: RnaMArray, pub bmarr: RnaMArray,
    pub fdmarr: RnaMArray, pub idmarr: RnaMArray, pub bdmarr: RnaMArray,
}
impl TestData {
    pub fn set_up() -> Self {
        let f = |v: f64| Value::Float(v);
        let i = |v: i64| Value::Int(v);
        let b = |v: bool| Value::Bool(v);
        Self {
            farr: RnaArray::new(Kind::Float, false, vec![f(1.0), f(2.0), f(3.0)]),
            iarr: RnaArray::new(Kind::Int, false, vec![i(7), i(8), i(9)]),
            barr: RnaArray::new(Kind::Bool, false, vec![b(false), b(true), b(false)]),
            fdarr: RnaArray::new(Kind::Float, true, vec![f(0.0)]),
            idarr: RnaArray::new(Kind::Int, true, vec![i(0)]),
            bdarr: RnaArray::new(Kind::Bool, true, vec![b(false)]),
            fmarr: RnaMArray::new(Kind::Float, false, [3, 4, 5], |n| f(n as f64)),
            imarr: RnaMArray::new(Kind::Int, false, [3, 4, 5], |n| i(n as i64)),
            bmarr: RnaMArray::new(Kind::Bool, false, [3, 4, 5], |n| b(n % 2 == 0)),
            fdmarr: RnaMArray::new(Kind::Float, true, [3, 4, 5], |n| f(n as f64)),
            idmarr: RnaMArray::new(Kind::Int, true, [3, 4, 5], |n| i(n as i64)),
            bdmarr: RnaMArray::new(Kind::Bool, true, [3, 4, 5], |n| b(n % 2 == 0)),
        }
    }
}
// Deterministic stand-ins for random.randint(-1000, 1000) based helpers.
pub fn rand_int(seed: u64) -> i64 { (seed.wrapping_mul(2654435761) % 2001) as i64 - 1000 }
pub fn rand_float(seed: u64) -> f64 { rand_int(seed) as f64 }
pub fn rand_bool(seed: u64) -> bool { seed % 2 == 1 }
pub fn make_random_array(len: usize, kind: Kind, seed: u64) -> Vec<Value> {
    (0..len).map(|n| match kind {
        Kind::Float => Value::Float(rand_float(seed + n as u64)),
        Kind::Int => Value::Int(rand_int(seed + n as u64)),
        Kind::Bool => Value::Bool(rand_bool(seed + n as u64)),
    }).collect()
}
pub fn make_random_3d_array(dims: [usize; 3], kind: Kind, seed: u64) -> Vec<Value> {
    make_random_array(dims[0] * dims[1] * dims[2], kind, seed)
}
pub fn prop_to_list(arr: &RnaArray) -> Vec<Value> { arr.to_list() }
pub fn suite() -> Vec<&'static str> { vec!["TestArray", "TestMArray"] }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_access() {
        let test = TestData::set_up();
        let rvals = [vec![Value::Float(1.0), Value::Float(2.0), Value::Float(3.0)],
                     vec![Value::Int(7), Value::Int(8), Value::Int(9)],
                     vec![Value::Bool(false), Value::Bool(true), Value::Bool(false)]];
        for (arr, rval) in [&test.farr, &test.iarr, &test.barr].iter().zip(&rvals) {
            assert_eq!(&prop_to_list(arr), rval);
            assert_eq!(&arr.slice(0, 3), rval);
            assert_eq!(arr.slice(1, 2), rval[1..2]);
            assert_eq!(arr.get(-1).unwrap(), arr.get(2).unwrap());
            assert_eq!(arr.get(-2).unwrap(), arr.get(1).unwrap());
            assert_eq!(arr.get(-3).unwrap(), arr.get(0).unwrap());
        }
    }
    #[test] fn test_access_fail() {
        let test = TestData::set_up();
        for arr in [&test.farr, &test.iarr, &test.barr] {
            assert_eq!(arr.get(4), Err(RnaError::IndexError));
        }
    }
    #[test] fn test_assign_array() {
        let mut test = TestData::set_up();
        // should accept int as float
        test.farr.assign_array(&[Value::Int(1), Value::Int(2), Value::Int(3)])
            .unwrap();
        assert_eq!(test.farr.items[0], Value::Float(1.0));
    }
    #[test] fn test_assign_array_fail() {
        let mut test = TestData::set_up();
        for arr in [&mut test.farr, &mut test.iarr, &mut test.barr] {
            assert_eq!(arr.assign_array(&[]), Err(RnaError::ValueError));
        }
        assert_eq!(test.farr.assign_array(
            &[Value::Float(1.0), Value::Float(2.0), Value::Str("3.0".into())]),
            Err(RnaError::TypeError));
        assert_eq!(test.iarr.assign_array(
            &[Value::Str("1".into()), Value::Int(2), Value::Int(3)]),
            Err(RnaError::TypeError));
        assert_eq!(test.barr.assign_array(
            &[Value::Bool(true), Value::Float(0.123), Value::Bool(false)]),
            Err(RnaError::TypeError));
        // shouldn't accept float as int
        assert_eq!(test.iarr.assign_array(
            &[Value::Int(1), Value::Int(2), Value::Float(3.0)]),
            Err(RnaError::TypeError));
        // non-dynamic arrays cannot change size
        assert_eq!(test.iarr.assign_array(&[Value::Int(1), Value::Int(2)]),
                   Err(RnaError::ValueError));
        assert_eq!(test.barr.assign_array(&[Value::Bool(true), Value::Bool(false)]),
                   Err(RnaError::ValueError));
    }
    #[test] fn test_assign_item_and_fail() {
        let mut test = TestData::set_up();
        for i in 0..3 {
            let val = rand_int(i as u64 + 1);
            test.iarr.assign_item(i, Value::Int(val)).unwrap();
            assert_eq!(test.iarr.get(i as i64).unwrap(), Value::Int(val));
            // float prop should accept also int
            test.farr.assign_item(i, Value::Int(val)).unwrap();
            assert_eq!(test.farr.get(i as i64).unwrap(), Value::Float(val as f64));
        }
        for arr in [&mut test.farr, &mut test.iarr, &mut test.barr] {
            assert_eq!(arr.assign_item(4, Value::Float(1.0)),
                       Err(RnaError::IndexError));
        }
        // not testing bool because bool allows not only (True|False)
        for arr in [&mut test.farr, &mut test.iarr] {
            assert_eq!(arr.assign_item(1, Value::Str("123".into())),
                       Err(RnaError::TypeError));
        }
    }
    #[test] fn test_dynamic_assign_array_and_fail() {
        let mut test = TestData::set_up();
        for length in 1..64 {
            let rval = make_random_array(length, Kind::Float, length as u64);
            test.fdarr.assign_array(&rval).unwrap();
            assert_eq!(prop_to_list(&test.fdarr), rval);
            let rval = make_random_array(length, Kind::Int, length as u64);
            test.idarr.assign_array(&rval).unwrap();
            assert_eq!(prop_to_list(&test.idarr), rval);
            let rval = make_random_array(length, Kind::Bool, length as u64);
            test.bdarr.assign_array(&rval).unwrap();
            assert_eq!(prop_to_list(&test.bdarr), rval);
        }
        for arr in [&mut test.fdarr, &mut test.idarr, &mut test.bdarr] {
            assert_eq!(arr.assign_array(&[]), Err(RnaError::ValueError));
        }
    }
    #[test] fn test_marray_assign_and_fail() {
        let mut test = TestData::set_up();
        let rval = make_random_3d_array([3, 4, 5], Kind::Float, 7);
        test.fmarr.assign_array([3, 4, 5], &rval).unwrap();
        assert_eq!(test.fmarr.data, rval);
        assert_eq!(test.fmarr.assign_array([3, 4, 5], &[]),
                   Err(RnaError::ValueError));
        // invalid sizes at each nesting level
        assert_eq!(test.fmarr.assign_array([2, 4, 5], &rval),
                   Err(RnaError::ValueError));
        assert_eq!(test.fmarr.assign_array([3, 3, 5], &rval),
                   Err(RnaError::ValueError));
        assert_eq!(test.fmarr.assign_array([3, 4, 4], &rval),
                   Err(RnaError::ValueError));
    }
    #[test] fn test_marray_assign_item_and_fail() {
        let mut test = TestData::set_up();
        let sub = make_random_array(20, Kind::Int, 3);
        test.imarr.assign_subarray(1, &sub).unwrap();
        assert_eq!(test.imarr.subarray(1), sub);
        assert_eq!(test.imarr.get(1, 0, 0), sub[0]);
        // wrong-size subarrays
        assert_eq!(test.imarr.assign_subarray(0, &sub[..19]),
                   Err(RnaError::ValueError));
        assert_eq!(test.imarr.assign_subarray(0, &make_random_array(25, Kind::Int, 1)),
                   Err(RnaError::ValueError));
    }
    #[test] fn test_marray_dynamic_and_access() {
        let mut test = TestData::set_up();
        for (arr, kind) in [(&mut test.fdmarr, Kind::Float),
                            (&mut test.idmarr, Kind::Int),
                            (&mut test.bdmarr, Kind::Bool)] {
            let rval = make_random_3d_array([3, 4, 5], kind, 11);
            arr.assign_array([3, 4, 5], &rval).unwrap();
            assert_eq!(arr.data, rval);
            assert_eq!(arr.get(2, 3, 4), rval[59]);
        }
        assert_eq!(suite(), vec!["TestArray", "TestMArray"]);
    }
}
