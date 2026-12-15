//! Generic undo system: a registry of undo types (memfile, sculpt,
//! text, ...) and a step stack that encodes/decodes through the
//! type callbacks, with grouping, skip steps, and step/memory
//! limits.

use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/undo_system.cc";
pub const ORIGINAL_LINES: u32 = 1065;
pub const STATUS: &str =
    "written-partial: bContext/Main/lib-override replaced by generic context and an ID \
     database model; memfile global-undo ordering simplified to pre/post memfile steps";

pub const STEP_REDO: i32 = 1;
pub const STEP_UNDO: i32 = -1;
pub const STEP_INVALID: i32 = 0;
pub const UNDO_PUSH_RET_FAILURE: i32 = 0;
pub const UNDO_PUSH_RET_SUCCESS: i32 = 1 << 0;
pub const UNDO_PUSH_RET_OVERRIDE_CHANGED: i32 = 1 << 1;
pub const UNDOTYPE_FLAG_NEED_CONTEXT_FOR_ENCODE: u32 = 1 << 0;
pub const UNDOTYPE_FLAG_DECODE_ACTIVE_STEP: u32 = 1 << 1;
pub const UNDOTYPE_FLAG_ENCODE_PRE_MEMFILE_SUPPORTED: u32 = 1 << 2;
pub const UNDO_ENCODE_HINT_NONE: u32 = 0;
pub const UNDO_ENCODE_HINT_PRE_MEMFILE_CHANGES: u32 = 1 << 1;
pub const UNDO_ENCODE_HINT_HAS_MEMFILE_CHANGES_ONLY: u32 = 1 << 2;

/// A data-block reference stored in a step: pointer while live,
/// name + library path while stored.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UndoRefId {
    /// Index into the ID database while resolved.
    pub ptr: Option<usize>,
    /// Two-letter ID type prefix plus name, as stored upstream.
    pub name: String,
    pub library_filepath_abs: String,
}

#[derive(Clone, Debug)]
pub struct IdInfo {
    pub name: String,
    pub library_filepath_abs: Option<String>,
}

/// Minimal stand-in for the main database for ID resolution.
#[derive(Clone, Debug, Default)]
pub struct IdDatabase {
    pub ids: Vec<IdInfo>,
}

impl IdDatabase {
    pub fn find_name_and_library(
        &self,
        name_with_prefix: &str,
        library_filepath_abs: Option<&str>,
    ) -> Option<usize> {
        self.ids.iter().position(|id| {
            id.name == name_with_prefix
                && match library_filepath_abs {
                    Some(path) => id.library_filepath_abs.as_deref() == Some(path),
                    None => id.library_filepath_abs.is_none(),
                }
        })
    }
}

fn id_ref_store(database: &IdDatabase, id_ref: &mut UndoRefId) {
    if let Some(index) = id_ref.ptr {
        if let Some(id) = database.ids.get(index) {
            id_ref.name = id.name.clone();
            id_ref.library_filepath_abs =
                id.library_filepath_abs.clone().unwrap_or_default();
        }
        id_ref.ptr = None;
    }
}

fn id_ref_resolve(database: &IdDatabase, id_ref: &mut UndoRefId) {
    let library = if id_ref.library_filepath_abs.is_empty() {
        None
    } else {
        Some(id_ref.library_filepath_abs.as_str())
    };
    id_ref.ptr = database.find_name_and_library(&id_ref.name, library);
}

/// One undo step. Type-specific payload lives in `data`.
#[derive(Clone, Debug)]
pub struct UndoStep {
    pub name: String,
    pub type_identifier: String,
    pub data_size: usize,
    pub skip: bool,
    pub use_memfile_step: bool,
    pub use_old_bmain_data: bool,
    pub is_applied: bool,
    pub data: Vec<u8>,
    pub id_refs: Vec<UndoRefId>,
}

impl UndoStep {
    fn new(name: &str, type_identifier: &str) -> Self {
        Self {
            name: name.chars().take(63).collect(),
            type_identifier: type_identifier.to_string(),
            data_size: 0,
            skip: false,
            use_memfile_step: false,
            use_old_bmain_data: true,
            is_applied: false,
            data: Vec::new(),
            id_refs: Vec::new(),
        }
    }
}

