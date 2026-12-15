//! Rust equivalent of upstream `wm_platform.cc`: platform file-association
//! registration dispatch. OS/Python effects are recorded actions, never run.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_platform.cc";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str =
    "written-partial: Windows registry/self-exec and freedesktop Python effects recorded, not executed";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Windows,
    MacOs,
    Other { with_python: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlatformAction {
    WindowsExecuteSelf { arg: &'static str },
    WindowsBlendExtension { register: bool },
    FreedesktopPython { expr: String, imports: [&'static str; 2] },
    NoOp,
}

pub const FREEDESKTOP_IMPORTS: [&str; 2] =
    ["_bpy_internal", "_bpy_internal.platform.freedesktop"];
pub const EXPR_BUF_LEN: usize = 128;

pub fn associate_set_action(
    do_register: bool,
    all_users: bool,
    platform: Platform,
) -> PlatformAction {
    match platform {
        Platform::Windows if all_users => PlatformAction::WindowsExecuteSelf {
            arg: if do_register {
                "--register-allusers"
            } else {
                "--unregister-allusers"
            },
        },
        Platform::Windows => PlatformAction::WindowsBlendExtension { register: do_register },
        Platform::MacOs => PlatformAction::NoOp,
        Platform::Other { with_python: false } => PlatformAction::NoOp,
        Platform::Other { with_python: true } => PlatformAction::FreedesktopPython {
            expr: format!(
                "_bpy_internal.platform.freedesktop.{}(all_users={})",
                if do_register { "register" } else { "unregister" },
                i32::from(all_users)
            ),
            imports: FREEDESKTOP_IMPORTS,
        },
    }
}

/// Records the action; error starts cleared. Freedesktop: a non-null returned
/// string becomes the error with result false, as does a raised exception.
pub fn wm_platform_associate_set(
    do_register: bool,
    all_users: bool,
    platform: Platform,
    effect: impl FnOnce(&PlatformAction) -> Result<Option<String>, String>,
    actions: &mut Vec<PlatformAction>,
) -> (bool, Option<String>) {
    let action = associate_set_action(do_register, all_users, platform);
    actions.push(action.clone());
    match action {
        PlatformAction::NoOp => (false, None),
        PlatformAction::FreedesktopPython { .. } => match effect(&action) {
            Ok(None) => (true, None),
            Ok(Some(value)) => (false, Some(value)),
            Err(msg) => (false, Some(msg)),
        },
        _ => match effect(&action) {
            Ok(_) => (true, None),
            Err(msg) => (false, Some(msg)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dispatch_table() {
        assert_eq!(
            associate_set_action(true, true, Platform::Windows),
            PlatformAction::WindowsExecuteSelf { arg: "--register-allusers" }
        );
        assert_eq!(
            associate_set_action(false, true, Platform::Windows),
            PlatformAction::WindowsExecuteSelf { arg: "--unregister-allusers" }
        );
        assert_eq!(
            associate_set_action(true, false, Platform::Windows),
            PlatformAction::WindowsBlendExtension { register: true }
        );
        assert_eq!(associate_set_action(true, true, Platform::MacOs), PlatformAction::NoOp);
        assert_eq!(
            associate_set_action(false, false, Platform::Other { with_python: false }),
            PlatformAction::NoOp
        );
        match associate_set_action(true, false, Platform::Other { with_python: true }) {
            PlatformAction::FreedesktopPython { expr, imports } => {
                assert_eq!(expr, "_bpy_internal.platform.freedesktop.register(all_users=0)");
                assert!(expr.len() < EXPR_BUF_LEN);
                assert_eq!(imports, FREEDESKTOP_IMPORTS);
            }
            other => panic!("{other:?}"),
        }
    }
    #[test]
    fn freedesktop_value_is_error() {
        let mut acts = Vec::new();
        let (ok, err) = wm_platform_associate_set(
            true,
            true,
            Platform::Other { with_python: true },
            |_| Ok(Some("denied".into())),
            &mut acts,
        );
        assert!(!ok);
        assert_eq!(err.as_deref(), Some("denied"));
        assert_eq!(acts.len(), 1);
    }
}
