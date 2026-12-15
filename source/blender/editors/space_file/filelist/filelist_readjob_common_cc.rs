//! Rust equivalent of Blender `filelist_readjob_common.cc`: shared worker
//! logic for directory/library/asset read jobs — path checking, recursive
//! directory walking, library group/datablock entries, font folders.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/filelist/filelist_readjob_common.cc";
pub const ORIGINAL_LINES: u32 = 883;
pub const STATUS: &str = "written-partial: blendhandle/indexer file IO, Windows registry font lookup and thumbnail cache omitted; path/entry logic over stand-ins";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InternEntry {
    pub name: String,
    pub relpath: String,
    pub typeflag: u32,
    pub blentype: i32,
    pub size: u64,
    pub mtime: i64,
    pub is_local_id: bool,
}

pub const FILE_TYPE_DIR: u32 = 1 << 30;
pub const FILE_TYPE_BLENDERLIB: u32 = 1 << 31;
pub const FILE_TYPE_BLENDER: u32 = 1 << 2;
pub const FILE_TYPE_FTFONT: u32 = 1 << 7;

/// Options for listing a .blend library's contents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListLibOptions(pub u32);
impl ListLibOptions {
    pub const NONE: Self = Self(0);
    pub const ADD_PARENT: Self = Self(1 << 0);
    pub const ASSETS_ONLY: Self = Self(1 << 1);
    pub const READ_GROUPS: Self = Self(1 << 2);
    pub fn contains(self, o: Self) -> bool {
        self.0 & o.0 == o.0
    }
}
impl std::ops::BitOr for ListLibOptions {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// ID group name -> two-letter ID code (subset; 0 = unknown).
pub fn groupname_to_code(group: &str) -> i32 {
    let name = group.split('/').next().unwrap_or(group);
    let code: &[u8; 2] = match name {
        "Object" => b"OB",
        "Mesh" => b"ME",
        "Material" => b"MA",
        "Texture" => b"TE",
        "Image" => b"IM",
        "Scene" => b"SC",
        "Camera" => b"CA",
        "Light" => b"LA",
        "World" => b"WO",
        "Collection" => b"GR",
        "Action" => b"AC",
        "NodeTree" => b"NT",
        "Brush" => b"BR",
        "Font" | "VectorFont" => b"VF",
        "Sound" => b"SO",
        "Text" => b"TX",
        "Armature" => b"AR",
        "Curve" => b"CU",
        "Lattice" => b"LT",
        "Key" => b"KE",
        "Library" => b"LI",
        "MovieClip" => b"MC",
        "Mask" => b"MS",
        "PaintCurve" => b"PC",
        "Palette" => b"PL",
        "ParticleSettings" => b"PA",
        "GreasePencil" => b"GD",
        "WorkSpace" => b"WS",
        "Screen" => b"SR",
        "WindowManager" => b"WM",
        "Volume" => b"VO",
        "Hair" => b"HA",
        "PointCloud" => b"PT",
        _ => return 0,
    };
    ((code[0] as i32) << 8) | code[1] as i32
}

/// Join the job's current relative directory with a file name.
pub fn current_relpath_append(current_relpath: &str, filename: &str) -> String {
    if current_relpath.is_empty() {
        filename.to_string()
    } else {
        format!("{}/{}", current_relpath.trim_end_matches('/'), filename)
    }
}

pub fn filelist_checkdir_return_always_valid(_dir: &str) -> bool {
    true
}

/// Walk `dir` up until an existing ancestor (per `exists`) or the root.
pub fn parent_dir_until_exists_or_default_root(
    dir: &str,
    exists: impl Fn(&str) -> bool,
) -> String {
    let mut cur = dir.trim_end_matches('/').to_string();
    loop {
        if cur.is_empty() {
            return "/".to_string();
        }
        if exists(&cur) {
            return cur;
        }
        match cur.rfind('/') {
            Some(0) | None => return "/".to_string(),
            Some(i) => cur.truncate(i),
        }
    }
}

/// Validate a directory path, adjusting to an existing ancestor if needed.
/// Returns (valid, possibly-adjusted path).
pub fn filelist_checkdir_dir(dir: &str, exists: impl Fn(&str) -> bool) -> (bool, String) {
    if exists(dir) {
        (true, dir.to_string())
    } else {
        (false, parent_dir_until_exists_or_default_root(dir, exists))
    }
}

/// Validate a library path: valid when the .blend part exists; the group
/// suffix after `.blend/` is preserved.
pub fn filelist_checkdir_lib(dir: &str, exists: impl Fn(&str) -> bool) -> (bool, String) {
    if let Some(pos) = dir.to_lowercase().find(".blend/") {
        let (file, group) = dir.split_at(pos + 6);
        if exists(file) {
            return (true, dir.to_string());
        }
        let adjusted = parent_dir_until_exists_or_default_root(file, exists);
        return (false, format!("{adjusted}{group}"));
    }
    filelist_checkdir_dir(dir, exists)
}

#[derive(Clone, Debug, Default)]
pub struct ReadJob {
    pub dir: String,
    pub entries: Vec<InternEntry>,
    pub cancelled: bool,
    pub needs_update: bool,
}

impl ReadJob {
    pub fn append_entries(&mut self, new_entries: Vec<InternEntry>) -> bool {
        if self.cancelled {
            return false;
        }
        self.entries.extend(new_entries);
        self.needs_update = true;
        true
    }
}

/// A directory queued for recursive scanning.
#[derive(Clone, Debug)]
pub struct TodoDir {
    pub path: String,
    pub relpath: String,
    pub depth: i32,
}

/// Should recursion descend into this entry? Bounded by `max_recursion`
/// (negative = unlimited) and never into `.`/`..`.
pub fn should_recurse_into_entry(max_recursion: i32, depth: i32, entry: &InternEntry) -> bool {
    if entry.name == "." || entry.name == ".." {
        return false;
    }
    if entry.typeflag & FILE_TYPE_DIR == 0 {
        return false;
    }
    max_recursion < 0 || depth < max_recursion
}

/// Recursive directory walk over a supplied tree model:
/// `list(path) -> entries`. Blend files are also descended into as
/// libraries when `do_lib` is set (their groups come from `lib_groups`).
pub fn filelist_readjob_recursive_dir_add_items(
    job: &mut ReadJob,
    root: &str,
    max_recursion: i32,
    do_lib: bool,
    list: &dyn Fn(&str) -> Vec<InternEntry>,
    lib_groups: &dyn Fn(&str) -> Vec<String>,
) {
    let mut stack = vec![TodoDir { path: root.to_string(), relpath: String::new(), depth: 0 }];
    while let Some(todo) = stack.pop() {
        if job.cancelled {
            break;
        }
        for mut entry in list(&todo.path) {
            if job.cancelled {
                break;
            }
            entry.relpath = current_relpath_append(&todo.relpath, &entry.name);
            let descend = should_recurse_into_entry(max_recursion, todo.depth, &entry);
            let is_blend = entry.typeflag & FILE_TYPE_BLENDER != 0;
            job.entries.push(entry.clone());
            if descend {
                stack.push(TodoDir {
                    path: format!("{}/{}", todo.path.trim_end_matches('/'), entry.name),
                    relpath: entry.relpath.clone(),
                    depth: todo.depth + 1,
                });
            } else if do_lib && is_blend {
                for group in lib_groups(&entry.name) {
                    job.entries.push(InternEntry {
                        name: group.clone(),
                        relpath: format!("{}/{group}", entry.relpath),
                        typeflag: FILE_TYPE_DIR | FILE_TYPE_BLENDERLIB,
                        blentype: groupname_to_code(&group),
                        ..Default::default()
                    });
                }
            }
        }
    }
    job.needs_update = true;
}

/// Entry for one library group (e.g. "Object") inside a .blend file.
pub fn list_lib_group_create(group_name: &str) -> InternEntry {
    InternEntry {
        name: group_name.to_string(),
        relpath: group_name.to_string(),
        typeflag: FILE_TYPE_DIR | FILE_TYPE_BLENDERLIB,
        blentype: groupname_to_code(group_name),
        ..Default::default()
    }
}

pub fn list_lib_add_datablock(
    entries: &mut Vec<InternEntry>,
    group: &str,
    name: &str,
    is_asset: bool,
    options: ListLibOptions,
) {
    if options.contains(ListLibOptions::ASSETS_ONLY) && !is_asset {
        return;
    }
    entries.push(InternEntry {
        name: name.to_string(),
        relpath: format!("{group}/{name}"),
        blentype: groupname_to_code(group),
        ..Default::default()
    });
}

/// System font directories per platform (registry lookup on Windows is
/// represented by the well-known Fonts folder).
pub fn user_font_directories(os: &str, home: &str) -> Vec<String> {
    match os {
        "windows" => vec!["C:/Windows/Fonts".to_string()],
        "macos" => vec![
            "/Library/Fonts".to_string(),
            format!("{home}/Library/Fonts"),
        ],
        _ => vec![
            "/usr/share/fonts".to_string(),
            format!("{home}/.fonts"),
            format!("{home}/.local/share/fonts"),
        ],
    }
}

pub fn add_userfonts(entries: &mut Vec<InternEntry>, os: &str, home: &str) -> usize {
    let dirs = user_font_directories(os, home);
    let count = dirs.len();
    for dir in dirs {
        entries.push(InternEntry {
            name: dir.clone(),
            relpath: dir,
            typeflag: FILE_TYPE_DIR | FILE_TYPE_FTFONT,
            ..Default::default()
        });
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn group_codes() {
        assert_eq!(groupname_to_code("Object"), 0x4f42);
        assert_eq!(groupname_to_code("Material/Steel"), 0x4d41);
        assert_eq!(groupname_to_code("Nope"), 0);
    }
    #[test]
    fn checkdir_adjusts() {
        let exists = |p: &str| p == "/a" || p == "/";
        assert_eq!(filelist_checkdir_dir("/a/b/c", exists), (false, "/a".into()));
        assert_eq!(filelist_checkdir_dir("/a", exists), (true, "/a".into()));
        let (ok, path) = filelist_checkdir_lib("/a/x.blend/Object", |p| p == "/a/x.blend");
        assert!(ok && path.ends_with("Object"));
    }
    #[test]
    fn recursion_bounds() {
        let dir = InternEntry {
            name: "sub".into(),
            typeflag: FILE_TYPE_DIR,
            ..Default::default()
        };
        assert!(should_recurse_into_entry(2, 1, &dir));
        assert!(!should_recurse_into_entry(2, 2, &dir));
        assert!(should_recurse_into_entry(-1, 99, &dir));
    }
    #[test]
    fn recursive_walk_and_lib_groups() {
        let list = |path: &str| -> Vec<InternEntry> {
            if path == "/root" {
                vec![
                    InternEntry { name: "a.blend".into(), typeflag: FILE_TYPE_BLENDER, ..Default::default() },
                    InternEntry { name: "sub".into(), typeflag: FILE_TYPE_DIR, ..Default::default() },
                ]
            } else {
                vec![InternEntry { name: "leaf.txt".into(), ..Default::default() }]
            }
        };
        let mut job = ReadJob::default();
        filelist_readjob_recursive_dir_add_items(
            &mut job,
            "/root",
            3,
            true,
            &list,
            &|_| vec!["Object".to_string()],
        );
        let rel: Vec<_> = job.entries.iter().map(|e| e.relpath.as_str()).collect();
        assert!(rel.contains(&"a.blend/Object"));
        assert!(rel.contains(&"sub/leaf.txt"));
    }
    #[test]
    fn assets_only_filter() {
        let mut entries = Vec::new();
        list_lib_add_datablock(&mut entries, "Object", "Cube", false, ListLibOptions::ASSETS_ONLY);
        list_lib_add_datablock(&mut entries, "Object", "Chair", true, ListLibOptions::ASSETS_ONLY);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "Chair");
    }
}