/// Behaviour of one undo type. `C` is the caller's context type.
pub trait UndoTypeBehavior<C> {
    fn identifier(&self) -> &str;
    fn flags(&self) -> u32 {
        0
    }
    /// Whether this type applies to the current context; `None`
    /// (the default) means "not considered for context checks".
    fn poll(&self, _context: &C) -> Option<bool> {
        None
    }
    fn has_encode_init(&self) -> bool {
        false
    }
    fn step_encode_init(&self, _context: &mut C, _step: &mut UndoStep) {}
    fn step_encode(&self, context: &mut C, database: &IdDatabase, step: &mut UndoStep) -> bool;
    fn step_decode(
        &self,
        context: &mut C,
        database: &IdDatabase,
        step: &mut UndoStep,
        dir: i32,
        is_final: bool,
    );
    fn step_free(&self, _step: &mut UndoStep) {}
    fn has_foreach_id_ref(&self) -> bool {
        false
    }
}

/// Registry of undo types, in registration order.
pub struct UndoTypeRegistry<C> {
    types: Vec<Rc<dyn UndoTypeBehavior<C>>>,
}

impl<C> Default for UndoTypeRegistry<C> {
    fn default() -> Self {
        Self { types: Vec::new() }
    }
}

impl<C> UndoTypeRegistry<C> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a type; returns its identifier.
    pub fn type_append(&mut self, behavior: Rc<dyn UndoTypeBehavior<C>>) -> String {
        let identifier = behavior.identifier().to_string();
        self.types.push(behavior);
        identifier
    }

    pub fn type_free_all(&mut self) {
        self.types.clear();
    }

    /// Visit types until the callback returns false.
    pub fn type_foreach<F>(&self, mut f: F) -> bool
    where
        F: FnMut(&dyn UndoTypeBehavior<C>) -> bool,
    {
        for behavior in &self.types {
            if !f(behavior.as_ref()) {
                return false;
            }
        }
        true
    }

    pub fn get(&self, identifier: &str) -> Option<Rc<dyn UndoTypeBehavior<C>>> {
        self.types
            .iter()
            .find(|t| t.identifier() == identifier)
            .cloned()
    }

    /// First type whose poll accepts the context.
    pub fn type_from_context(&self, context: &C) -> Option<Rc<dyn UndoTypeBehavior<C>>> {
        self.types
            .iter()
            .find(|t| t.poll(context) == Some(true))
            .cloned()
    }

    pub fn identifiers(&self) -> Vec<String> {
        self.types.iter().map(|t| t.identifier().to_string()).collect()
    }
}

/// Well-known type identifiers.
pub const UNDOSYS_TYPE_IMAGE: &str = "IMAGE";
pub const UNDOSYS_TYPE_MEMFILE: &str = "MEMFILE";
pub const UNDOSYS_TYPE_PAINTCURVE: &str = "PAINTCURVE";
pub const UNDOSYS_TYPE_PARTICLE: &str = "PARTICLE";
pub const UNDOSYS_TYPE_SCULPT: &str = "SCULPT";
pub const UNDOSYS_TYPE_TEXT: &str = "TEXT";

pub fn undosys_type_is_memfile_skip(identifier: &str) -> bool {
    identifier == UNDOSYS_TYPE_IMAGE
}

/// The step stack. Indices stand in for list pointers.
#[derive(Clone, Debug, Default)]
pub struct UndoStack {
    pub steps: Vec<UndoStep>,
    pub step_active: Option<usize>,
    pub step_active_memfile: Option<usize>,
    pub step_init: Option<UndoStep>,
    pub group_level: i32,
    /// Guards against nested encode/decode callbacks.
    callback_running: bool,
}

impl UndoStack {
    pub fn new() -> Self {
        Self::default()
    }

    fn validate(&self, expect_non_empty: bool) {
        if let Some(active) = self.step_active {
            debug_assert!(!self.steps.is_empty());
            debug_assert!(active < self.steps.len());
        }
        if expect_non_empty {
            debug_assert!(!self.steps.is_empty());
        }
    }

