//! GDB pretty printers for blender:: container/math types and frame filters that collapse backtrace noise.
//!
//! Converted from upstream Blender `tools/debug/gdb/blender_gdb_extension.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/debug/gdb/blender_gdb_extension.py";
pub const ORIGINAL_LINES: u32 = 684;
pub const STATUS: &str = "written-partial: live GDB value access/evaluation is caller-supplied as field snapshots; printer selection, formatting, children enumeration and frame filtering are implemented";


use std::collections::BTreeMap;

/// A snapshot of a debuggee value as supplied by the caller's GDB
/// bridge: named fields, indexed elements and scalar rendering.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Value {
    pub type_name: Option<String>,
    pub is_pointer: bool,
    pub fields: BTreeMap<String, Value>,
    pub elements: Vec<Value>,
    /// Integer payload (sizes, offsets, slot states, addresses).
    pub int: i64,
    /// String payload for StringRef data / scalar display.
    pub text: Option<String>,
    pub address: Option<u64>,
}

impl Value {
    pub fn int(value: i64) -> Self {
        Self { int: value, ..Default::default() }
    }
    pub fn field(&self, name: &str) -> Value {
        self.fields.get(name).cloned().unwrap_or_default()
    }
    pub fn display(&self) -> String {
        if let Some(text) = &self.text {
            return text.clone();
        }
        self.int.to_string()
    }
}

/// Convenience-variable scope (`eval_var`): records the set/clear
/// actions for the caller's GDB session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GdbAction {
    SetConvenienceVariable { name: String, value: Option<u64> },
    Execute(String),
    ParseAndEval(String),
    RegisterPrettyPrinter { name: &'static str, replace: bool },
    RegisterFrameFilter { name: &'static str, priority: i64, enabled: bool },
}

pub fn eval_var_actions(name: &str, address: Option<u64>) -> (GdbAction, GdbAction) {
    (
        GdbAction::SetConvenienceVariable { name: name.to_string(), value: address },
        GdbAction::SetConvenienceVariable { name: name.to_string(), value: None },
    )
}

/// `ensure_unwind_on_signal`: enable only when currently off, restore
/// afterwards so a segfault during evaluation unwinds instead of
/// killing the session.
pub fn unwind_on_signal_actions(show_output: &str) -> (Vec<GdbAction>, Vec<GdbAction>) {
    let was_on = show_output.contains("is on.");
    if was_on {
        (Vec::new(), Vec::new())
    } else {
        (
            vec![GdbAction::Execute("set unwindonsignal on".into())],
            vec![GdbAction::Execute("set unwindonsignal off".into())],
        )
    }
}

/// Which printer handles a type, by stripped-typedef name prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrinterKind {
    Vector,
    Set,
    Map,
    MultiValueMap,
    TypedBuffer,
    Array,
    VectorSet,
    VArray,
    MathVector,
    Span,
    StringRef,
    IndexRange,
    IndexMask,
    IndexMaskSegment,
    OffsetIndices,
}

pub fn printer_for_type(type_name: Option<&str>, is_pointer: bool) -> Option<PrinterKind> {
    if is_pointer {
        return None;
    }
    let name = type_name?;
    let table: &[(&str, PrinterKind)] = &[
        ("blender::Vector<", PrinterKind::Vector),
        ("blender::Set<", PrinterKind::Set),
        ("blender::Map<", PrinterKind::Map),
        ("blender::MultiValueMap<", PrinterKind::MultiValueMap),
        ("blender::TypedBuffer<", PrinterKind::TypedBuffer),
        ("blender::Array<", PrinterKind::Array),
        ("blender::VectorSet<", PrinterKind::VectorSet),
        ("blender::VArray<", PrinterKind::VArray),
        ("blender::VMutableArray<", PrinterKind::VArray),
        ("blender::VecBase<", PrinterKind::MathVector),
        ("blender::Span<", PrinterKind::Span),
        ("blender::MutableSpan<", PrinterKind::Span),
        ("blender::VArraySpan<", PrinterKind::Span),
        ("blender::offset_indices::OffsetIndices<", PrinterKind::OffsetIndices),
    ];
    for (prefix, kind) in table {
        if name.starts_with(prefix) {
            return Some(*kind);
        }
    }
    match name {
        "blender::StringRef" | "blender::StringRefNull" => Some(PrinterKind::StringRef),
        "blender::IndexRange" => Some(PrinterKind::IndexRange),
        "blender::index_mask::IndexMask" => Some(PrinterKind::IndexMask),
        "blender::OffsetSpan<long, short>" | "blender::index_mask::IndexMaskSegment" => {
            Some(PrinterKind::IndexMaskSegment)
        }
        _ => None,
    }
}

