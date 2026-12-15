//! Public interface of the wcwidth module: four width functions over char32_t code points.
//! Write-only conversion; unverified (no build per standing orders).

pub const ORIGINAL_PATH: &str = "extern/wcwidth/wcwidth.h";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";


/// C `char32_t`: one Unicode code point.
pub type Char32 = u32;

/// Signature of `mk_wcwidth` / `mk_wcwidth_cjk`.
pub type WcwidthFn = fn(Char32) -> i32;
/// Signature of `mk_wcswidth` / `mk_wcswidth_cjk` (pointer+length in C,
/// a slice plus explicit cap here to mirror the original contract).
pub type WcswidthFn = fn(&[Char32], usize) -> i32;

/// The four entry points declared by the header, as an interface a
/// provider (see the wcwidth.c conversion) can implement.
pub trait MkWcwidth {
    fn mk_wcwidth(ucs: Char32) -> i32;
    fn mk_wcswidth(pwcs: &[Char32], n: usize) -> i32;
    fn mk_wcwidth_cjk(ucs: Char32) -> i32;
    fn mk_wcswidth_cjk(pwcs: &[Char32], n: usize) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Stub;
    impl MkWcwidth for Stub {
        fn mk_wcwidth(_: Char32) -> i32 { 1 }
        fn mk_wcswidth(p: &[Char32], n: usize) -> i32 { n.min(p.len()) as i32 }
        fn mk_wcwidth_cjk(_: Char32) -> i32 { 2 }
        fn mk_wcswidth_cjk(p: &[Char32], n: usize) -> i32 { 2 * n.min(p.len()) as i32 }
    }
    #[test] fn interface_shape() {
        assert_eq!(Stub::mk_wcwidth(0x61), 1);
        assert_eq!(Stub::mk_wcswidth(&[1, 2, 3], 2), 2);
        assert_eq!(Stub::mk_wcwidth_cjk(0x61), 2);
        assert_eq!(Stub::mk_wcswidth_cjk(&[1, 2, 3], 2), 4);
    }
}
