//! Custom asset-library list item and active-library settings layout.
//!
//! The original builds `ui::Layout` rows directly and reads/writes RNA
//! properties. Here the library definition is a stand-in value, the
//! layout is returned as ordered [`LayoutAction`]s (with active /
//! enabled / red-alert state), and renaming is an RNA write action.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/asset/intern/custom_asset_library_list_ui.cc";
pub const ORIGINAL_LINES: u32 = 181;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetLibraryType {
    Essentials,
    Custom,
    Project,
    ExtensionRepo,
}
impl AssetLibraryType {
    /// Source string of the translated enum name
    /// (`rna_enum_asset_library_type_items`).
    pub fn enum_name(self) -> &'static str {
        match self {
            Self::Essentials => "Essentials",
            Self::Custom => "Custom",
            Self::Project => "Project",
            Self::ExtensionRepo => "Extension Repository",
        }
    }
}

/// `ASSET_LIBRARY_*` flags on `UserAssetLibrary::flag`.
pub mod library_flag {
    pub const USE_REMOTE_URL: u32 = 1 << 0;
    pub const USE_AUTH_TOKEN: u32 = 1 << 1;
    pub const PROJECT_DEFINED: u32 = 1 << 2;
}
/// `USER_EXTENSION_REPO_FLAG_*` flags.
pub mod repo_flag {
    pub const USE_ACCESS_TOKEN: u32 = 1 << 0;
    pub const USE_ACCESS_TOKEN_ASSET_LIBRARIES: u32 = 1 << 1;
}

/// Stand-in for `UserAssetLibrary` (fields this file reads).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UserAssetLibrary {
    pub name: String,
    pub path: String,
    pub flag: u32,
    pub remote_url: String,   // empty = unset (`remote_url[0]`)
    pub extension_id: String, // empty = not extension-defined
    pub auth_token: Option<String>,
    pub invalid_uuid: Option<String>,
}
impl UserAssetLibrary {
    pub fn uses_remote_url(&self) -> bool {
        self.flag & library_flag::USE_REMOTE_URL != 0
    }
    pub fn uses_auth_token(&self) -> bool {
        self.flag & library_flag::USE_AUTH_TOKEN != 0
    }
    pub fn is_project_defined(&self) -> bool {
        self.flag & library_flag::PROJECT_DEFINED != 0
    }
}

/// Stand-in for `bUserExtensionRepo`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UserExtensionRepo {
    pub name: String,
    pub flag: u32,
    pub access_token: Option<String>,
}
impl UserExtensionRepo {
    pub fn token_for_asset_libraries(&self) -> bool {
        self.flag & repo_flag::USE_ACCESS_TOKEN_ASSET_LIBRARIES != 0
    }
    pub fn uses_access_token(&self) -> bool {
        self.flag & repo_flag::USE_ACCESS_TOKEN != 0
    }
}

/// Stand-in for `AnyAssetLibraryDefinition`.
#[derive(Clone, Debug, PartialEq)]
pub struct AnyAssetLibraryDefinition {
    pub library_type: AssetLibraryType,
    pub user_library: Option<UserAssetLibrary>,
    pub extension_repo: Option<UserExtensionRepo>,
}
impl AnyAssetLibraryDefinition {
    pub fn is_extension_repo(&self) -> bool {
        self.extension_repo.is_some()
    }
}

/// Global/preference state the layout reads (`G.f`, `U`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AssetLibraryUiContext {
    pub internet_allowed: bool, // G_FLAG_INTERNET_ALLOW
    pub experimental_remote_libraries: bool,
}

/// One element of the settings layout, in draw order.
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutAction {
    Property {
        rna_struct: &'static str,
        property: &'static str,
        label: Option<&'static str>, // None = property's own label
        icon: &'static str,
        active: bool,
        enabled: bool,
        red_alert: bool,
        in_advanced_panel: bool,
        in_authentication_column: bool,
    },
    Label {
        text: &'static str,
        icon: &'static str,
        red_alert: bool,
        centered: bool,
        multiline_rows: Option<u32>,
    },
    AdvancedPanel {
        use_property_split: bool,
    },
    /// "Regenerate UUID" button: clears `invalid_uuid` when pressed.
    RegenerateUuidButton {
        label: &'static str,
    },
}