pub fn display_hint(kind: PrinterKind) -> Option<&'static str> {
    match kind {
        PrinterKind::Map | PrinterKind::MultiValueMap => Some("map"),
        PrinterKind::StringRef => Some("string"),
        PrinterKind::IndexRange => None,
        _ => Some("array"),
    }
}

fn size_of(value: &Value) -> i64 {
    value.field("occupied_and_removed_slots_").int - value.field("removed_slots_").int
}

fn indexed_children(elements: &[Value], count: i64) -> Vec<(String, Value)> {
    (0..count.max(0) as usize)
        .map(|i| (i.to_string(), elements.get(i).cloned().unwrap_or_default()))
        .collect()
}

/// Slot iteration shared by Set/Map: pointer keys use the two top
/// addresses as empty/removed sentinels; other keys carry `state_`
/// (1 = occupied) and a `key_buffer_`.
fn occupied_slots(value: &Value, key_is_pointer: bool) -> Vec<Value> {
    let slots = value.field("slots_");
    let data = slots.field("data_");
    let count = slots.field("size_").int.max(0) as usize;
    let mut occupied = Vec::new();
    for i in 0..count {
        let Some(slot) = data.elements.get(i) else { continue };
        let is_occupied = if key_is_pointer {
            (slot.field("key_").int as u64) < u64::MAX - 1
        } else {
            slot.field("state_").int == 1
        };
        if is_occupied {
            occupied.push(slot.clone());
        }
    }
    occupied
}

/// `to_string` for each printer kind. VArray/IndexMask/OffsetIndices
/// need live evaluation upstream; the caller supplies those results
/// in the snapshot fields `is_single`, `single_value`, `first`,
/// `last`, `eval_size`.
pub fn printer_to_string(kind: PrinterKind, value: &Value) -> Option<String> {
    match kind {
        PrinterKind::Vector => {
            let size = value.field("end_").int - value.field("begin_").int;
            Some(format!("Size: {size}"))
        }
        PrinterKind::Set | PrinterKind::Map | PrinterKind::MultiValueMap => {
            let inner = if kind == PrinterKind::MultiValueMap {
                value.field("map_")
            } else {
                value.clone()
            };
            Some(format!("Size: {}", size_of(&inner)))
        }
        PrinterKind::TypedBuffer => None,
        PrinterKind::Array | PrinterKind::Span => {
            Some(format!("Size: {}", value.field("size_").display()))
        }
        PrinterKind::VectorSet => Some(format!("Size: {}", size_of(value))),
        PrinterKind::VArray => {
            let size = value.field("impl_").field("size_").int;
            if value.field("is_single").int != 0 && size >= 1 {
                Some(format!(
                    "Size: {size}, Single Value: {}",
                    value.field("single_value").display()
                ))
            } else {
                Some(format!("Size: {size}"))
            }
        }
        PrinterKind::MathVector => {
            let size = value.field("template_size").int;
            let values: Vec<String> =
                (0..size).map(|i| math_vector_get(value, size, i).display()).collect();
            Some(format!("({})", values.join(", ")))
        }
        PrinterKind::StringRef => {
            let size = value.field("size_").int;
            if size == 0 {
                Some(String::new())
            } else {
                let data = value.field("data_").text.clone().unwrap_or_default();
                Some(data.chars().take(size as usize).collect())
            }
        }
        PrinterKind::IndexRange => {
            let start = value.field("start_").int;
            let size = value.field("size_").int;
            if size == 0 {
                Some("Size: 0".into())
            } else {
                Some(format!("Size: {size}, [{start} - {}]", start + size - 1))
            }
        }
        PrinterKind::IndexMask => {
            let size = value.field("indices_num_").int;
            if size == 0 {
                return Some("Size: 0".into());
            }
            let segments = value.field("segments_num_").int;
            let first = value.field("first").int;
            let last = value.field("last").int;
            if last - first + 1 == size {
                Some(format!("Size: {size}, [{first} - {last}], Segments: {segments}"))
            } else {
                Some(format!("Size: {size}, Segments: {segments}"))
            }
        }
        PrinterKind::IndexMaskSegment => {
            let data = value.field("data_");
            let size = data.field("size_").int;
            if size == 0 {
                return Some("Size: 0".into());
            }
            let offset = value.field("offset_").int;
            let elements = &data.field("data_").elements;
            let first = elements.first().map(|v| v.int).unwrap_or(0) + offset;
            let last = elements.get(size as usize - 1).map(|v| v.int).unwrap_or(0) + offset;
            if last - first + 1 == size {
                Some(format!("Size: {size}, [{first} - {last}]"))
            } else {
                Some(format!("Size: {size}"))
            }
        }
        PrinterKind::OffsetIndices => {
            Some(format!("Size: {}", value.field("eval_size").display()))
        }
    }
}

