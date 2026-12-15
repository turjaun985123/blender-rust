//! Filepath template: split directory/name editing (trailing-slash
//! and drive-root preservation), browser-button layout decisions.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_filepath.cc";
pub const ORIGINAL_LINES: u32 = 347;
pub const STATUS: &str = "written-partial: RNA string property binding, button drawing";

pub const FILE_MAX: usize = 1024;
pub const FILE_MAXFILE: usize = 256;

fn is_slash(c: char) -> bool {
    c == '/' || c == '\\'
}
fn slash_rstrip(path: &str) -> &str {
    path.trim_end_matches(is_slash)
}
fn is_win32_drive_only(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}
fn truncate(s: &str, max: usize) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if out.len() + c.len_utf8() >= max {
            break;
        }
        out.push(c);
    }
    out
}

/// `path_split_get`: split into (dir, name); returns trailing-slash
/// flag too. Root-only paths keep the original as dir, empty name.
pub fn path_split_get(path: &str) -> (String, String, bool) {
    let path = truncate(path, FILE_MAX);
    let has_trailing_slash = path.chars().last().map(is_slash).unwrap_or(false);
    let stripped = slash_rstrip(&path);
    if has_trailing_slash && (stripped.is_empty() || is_win32_drive_only(stripped)) {
        return (path.clone(), String::new(), true);
    }
    match stripped.rfind(is_slash) {
        Some(idx) => (
            stripped[..=idx].to_string(),
            truncate(&stripped[idx + 1..], FILE_MAXFILE),
            has_trailing_slash,
        ),
        None => (String::new(), truncate(stripped, FILE_MAXFILE), has_trailing_slash),
    }
}

