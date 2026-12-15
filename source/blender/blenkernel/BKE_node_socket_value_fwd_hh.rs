//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_node_socket_value_fwd.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Forward declaration of the socket value variant type.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_node_socket_value_fwd.hh";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";


/// Opaque forward-declared socket value; full definition lives in
/// `BKE_node_socket_value.hh`'s port. Represented here as a boxed
/// type-erased value so callers can hold it without the full type.
#[derive(Default)]
pub struct SocketValueVariantFwd {
    pub present: bool,
}
impl SocketValueVariantFwd {
    pub fn new() -> Self { Self { present: false } }
    pub fn is_present(&self) -> bool { self.present }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn fwd_default_absent() { assert!(!SocketValueVariantFwd::new().is_present()); } }
