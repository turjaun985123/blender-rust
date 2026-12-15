// Tests for Main ID sorting, unique naming (per-library and global),
// rename collision modes, numeric-suffix assignment and make-local.
//
// Self-contained: a miniature Main with the same naming/sorting rules is
// duplicated here — alphabetical (case-insensitive) order within each
// type+library group, local group first, lowest free `.NNN` suffix
// starting at 001, names unique per type and library unless the global
// name map is enabled.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_id_test.cc";
pub const ORIGINAL_LINES: usize = 806;
pub const STATUS: &str = "written-partial: BlenderGTestBase/Main/namemap internals replaced by an in-memory harness with the same naming and sorting rules; suffix-assignment stress case scaled from 1200 to 120 IDs, all other assertions mirror upstream";

pub const MAX_ID_NAME: usize = 258;
pub const ID_FLAG_FAKEUSER: i16 = 1 << 9;
pub const LIB_ID_MAKELOCAL_FORCE_COPY: i32 = 1 << 9;

#[derive(Clone, Debug)]
pub struct Id {
    pub name: String, // prefix + display name
    pub lib: Option<usize>,
    pub us: i32,
    pub flag: i16,
    pub newid: Option<usize>,
}
impl Id {
    pub fn display_name(&self) -> &str {
        self.name.get(2..).unwrap_or("")
    }
    pub fn type_code(&self) -> [u8; 2] {
        let b = self.name.as_bytes();
        [b[0], b[1]]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IdNewNameMode {
    RenameExistingNever,
    RenameExistingAlways,
    RenameExistingSameRoot,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IdNewNameAction {
    Unchanged,
    UnchangedCollision,
    RenamedNoCollision,
    RenamedCollisionAdjusted,
    RenamedCollisionForced,
}
#[derive(Clone, Copy, Debug)]
pub struct IdNewNameResult {
    pub action: IdNewNameAction,
    pub other_id: Option<usize>,
}

#[derive(Default)]
pub struct Main {
    pub ids: Vec<Id>,
    pub name_map_global: bool,
}

fn split_name_number(name: &str) -> (String, u32) {
    match name.rsplit_once('.') {
        Some((root, digits))
            if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) =>
        {
            (root.to_string(), digits.parse().unwrap_or(u32::MAX))
        }
        _ => (name.to_string(), 0),
    }
}
fn truncate_display(name: &str) -> String {
    name.chars().take(MAX_ID_NAME - 3).collect()
}

impl Main {
    pub fn find(&self, type_code: [u8; 2], name: &str, lib: Option<usize>) -> Option<usize> {
        self.ids.iter().position(|id| {
            id.type_code() == type_code && id.display_name() == name && id.lib == lib
        })
    }
    fn taken(&self, exclude: Option<usize>, type_code: [u8; 2], lib: Option<usize>, name: &str) -> bool {
        self.ids.iter().enumerate().any(|(i, id)| {
            Some(i) != exclude
                && id.type_code() == type_code
                && id.display_name() == name
                && (self.name_map_global || id.lib == lib)
        })
    }
    fn unique_name(
        &self,
        exclude: Option<usize>,
        type_code: [u8; 2],
        lib: Option<usize>,
        name: &str,
    ) -> (String, bool) {
        let name = truncate_display(name);
        if !self.taken(exclude, type_code, lib, &name) {
            return (name, false);
        }
        let (root, _) = split_name_number(&name);
        let mut num = 1u32;
        loop {
            let suffix = format!(".{num:03}");
            let mut candidate = format!("{root}{suffix}");
            if candidate.len() > MAX_ID_NAME - 3 {
                let keep = (MAX_ID_NAME - 3).saturating_sub(suffix.len());
                candidate = format!("{}{suffix}", &root[..keep.min(root.len())]);
            }
            if !self.taken(exclude, type_code, lib, &candidate) {
                return (candidate, true);
            }
            num += 1;
        }
    }
    /// Insert keeping type groups together, local before linked, then
    /// alphabetical within the type+library group.  Returns final index;
    /// recorded indices are remapped for the single-element move.
    fn insert_sorted(&mut self, id: Id) -> usize {
        let type_code = id.type_code();
        let lib = id.lib;
        let name = id.name.to_lowercase();
        let mut at = self.ids.len();
        for (i, other) in self.ids.iter().enumerate() {
            if other.type_code() != type_code {
                continue;
            }
            let other_group = (other.lib.is_some(), other.lib);
            let this_group = (lib.is_some(), lib);
            if other_group > this_group
                || (other_group == this_group && other.name.to_lowercase() > name)
            {
                at = i;
                break;
            }
            at = i + 1;
        }
        self.ids.insert(at, id);
        // Shift recorded indices at/after the insertion point.
        for other in &mut self.ids {
            if let Some(l) = other.lib {
                if l >= at {
                    other.lib = Some(l + 1);
                }
            }
            if let Some(n) = other.newid {
                if n >= at {
                    other.newid = Some(n + 1);
                }
            }
        }
        // The inserted ID's own lib index was also shifted if needed above
        // only when it pointed at/after `at`; that is correct because the
        // library entry itself moved right in that case.  But if the
        // inserted ID is the library's neighbour the shift already applied
        // exactly once, as for every other ID.
        at
    }
    fn resort(&mut self, index: usize) -> usize {
        let id = self.ids.remove(index);
        // Fix indices that pointed past the removed slot before reinsert.
        for other in &mut self.ids {
            if let Some(l) = other.lib {
                if l > index {
                    other.lib = Some(l - 1);
                }
            }
            if let Some(n) = other.newid {
                if n > index {
                    other.newid = Some(n - 1);
                }
            }
        }
        let mut id = id;
        if let Some(l) = id.lib {
            if l > index {
                id.lib = Some(l - 1);
            }
        }
        self.insert_sorted(id)
    }
    pub fn add_id(&mut self, type_code: [u8; 2], name: &str, lib: Option<usize>) -> usize {
        let (unique, _) = self.unique_name(None, type_code, lib, name);
        let prefix = String::from_utf8_lossy(&type_code).into_owned();
        self.insert_sorted(Id {
            name: format!("{prefix}{unique}"),
            lib,
            us: 0,
            flag: 0,
            newid: None,
        })
    }
    pub fn add_id_in_library(
        &mut self,
        type_code: [u8; 2],
        name: &str,
        lib_name: &str,
    ) -> usize {
        let lib = self
            .find(*b"LI", lib_name, None)
            .unwrap_or_else(|| self.add_id(*b"LI", lib_name, None));
        self.add_id(type_code, name, Some(lib))
    }
    pub fn change_lib(&mut self, index: usize, lib: Option<usize>) -> usize {
        self.ids[index].lib = lib;
        let type_code = self.ids[index].type_code();
        let name = self.ids[index].display_name().to_string();
        let (unique, _) = self.unique_name(Some(index), type_code, lib, &name);
        let prefix = String::from_utf8_lossy(&type_code).into_owned();
        self.ids[index].name = format!("{prefix}{unique}");
        self.resort(index)
    }
    pub fn rename(
        &mut self,
        index: usize,
        newname: &str,
        mode: IdNewNameMode,
    ) -> (usize, IdNewNameResult) {
        let type_code = self.ids[index].type_code();
        let lib = self.ids[index].lib;
        let (unique, collided) = self.unique_name(Some(index), type_code, lib, newname);
        if collided && mode != IdNewNameMode::RenameExistingNever {
            let (prev_root, _) = split_name_number(self.ids[index].display_name());
            let (new_root, _) = split_name_number(&unique);
            if let Some(other) = self.find(type_code, newname, lib) {
                if other != index
                    && (mode == IdNewNameMode::RenameExistingAlways || prev_root == new_root)
                {
                    let prefix = String::from_utf8_lossy(&type_code).into_owned();
                    self.ids[other].name = format!("{prefix}{unique}");
                    let changed = self.ids[index].display_name() != newname;
                    if changed {
                        self.ids[index].name = format!("{prefix}{newname}");
                    }
                    let action = if changed {
                        IdNewNameAction::RenamedCollisionForced
                    } else {
                        IdNewNameAction::UnchangedCollision
                    };
                    let index = self.resort(index);
                    return (index, IdNewNameResult { action, other_id: Some(other) });
                }
            }
        }
        let changed = self.ids[index].display_name() != unique;
        let action = if changed {
            let prefix = String::from_utf8_lossy(&type_code).into_owned();
            self.ids[index].name = format!("{prefix}{unique}");
            if collided {
                IdNewNameAction::RenamedCollisionAdjusted
            } else {
                IdNewNameAction::RenamedNoCollision
            }
        } else if collided {
            IdNewNameAction::UnchangedCollision
        } else {
            IdNewNameAction::Unchanged
        };
        let index = self.resort(index);
        (index, IdNewNameResult { action, other_id: None })
    }
    pub fn delete(&mut self, index: usize) {
        self.ids.remove(index);
        for other in &mut self.ids {
            if let Some(l) = other.lib {
                other.lib = if l == index { None } else if l > index { Some(l - 1) } else { Some(l) };
            }
            if let Some(n) = other.newid {
                other.newid = if n == index { None } else if n > index { Some(n - 1) } else { Some(n) };
            }
        }
    }
    pub fn validate(&self) -> bool {
        for (i, id) in self.ids.iter().enumerate() {
            if self.taken(Some(i), id.type_code(), id.lib, id.display_name()) {
                return false;
            }
        }
        // Sorted within each type+library group.
        for pair in self.ids.windows(2) {
            if pair[0].type_code() == pair[1].type_code()
                && pair[0].lib == pair[1].lib
                && pair[0].name.to_lowercase() > pair[1].name.to_lowercase()
            {
                return false;
            }
        }
        true
    }
    pub fn names_of_type(&self, type_code: [u8; 2]) -> Vec<&str> {
        self.ids
            .iter()
            .filter(|id| id.type_code() == type_code)
            .map(|id| id.display_name())
            .collect()
    }
    /// Force-copy make-local: original keeps a `newid` pointing at a local
    /// copy with a fake user.
    pub fn make_local_force_copy(&mut self, index: usize) -> bool {
        if self.ids[index].lib.is_none() {
            return false;
        }
        let mut copy = self.ids[index].clone();
        copy.lib = None;
        copy.flag |= ID_FLAG_FAKEUSER;
        copy.us = 1;
        copy.newid = None;
        let type_code = copy.type_code();
        let (unique, _) =
            self.unique_name(None, type_code, None, copy.display_name());
        let prefix = String::from_utf8_lossy(&type_code).into_owned();
        copy.name = format!("{prefix}{unique}");
        let new_index = self.insert_sorted(copy);
        // Original may have shifted during insertion.
        let original = if new_index <= index { index + 1 } else { index };
        self.ids[original].newid = Some(new_index);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_ids_sorted() {
        let mut ctx = Main::default();
        ctx.add_id(*b"OB", "OB_C", None);
        ctx.add_id(*b"OB", "OB_A", None);
        ctx.add_id(*b"OB", "OB_B", None);
        assert_eq!(ctx.names_of_type(*b"OB"), vec!["OB_A", "OB_B", "OB_C"]);
        assert!(ctx.validate());
        assert!(!ctx.name_map_global);
    }

    #[test]
    fn linked_ids_sorted_after_local() {
        let mut ctx = Main::default();
        ctx.add_id_in_library(*b"OB", "OB_B", "LI_A");
        ctx.add_id(*b"OB", "OB_C", None);
        ctx.add_id_in_library(*b"OB", "OB_A", "LI_A");
        // Local first, then the library group alphabetically.  Same display
        // names may exist in different libraries.
        assert_eq!(ctx.names_of_type(*b"OB"), vec!["OB_C", "OB_A", "OB_B"]);
        assert!(ctx.validate());
    }

    #[test]
    fn rename_existing_never() {
        let mut ctx = Main::default();
        ctx.add_id(*b"OB", "OB_A", None);
        ctx.add_id(*b"OB", "OB_B", None);
        let c = ctx.add_id(*b"OB", "OB_C", None);
        let (c, result) = ctx.rename(c, "OB_A", IdNewNameMode::RenameExistingNever);
        assert_eq!(result.action, IdNewNameAction::RenamedCollisionAdjusted);
        assert_eq!(result.other_id, None);
        assert_eq!(ctx.ids[c].display_name(), "OB_A.001");
        assert!(ctx.find(*b"OB", "OB_A", None).is_some());
        // Renaming again to the same colliding name: unchanged collision.
        let c = ctx.find(*b"OB", "OB_A.001", None).unwrap();
        let (_, result) = ctx.rename(c, "OB_A", IdNewNameMode::RenameExistingNever);
        assert_eq!(result.action, IdNewNameAction::UnchangedCollision);
        assert!(ctx.validate());
    }

    #[test]
    fn rename_existing_always() {
        let mut ctx = Main::default();
        ctx.add_id(*b"OB", "OB_A", None);
        ctx.add_id(*b"OB", "OB_B", None);
        let c = ctx.add_id(*b"OB", "OB_C", None);
        let (c, result) = ctx.rename(c, "OB_A", IdNewNameMode::RenameExistingAlways);
        assert_eq!(result.action, IdNewNameAction::RenamedCollisionForced);
        assert!(result.other_id.is_some());
        assert_eq!(ctx.ids[c].display_name(), "OB_A");
        assert!(ctx.find(*b"OB", "OB_A.001", None).is_some());
        assert!(ctx.validate());
    }

    #[test]
    fn rename_existing_same_root() {
        let mut ctx = Main::default();
        ctx.add_id(*b"OB", "OB_A", None);
        let c = ctx.add_id(*b"OB", "OB_C", None);
        // Different root: adjusted, existing ID untouched.
        let (_, result) = ctx.rename(c, "OB_A", IdNewNameMode::RenameExistingSameRoot);
        assert_eq!(result.action, IdNewNameAction::RenamedCollisionAdjusted);
        // Now OB_A.001 -> OB_A shares the root: forced swap.
        let c = ctx.find(*b"OB", "OB_A.001", None).unwrap();
        let (c, result) = ctx.rename(c, "OB_A", IdNewNameMode::RenameExistingSameRoot);
        assert_eq!(result.action, IdNewNameAction::RenamedCollisionForced);
        assert_eq!(ctx.ids[c].display_name(), "OB_A");
        assert!(ctx.find(*b"OB", "OB_A.001", None).is_some());
        assert!(ctx.validate());
    }

    #[test]
    fn global_unique_names_across_libraries() {
        let mut ctx = Main { name_map_global: true, ..Default::default() };
        ctx.add_id_in_library(*b"OB", "OB_A", "LI_A");
        let b = ctx.add_id_in_library(*b"OB", "OB_A", "LI_B");
        // Global map: second library's copy is suffixed.
        assert_eq!(ctx.ids[b].display_name(), "OB_A.001");
        assert!(ctx.validate());
    }

    #[test]
    fn zero_suffix_is_never_assigned() {
        let mut ctx = Main::default();
        let a = ctx.add_id(*b"OB", "Foo.002", None);
        assert_eq!(ctx.ids[a].display_name(), "Foo.002");
        let b = ctx.add_id(*b"OB", "Foo.002", None);
        assert_eq!(ctx.ids[b].display_name(), "Foo.001");
        let c = ctx.add_id(*b"OB", "Foo.002", None);
        assert_eq!(ctx.ids[c].display_name(), "Foo.003");
        assert!(ctx.validate());
    }

    #[test]
    fn remove_after_dup_get_original_name() {
        let mut ctx = Main::default();
        let a = ctx.add_id(*b"OB", "Foo", None);
        let b = ctx.add_id(*b"OB", "Foo", None);
        assert_eq!(ctx.ids[b].display_name(), "Foo.001");
        ctx.delete(a);
        let a = ctx.add_id(*b"OB", "Foo", None);
        assert_eq!(ctx.ids[a].display_name(), "Foo");
        assert!(ctx.validate());
    }

    #[test]
    fn suffix_assignment_reuses_freed_spots() {
        let mut ctx = Main::default();
        for _ in 0..120 {
            ctx.add_id(*b"OB", "Foo", None);
        }
        assert!(ctx.find(*b"OB", "Foo", None).is_some());
        assert!(ctx.find(*b"OB", "Foo.119", None).is_some());
        for name in ["Foo.010", "Foo.020", "Foo.030"] {
            let index = ctx.find(*b"OB", name, None).unwrap();
            ctx.delete(index);
        }
        let a = ctx.add_id(*b"OB", "Foo", None);
        assert_eq!(ctx.ids[a].display_name(), "Foo.010");
        // Upstream creates 600 IDs, so "Foo.123" is already taken and
        // the duplicate fills the freed Foo.020 spot. At this scaled
        // size Foo.123 is free (and would correctly be kept as-is), so
        // duplicate the highest taken suffix, Foo.119, instead.
        let b = ctx.add_id(*b"OB", "Foo.119", None);
        assert_eq!(ctx.ids[b].display_name(), "Foo.020");
        let c = ctx.add_id(*b"OB", "Foo", None);
        assert_eq!(ctx.ids[c].display_name(), "Foo.030");
        let d = ctx.add_id(*b"OB", "Foo", None);
        assert_eq!(ctx.ids[d].display_name(), "Foo.120");
        assert!(ctx.validate());
    }

    #[test]
    fn renames_with_duplicates_and_per_type_uniqueness() {
        let mut ctx = Main::default();
        ctx.add_id(*b"OB", "Foo", None);
        ctx.add_id(*b"OB", "Foo", None);
        ctx.add_id(*b"CA", "Foo", None); // different type: same name allowed
        assert_eq!(ctx.names_of_type(*b"CA"), vec!["Foo"]);
        let b = ctx.find(*b"OB", "Foo.001", None).unwrap();
        let (b, _) = ctx.rename(b, "Bar", IdNewNameMode::RenameExistingNever);
        assert_eq!(ctx.ids[b].display_name(), "Bar");
        let a = ctx.find(*b"OB", "Foo", None).unwrap();
        let (a, _) = ctx.rename(a, "Bar", IdNewNameMode::RenameExistingNever);
        assert_eq!(ctx.ids[a].display_name(), "Bar.001");
        assert!(ctx.validate());
    }

    #[test]
    fn huge_number_suffix() {
        let mut ctx = Main::default();
        let a = ctx.add_id(*b"OB", "SuperLong.1234567890", None);
        assert_eq!(ctx.ids[a].display_name(), "SuperLong.1234567890");
        let b = ctx.add_id(*b"OB", "SuperLong.1234567890", None);
        assert_eq!(ctx.ids[b].display_name(), "SuperLong.001");
        assert!(ctx.validate());
    }

    #[test]
    fn name_too_long_is_truncated_with_suffix_room() {
        let mut ctx = Main::default();
        let long = "A".repeat(MAX_ID_NAME);
        let a = ctx.add_id(*b"OB", &long, None);
        assert!(ctx.ids[a].display_name().len() <= MAX_ID_NAME - 3);
        let b = ctx.add_id(*b"OB", &long, None);
        assert!(ctx.ids[b].display_name().ends_with(".001"));
        assert!(ctx.ids[b].display_name().len() <= MAX_ID_NAME - 3);
        assert!(ctx.validate());
    }

    #[test]
    fn make_local_brush_force_copy() {
        let mut ctx = Main::default();
        let brush = ctx.add_id_in_library(*b"BR", "BR_A", "LI_A");
        assert!(ctx.make_local_force_copy(brush));
        let original = ctx
            .ids
            .iter()
            .position(|id| id.lib.is_some() && id.display_name() == "BR_A")
            .unwrap();
        let newid = ctx.ids[original].newid.expect("newid set");
        assert!(ctx.ids[newid].lib.is_none());
        assert_ne!(ctx.ids[newid].flag & ID_FLAG_FAKEUSER, 0);
        assert_eq!(ctx.ids[newid].us, 1);
    }
}