fn path_join(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        return name.to_string();
    }
    if name.is_empty() {
        return dir.to_string();
    }
    if dir.ends_with(is_slash) {
        format!("{dir}{name}")
    } else {
        format!("{dir}/{name}")
    }
}
fn slash_ensure(path: &mut String) {
    if !path.is_empty() && !path.ends_with(is_slash) {
        path.push('/');
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathPart {
    Directory,
    Name,
}

/// Owned by a text field editing one part of the path.
#[derive(Clone, Debug, PartialEq)]
pub struct PathSplitEdit {
    pub ptr_id: usize,
    pub prop_id: usize,
    pub part: PathPart,
    pub text: String,
}
impl PathSplitEdit {
    pub fn new(ptr_id: usize, prop_id: usize, part: PathPart, path: &str) -> Self {
        let (dir, name, _) = path_split_get(path);
        let text = match part {
            PathPart::Name => name,
            PathPart::Directory => {
                let stripped = slash_rstrip(&dir);
                if stripped.is_empty() {
                    dir
                } else {
                    stripped.to_string()
                }
            }
        };
        Self {
            ptr_id,
            prop_id,
            part,
            text,
        }
    }
    pub fn max_length(&self) -> usize {
        match self.part {
            PathPart::Name => FILE_MAXFILE,
            PathPart::Directory => FILE_MAX,
        }
    }
}

/// `path_split_edit_apply`: returns the new full path, or None when
/// the edit is rejected (empty name, or name containing a slash).
pub fn path_split_edit_apply(edit: &PathSplitEdit, current_path: &str) -> Option<String> {
    if edit.part == PathPart::Name && (edit.text.is_empty() || edit.text.contains(is_slash)) {
        return None;
    }
    let (dir, name, has_trailing_slash) = path_split_get(current_path);
    let mut new_path = match edit.part {
        PathPart::Name => path_join(&dir, &edit.text),
        PathPart::Directory => path_join(&edit.text, &name),
    };
    if has_trailing_slash {
        slash_ensure(&mut new_path);
    }
    Some(truncate(&new_path, FILE_MAX))
}

/// `path_split_edit_identity_cmp`.
pub fn path_split_edit_identity_cmp(a: &PathSplitEdit, b: &PathSplitEdit) -> bool {
    a.ptr_id == b.ptr_id && a.prop_id == b.prop_id && a.part == b.part
}

#[derive(Clone, Debug, PartialEq)]
pub struct SplitButton {
    pub edit: PathSplitEdit,
    pub disabled: bool,
    pub no_utf8: bool,
    pub undo: bool,
    pub placeholder: Option<String>,
}

/// `template_filepath_split_button` state.
pub fn template_filepath_split_button(
    ptr_id: usize,
    prop_id: usize,
    part: PathPart,
    path: &str,
    editable: bool,
    is_utf8: bool,
    undo_allowed: bool,
) -> SplitButton {
    SplitButton {
        edit: PathSplitEdit::new(ptr_id, prop_id, part, path),
        disabled: !editable,
        no_utf8: !is_utf8,
        undo: undo_allowed,
        placeholder: None,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem {
    Label(String),
    DirButton(SplitButton),
    SlashSeparator,
    NameButton(SplitButton),
    HiddenPropButton,
    Prop {
        label: Option<String>,
        placeholder: Option<String>,
        no_open_button: bool,
    },
    BrowserOp {
        idname: String,
        icon: String,
        filter_glob: Option<String>,
    },
    Decorator,
}

/// `template_filepath_split_name_buttons`.
pub fn template_filepath_split_name_buttons(
    ptr_id: usize,
    prop_id: usize,
    path: &str,
    label: &str,
    placeholder: Option<&str>,
    editable: bool,
) -> Vec<LayoutItem> {
    let mut items = Vec::new();
    if !label.is_empty() {
        items.push(LayoutItem::Label(label.to_string()));
    }
    let mut dir_but =
        template_filepath_split_button(ptr_id, prop_id, PathPart::Directory, path, editable, true, true);
    if placeholder.is_some() && path.is_empty() {
        dir_but.placeholder = placeholder.map(|s| s.to_string());
    }
    items.push(LayoutItem::DirButton(dir_but));
    items.push(LayoutItem::SlashSeparator);
    items.push(LayoutItem::NameButton(template_filepath_split_button(
        ptr_id,
        prop_id,
        PathPart::Name,
        path,
        editable,
        true,
        true,
    )));
    // Hidden button so the browser operator can find the property.
    items.push(LayoutItem::HiddenPropButton);
    items
}

#[derive(Clone, Debug)]
pub struct TemplatePathData {
    pub ptr_id: usize,
    pub prop_id: usize,
    pub path: String,
    pub ui_name: String,
    pub editable: bool,
    pub filter_glob: Option<String>,
}

/// `template_filepath_buttons`.
pub fn template_filepath_buttons(
    data: &TemplatePathData,
    pathselect_op: Option<&str>,
    text: Option<&str>,
    placeholder: Option<&str>,
    split_name: bool,
    use_property_split: bool,
) -> Vec<LayoutItem> {
    let mut items = Vec::new();
    let mut text = text;
    if use_property_split {
        items.push(LayoutItem::Label(
            text.unwrap_or(&data.ui_name).to_string(),
        ));
        text = Some("");
    }
    if split_name {
        let label = text.unwrap_or(&data.ui_name);
        items.extend(template_filepath_split_name_buttons(
            data.ptr_id,
            data.prop_id,
            &data.path,
            label,
            placeholder,
            data.editable,
        ));
    } else {
        items.push(LayoutItem::Prop {
            label: text.map(|s| s.to_string()),
            placeholder: placeholder.map(|s| s.to_string()),
            no_open_button: true,
        });
    }
    if let Some(op) = pathselect_op {
        items.push(LayoutItem::BrowserOp {
            idname: op.to_string(),
            icon: if data.editable {
                "FILEBROWSER".into()
            } else {
                "FOLDER_REDIRECT".into()
            },
            filter_glob: data.filter_glob.clone(),
        });
    }
    if use_property_split {
        items.push(LayoutItem::Decorator);
    }
    items
}

/// `template_filepath`: choose split vs plain by property subtype
/// (dir-path subtypes split the name off) — decision stand-in.
pub fn template_filepath(
    data: &TemplatePathData,
    pathselect_op: Option<&str>,
    text: Option<&str>,
    placeholder: Option<&str>,
    split_name: bool,
) -> Vec<LayoutItem> {
    template_filepath_buttons(data, pathselect_op, text, placeholder, split_name, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_basic_and_trailing() {
        assert_eq!(
            path_split_get("/home/user/file.blend"),
            ("/home/user/".into(), "file.blend".into(), false)
        );
        assert_eq!(
            path_split_get("/home/user/"),
            ("/home/".into(), "user".into(), true)
        );
        assert_eq!(path_split_get("/"), ("/".into(), "".into(), true));
        assert_eq!(path_split_get("C:\\"), ("C:\\".into(), "".into(), true));
        assert_eq!(
            path_split_get("file.blend"),
            ("".into(), "file.blend".into(), false)
        );
    }
    #[test]
    fn edit_name_preserves_dir_and_slash() {
        let mut edit = PathSplitEdit::new(1, 2, PathPart::Name, "/a/b/");
        assert_eq!(edit.text, "b");
        edit.text = "c".into();
        assert_eq!(
            path_split_edit_apply(&edit, "/a/b/").as_deref(),
            Some("/a/c/")
        );
        edit.text = "".into();
        assert!(path_split_edit_apply(&edit, "/a/b/").is_none());
        edit.text = "x/y".into();
        assert!(path_split_edit_apply(&edit, "/a/b/").is_none());
    }
    #[test]
    fn edit_directory_keeps_name() {
        let mut edit = PathSplitEdit::new(1, 2, PathPart::Directory, "/a/b/file.blend");
        assert_eq!(edit.text, "/a/b");
        edit.text = "/elsewhere".into();
        assert_eq!(
            path_split_edit_apply(&edit, "/a/b/file.blend").as_deref(),
            Some("/elsewhere/file.blend")
        );
    }
    #[test]
    fn identity_cmp() {
        let a = PathSplitEdit::new(1, 2, PathPart::Name, "/a/b");
        let b = PathSplitEdit::new(1, 2, PathPart::Name, "/x/y");
        let c = PathSplitEdit::new(1, 2, PathPart::Directory, "/a/b");
        assert!(path_split_edit_identity_cmp(&a, &b));
        assert!(!path_split_edit_identity_cmp(&a, &c));
    }
    #[test]
    fn buttons_split_and_browser_icon() {
        let data = TemplatePathData {
            ptr_id: 1,
            prop_id: 2,
            path: "/a/b.blend".into(),
            ui_name: "Path".into(),
            editable: false,
            filter_glob: Some("*.blend".into()),
        };
        let items = template_filepath(&data, Some("WM_OT_open"), None, None, true);
        assert!(items.iter().any(|i| matches!(i, LayoutItem::SlashSeparator)));
        assert!(items.iter().any(|i| matches!(
            i,
            LayoutItem::BrowserOp { icon, .. } if icon == "FOLDER_REDIRECT"
        )));
    }
}