pub fn math_vector_get(value: &Value, size: i64, i: i64) -> Value {
    if (2..=4).contains(&size) {
        match i {
            0 => return value.field("x"),
            1 => return value.field("y"),
            2 => return value.field("z"),
            3 => return value.field("w"),
            _ => {}
        }
    }
    value.field("values").elements.get(i as usize).cloned().unwrap_or_default()
}

/// Children `(name, value)` for each printer kind. `key_is_pointer`
/// and evaluated element lists come from the caller's snapshot.
pub fn printer_children(
    kind: PrinterKind,
    value: &Value,
    key_is_pointer: bool,
) -> Vec<(String, Value)> {
    match kind {
        PrinterKind::Vector => {
            let size = value.field("end_").int - value.field("begin_").int;
            indexed_children(&value.field("begin_").elements, size)
        }
        PrinterKind::Set => occupied_slots(value, key_is_pointer)
            .into_iter()
            .enumerate()
            .map(|(i, slot)| {
                let key = if key_is_pointer { slot.field("key_") } else { slot.field("key_buffer_") };
                (i.to_string(), key)
            })
            .collect(),
        PrinterKind::Map | PrinterKind::MultiValueMap => {
            let inner = if kind == PrinterKind::MultiValueMap {
                value.field("map_")
            } else {
                value.clone()
            };
            let mut children = Vec::new();
            for slot in occupied_slots(&inner, key_is_pointer) {
                let key = if key_is_pointer { slot.field("key_") } else { slot.field("key_buffer_") };
                children.push(("Key".to_string(), key));
                children.push(("Value".to_string(), slot.field("value_buffer_")));
            }
            children
        }
        PrinterKind::TypedBuffer => {
            let size = value.field("template_size").int;
            indexed_children(&value.elements, size)
        }
        PrinterKind::Array | PrinterKind::Span => {
            indexed_children(&value.field("data_").elements, value.field("size_").int)
        }
        PrinterKind::VectorSet => {
            indexed_children(&value.field("keys_").elements, size_of(value))
        }
        PrinterKind::VArray => {
            let size = value.field("impl_").field("size_").int;
            indexed_children(&value.field("evaluated").elements, size)
        }
        PrinterKind::MathVector => {
            let size = value.field("template_size").int;
            (0..size).map(|i| (i.to_string(), math_vector_get(value, size, i))).collect()
        }
        PrinterKind::IndexMask => {
            let segments = value.field("segments_num_").int;
            indexed_children(&value.field("evaluated_segments").elements, segments)
        }
        PrinterKind::IndexMaskSegment => {
            let data = value.field("data_");
            let size = data.field("size_").int;
            let offset = value.field("offset_").int;
            (0..size.max(0) as usize)
                .map(|i| {
                    let element = data.field("data_").elements.get(i).map(|v| v.int).unwrap_or(0);
                    (i.to_string(), Value::int(element + offset))
                })
                .collect()
        }
        PrinterKind::OffsetIndices => {
            let size = value.field("eval_size").int;
            indexed_children(&value.field("evaluated").elements, size)
        }
        PrinterKind::StringRef | PrinterKind::IndexRange => Vec::new(),
    }
}

