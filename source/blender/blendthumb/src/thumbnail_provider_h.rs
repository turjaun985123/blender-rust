//! Rust port of upstream Blender file `source/blender/blendthumb/src/thumbnail_provider.h` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/blendthumb/src/thumbnail_provider.h";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial: Objective-C QLThumbnailProvider subclass declaration recorded as descriptor";


/// `@interface ThumbnailProvider : QLThumbnailProvider` (QuickLookThumbnailing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjcClassDecl {
    pub name: &'static str,
    pub superclass: &'static str,
    pub framework: &'static str,
    pub assume_nonnull: bool,
}
pub const THUMBNAIL_PROVIDER: ObjcClassDecl = ObjcClassDecl {
    name: "ThumbnailProvider",
    superclass: "QLThumbnailProvider",
    framework: "QuickLookThumbnailing/QuickLookThumbnailing.h",
    assume_nonnull: true,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn decl() { assert_eq!(THUMBNAIL_PROVIDER.superclass, "QLThumbnailProvider"); }
}
