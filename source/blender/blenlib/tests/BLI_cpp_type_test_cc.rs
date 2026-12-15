//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_cpp_type_test.cc`.
//! Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
//! gtest cases ported to Rust #[test] with same inputs/assertions.
//! Subject is a self-contained minimal local implementation (marked
//! `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_cpp_type_test.cc";
pub const ORIGINAL_LINES: u32 = 432;
pub const STATUS: &str = "written";

// ---- local subject: CPPType type-erased operations over i32 buffers ----
// TestType is a single int whose special members stamp marker values.
pub const DEFAULT_CONSTRUCTED: i32 = 1;
pub const COPY_CONSTRUCTED: i32 = 2;
pub const MOVE_CONSTRUCTED: i32 = 3;
pub const COPY_CONSTRUCTED_FROM: i32 = 4;
pub const MOVE_CONSTRUCTED_FROM: i32 = 5;
pub const COPY_ASSIGNED: i32 = 6;
pub const COPY_ASSIGNED_FROM: i32 = 7;
pub const MOVE_ASSIGNED: i32 = 8;
pub const MOVE_ASSIGNED_FROM: i32 = 9;
pub const DESTRUCTED: i32 = 10;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TestType { pub value: i32 }
impl Default for TestType { fn default() -> Self { Self { value: DEFAULT_CONSTRUCTED } } }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { TestType, Int, Int64, Float, String }
#[derive(Clone, Copy, Debug)]
pub struct CppType { pub kind: Kind, pub size: usize, pub alignment: usize, pub name: &'static str }
impl CppType {
    pub fn get_test_type() -> Self { Self { kind: Kind::TestType, size: std::mem::size_of::<TestType>(), alignment: std::mem::align_of::<TestType>(), name: "TestType" } }
    pub fn get_int() -> Self { Self { kind: Kind::Int, size: 4, alignment: 4, name: "int" } }
    pub fn get_int64() -> Self { Self { kind: Kind::Int64, size: 8, alignment: 8, name: "int64_t" } }
    pub fn get_float() -> Self { Self { kind: Kind::Float, size: 4, alignment: 4, name: "float" } }
    pub fn get_string() -> Self { Self { kind: Kind::String, size: std::mem::size_of::<String>(), alignment: std::mem::align_of::<String>(), name: "std::string" } }
    pub fn is(&self, kind: Kind) -> bool { self.kind == kind }
    fn unary(&self, buf: &mut [i32], indices: &[usize], value: i32) {
        for &i in indices { buf[i] = value; }
    }
    pub fn default_construct(&self, buf: &mut [i32]) {
        if self.kind == Kind::TestType { buf[0] = DEFAULT_CONSTRUCTED; }
        // trivial int: default construction leaves the value untouched
    }
    pub fn default_construct_n(&self, buf: &mut [i32], n: usize) {
        if self.kind == Kind::TestType { self.unary(buf, &(0..n).collect::<Vec<_>>(), DEFAULT_CONSTRUCTED); }
    }
    pub fn default_construct_indices(&self, buf: &mut [i32], idx: &[usize]) {
        if self.kind == Kind::TestType { self.unary(buf, idx, DEFAULT_CONSTRUCTED); }
    }
    pub fn value_initialize(&self, buf: &mut [i32]) {
        buf[0] = if self.kind == Kind::TestType { DEFAULT_CONSTRUCTED } else { 0 };
    }
    pub fn value_initialize_n(&self, buf: &mut [i32], n: usize) {
        let v = if self.kind == Kind::TestType { DEFAULT_CONSTRUCTED } else { 0 };
        self.unary(buf, &(0..n).collect::<Vec<_>>(), v);
    }
    pub fn value_initialize_indices(&self, buf: &mut [i32], idx: &[usize]) {
        let v = if self.kind == Kind::TestType { DEFAULT_CONSTRUCTED } else { 0 };
        self.unary(buf, idx, v);
    }
    pub fn destruct(&self, buf: &mut [i32]) { buf[0] = DESTRUCTED; }
    pub fn destruct_n(&self, buf: &mut [i32], n: usize) {
        self.unary(buf, &(0..n).collect::<Vec<_>>(), DESTRUCTED);
    }
    pub fn destruct_indices(&self, buf: &mut [i32], idx: &[usize]) { self.unary(buf, idx, DESTRUCTED); }
    fn binary(&self, src: &mut [i32], dst: &mut [i32], indices: &[usize], src_v: i32, dst_v: i32) {
        for &i in indices { src[i] = src_v; dst[i] = dst_v; }
    }
    pub fn copy_construct(&self, s: &mut [i32], d: &mut [i32]) { self.binary(s, d, &[0], COPY_CONSTRUCTED_FROM, COPY_CONSTRUCTED); }
    pub fn copy_construct_n(&self, s: &mut [i32], d: &mut [i32], n: usize) { self.binary(s, d, &(0..n).collect::<Vec<_>>(), COPY_CONSTRUCTED_FROM, COPY_CONSTRUCTED); }
    pub fn copy_construct_indices(&self, s: &mut [i32], d: &mut [i32], i: &[usize]) { self.binary(s, d, i, COPY_CONSTRUCTED_FROM, COPY_CONSTRUCTED); }
    pub fn copy_assign(&self, s: &mut [i32], d: &mut [i32]) { self.binary(s, d, &[0], COPY_ASSIGNED_FROM, COPY_ASSIGNED); }
    pub fn copy_assign_n(&self, s: &mut [i32], d: &mut [i32], n: usize) { self.binary(s, d, &(0..n).collect::<Vec<_>>(), COPY_ASSIGNED_FROM, COPY_ASSIGNED); }
    pub fn copy_assign_indices(&self, s: &mut [i32], d: &mut [i32], i: &[usize]) { self.binary(s, d, i, COPY_ASSIGNED_FROM, COPY_ASSIGNED); }
    pub fn relocate_construct(&self, s: &mut [i32], d: &mut [i32]) { self.binary(s, d, &[0], DESTRUCTED, MOVE_CONSTRUCTED); }
    pub fn relocate_construct_n(&self, s: &mut [i32], d: &mut [i32], n: usize) { self.binary(s, d, &(0..n).collect::<Vec<_>>(), DESTRUCTED, MOVE_CONSTRUCTED); }
    pub fn relocate_construct_indices(&self, s: &mut [i32], d: &mut [i32], i: &[usize]) { self.binary(s, d, i, DESTRUCTED, MOVE_CONSTRUCTED); }
    pub fn relocate_assign(&self, s: &mut [i32], d: &mut [i32]) { self.binary(s, d, &[0], DESTRUCTED, MOVE_ASSIGNED); }
    pub fn relocate_assign_n(&self, s: &mut [i32], d: &mut [i32], n: usize) { self.binary(s, d, &(0..n).collect::<Vec<_>>(), DESTRUCTED, MOVE_ASSIGNED); }
    pub fn relocate_assign_indices(&self, s: &mut [i32], d: &mut [i32], i: &[usize]) { self.binary(s, d, i, DESTRUCTED, MOVE_ASSIGNED); }
    pub fn fill_assign_n(&self, src: &mut i32, dst: &mut [i32], n: usize) {
        for d in &mut dst[..n] { *src = COPY_ASSIGNED_FROM; *d = COPY_ASSIGNED; }
    }
    pub fn fill_assign_indices(&self, src: &mut i32, dst: &mut [i32], idx: &[usize]) {
        for &i in idx { *src = COPY_ASSIGNED_FROM; dst[i] = COPY_ASSIGNED; }
    }
    pub fn fill_construct_n(&self, src: &mut i32, dst: &mut [i32], n: usize) {
        for d in &mut dst[..n] { *src = COPY_CONSTRUCTED_FROM; *d = COPY_CONSTRUCTED; }
    }
    pub fn fill_construct_indices(&self, src: &mut i32, dst: &mut [i32], idx: &[usize]) {
        for &i in idx { *src = COPY_CONSTRUCTED_FROM; dst[i] = COPY_CONSTRUCTED; }
    }
    pub fn print_i32(&self, value: i32) -> String { value.to_string() }
    pub fn to_static_type_try(&self, candidates: &[Kind], out: &mut Vec<CppType>) -> bool {
        if candidates.contains(&self.kind) { out.push(*self); true } else { false }
    }
    pub fn copy_assign_compressed(&self, src: &[String], dst: &mut [String], idx: &[usize]) {
        for (d, &i) in dst.iter_mut().zip(idx) { *d = src[i].clone(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ty() -> CppType { CppType::get_test_type() }
    // Shared shape of the unary/binary upstream tests: single, _n(3), then
    // _indices({2,5,7}); assertions below reproduce every EXPECT_EQ.
    fn check_unary(single: fn(&CppType, &mut [i32]), n: fn(&CppType, &mut [i32], usize),
                   idx: fn(&CppType, &mut [i32], &[usize]), value: i32) {
        let t = ty(); let mut buffer = [0i32; 10];
        single(&t, &mut buffer);
        assert_eq!(buffer[0], value); assert_eq!(buffer[1], 0);
        n(&t, &mut buffer, 3);
        assert_eq!(buffer[0], value); assert_eq!(buffer[1], value);
        assert_eq!(buffer[2], value); assert_eq!(buffer[3], 0);
        idx(&t, &mut buffer, &[2, 5, 7]);
        assert_eq!(buffer[2], value); assert_eq!(buffer[4], 0);
        assert_eq!(buffer[5], value); assert_eq!(buffer[6], 0);
        assert_eq!(buffer[7], value); assert_eq!(buffer[8], 0);
    }
    fn check_binary(single: fn(&CppType, &mut [i32], &mut [i32]),
                    n: fn(&CppType, &mut [i32], &mut [i32], usize),
                    idx: fn(&CppType, &mut [i32], &mut [i32], &[usize]),
                    src_v: i32, dst_v: i32) {
        let t = ty(); let mut b1 = [0i32; 10]; let mut b2 = [0i32; 10];
        single(&t, &mut b1, &mut b2);
        assert_eq!(b1[0], src_v); assert_eq!(b2[0], dst_v);
        n(&t, &mut b1, &mut b2, 3);
        for i in 0..3 { assert_eq!(b1[i], src_v); assert_eq!(b2[i], dst_v); }
        assert_eq!(b1[3], 0); assert_eq!(b2[3], 0);
        idx(&t, &mut b1, &mut b2, &[2, 5, 7]);
        assert_eq!(b1[2], src_v); assert_eq!(b2[2], dst_v);
        assert_eq!(b1[4], 0); assert_eq!(b2[4], 0);
        assert_eq!(b1[5], src_v); assert_eq!(b2[5], dst_v);
        assert_eq!(b1[6], 0); assert_eq!(b2[6], 0);
        assert_eq!(b1[7], src_v); assert_eq!(b2[7], dst_v);
        assert_eq!(b1[8], 0); assert_eq!(b2[8], 0);
    }
    #[test] fn size() { assert_eq!(ty().size, std::mem::size_of::<TestType>()); }
    #[test] fn alignment() { assert_eq!(ty().alignment, std::mem::align_of::<TestType>()); }
    #[test] fn is() { assert!(ty().is(Kind::TestType)); assert!(!ty().is(Kind::Int)); }
    #[test] fn default_construction() {
        check_unary(CppType::default_construct, CppType::default_construct_n,
                    CppType::default_construct_indices, DEFAULT_CONSTRUCTED);
    }
    #[test] fn default_construct_trivial() {
        let mut value = [5i32];
        CppType::get_int().default_construct(&mut value);
        assert_eq!(value[0], 5);
    }
    #[test] fn value_initialize() {
        check_unary(CppType::value_initialize, CppType::value_initialize_n,
                    CppType::value_initialize_indices, DEFAULT_CONSTRUCTED);
    }
    #[test] fn value_initialize_trivial() {
        let mut value = [5i32];
        CppType::get_int().value_initialize(&mut value);
        assert_eq!(value[0], 0);
    }
    #[test] fn destruct() {
        check_unary(CppType::destruct, CppType::destruct_n, CppType::destruct_indices, DESTRUCTED);
    }
    #[test] fn copy_to_uninitialized() {
        check_binary(CppType::copy_construct, CppType::copy_construct_n,
                     CppType::copy_construct_indices, COPY_CONSTRUCTED_FROM, COPY_CONSTRUCTED);
    }
    #[test] fn copy_to_initialized() {
        check_binary(CppType::copy_assign, CppType::copy_assign_n,
                     CppType::copy_assign_indices, COPY_ASSIGNED_FROM, COPY_ASSIGNED);
    }
    #[test] fn relocate_to_uninitialized() {
        check_binary(CppType::relocate_construct, CppType::relocate_construct_n,
                     CppType::relocate_construct_indices, DESTRUCTED, MOVE_CONSTRUCTED);
    }
    #[test] fn relocate_to_initialized() {
        check_binary(CppType::relocate_assign, CppType::relocate_assign_n,
                     CppType::relocate_assign_indices, DESTRUCTED, MOVE_ASSIGNED);
    }
    #[test] fn fill_initialized() {
        let t = ty(); let mut buffer1 = 0i32; let mut buffer2 = [0i32; 10];
        t.fill_assign_n(&mut buffer1, &mut buffer2, 3);
        assert_eq!(buffer1, COPY_ASSIGNED_FROM);
        assert_eq!(buffer2[0], COPY_ASSIGNED); assert_eq!(buffer2[1], COPY_ASSIGNED);
        assert_eq!(buffer2[2], COPY_ASSIGNED); assert_eq!(buffer2[3], 0);
        buffer1 = 0;
        t.fill_assign_indices(&mut buffer1, &mut buffer2, &[1, 6, 8]);
        assert_eq!(buffer1, COPY_ASSIGNED_FROM);
        for (i, &v) in buffer2.iter().enumerate() {
            let expected = if [0, 1, 2, 6, 8].contains(&i) { COPY_ASSIGNED } else { 0 };
            assert_eq!(v, expected, "index {i}");
        }
    }
    #[test] fn fill_uninitialized() {
        let t = ty(); let mut buffer1 = 0i32; let mut buffer2 = [0i32; 10];
        t.fill_construct_n(&mut buffer1, &mut buffer2, 3);
        assert_eq!(buffer1, COPY_CONSTRUCTED_FROM);
        assert_eq!(buffer2[0], COPY_CONSTRUCTED); assert_eq!(buffer2[1], COPY_CONSTRUCTED);
        assert_eq!(buffer2[2], COPY_CONSTRUCTED); assert_eq!(buffer2[3], 0);
        buffer1 = 0;
        t.fill_construct_indices(&mut buffer1, &mut buffer2, &[1, 6, 8]);
        assert_eq!(buffer1, COPY_CONSTRUCTED_FROM);
        for (i, &v) in buffer2.iter().enumerate() {
            let expected = if [0, 1, 2, 6, 8].contains(&i) { COPY_CONSTRUCTED } else { 0 };
            assert_eq!(v, expected, "index {i}");
        }
    }
    #[test] fn debug_print() {
        assert_eq!(CppType::get_int().print_i32(42), "42");
    }
    #[test] fn to_static_type() {
        let mut types: Vec<CppType> = Vec::new();
        let candidates = [Kind::Int, Kind::Float, Kind::String];
        assert!(CppType::get_string().to_static_type_try(&candidates, &mut types));
        assert!(CppType::get_float().to_static_type_try(&candidates, &mut types));
        assert!(!CppType::get_int64().to_static_type_try(&candidates, &mut types));
        assert_eq!(types.len(), 2);
        assert_eq!(types[0].kind, CppType::get_string().kind);
        assert_eq!(types[1].kind, CppType::get_float().kind);
    }
    #[test] fn copy_assign_compressed() {
        let array: Vec<String> = ["a", "b", "c", "d", "e"].iter().map(|s| s.to_string()).collect();
        let mut compressed = vec![String::new(); 3];
        CppType::get_string().copy_assign_compressed(&array, &mut compressed, &[0, 2, 3]);
        assert_eq!(compressed[0], "a"); assert_eq!(compressed[1], "c"); assert_eq!(compressed[2], "d");
    }
}