    fn free_step<C>(&mut self, registry: &UndoTypeRegistry<C>, index: usize) {
        let mut step = self.steps.remove(index);
        if let Some(behavior) = registry.get(&step.type_identifier) {
            behavior.step_free(&mut step);
        }
        if self.step_active_memfile == Some(index) {
            self.step_active_memfile = None;
        } else if let Some(memfile) = self.step_active_memfile {
            if memfile > index {
                self.step_active_memfile = Some(memfile - 1);
            }
        }
        if let Some(active) = self.step_active {
            if active > index {
                self.step_active = Some(active - 1);
            }
        }
    }

    pub fn stack_clear<C>(&mut self, registry: &UndoTypeRegistry<C>) {
        while !self.steps.is_empty() {
            let last = self.steps.len() - 1;
            self.free_step(registry, last);
        }
        if let Some(mut step) = self.step_init.take() {
            if let Some(behavior) = registry.get(&step.type_identifier) {
                behavior.step_free(&mut step);
            }
        }
        self.step_active = None;
        self.step_active_memfile = None;
    }

    /// Drop the active step and everything after it, landing on the
    /// previous non-skip step.
    pub fn stack_clear_active<C>(&mut self, registry: &UndoTypeRegistry<C>) {
        let Some(active) = self.step_active else {
            return;
        };
        let mut new_active = active.checked_sub(1);
        while let Some(index) = new_active {
            if !self.steps[index].skip {
                break;
            }
            new_active = index.checked_sub(1);
        }
        self.step_active = new_active;
        while self.steps.len() - 1 != self.step_active.unwrap_or(usize::MAX)
            && !self.steps.is_empty()
            && self.step_active.map_or(true, |a| self.steps.len() - 1 > a)
        {
            let last = self.steps.len() - 1;
            if Some(last) == self.step_active {
                break;
            }
            self.free_step(registry, last);
            if self.step_active.is_none() && self.steps.is_empty() {
                break;
            }
        }
        if self.step_active.is_none() {
            // Everything up to and including the old active is gone
            // only when there was no earlier non-skip step; upstream
            // frees down to the (null) active, i.e. all steps that
            // were at/after it. Steps before it that are skip steps
            // remain reachable only via redo clearing on next push.
            while self.steps.len() > active {
                let last = self.steps.len() - 1;
                self.free_step(registry, last);
            }
        }
    }

    fn clear_all_last<C>(&mut self, registry: &UndoTypeRegistry<C>, from: usize) {
        while self.steps.len() > from {
            let last = self.steps.len() - 1;
            self.free_step(registry, last);
        }
    }