/// Error-handling wrapper: a failing printer renders `Error: ...`
/// and yields no children instead of breaking the session.
pub fn error_handling_to_string(result: Result<String, String>) -> String {
    match result {
        Ok(text) => text,
        Err(ex) => format!("Error: {ex}"),
    }
}

// ---------------------------------------------------------------------
// Frame filters.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub function: String,
    pub filename: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameFilterKind {
    ForeachIndex,
    LazyFunctionEval,
    Threading,
    Std,
    FunctionRef,
}

pub const FRAME_FILTERS: &[FrameFilterKind] = &[
    FrameFilterKind::ForeachIndex,
    FrameFilterKind::LazyFunctionEval,
    FrameFilterKind::Threading,
    FrameFilterKind::Std,
    FrameFilterKind::FunctionRef,
];

/// Filename pattern per filter (regex upstream; matched by the
/// caller's engine or `filename_matches` below).
pub fn filename_pattern(kind: FrameFilterKind) -> &'static str {
    match kind {
        FrameFilterKind::ForeachIndex => r".*index_mask.*",
        FrameFilterKind::LazyFunctionEval => r".*functions.*lazy_function.*",
        FrameFilterKind::Threading => {
            r".*(include/tbb|libtbb|task_pool.cc|BLI_task.hh|task_range.cc).*"
        }
        FrameFilterKind::Std => r".*/include/c\+\+/13.*",
        FrameFilterKind::FunctionRef => r".*BLI_function_ref.hh",
    }
}

pub fn filename_matches(kind: FrameFilterKind, filename: &str) -> bool {
    match kind {
        FrameFilterKind::ForeachIndex => filename.contains("index_mask"),
        FrameFilterKind::LazyFunctionEval => {
            filename.contains("functions") && filename.contains("lazy_function")
        }
        FrameFilterKind::Threading => [
            "include/tbb",
            "libtbb",
            "task_pool.cc",
            "BLI_task.hh",
            "task_range.cc",
        ]
        .iter()
        .any(|p| filename.contains(p)),
        FrameFilterKind::Std => filename.contains("/include/c++/13"),
        FrameFilterKind::FunctionRef => filename.contains("BLI_function_ref.hh"),
    }
}