fn property(
    rna_struct: &'static str,
    property: &'static str,
    label: Option<&'static str>,
    icon: &'static str,
) -> LayoutAction {
    LayoutAction::Property {
        rna_struct,
        property,
        label,
        icon,
        active: true,
        enabled: true,
        red_alert: false,
        in_advanced_panel: false,
        in_authentication_column: false,
    }
}
fn mark_auth(action: &mut LayoutAction, enabled: bool, red_alert: bool) {
    if let LayoutAction::Property {
        enabled: e,
        red_alert: r,
        in_advanced_panel,
        in_authentication_column,
        ..
    } = action
    {
        *e = enabled;
        *r = red_alert;
        *in_advanced_panel = true;
        *in_authentication_column = true;
    }
}

/// `AssetLibraryListItemCommon`: label + index of one list entry.
#[derive(Clone, Debug, PartialEq)]
pub struct AssetLibraryListItemCommon {
    pub library: AnyAssetLibraryDefinition,
    pub index_in_list: i32,
    label: String,
}
impl AssetLibraryListItemCommon {
    pub fn new(library: AnyAssetLibraryDefinition, index_in_list: i32) -> Self {
        // User name wins, then extension repo name, else enum name.
        let label = if let Some(user) = &library.user_library {
            user.name.clone()
        } else if let Some(repo) = &library.extension_repo {
            repo.name.clone()
        } else {
            library.library_type.enum_name().to_string()
        };
        Self { library, index_in_list, label }
    }
    pub fn label(&self) -> &str {
        &self.label
    }
    pub fn supports_renaming(&self) -> bool {
        self.library.user_library.is_some()
    }
    /// Rename via RNA (`name` set + update); `None` without a user
    /// library (original dereferences it, guarded by the tree view).
    pub fn rename(&self, new_name: &str) -> Option<RenameAction> {
        self.library.user_library.as_ref().map(|_| RenameAction {
            rna_struct: "UserAssetLibrary",
            property: "name",
            new_name: new_name.to_string(),
            call_update: true,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RenameAction {
    pub rna_struct: &'static str,
    pub property: &'static str,
    pub new_name: String,
    pub call_update: bool,
}

/// `draw_active_library_settings`. `repo_for_library` is the result of
/// `BKE_preferences_extension_asset_library_repo_get`.
pub fn draw_active_library_settings(
    ctx: &AssetLibraryUiContext,
    library: &AnyAssetLibraryDefinition,
    repo_for_library: Option<&UserExtensionRepo>,
) -> Vec<LayoutAction> {
    let mut out = Vec::new();
    if library.library_type == AssetLibraryType::Essentials {
        let mut a = property(
            "PreferencesAssetLibraries",
            "use_online_essentials",
            Some("Include Online Essentials"),
            "NONE",
        );
        if let LayoutAction::Property { active, .. } = &mut a {
            *active = ctx.internet_allowed; // greyed when offline
        }
        out.push(a);
    }
    let Some(user) = &library.user_library else { return out };

    if user.uses_remote_url() {
        if ctx.experimental_remote_libraries {
            // URL defined by the extension: disabled, red while empty.
            let mut a = property("UserAssetLibrary", "remote_url", Some(""), "INTERNET");
            if let LayoutAction::Property { enabled, red_alert, .. } = &mut a {
                *red_alert = user.remote_url.is_empty();
                *enabled = user.extension_id.is_empty();
            }
            out.push(a);
        }
        out.push(property(
            "UserAssetLibrary",
            "import_method",
            Some("Import Method"),
            "NONE",
        ));
        if user.is_project_defined() {
            return out; // no auth UI for project remote libraries yet
        }
        out.push(LayoutAction::AdvancedPanel { use_property_split: true });
        match repo_for_library {
            Some(repo) if repo.token_for_asset_libraries() => {
                out.push(LayoutAction::Label {
                    text: "Defined by the extension repository",
                    icon: "STATUS_INFO",
                    red_alert: false,
                    centered: true,
                    multiline_rows: None,
                });
                // Repository token shown read-only (column disabled).
                let mut t = property("UserExtensionRepo", "use_access_token", None, "NONE");
                mark_auth(&mut t, false, false);
                out.push(t);
                if repo.uses_access_token() {
                    let icon = if repo.access_token.is_some() { "LOCKED" } else { "UNLOCKED" };
                    let mut s =
                        property("UserExtensionRepo", "access_token", Some("Secret"), icon);
                    mark_auth(&mut s, false, false);
                    out.push(s);
                }
            }
            _ => {
                let mut t = property("UserAssetLibrary", "use_auth_token", None, "NONE");
                mark_auth(&mut t, true, false);
                out.push(t);
                if user.uses_auth_token() {
                    let icon = if user.auth_token.is_some() { "LOCKED" } else { "UNLOCKED" };
                    let mut s =
                        property("UserAssetLibrary", "auth_token", Some("Secret"), icon);
                    mark_auth(&mut s, true, user.auth_token.is_none());
                    out.push(s);
                }
            }
        }
    } else {
        if user.invalid_uuid.is_some() {
            out.push(LayoutAction::Label {
                text: "Asset Library has an invalid identifier (invalid UUID). \
                       Either manually edit the configuration file or regenerate it here.",
                icon: "ERROR",
                red_alert: true,
                centered: false,
                multiline_rows: Some(7),
            });
            out.push(LayoutAction::RegenerateUuidButton { label: "Regenerate UUID" });
        }
        out.push(property("UserAssetLibrary", "path", None, "NONE"));
        out.push(property(
            "UserAssetLibrary",
            "import_method",
            Some("Import Method"),
            "NONE",
        ));
        out.push(property("UserAssetLibrary", "use_relative_path", None, "NONE"));
    }
    out
}

/// Effect of pressing "Regenerate UUID".
pub fn regenerate_uuid(library: &mut UserAssetLibrary) {
    library.invalid_uuid = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn user_lib(flag: u32) -> AnyAssetLibraryDefinition {
        AnyAssetLibraryDefinition {
            library_type: AssetLibraryType::Custom,
            user_library: Some(UserAssetLibrary {
                name: "Mine".into(),
                flag,
                ..Default::default()
            }),
            extension_repo: None,
        }
    }
    #[test]
    fn label_precedence_and_renaming() {
        let item = AssetLibraryListItemCommon::new(user_lib(0), 2);
        assert_eq!(item.label(), "Mine");
        assert!(item.supports_renaming());
        assert_eq!(item.rename("New").unwrap().new_name, "New");
        let ess = AnyAssetLibraryDefinition {
            library_type: AssetLibraryType::Essentials,
            user_library: None,
            extension_repo: None,
        };
        let item = AssetLibraryListItemCommon::new(ess, 0);
        assert_eq!(item.label(), "Essentials");
        assert!(!item.supports_renaming() && item.rename("X").is_none());
    }
    #[test]
    fn local_layout_with_invalid_uuid() {
        let mut lib = user_lib(0);
        lib.user_library.as_mut().unwrap().invalid_uuid = Some("bad".into());
        let a = draw_active_library_settings(&AssetLibraryUiContext::default(), &lib, None);
        assert!(matches!(a[0], LayoutAction::Label { red_alert: true, .. }));
        assert!(matches!(a[1], LayoutAction::RegenerateUuidButton { .. }));
        assert_eq!(a.len(), 5);
    }
    #[test]
    fn remote_project_stops_before_auth() {
        let lib = user_lib(library_flag::USE_REMOTE_URL | library_flag::PROJECT_DEFINED);
        let ctx = AssetLibraryUiContext {
            internet_allowed: true,
            experimental_remote_libraries: true,
        };
        let a = draw_active_library_settings(&ctx, &lib, None);
        assert_eq!(a.len(), 2);
        assert!(matches!(
            a[0],
            LayoutAction::Property { property: "remote_url", red_alert: true, .. }
        ));
    }
    #[test]
    fn essentials_row_follows_internet_flag() {
        let lib = AnyAssetLibraryDefinition {
            library_type: AssetLibraryType::Essentials,
            user_library: None,
            extension_repo: None,
        };
        let a = draw_active_library_settings(&AssetLibraryUiContext::default(), &lib, None);
        assert!(matches!(
            a[0],
            LayoutAction::Property { property: "use_online_essentials", active: false, .. }
        ));
    }
}
