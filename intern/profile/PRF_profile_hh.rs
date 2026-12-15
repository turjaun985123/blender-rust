//! Rust counterpart of upstream Blender file
//! `intern/profile/PRF_profile.hh`.
//!
//! A tiny wrapper around the TracyClient library profiling API. In the
//! original, `PRF_*` macros forward to Tracy macros when `WITH_TRACY`
//! is defined and expand to nothing otherwise; zone lifetime is the
//! lifetime of a Tracy zone object declared in the scope.
//!
//! Following the workspace convention, the Tracy library calls are
//! recorded as [`ProfileAction`]s instead of being performed: a
//! [`Profiler`] with `enabled == true` (the `WITH_TRACY` build) appends
//! every frame mark, zone begin/end, annotation, and memory event to a
//! shared log, and a disabled profiler records nothing at all, matching
//! the no-op macro branch. [`Zone`] is the RAII guard corresponding to
//! `ZoneScoped*` / `ZoneNamed*`: dropping it ends the zone. Zone names
//! are owned strings here, where the original asks for `ustr`s so the
//! name lifetime is managed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/profile/PRF_profile.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 109;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::cell::RefCell;
use std::rc::Rc;

/// Set of category colors, chosen with color-blindness in mind. The
/// discriminant is the 24-bit RGB color handed to Tracy.
///
/// Note: pure black (`0x000000`) is never used, as Tracy reads it as
/// "no user provided color".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum ProfileCategory {
    Default = 0x666666,
    Core = 0x0088FE,
    Draw = 0x00C49F,
    Editor = 0xFFBB28,
    Unused1 = 0xFF8042,
    Unused2 = 0x8884D8,
}

/// All categories, in declaration order.
pub const PROFILE_CATEGORIES: &[ProfileCategory] = &[
    ProfileCategory::Default,
    ProfileCategory::Core,
    ProfileCategory::Draw,
    ProfileCategory::Editor,
    ProfileCategory::Unused1,
    ProfileCategory::Unused2,
];

impl ProfileCategory {
    /// The 24-bit RGB color value (`uint32_t(category)` in the original).
    pub fn color(self) -> u32 {
        self as u32
    }

    /// Red, green, and blue components of the category color.
    pub fn rgb(self) -> (u8, u8, u8) {
        let color = self.color();
        (
            ((color >> 16) & 0xFF) as u8,
            ((color >> 8) & 0xFF) as u8,
            (color & 0xFF) as u8,
        )
    }

    /// Category for a raw color value, if it is one of the declared set.
    pub fn from_color(color: u32) -> Option<ProfileCategory> {
        PROFILE_CATEGORIES
            .iter()
            .copied()
            .find(|category| category.color() == color)
    }

    /// Declaration name of the category (`Unused_1` / `Unused_2` keep
    /// their original spelling).
    pub fn name(self) -> &'static str {
        match self {
            ProfileCategory::Default => "Default",
            ProfileCategory::Core => "Core",
            ProfileCategory::Draw => "Draw",
            ProfileCategory::Editor => "Editor",
            ProfileCategory::Unused1 => "Unused_1",
            ProfileCategory::Unused2 => "Unused_2",
        }
    }

    /// Whether this is one of the reserved, not-yet-assigned categories.
    pub fn is_unused(self) -> bool {
        matches!(self, ProfileCategory::Unused1 | ProfileCategory::Unused2)
    }
}

