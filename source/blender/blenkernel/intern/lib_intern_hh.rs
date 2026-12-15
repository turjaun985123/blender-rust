//! Internal declarations shared by the library-ID implementation files.
//!
//! The upstream header only declares two editor callback slots and one
//! helper that makes a copied data-block fully local.  In Rust the callback
//! slots become an explicit registry value (no mutable globals), and the
//! helper operates on a minimal local `Id` record.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_intern.hh";
pub const ORIGINAL_LINES: usize = 27;
pub const STATUS: &str = "written";

/// Tag bits needed here, verified against `DNA_ID.h`.
pub mod tag {
    pub const EXTERN: i32 = 1 << 0;
    pub const INDIRECT: i32 = 1 << 1;
}
/// Flag bits needed here, verified against `DNA_ID.h`.
pub mod flag {
    pub const INDIRECT_WEAK_LINK: i16 = 1 << 11;
    pub const LINKED_AND_PACKED: i16 = 1 << 15;
}

/// Minimal data-block header: name includes the two-character type prefix,
/// `lib` is the owning library name when linked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Id {
    pub name: String,
    pub lib: Option<String>,
    pub flag: i16,
    pub tag: i32,
    pub us: i32,
}

impl Id {
    pub fn new(name: &str, lib: Option<&str>) -> Self {
        Self { name: name.to_string(), lib: lib.map(str::to_string), ..Self::default() }
    }
    pub fn is_linked(&self) -> bool {
        self.lib.is_some()
    }
    pub fn is_packed(&self) -> bool {
        self.is_linked() && self.flag & flag::LINKED_AND_PACKED != 0
    }
}

/// Placeholder for `Main`: only identity matters for the declarations here.
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub filepath: String,
    pub is_locked_for_linking: bool,
}

/// Callback invoked before an ID disappears so editors can drop references.
/// Receives the ID name (with type prefix).
pub type FreeNotifierReferenceCb = fn(&str);
/// Callback invoked with `(old_name, new_name)` pairs; `None` means unassign.
pub type RemapEditorIdReferenceCb = fn(&[(String, Option<String>)]);

/// The two upstream global callback slots, as an owned registry.
#[derive(Clone, Copy, Default)]
pub struct LibInternCallbacks {
    pub free_notifier_reference_cb: Option<FreeNotifierReferenceCb>,
    pub remap_editor_id_reference_cb: Option<RemapEditorIdReferenceCb>,
}

impl LibInternCallbacks {
    pub fn notify_free(&self, id: &Id) {
        if let Some(cb) = self.free_notifier_reference_cb {
            cb(&id.name);
        }
    }
    pub fn notify_remap_to_none(&self, id: &Id) {
        if let Some(cb) = self.remap_editor_id_reference_cb {
            cb(&[(id.name.clone(), None)]);
        }
    }
}

/// Ensure a freshly copied ID is fully local: drop its library, clear the
/// direct/indirect linked tags and the weak-link flag.  `flags` mirrors the
/// `LIB_ID_MAKELOCAL_*` set; bit 18 (`LIB_ID_MAKELOCAL_LINKEDPACKED_KEEP`)
/// keeps a packed linked copy linked, matching the make-local rules.
pub fn lib_id_copy_ensure_local(_bmain: &mut Main, old_id: &Id, new_id: &mut Id, flags: i32) {
    const LINKEDPACKED_KEEP: i32 = 1 << 18;
    if old_id.is_packed() && flags & LINKEDPACKED_KEEP != 0 {
        return;
    }
    new_id.lib = None;
    new_id.tag &= !(tag::EXTERN | tag::INDIRECT);
    new_id.flag &= !flag::INDIRECT_WEAK_LINK;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_becomes_local() {
        let old = Id::new("OBCube", Some("//lib.blend"));
        let mut new = old.clone();
        new.tag = tag::EXTERN;
        new.flag = flag::INDIRECT_WEAK_LINK;
        lib_id_copy_ensure_local(&mut Main::default(), &old, &mut new, 0);
        assert!(!new.is_linked());
        assert_eq!(new.tag, 0);
        assert_eq!(new.flag, 0);
    }
    #[test]
    fn packed_copy_can_stay_linked() {
        let mut old = Id::new("OBCube", Some("//lib.blend"));
        old.flag = flag::LINKED_AND_PACKED;
        let mut new = old.clone();
        lib_id_copy_ensure_local(&mut Main::default(), &old, &mut new, 1 << 18);
        assert!(new.is_linked());
    }
}