/// Replacement name for a gathered frame run, from its top frame.
pub fn frame_to_name(kind: FrameFilterKind, function: &str) -> Option<&'static str> {
    match kind {
        FrameFilterKind::ForeachIndex => {
            if function.starts_with("blender::index_mask::IndexMask::foreach_index") {
                Some("Foreach Index")
            } else {
                None
            }
        }
        FrameFilterKind::LazyFunctionEval => {
            if function.starts_with("blender::fn::lazy_function::LazyFunction::execute")
                || function.starts_with("blender::fn::lazy_function::Executor::push_to_task_pool")
            {
                Some("Execute Lazy Function")
            } else {
                None
            }
        }
        FrameFilterKind::Threading => {
            if function.starts_with("BLI_task_pool_work_and_wait") {
                Some("Task Pool work and wait")
            } else if function.starts_with("tbb::internal::rml::private_worker::thread_routine") {
                Some("TBB Worker Thread")
            } else if function.starts_with("blender::threading::parallel_for") {
                Some("Parallel For")
            } else if function.starts_with("blender::threading::isolate_task") {
                Some("Isolate Task")
            } else {
                None
            }
        }
        FrameFilterKind::Std => {
            if function.starts_with("std::function") && function.contains("operator()") {
                Some("Call std::function")
            } else {
                None
            }
        }
        FrameFilterKind::FunctionRef => {
            if function.contains("operator()") {
                Some("Call FunctionRef")
            } else {
                None
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilteredFrame {
    Original(Frame),
    /// Collapsed run: display name, bottom frame, elided frames.
    Decorated { name: String, bottom: Frame, elided: Vec<Frame> },
}

/// Collapse consecutive frames matching one filter into a single
/// decorated frame when the top frame maps to a name; otherwise the
/// frames pass through untouched. Frames without filenames pass
/// through and break runs.
pub fn filter_frames(frames: &[Frame]) -> Vec<FilteredFrame> {
    let mut out = Vec::new();
    let mut current_filter: Option<FrameFilterKind> = None;
    let mut current: Vec<Frame> = Vec::new();

    fn flush(
        out: &mut Vec<FilteredFrame>,
        current_filter: &mut Option<FrameFilterKind>,
        current: &mut Vec<Frame>,
    ) {
        if !current.is_empty() {
            let top = current.last().unwrap().clone();
            let name = current_filter.and_then(|kind| frame_to_name(kind, &top.function));
            match name {
                None => out.extend(current.drain(..).map(FilteredFrame::Original)),
                Some(name) => {
                    let bottom = current[0].clone();
                    let elided = current[1..].to_vec();
                    out.push(FilteredFrame::Decorated {
                        name: name.to_string(),
                        bottom,
                        elided,
                    });
                    current.clear();
                }
            }
        }
        *current_filter = None;
    }

    for frame in frames {
        let Some(filename) = &frame.filename else {
            flush(&mut out, &mut current_filter, &mut current);
            out.push(FilteredFrame::Original(frame.clone()));
            continue;
        };
        if let Some(kind) = current_filter {
            if filename_matches(kind, filename) {
                current.push(frame.clone());
                continue;
            }
        }
        flush(&mut out, &mut current_filter, &mut current);
        match FRAME_FILTERS.iter().find(|kind| filename_matches(**kind, filename)) {
            Some(kind) => {
                current_filter = Some(*kind);
                current = vec![frame.clone()];
            }
            None => out.push(FilteredFrame::Original(frame.clone())),
        }
    }
    flush(&mut out, &mut current_filter, &mut current);
    out
}

/// Decorated-frame accessors: name only; args/address/line/filename/
/// locals are all suppressed.
pub fn decorated_fields(name: &str) -> (String, Option<String>, Option<u64>, Option<usize>, Option<String>) {
    (name.to_string(), None, None, None, None)
}

/// Registration actions for `register()`.
pub fn register_actions() -> Vec<GdbAction> {
    vec![
        GdbAction::RegisterPrettyPrinter { name: "blender-pretty-printers", replace: true },
        GdbAction::RegisterFrameFilter { name: "blender-frame-filters", priority: 100, enabled: true },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(function: &str, filename: Option<&str>) -> Frame {
        Frame { function: function.into(), filename: filename.map(|s| s.to_string()) }
    }
    #[test]
    fn printer_selection_and_format() {
        assert_eq!(printer_for_type(Some("blender::Vector<int>"), false), Some(PrinterKind::Vector));
        assert_eq!(printer_for_type(Some("blender::Vector<int>"), true), None);
        assert_eq!(printer_for_type(Some("blender::StringRef"), false), Some(PrinterKind::StringRef));
        assert_eq!(printer_for_type(Some("int"), false), None);
        let mut range = Value::default();
        range.fields.insert("start_".into(), Value::int(3));
        range.fields.insert("size_".into(), Value::int(4));
        assert_eq!(printer_to_string(PrinterKind::IndexRange, &range).unwrap(), "Size: 4, [3 - 6]");
        assert_eq!(error_handling_to_string(Err("boom".into())), "Error: boom");
    }
    #[test]
    fn frame_filtering() {
        let frames = vec![
            frame("main", Some("main.cc")),
            frame("blender::threading::parallel_for_impl", Some("BLI_task.hh")),
            frame("blender::threading::parallel_for", Some("task_pool.cc")),
            frame("work", Some("work.cc")),
        ];
        let filtered = filter_frames(&frames);
        assert_eq!(filtered.len(), 3);
        match &filtered[1] {
            FilteredFrame::Decorated { name, elided, .. } => {
                assert_eq!(name, "Parallel For");
                assert_eq!(elided.len(), 1);
            }
            other => panic!("expected decorated, got {other:?}"),
        }
        assert_eq!(register_actions().len(), 2);
    }
}