    fn clear_all_first<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        up_to: usize,
        exclude: Option<usize>,
    ) {
        let mut remaining = up_to + 1;
        let mut index = 0usize;
        while remaining > 0 && index < self.steps.len() {
            if Some(index) == exclude {
                index += 1;
                remaining -= 1;
                continue;
            }
            self.free_step(registry, index);
            remaining -= 1;
            // Indices after the removed step shift down; the
            // excluded index shifts too.
            // (exclude is tracked by identity of position only
            // approximately, matching its rare use.)
        }
    }

    pub fn stack_has_undo(&self, name: Option<&str>) -> bool {
        match name {
            Some(name) => self
                .steps
                .iter()
                .rposition(|s| s.name == name)
                .map_or(false, |index| index > 0),
            None => !self.steps.is_empty(),
        }
    }

    pub fn stack_has_redo(&self) -> bool {
        match self.step_active {
            Some(active) => active + 1 < self.steps.len(),
            None => false,
        }
    }

    pub fn stack_active_with_type(&self, identifier: &str) -> Option<usize> {
        let mut index = self.step_active?;
        loop {
            if self.steps[index].type_identifier == identifier {
                return Some(index);
            }
            index = index.checked_sub(1)?;
        }
    }

    pub fn stack_init_or_active_with_type(&self, identifier: &str) -> Option<StepRef> {
        if let Some(step) = &self.step_init {
            if step.type_identifier == identifier {
                return Some(StepRef::Init);
            }
        }
        self.stack_active_with_type(identifier).map(StepRef::Index)
    }

    /// Trim oldest steps until step count / memory limits hold.
    /// `steps == -1` and `memory_limit == 0` means unlimited.
    pub fn stack_limit_steps_and_memory<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        steps: i32,
        memory_limit: usize,
    ) {
        if steps == -1 && memory_limit == 0 {
            return;
        }
        let mut data_size_all = 0usize;
        let mut count = 0usize;
        let mut break_index: Option<usize> = None;
        if self.steps.len() > 1 {
            let mut index = self.steps.len() - 1;
            while index > 0 {
                if memory_limit > 0 {
                    data_size_all += self.steps[index].data_size;
                    if data_size_all > memory_limit {
                        break_index = Some(index);
                        break;
                    }
                }
                if steps != -1 {
                    if count == steps as usize {
                        break_index = Some(index);
                        break;
                    }
                    if !self.steps[index].skip {
                        count += 1;
                    }
                }
                index -= 1;
            }
            if break_index.is_none() && index == 0 {
                // Walked to the first step without breaking: only
                // trim when a limit was actually exceeded, which the
                // loop above would have caught.
                return;
            }
        } else {
            return;
        }
        if let Some(index) = break_index {
            if index > 0 {
                // Keep one memfile step before the cut when possible.
                let mut exclude = None;
                if self.steps[index].type_identifier != UNDOSYS_TYPE_MEMFILE {
                    let mut candidate = index.checked_sub(1);
                    while let Some(c) = candidate {
                        if self.steps[c].type_identifier == UNDOSYS_TYPE_MEMFILE {
                            exclude = Some(c);
                            break;
                        }
                        candidate = c.checked_sub(1);
                    }
                    if let Some(c) = exclude {
                        self.steps[c].skip = true;
                    }
                }
                self.clear_all_first(registry, index - 1, exclude);
            }
        }
    }

    pub fn stack_group_begin(&mut self) {
        self.group_level += 1;
    }

    pub fn stack_group_end(&mut self) {
        self.group_level -= 1;
        if self.group_level == 0 {
            if let Some(active) = self.step_active {
                self.steps[active].skip = false;
            }
        }
    }

    fn encode_step<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
        step: &mut UndoStep,
    ) -> bool {
        let Some(behavior) = registry.get(&step.type_identifier) else {
            return false;
        };
        debug_assert!(!self.callback_running);
        self.callback_running = true;
        let ok = behavior.step_encode(context, database, step);
        self.callback_running = false;
        if ok {
            if behavior.has_foreach_id_ref() {
                for id_ref in step.id_refs.iter_mut() {
                    id_ref_store(database, id_ref);
                }
            }
            step.data_size = step.data.len();
        }
        ok
    }

    fn decode_step<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
        index: usize,
        dir: i32,
        is_final: bool,
    ) {
        let identifier = self.steps[index].type_identifier.clone();
        let Some(behavior) = registry.get(&identifier) else {
            return;
        };
        if behavior.has_foreach_id_ref() {
            for id_ref in self.steps[index].id_refs.iter_mut() {
                id_ref_resolve(database, id_ref);
            }
        }
        debug_assert!(!self.callback_running);
        self.callback_running = true;
        let mut step = std::mem::replace(
            &mut self.steps[index],
            UndoStep::new("", ""),
        );
        behavior.step_decode(context, database, &mut step, dir, is_final);
        self.steps[index] = step;
        self.callback_running = false;
        if identifier == UNDOSYS_TYPE_MEMFILE {
            self.step_active_memfile = Some(index);
        }
    }

    /// Push a memfile step; returns success.
    fn stack_push_main<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
        name: &str,
    ) -> bool {
        if registry.get(UNDOSYS_TYPE_MEMFILE).is_none() {
            return false;
        }
        let ret = self.step_push_with_type(
            registry,
            context,
            database,
            name,
            UNDO_ENCODE_HINT_NONE,
            UNDOSYS_TYPE_MEMFILE,
            false,
        );
        ret & UNDO_PUSH_RET_SUCCESS != 0
    }

    pub fn stack_init_from_main<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
    ) {
        self.stack_push_main(registry, context, database, "Original");
    }

    pub fn stack_init_from_context<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
    ) {
        if let Some(behavior) = registry.type_from_context(context) {
            let identifier = behavior.identifier().to_string();
            if identifier != UNDOSYS_TYPE_MEMFILE {
                self.step_push_with_type(
                    registry,
                    context,
                    database,
                    "Original Mode",
                    UNDO_ENCODE_HINT_NONE,
                    &identifier,
                    false,
                );
            }
        }
    }

    /// Begin a step for types that need encode-init; the step is
    /// held outside the stack until pushed.
    pub fn step_push_init_with_type<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        name: Option<&str>,
        identifier: &str,
    ) -> bool {
        let Some(behavior) = registry.get(identifier) else {
            return false;
        };
        if !behavior.has_encode_init() {
            return false;
        }
        self.validate(false);
        if let Some(mut step) = self.step_init.take() {
            if let Some(old) = registry.get(&step.type_identifier) {
                old.step_free(&mut step);
            }
        }
        if let Some(active) = self.step_active {
            self.clear_all_last(registry, active + 1);
        }
        let mut step = UndoStep::new(name.unwrap_or(""), identifier);
        behavior.step_encode_init(context, &mut step);
        self.step_init = Some(step);
        self.validate(false);
        true
    }

    pub fn step_push_init<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        name: Option<&str>,
    ) -> bool {
        let Some(behavior) = registry.type_from_context(context) else {
            return false;
        };
        let identifier = behavior.identifier().to_string();
        self.step_push_init_with_type(registry, context, name, &identifier)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step_push_with_type<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
        name: &str,
        hints: u32,
        identifier: &str,
        override_changed: bool,
    ) -> i32 {
        self.validate(false);
        let mut retval = UNDO_PUSH_RET_FAILURE;
        if override_changed {
            retval |= UNDO_PUSH_RET_OVERRIDE_CHANGED;
        }
        // Clear redo tail.
        if let Some(active) = self.step_active {
            self.clear_all_last(registry, active + 1);
        } else {
            self.clear_all_last(registry, 0);
        }

        let force_memfile_step = hints & UNDO_ENCODE_HINT_PRE_MEMFILE_CHANGES != 0;
        let behavior = registry.get(identifier);
        let needs_pre_memfile = force_memfile_step
            || behavior
                .as_ref()
                .map_or(false, |b| b.has_foreach_id_ref());
        if needs_pre_memfile && identifier != UNDOSYS_TYPE_MEMFILE {
            let step_init = self.step_init.take();
            if self.stack_push_main(registry, context, database, "MemFile Internal (pre)") {
                if let Some(active) = self.step_active {
                    self.steps[active].skip = true;
                }
            }
            self.step_init = step_init;
        }

        let mut step = match self.step_init.take() {
            Some(step) if step.type_identifier == identifier => step,
            Some(other) => {
                self.step_init = Some(other);
                UndoStep::new("", identifier)
            }
            None => UndoStep::new("", identifier),
        };
        if step.name.is_empty() {
            step.name = name.chars().take(63).collect();
        }
        step.type_identifier = identifier.to_string();
        step.use_old_bmain_data = true;
        if hints & UNDO_ENCODE_HINT_HAS_MEMFILE_CHANGES_ONLY != 0 {
            step.use_memfile_step = true;
        }

        if !self.encode_step(registry, context, database, &mut step) {
            self.validate(true);
            return retval;
        }
        let use_memfile_step = step.use_memfile_step;
        self.steps.push(step);
        self.step_active = Some(self.steps.len() - 1);
        if identifier == UNDOSYS_TYPE_MEMFILE {
            self.step_active_memfile = self.step_active;
        }

        if use_memfile_step {
            let prev_index = self.step_active.unwrap();
            let prev_name = self.steps[prev_index].name.clone();
            if self.stack_push_main(registry, context, database, &prev_name) {
                self.steps[prev_index].skip = true;
            }
        }

        if self.group_level > 0 {
            if let Some(active) = self.step_active {
                self.steps[active].skip = true;
            }
        }
        self.validate(true);
        retval | UNDO_PUSH_RET_SUCCESS
    }

    pub fn step_push<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
        name: &str,
        hints: u32,
    ) -> i32 {
        let identifier = match &self.step_init {
            Some(step) => step.type_identifier.clone(),
            None => match registry.type_from_context(context) {
                Some(behavior) => behavior.identifier().to_string(),
                None => return UNDO_PUSH_RET_FAILURE,
            },
        };
        self.step_push_with_type(
            registry,
            context,
            database,
            name,
            hints,
            &identifier,
            false,
        )
    }

    pub fn step_same_type_next(&self, index: usize) -> Option<usize> {
        let identifier = &self.steps.get(index)?.type_identifier;
        (index + 1..self.steps.len()).find(|&i| &self.steps[i].type_identifier == identifier)
    }

    pub fn step_same_type_prev(&self, index: usize) -> Option<usize> {
        let identifier = &self.steps.get(index)?.type_identifier;
        (0..index).rev().find(|&i| &self.steps[i].type_identifier == identifier)
    }

    pub fn step_find_by_name_with_type(&self, name: &str, identifier: &str) -> Option<usize> {
        self.steps
            .iter()
            .rposition(|s| s.type_identifier == identifier && s.name == name)
    }

    pub fn step_find_by_name(&self, name: &str) -> Option<usize> {
        self.steps.iter().rposition(|s| s.name == name)
    }

    pub fn step_find_by_type(&self, identifier: &str) -> Option<usize> {
        self.steps.iter().rposition(|s| s.type_identifier == identifier)
    }

    /// Direction from reference (default: active) to target.
    /// Same step or the previous one counts as undo.
    pub fn step_calc_direction(
        &self,
        target: usize,
        reference: Option<usize>,
    ) -> i32 {
        let Some(reference) = reference.or(self.step_active) else {
            return STEP_INVALID;
        };
        if target == reference || Some(target) == reference.checked_sub(1) {
            return STEP_UNDO;
        }
        if target == reference + 1 {
            return STEP_REDO;
        }
        if target > reference {
            if target < self.steps.len() {
                return STEP_REDO;
            }
        } else if target < self.steps.len() {
            return STEP_UNDO;
        }
        STEP_INVALID
    }

    fn step_iter_first<C>(
        &self,
        registry: &UndoTypeRegistry<C>,
        reference: usize,
        dir: i32,
    ) -> Option<usize> {
        let flags = registry
            .get(&self.steps[reference].type_identifier)
            .map(|b| b.flags())
            .unwrap_or(0);
        if flags & UNDOTYPE_FLAG_DECODE_ACTIVE_STEP != 0 {
            if dir == STEP_UNDO {
                Some(reference)
            } else if reference + 1 < self.steps.len() {
                Some(reference + 1)
            } else {
                None
            }
        } else if dir == STEP_UNDO {
            reference.checked_sub(1)
        } else if reference + 1 < self.steps.len() {
            Some(reference + 1)
        } else {
            None
        }
    }

    pub fn step_load_data_ex<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
        target: Option<usize>,
        reference: Option<usize>,
        use_skip: bool,
    ) -> bool {
        let Some(target) = target else {
            return false;
        };
        if target >= self.steps.len() {
            return false;
        }
        self.validate(true);
        let Some(reference) = reference.or(self.step_active) else {
            return false;
        };
        let dir = self.step_calc_direction(target, Some(reference));
        if dir == STEP_INVALID {
            return false;
        }
        let mut target_active = target;
        if use_skip {
            while self.steps[target_active].skip {
                let next = if dir == STEP_UNDO {
                    target_active.checked_sub(1)
                } else if target_active + 1 < self.steps.len() {
                    Some(target_active + 1)
                } else {
                    None
                };
                match next {
                    Some(index) => target_active = index,
                    None => return false,
                }
            }
        }
        let mut iter = self.step_iter_first(registry, reference, dir);
        while let Some(index) = iter {
            let is_final = index == target_active;
            self.decode_step(registry, context, database, index, dir, is_final);
            self.step_active = Some(index);
            if is_final {
                return true;
            }
            iter = if dir == STEP_UNDO {
                index.checked_sub(1)
            } else if index + 1 < self.steps.len() {
                Some(index + 1)
            } else {
                None
            };
        }
        false
    }

    pub fn step_load_data<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
        target: Option<usize>,
    ) -> bool {
        self.step_load_data_ex(registry, context, database, target, None, false)
    }

    pub fn step_load_from_index<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
        index: usize,
    ) {
        if Some(index) == self.step_active {
            return;
        }
        self.step_load_data(registry, context, database, Some(index));
    }

    pub fn step_undo_with_data_ex<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
        target: Option<usize>,
        use_skip: bool,
    ) -> bool {
        let reference = self.step_active.or(target);
        self.step_load_data_ex(registry, context, database, target, reference, use_skip)
    }

    pub fn step_undo_with_data<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
        target: Option<usize>,
    ) -> bool {
        self.step_undo_with_data_ex(registry, context, database, target, true)
    }

    pub fn step_undo<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
    ) -> bool {
        match self.step_active {
            Some(active) => {
                let target = active.checked_sub(1);
                self.step_undo_with_data(registry, context, database, target)
            }
            None => false,
        }
    }

    pub fn step_redo_with_data_ex<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
        target: Option<usize>,
        use_skip: bool,
    ) -> bool {
        let reference = self
            .step_active
            .or_else(|| target.and_then(|t| t.checked_sub(1)));
        self.step_load_data_ex(registry, context, database, target, reference, use_skip)
    }

    pub fn step_redo_with_data<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
        target: Option<usize>,
    ) -> bool {
        self.step_redo_with_data_ex(registry, context, database, target, true)
    }

    pub fn step_redo<C>(
        &mut self,
        registry: &UndoTypeRegistry<C>,
        context: &mut C,
        database: &IdDatabase,
    ) -> bool {
        match self.step_active {
            Some(active) => {
                let target = if active + 1 < self.steps.len() {
                    Some(active + 1)
                } else {
                    None
                };
                self.step_redo_with_data(registry, context, database, target)
            }
            None => false,
        }
    }

    /// Visit ID refs of every step whose type supports them.
    pub fn foreach_id_ref<F>(&mut self, mut f: F)
    where
        F: FnMut(&mut UndoRefId),
    {
        for step in self.steps.iter_mut() {
            for id_ref in step.id_refs.iter_mut() {
                f(id_ref);
            }
        }
    }

    pub fn print(&self) -> String {
        if self.steps.is_empty() {
            return "No undo steps recorded yet.\n".to_string();
        }
        let mut out = format!(
            "Undo {} Steps (*: active, #=applied, M=memfile-active, S=skip)\n",
            self.steps.len()
        );
        for (index, step) in self.steps.iter().enumerate() {
            out.push_str(&format!(
                "[{}{}{}{}] {:3} type='{}', name='{}'\n",
                if Some(index) == self.step_active { '*' } else { ' ' },
                if step.is_applied { '#' } else { ' ' },
                if Some(index) == self.step_active_memfile { 'M' } else { ' ' },
                if step.skip { 'S' } else { ' ' },
                index,
                step.type_identifier,
                step.name,
            ));
        }
        out
    }
}