/// One Tracy library call the `PRF_*` macros would have made, recorded
/// instead of performed. `zone` ids distinguish nested/named zones the
/// way the original's zone variables do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileAction {
    /// `PRF_frame_mark` (`FrameMark`).
    FrameMark,
    /// `PRF_frame_mark_start(name)` (`FrameMarkStart`).
    FrameMarkStart { name: String },
    /// `PRF_frame_mark_end(name)` (`FrameMarkEnd`).
    FrameMarkEnd { name: String },
    /// `PRF_scope` / `PRF_scope_with_name` / `PRF_scope_var` /
    /// `PRF_scope_var_with_name` (`ZoneScopedC` / `ZoneScopedNC` /
    /// `ZoneNamedC` / `ZoneNamedNC`, always active). `name` is the
    /// optional UI name; unnamed zones take their name from the call
    /// site in Tracy.
    ZoneBegin {
        zone: u64,
        name: Option<String>,
        category: ProfileCategory,
    },
    /// End of a zone's lifetime (the zone object's destructor).
    ZoneEnd { zone: u64 },
    /// `PRF_scope_set_dynamic_name` / `PRF_scope_var_set_dynamic_name`
    /// (`ZoneNameF` / `ZoneNameVF`), already formatted.
    ZoneSetName { zone: u64, name: String },
    /// `PRF_scope_add_text` / `PRF_scope_var_add_text` (`ZoneTextF` /
    /// `ZoneTextVF`), already formatted: a text string attached to the
    /// zone, e.g. a filename or object name.
    ZoneAddText { zone: u64, text: String },
    /// `PRF_scope_add_value` / `PRF_scope_var_add_value` (`ZoneValue` /
    /// `ZoneValueV`): a numeric value attached to the zone.
    ZoneAddValue { zone: u64, value: u64 },
    /// `PRF_memory_alloc(ptr, size)` (`TracyAlloc`). The pointer is an
    /// opaque caller-chosen id, since no real allocation is tracked.
    MemoryAlloc { ptr: u64, size: usize },
    /// `PRF_memory_free(ptr)` (`TracyFree`).
    MemoryFree { ptr: u64 },
}

/// Shared, append-only log of recorded [`ProfileAction`]s.
pub type ProfileLog = Rc<RefCell<Vec<ProfileAction>>>;

/// The profiling facade. `enabled` corresponds to building with
/// `WITH_TRACY`: when false, every operation is a no-op and nothing is
/// recorded, exactly like the empty macro definitions.
#[derive(Debug, Clone)]
pub struct Profiler {
    enabled: bool,
    log: ProfileLog,
    next_zone: Rc<RefCell<u64>>,
}

impl Profiler {
    /// A profiler with Tracy enabled (`WITH_TRACY` defined).
    pub fn enabled() -> Profiler {
        Profiler::new(true)
    }

    /// A profiler with Tracy disabled: all `PRF_*` operations no-op.
    pub fn disabled() -> Profiler {
        Profiler::new(false)
    }

    fn new(enabled: bool) -> Profiler {
        Profiler {
            enabled,
            log: Rc::new(RefCell::new(Vec::new())),
            next_zone: Rc::new(RefCell::new(1)),
        }
    }

    /// Whether Tracy is enabled for this profiler.
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Recorded actions so far, in order. Always empty when disabled.
    pub fn actions(&self) -> Vec<ProfileAction> {
        self.log.borrow().clone()
    }

    fn record(&self, action: ProfileAction) {
        if self.enabled {
            self.log.borrow_mut().push(action);
        }
    }

    /// `PRF_frame_mark`: mark the end of a frame.
    pub fn frame_mark(&self) {
        self.record(ProfileAction::FrameMark);
    }

    /// `PRF_frame_mark_start(name)`: start a named frame.
    pub fn frame_mark_start(&self, name: &str) {
        self.record(ProfileAction::FrameMarkStart {
            name: name.to_string(),
        });
    }

    /// `PRF_frame_mark_end(name)`: end a named frame.
    pub fn frame_mark_end(&self, name: &str) {
        self.record(ProfileAction::FrameMarkEnd {
            name: name.to_string(),
        });
    }

    /// `PRF_scope(category)` / `PRF_scope_var(var, category)`: begin a
    /// zone for the current scope. The returned [`Zone`] ends the zone
    /// when dropped; keep it alive for the scope being profiled (the
    /// `var` variant exists for nested scopes, which the distinct zone
    /// ids model here).
    pub fn scope(&self, category: ProfileCategory) -> Zone {
        self.begin_zone(None, category)
    }

    /// `PRF_scope_with_name(ui_name, category)` /
    /// `PRF_scope_var_with_name(var, ui_name, category)`: begin a zone
    /// with an explicit UI name.
    pub fn scope_with_name(&self, ui_name: &str, category: ProfileCategory) -> Zone {
        self.begin_zone(Some(ui_name.to_string()), category)
    }

