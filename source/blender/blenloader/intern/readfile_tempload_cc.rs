//! Rust port of upstream `source/blender/blenloader/intern/readfile_tempload.cc`.
//!
//! Loads a single named ID from a `.blend` file into a throwaway Main
//! (peek at one data-block without linking it into the real
//! database), then frees that Main wholesale. The real Main is only
//! read as a reference for filepath / color-space so relative-path
//! remapping inside the temp load behaves as for the real file.
//! Over stand-in DNA the library-link machinery is a
//! [`LibrarySource`] trait; sequencing, failure behaviour and
//! ownership (context always returned, even on open failure) match
//! upstream.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/readfile_tempload.cc";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

/// Stand-in ID data-block: type code plus name (name carries the
/// two-letter type prefix, as in DNA `ID::name`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Id {
    pub idcode: i16,
    pub name: String,
    pub tag: u32,
}

/// `ID_TAG_TEMP_MAIN`: IDs read into the temp Main are tagged so
/// code can tell them apart from the real database.
pub const ID_TAG_TEMP_MAIN: u32 = 1 << 12;

/// Stand-in Main: identity plus reference data copied from the real
/// Main by `BKE_main_init_from_reference`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Main {
    pub blendfile_path: String,
    pub colorspace: String,
    pub ids: Vec<Id>,
}

impl Main {
    pub fn new() -> Self {
        Self::default()
    }

    /// Copy filepath and color-space so remapping is performed
    /// properly; IDs are *not* copied.
    pub fn init_from_reference(&mut self, reference: &Main) {
        self.blendfile_path = reference.blendfile_path.clone();
        self.colorspace = reference.colorspace.clone();
    }
}

/// Sink for `ReportList` messages from opening/linking.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reports {
    pub messages: Vec<String>,
}

impl Reports {
    pub fn error(&mut self, message: impl Into<String>) {
        self.messages.push(message.into());
    }
}

/// Library-link API this file drives, in upstream call order:
/// open handle, begin link, link one named part, end link, close.
/// `None` from `open` mirrors a null `BlendHandle`.
pub trait LibrarySource {
    type Handle;
    fn open(&mut self, path: &str, reports: &mut Reports) -> Option<Self::Handle>;
    fn link_begin(&mut self, handle: &mut Self::Handle, path: &str, temp_main: &mut Main);
    /// Link ID `idname` of type `idcode`; index in temp Main, or
    /// `None` if absent. Linked IDs carry `id_tag_extra`.
    fn link_named_part(
        &mut self,
        handle: &mut Self::Handle,
        idcode: i16,
        idname: &str,
        id_tag_extra: u32,
        temp_main: &mut Main,
    ) -> Option<usize>;
    fn link_end(&mut self, handle: &mut Self::Handle, reports: &mut Reports);
    fn close(&mut self, handle: Self::Handle);
}

/// `TempLibraryContext`: owns the temp Main and, if found, the one
/// ID asked for. Returned non-null even when the file could not be
/// opened, so callers can always free it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TempLibraryContext {
    pub bmain_base: Main,
    pub temp_id: Option<usize>,
}

impl TempLibraryContext {
    pub fn temp_id(&self) -> Option<&Id> {
        self.temp_id.and_then(|i| self.bmain_base.ids.get(i))
    }
}

/// `BLO_library_temp_load_id`.
pub fn blo_library_temp_load_id<S: LibrarySource>(
    source: &mut S,
    real_main: &Main,
    blend_file_path: &str,
    idcode: i16,
    idname: &str,
    reports: &mut Reports,
) -> TempLibraryContext {
    let mut ctx = TempLibraryContext { bmain_base: Main::new(), temp_id: None };
    ctx.bmain_base.init_from_reference(real_main);

    let Some(mut handle) = source.open(blend_file_path, reports) else {
        return ctx; // empty temp Main, still freeable
    };

    source.link_begin(&mut handle, blend_file_path, &mut ctx.bmain_base);
    ctx.temp_id = source.link_named_part(
        &mut handle,
        idcode,
        idname,
        ID_TAG_TEMP_MAIN,
        &mut ctx.bmain_base,
    );
    source.link_end(&mut handle, reports);
    source.close(handle);
    ctx
}

/// `BLO_library_temp_free`: frees temp Main and context. Consuming
/// `self` makes double-free unrepresentable.
pub fn blo_library_temp_free(ctx: TempLibraryContext) {
    drop(ctx);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeSource {
        open_ok: bool,
        catalog: Vec<Id>,
        calls: Vec<&'static str>,
    }
    impl LibrarySource for FakeSource {
        type Handle = ();
        fn open(&mut self, _p: &str, reports: &mut Reports) -> Option<()> {
            self.calls.push("open");
            if self.open_ok {
                Some(())
            } else {
                reports.error("cannot open");
                None
            }
        }
        fn link_begin(&mut self, _h: &mut (), _p: &str, _m: &mut Main) {
            self.calls.push("begin");
        }
        fn link_named_part(
            &mut self,
            _h: &mut (),
            idcode: i16,
            idname: &str,
            tag: u32,
            m: &mut Main,
        ) -> Option<usize> {
            self.calls.push("named");
            let mut id = self
                .catalog
                .iter()
                .find(|i| i.idcode == idcode && i.name == idname)?
                .clone();
            id.tag |= tag;
            m.ids.push(id);
            Some(m.ids.len() - 1)
        }
        fn link_end(&mut self, _h: &mut (), _r: &mut Reports) {
            self.calls.push("end");
        }
        fn close(&mut self, _h: ()) {
            self.calls.push("close");
        }
    }

    fn real_main() -> Main {
        Main {
            blendfile_path: "/proj/scene.blend".into(),
            colorspace: "sRGB".into(),
            ids: vec![],
        }
    }

    #[test]
    fn loads_named_id_tagged_temp_with_reference_copied() {
        let mut src = FakeSource {
            open_ok: true,
            catalog: vec![Id { idcode: 0x4d45, name: "MECube".into(), tag: 0 }],
            calls: vec![],
        };
        let mut reports = Reports::default();
        let ctx = blo_library_temp_load_id(
            &mut src, &real_main(), "/lib.blend", 0x4d45, "MECube", &mut reports,
        );
        assert_eq!(src.calls, ["open", "begin", "named", "end", "close"]);
        assert_eq!(ctx.bmain_base.blendfile_path, "/proj/scene.blend");
        assert_eq!(ctx.temp_id().unwrap().tag & ID_TAG_TEMP_MAIN, ID_TAG_TEMP_MAIN);
        blo_library_temp_free(ctx);
    }

    #[test]
    fn open_failure_still_returns_freeable_context() {
        let mut src = FakeSource { open_ok: false, catalog: vec![], calls: vec![] };
        let mut reports = Reports::default();
        let ctx = blo_library_temp_load_id(
            &mut src, &real_main(), "/nope.blend", 1, "X", &mut reports,
        );
        assert!(ctx.temp_id.is_none() && ctx.bmain_base.ids.is_empty());
        assert_eq!(reports.messages.len(), 1);
        blo_library_temp_free(ctx);
    }

    #[test]
    fn missing_id_yields_none_but_link_is_closed() {
        let mut src = FakeSource { open_ok: true, catalog: vec![], calls: vec![] };
        let mut reports = Reports::default();
        let ctx = blo_library_temp_load_id(
            &mut src, &real_main(), "/lib.blend", 1, "OBGhost", &mut reports,
        );
        assert!(ctx.temp_id.is_none());
        assert_eq!(src.calls.last(), Some(&"close"));
    }
}