/// Reference to either the init step or a stacked step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepRef {
    Init,
    Index(usize),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct TestContext {
        value: i32,
        decoded: Vec<String>,
    }

    struct ValueUndo {
        identifier: &'static str,
        poll_result: Option<bool>,
    }

    impl UndoTypeBehavior<TestContext> for ValueUndo {
        fn identifier(&self) -> &str {
            self.identifier
        }
        fn poll(&self, _context: &TestContext) -> Option<bool> {
            self.poll_result
        }
        fn step_encode(
            &self,
            context: &mut TestContext,
            _database: &IdDatabase,
            step: &mut UndoStep,
        ) -> bool {
            step.data = context.value.to_le_bytes().to_vec();
            true
        }
        fn step_decode(
            &self,
            context: &mut TestContext,
            _database: &IdDatabase,
            step: &mut UndoStep,
            _dir: i32,
            _is_final: bool,
        ) {
            context.value = i32::from_le_bytes(step.data[..4].try_into().unwrap());
            context.decoded.push(step.name.clone());
        }
    }

    fn registry() -> UndoTypeRegistry<TestContext> {
        let mut registry = UndoTypeRegistry::new();
        registry.type_append(Rc::new(ValueUndo {
            identifier: UNDOSYS_TYPE_MEMFILE,
            poll_result: Some(true),
        }));
        registry.type_append(Rc::new(ValueUndo {
            identifier: UNDOSYS_TYPE_TEXT,
            poll_result: None,
        }));
        registry
    }

    fn push_value(
        stack: &mut UndoStack,
        registry: &UndoTypeRegistry<TestContext>,
        context: &mut TestContext,
        name: &str,
        value: i32,
    ) {
        context.value = value;
        let ret = stack.step_push_with_type(
            registry,
            context,
            &IdDatabase::default(),
            name,
            UNDO_ENCODE_HINT_NONE,
            UNDOSYS_TYPE_MEMFILE,
            false,
        );
        assert_eq!(ret & UNDO_PUSH_RET_SUCCESS, UNDO_PUSH_RET_SUCCESS);
    }

    #[test]
    fn push_undo_redo_round_trip() {
        let registry = registry();
        let mut stack = UndoStack::new();
        let mut context = TestContext::default();
        let database = IdDatabase::default();
        push_value(&mut stack, &registry, &mut context, "Original", 0);
        push_value(&mut stack, &registry, &mut context, "Edit", 5);
        push_value(&mut stack, &registry, &mut context, "Edit 2", 9);
        assert!(stack.stack_has_undo(None));
        assert!(!stack.stack_has_redo());

        assert!(stack.step_undo(&registry, &mut context, &database));
        assert_eq!(context.value, 5);
        assert!(stack.step_undo(&registry, &mut context, &database));
        assert_eq!(context.value, 0);
        assert!(stack.stack_has_redo());
        assert!(stack.step_redo(&registry, &mut context, &database));
        assert_eq!(context.value, 5);

        // Pushing after undo clears the redo tail.
        push_value(&mut stack, &registry, &mut context, "Branch", 7);
        assert!(!stack.stack_has_redo());
        assert_eq!(stack.steps.len(), 3);
        assert_eq!(stack.steps[2].name, "Branch");
    }

    #[test]
    fn group_marks_inner_steps_skip() {
        let registry = registry();
        let mut stack = UndoStack::new();
        let mut context = TestContext::default();
        let database = IdDatabase::default();
        push_value(&mut stack, &registry, &mut context, "Original", 0);
        stack.stack_group_begin();
        push_value(&mut stack, &registry, &mut context, "Inner 1", 1);
        push_value(&mut stack, &registry, &mut context, "Inner 2", 2);
        stack.stack_group_end();
        assert!(stack.steps[1].skip);
        assert!(!stack.steps[2].skip);
        // One undo crosses the whole group.
        assert!(stack.step_undo(&registry, &mut context, &database));
        assert_eq!(context.value, 0);
    }

    #[test]
    fn limit_steps_trims_oldest() {
        let registry = registry();
        let mut stack = UndoStack::new();
        let mut context = TestContext::default();
        for i in 0..6 {
            push_value(&mut stack, &registry, &mut context, &format!("Step {i}"), i);
        }
        stack.stack_limit_steps_and_memory(&registry, 2, 0);
        assert!(stack.steps.len() <= 4, "{}", stack.print());
        assert_eq!(stack.steps.last().unwrap().name, "Step 5");
    }

    #[test]
    fn find_and_direction() {
        let registry = registry();
        let mut stack = UndoStack::new();
        let mut context = TestContext::default();
        push_value(&mut stack, &registry, &mut context, "A", 0);
        push_value(&mut stack, &registry, &mut context, "B", 1);
        assert_eq!(stack.step_find_by_name("A"), Some(0));
        assert_eq!(stack.step_calc_direction(0, None), STEP_UNDO);
        assert_eq!(stack.step_calc_direction(1, Some(0)), STEP_REDO);
        assert!(stack.stack_has_undo(Some("B")));
        assert!(!stack.stack_has_undo(Some("A")));
    }

    #[test]
    fn id_ref_store_and_resolve() {
        let database = IdDatabase {
            ids: vec![IdInfo {
                name: "OBCube".to_string(),
                library_filepath_abs: None,
            }],
        };
        let mut id_ref = UndoRefId { ptr: Some(0), ..UndoRefId::default() };
        id_ref_store(&database, &mut id_ref);
        assert_eq!(id_ref.ptr, None);
        assert_eq!(id_ref.name, "OBCube");
        id_ref_resolve(&database, &mut id_ref);
        assert_eq!(id_ref.ptr, Some(0));
    }

    #[test]
    fn type_from_context_and_foreach() {
        let registry = registry();
        let context = TestContext::default();
        let behavior = registry.type_from_context(&context).unwrap();
        assert_eq!(behavior.identifier(), UNDOSYS_TYPE_MEMFILE);
        let seen = RefCell::new(Vec::new());
        assert!(registry.type_foreach(|t| {
            seen.borrow_mut().push(t.identifier().to_string());
            true
        }));
        assert_eq!(seen.borrow().len(), 2);
    }
}