    fn begin_zone(&self, name: Option<String>, category: ProfileCategory) -> Zone {
        let zone = {
            let mut next = self.next_zone.borrow_mut();
            let zone = *next;
            *next += 1;
            zone
        };
        self.record(ProfileAction::ZoneBegin {
            zone,
            name,
            category,
        });
        Zone {
            id: zone,
            enabled: self.enabled,
            log: Rc::clone(&self.log),
            active: true,
        }
    }

    /// `PRF_memory_alloc(ptr, size)`: report an allocation to Tracy.
    pub fn memory_alloc(&self, ptr: u64, size: usize) {
        self.record(ProfileAction::MemoryAlloc { ptr, size });
    }

    /// `PRF_memory_free(ptr)`: report a free to Tracy.
    pub fn memory_free(&self, ptr: u64) {
        self.record(ProfileAction::MemoryFree { ptr });
    }
}

/// RAII zone guard: the counterpart of the Tracy zone object declared
/// by `ZoneScoped*` / `ZoneNamed*`. Dropping it (or calling
/// [`Zone::end`]) records the zone end. Annotations
/// (`PRF_scope_set_dynamic_name`, `PRF_scope_add_text`,
/// `PRF_scope_add_value`, and their `var` forms, which target a named
/// zone rather than the innermost one) are methods on the guard, so
/// they always address the right zone.
#[derive(Debug)]
pub struct Zone {
    id: u64,
    enabled: bool,
    log: ProfileLog,
    active: bool,
}

impl Zone {
    /// Id distinguishing this zone from other live zones.
    pub fn id(&self) -> u64 {
        self.id
    }

    fn record(&self, action: ProfileAction) {
        if self.enabled && self.active {
            self.log.borrow_mut().push(action);
        }
    }

    /// `PRF_scope_set_dynamic_name(fmt, ...)` /
    /// `PRF_scope_var_set_dynamic_name(var, fmt, ...)`: set the zone's
    /// name on a per-call basis. Takes the already-formatted string.
    pub fn set_dynamic_name(&self, name: String) {
        self.record(ProfileAction::ZoneSetName {
            zone: self.id,
            name,
        });
    }

    /// `PRF_scope_add_text(fmt, ...)` /
    /// `PRF_scope_var_add_text(var, fmt, ...)`: attach a text string
    /// (e.g. filename, object name) to the zone. Takes the
    /// already-formatted string.
    pub fn add_text(&self, text: String) {
        self.record(ProfileAction::ZoneAddText {
            zone: self.id,
            text,
        });
    }

    /// `PRF_scope_add_value(value)` /
    /// `PRF_scope_var_add_value(var, value)`: attach a numeric value.
    pub fn add_value(&self, value: u64) {
        self.record(ProfileAction::ZoneAddValue {
            zone: self.id,
            value,
        });
    }

    /// End the zone now instead of at drop. Ending twice records once.
    pub fn end(mut self) {
        self.finish();
    }

    fn finish(&mut self) {
        if self.active {
            self.active = false;
            if self.enabled {
                self.log
                    .borrow_mut()
                    .push(ProfileAction::ZoneEnd { zone: self.id });
            }
        }
    }
}

impl Drop for Zone {
    fn drop(&mut self) {
        self.finish();
    }
}

/// The `PRF_*` macro surface and the Tracy macro each forwards to when
/// `WITH_TRACY` is defined (all expand to nothing otherwise), as
/// declared in the original header.
pub const MACRO_FORWARDS: &[(&str, &str)] = &[
    ("PRF_frame_mark", "FrameMark"),
    ("PRF_frame_mark_start", "FrameMarkStart"),
    ("PRF_frame_mark_end", "FrameMarkEnd"),
    ("PRF_scope", "ZoneScopedC"),
    ("PRF_scope_with_name", "ZoneScopedNC"),
    ("PRF_scope_set_dynamic_name", "ZoneNameF"),
    ("PRF_scope_add_text", "ZoneTextF"),
    ("PRF_scope_add_value", "ZoneValue"),
    ("PRF_scope_var", "ZoneNamedC"),
    ("PRF_scope_var_with_name", "ZoneNamedNC"),
    ("PRF_scope_var_set_dynamic_name", "ZoneNameVF"),
    ("PRF_scope_var_add_text", "ZoneTextVF"),
    ("PRF_scope_var_add_value", "ZoneValueV"),
    ("PRF_memory_alloc", "TracyAlloc"),
    ("PRF_memory_free", "TracyFree"),
];

/// Tracy macro a `PRF_*` macro forwards to, if it is part of the
/// declared surface.
pub fn tracy_forward(prf_macro: &str) -> Option<&'static str> {
    MACRO_FORWARDS
        .iter()
        .find(|(name, _)| *name == prf_macro)
        .map(|(_, tracy)| *tracy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_colors() {
        assert_eq!(ProfileCategory::Default.color(), 0x666666);
        assert_eq!(ProfileCategory::Core.color(), 0x0088FE);
        assert_eq!(ProfileCategory::Draw.rgb(), (0x00, 0xC4, 0x9F));
        assert_eq!(ProfileCategory::Editor.name(), "Editor");
        assert!(ProfileCategory::Unused1.is_unused());
        assert!(!ProfileCategory::Core.is_unused());
        // Pure black means "no user provided color" to Tracy: unused.
        assert_eq!(ProfileCategory::from_color(0x000000), None);
        assert_eq!(
            ProfileCategory::from_color(0x8884D8),
            Some(ProfileCategory::Unused2)
        );
    }

    #[test]
    fn enabled_profiler_records_zone_lifecycle() {
        let profiler = Profiler::enabled();
        profiler.frame_mark_start("main");
        {
            let zone = profiler.scope_with_name("draw", ProfileCategory::Draw);
            zone.set_dynamic_name("draw: Cube".to_string());
            zone.add_text("Cube".to_string());
            zone.add_value(42);
        }
        profiler.frame_mark_end("main");
        profiler.frame_mark();
        profiler.memory_alloc(0x1000, 256);
        profiler.memory_free(0x1000);
        assert_eq!(
            profiler.actions(),
            vec![
                ProfileAction::FrameMarkStart {
                    name: "main".to_string()
                },
                ProfileAction::ZoneBegin {
                    zone: 1,
                    name: Some("draw".to_string()),
                    category: ProfileCategory::Draw,
                },
                ProfileAction::ZoneSetName {
                    zone: 1,
                    name: "draw: Cube".to_string()
                },
                ProfileAction::ZoneAddText {
                    zone: 1,
                    text: "Cube".to_string()
                },
                ProfileAction::ZoneAddValue { zone: 1, value: 42 },
                ProfileAction::ZoneEnd { zone: 1 },
                ProfileAction::FrameMarkEnd {
                    name: "main".to_string()
                },
                ProfileAction::FrameMark,
                ProfileAction::MemoryAlloc {
                    ptr: 0x1000,
                    size: 256
                },
                ProfileAction::MemoryFree { ptr: 0x1000 },
            ]
        );
    }

    #[test]
    fn nested_zones_get_distinct_ids_and_end_in_drop_order() {
        let profiler = Profiler::enabled();
        let outer = profiler.scope(ProfileCategory::Core);
        let inner = profiler.scope(ProfileCategory::Editor);
        assert_ne!(outer.id(), inner.id());
        inner.end();
        drop(outer);
        let ends: Vec<u64> = profiler
            .actions()
            .into_iter()
            .filter_map(|action| match action {
                ProfileAction::ZoneEnd { zone } => Some(zone),
                _ => None,
            })
            .collect();
        assert_eq!(ends, vec![2, 1]);
    }

    #[test]
    fn disabled_profiler_is_a_no_op() {
        let profiler = Profiler::disabled();
        assert!(!profiler.is_enabled());
        profiler.frame_mark();
        profiler.frame_mark_start("main");
        {
            let zone = profiler.scope(ProfileCategory::Default);
            zone.add_text("ignored".to_string());
            zone.add_value(1);
        }
        profiler.frame_mark_end("main");
        profiler.memory_alloc(0x1000, 8);
        profiler.memory_free(0x1000);
        assert!(profiler.actions().is_empty());
    }

    #[test]
    fn macro_surface() {
        assert_eq!(MACRO_FORWARDS.len(), 15);
        assert_eq!(tracy_forward("PRF_scope"), Some("ZoneScopedC"));
        assert_eq!(tracy_forward("PRF_memory_free"), Some("TracyFree"));
        assert_eq!(tracy_forward("PRF_plot"), None);
    }
}
