//! Rust port of upstream Blender file
//! `extern/gmock/include/gmock/gmock-spec-builders.h`
//! (GoogleMock, third-party; Google Inc., BSD-3-Clause).
//!
//! Upstream commit: 7d892b4e. Implements the expectation machinery:
//! `Expectation`/`ExpectationSet`/`Sequence`/`InSequence`, clause-order
//! checking for `ON_CALL`/`EXPECT_CALL` specs (`With`, `Times`,
//! `InSequence`, `After`, `WillOnce`, `WillRepeatedly`,
//! `RetiresOnSaturation`, `WillByDefault`), `FunctionMocker` dispatch
//! (matching, saturation, retirement, prerequisites, uninteresting-call
//! reactions), the `Mock` registry, and `MockFunction`. Argument
//! matchers arrive as predicates (the matcher types live in
//! gmock-matchers.h); actions are closures (gmock-actions.h).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "extern/gmock/include/gmock/gmock-spec-builders.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2148;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: gtest failure reporting, global g_gmock_mutex locking, leaked-mock detection and ON_CALL/EXPECT_CALL macro syntax unported";

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;
use std::sync::Mutex;

/// `Cardinality` (defined in gmock-cardinalities.h; the subset this
/// header's logic needs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cardinality {
    pub min: i32,
    /// `None` = unbounded.
    pub max: Option<i32>,
}
impl Cardinality {
    pub fn exactly(n: i32) -> Self { Self { min: n, max: Some(n) } }
    pub fn at_least(n: i32) -> Self { Self { min: n, max: None } }
    pub fn at_most(n: i32) -> Self { Self { min: 0, max: Some(n) } }
    pub fn between(min: i32, max: i32) -> Self {
        Self { min, max: Some(max) }
    }
    pub fn any_number() -> Self { Self { min: 0, max: None } }
    pub fn is_satisfied_by(&self, count: i32) -> bool {
        count >= self.min && self.max.is_none_or(|m| count <= m)
    }
    pub fn is_saturated_by(&self, count: i32) -> bool {
        self.max.is_some_and(|m| count >= m)
    }
    pub fn is_over_saturated_by(&self, count: i32) -> bool {
        self.max.is_some_and(|m| count > m)
    }
    pub fn describe(&self) -> String {
        match (self.min, self.max) {
            (0, None) => "any number of times".to_owned(),
            (n, Some(m)) if n == m => format!("exactly {n} time(s)"),
            (n, None) => format!("at least {n} time(s)"),
            (0, Some(m)) => format!("at most {m} time(s)"),
            (n, Some(m)) => format!("between {n} and {m} times"),
        }
    }
}

/// `internal::CallReaction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallReaction {
    Allow,
    Warn,
    Fail,
}

/// `ExpectationBase`: shared state behind an `Expectation` handle.
#[derive(Debug)]
pub struct ExpectationBase {
    pub file: String,
    pub line: i32,
    pub source_text: String,
    pub description: String,
    cardinality: Cardinality,
    cardinality_specified: bool,
    call_count: i32,
    retired: bool,
    pub retires_on_saturation: bool,
    prerequisites: Vec<Expectation>,
    /// Number of `WillOnce` actions, for the action-count check.
    pub once_action_count: usize,
    pub repeated_action_specified: bool,
}
impl ExpectationBase {
    pub fn new(file: &str, line: i32, source_text: &str) -> Self {
        Self {
            file: file.to_owned(),
            line,
            source_text: source_text.to_owned(),
            description: String::new(),
            // Default cardinality is inferred from WillOnce count;
            // start as Exactly(1) like a bare EXPECT_CALL.
            cardinality: Cardinality::exactly(1),
            cardinality_specified: false,
            call_count: 0,
            retired: false,
            retires_on_saturation: false,
            prerequisites: Vec::new(),
            once_action_count: 0,
            repeated_action_specified: false,
        }
    }
    pub fn cardinality(&self) -> Cardinality { self.cardinality }
    pub fn cardinality_specified(&self) -> bool { self.cardinality_specified }
    pub fn set_cardinality(&mut self, c: Cardinality) {
        self.cardinality = c;
    }
    /// `SpecifyCardinality` / `UntypedTimes`.
    pub fn specify_cardinality(&mut self, c: Cardinality) {
        self.cardinality = c;
        self.cardinality_specified = true;
    }
    pub fn call_count(&self) -> i32 { self.call_count }
    pub fn increment_call_count(&mut self) { self.call_count += 1; }
    pub fn is_retired(&self) -> bool { self.retired }
    pub fn retire(&mut self) { self.retired = true; }
    pub fn retire_all_prerequisites(&mut self) {
        for p in &self.prerequisites {
            p.retire();
        }
    }
    pub fn is_satisfied(&self) -> bool {
        self.cardinality.is_satisfied_by(self.call_count)
    }
    pub fn is_saturated(&self) -> bool {
        self.cardinality.is_saturated_by(self.call_count)
    }
    pub fn is_over_saturated(&self) -> bool {
        self.cardinality.is_over_saturated_by(self.call_count)
    }
    pub fn all_prerequisites_are_satisfied(&self) -> bool {
        self.prerequisites.iter().all(|p| p.is_satisfied())
    }
    pub fn find_unsatisfied_prerequisites(&self, out: &mut ExpectationSet) {
        for p in &self.prerequisites {
            if !p.is_satisfied() {
                *out += p.clone();
            }
        }
    }
    pub fn add_prerequisite(&mut self, e: Expectation) {
        self.prerequisites.push(e);
    }
    pub fn describe_location(&self) -> String {
        format!("{}:{}", self.file, self.line)
    }
    pub fn describe_call_count(&self) -> String {
        format!("called {} time(s), expected {}", self.call_count,
                self.cardinality.describe())
    }
    /// `CheckActionCountIfNotDone`: more `WillOnce` actions than the
    /// cardinality allows is a spec error (unless WillRepeatedly).
    pub fn check_action_count(&self) -> Option<String> {
        if let Some(max) = self.cardinality.max {
            if self.once_action_count as i32 > max
                && !self.repeated_action_specified
            {
                return Some(format!(
                    "too many WillOnce actions ({}) for cardinality {}",
                    self.once_action_count, self.cardinality.describe()));
            }
        }
        None
    }
}

/// `Expectation`: handle to shared expectation state; the default is
/// the null handle `Sequence` starts from.
#[derive(Clone, Default)]
pub struct Expectation {
    base: Option<Rc<RefCell<ExpectationBase>>>,
}
impl std::fmt::Debug for Expectation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Expectation({})",
               if self.base.is_some() { "set" } else { "null" })
    }
}
impl Expectation {
    pub fn new(base: Rc<RefCell<ExpectationBase>>) -> Self {
        Self { base: Some(base) }
    }
    pub fn is_null(&self) -> bool { self.base.is_none() }
    pub fn base(&self) -> Option<&Rc<RefCell<ExpectationBase>>> {
        self.base.as_ref()
    }
    pub fn is_satisfied(&self) -> bool {
        self.base.as_ref().is_none_or(|b| b.borrow().is_satisfied())
    }
    pub fn retire(&self) {
        if let Some(b) = &self.base {
            b.borrow_mut().retire();
        }
    }
    pub fn add_prerequisite(&self, e: Expectation) {
        if let Some(b) = &self.base {
            if !e.is_null() {
                b.borrow_mut().add_prerequisite(e);
            }
        }
    }
}
impl PartialEq for Expectation {
    fn eq(&self, other: &Self) -> bool {
        match (&self.base, &other.base) {
            (None, None) => true,
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}
impl Eq for Expectation {}

/// `ExpectationSet`.
#[derive(Clone, Debug, Default)]
pub struct ExpectationSet {
    expectations: Vec<Expectation>,
}
impl ExpectationSet {
    pub fn new() -> Self { Self::default() }
    pub fn size(&self) -> usize { self.expectations.len() }
    pub fn is_empty(&self) -> bool { self.expectations.is_empty() }
    pub fn iter(&self) -> std::slice::Iter<'_, Expectation> {
        self.expectations.iter()
    }
    pub fn all_satisfied(&self) -> bool {
        self.expectations.iter().all(|e| e.is_satisfied())
    }
}
impl From<Expectation> for ExpectationSet {
    fn from(e: Expectation) -> Self {
        Self { expectations: vec![e] }
    }
}
impl std::ops::AddAssign<Expectation> for ExpectationSet {
    fn add_assign(&mut self, e: Expectation) {
        self.expectations.push(e);
    }
}
impl std::ops::AddAssign<&ExpectationSet> for ExpectationSet {
    fn add_assign(&mut self, other: &ExpectationSet) {
        self.expectations.extend(other.expectations.iter().cloned());
    }
}
impl PartialEq for ExpectationSet {
    fn eq(&self, other: &Self) -> bool {
        self.expectations == other.expectations
    }
}
impl Eq for ExpectationSet {}

/// `Sequence`: expectations added form a prerequisite chain.
#[derive(Debug, Default)]
pub struct Sequence {
    last_expectation: RefCell<Expectation>,
}
impl Sequence {
    pub fn new() -> Self { Self::default() }
    pub fn add_expectation(&self, expectation: &Expectation) {
        let last = self.last_expectation.borrow().clone();
        expectation.add_prerequisite(last);
        *self.last_expectation.borrow_mut() = expectation.clone();
    }
}

thread_local! {
    static IN_SEQUENCE_LAST: RefCell<Option<Expectation>> =
        const { RefCell::new(None) };
    static IN_SEQUENCE_DEPTH: RefCell<usize> = const { RefCell::new(0) };
}

/// `InSequence`: while alive, newly created expectations are sequenced
/// in creation order.
pub struct InSequence {
    _private: (),
}
impl InSequence {
    pub fn new() -> Self {
        IN_SEQUENCE_DEPTH.with(|d| *d.borrow_mut() += 1);
        Self { _private: () }
    }
}
impl Default for InSequence {
    fn default() -> Self { Self::new() }
}
impl Drop for InSequence {
    fn drop(&mut self) {
        IN_SEQUENCE_DEPTH.with(|d| {
            let mut depth = d.borrow_mut();
            *depth = depth.saturating_sub(1);
            if *depth == 0 {
                IN_SEQUENCE_LAST.with(|l| *l.borrow_mut() = None);
            }
        });
    }
}
/// Called when an expectation is created; chains it if an `InSequence`
/// is active on this thread.
pub fn register_expectation_for_in_sequence(e: &Expectation) {
    IN_SEQUENCE_DEPTH.with(|d| {
        if *d.borrow() > 0 {
            IN_SEQUENCE_LAST.with(|l| {
                let mut last = l.borrow_mut();
                if let Some(prev) = last.take() {
                    e.add_prerequisite(prev);
                }
                *last = Some(e.clone());
            });
        }
    });
}

/// Clause ordering state (`TypedExpectation::Clause` /
/// `UntypedOnCallSpecBase::Clause`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Clause {
    None = 0,
    With = 1,
    Times = 2,
    InSequence = 3,
    After = 4,
    WillOnce = 5,
    WillRepeatedly = 6,
    RetiresOnSaturation = 7,
    WillByDefault = 8,
}

/// An action over the argument tuple.
pub type Action<Args, R> = Rc<dyn Fn(&Args) -> R>;
/// Argument-matcher predicate (from `With(...)` / the call's matchers).
pub type ArgumentPredicate<Args> = Rc<dyn Fn(&Args) -> bool>;

/// `OnCallSpec<F>`: default-behaviour spec.
pub struct OnCallSpec<Args, R> {
    pub file: String,
    pub line: i32,
    predicate: ArgumentPredicate<Args>,
    extra_predicate: Option<ArgumentPredicate<Args>>,
    action: Option<Action<Args, R>>,
    last_clause: Clause,
    pub spec_errors: Vec<String>,
}
impl<Args, R> OnCallSpec<Args, R> {
    pub fn new(file: &str, line: i32, predicate: ArgumentPredicate<Args>) -> Self {
        Self {
            file: file.to_owned(), line, predicate,
            extra_predicate: None, action: None,
            last_clause: Clause::None, spec_errors: Vec::new(),
        }
    }
    pub fn with(&mut self, extra: ArgumentPredicate<Args>) -> &mut Self {
        if self.last_clause >= Clause::With {
            self.spec_errors.push(
                ".With() must be the first clause in an ON_CALL()".to_owned());
        }
        self.last_clause = Clause::With;
        self.extra_predicate = Some(extra);
        self
    }
    pub fn will_by_default(&mut self, action: Action<Args, R>) -> &mut Self {
        if self.last_clause >= Clause::WillByDefault {
            self.spec_errors.push(
                ".WillByDefault() must appear exactly once".to_owned());
        }
        self.last_clause = Clause::WillByDefault;
        self.action = Some(action);
        self
    }
    pub fn matches(&self, args: &Args) -> bool {
        (self.predicate)(args)
            && self.extra_predicate.as_ref().is_none_or(|p| p(args))
    }
    pub fn get_action(&self) -> Option<&Action<Args, R>> {
        if self.last_clause != Clause::WillByDefault {
            return None;
        }
        self.action.as_ref()
    }
}

/// `TypedExpectation<F>`: one `EXPECT_CALL` spec.
pub struct TypedExpectation<Args, R> {
    base: Rc<RefCell<ExpectationBase>>,
    predicate: ArgumentPredicate<Args>,
    extra_predicate: Option<ArgumentPredicate<Args>>,
    once_actions: VecDeque<Action<Args, R>>,
    repeated_action: Option<Action<Args, R>>,
    last_clause: Clause,
    pub spec_errors: Vec<String>,
}
impl<Args, R> TypedExpectation<Args, R> {
    pub fn new(
        file: &str, line: i32, source_text: &str,
        predicate: ArgumentPredicate<Args>,
    ) -> Self {
        Self {
            base: Rc::new(RefCell::new(ExpectationBase::new(
                file, line, source_text))),
            predicate, extra_predicate: None,
            once_actions: VecDeque::new(), repeated_action: None,
            last_clause: Clause::None, spec_errors: Vec::new(),
        }
    }
    pub fn handle(&self) -> Expectation {
        Expectation::new(Rc::clone(&self.base))
    }
    pub fn base(&self) -> &Rc<RefCell<ExpectationBase>> { &self.base }
    fn expect_clause(&mut self, clause: Clause, message: &str) {
        if self.last_clause > clause {
            self.spec_errors.push(message.to_owned());
        }
        if clause > self.last_clause {
            self.last_clause = clause;
        }
    }
    pub fn with(&mut self, extra: ArgumentPredicate<Args>) -> &mut Self {
        if self.last_clause == Clause::With {
            self.spec_errors.push(
                ".With() cannot appear more than once".to_owned());
        } else {
            self.expect_clause(Clause::With,
                ".With() must be the first clause in an EXPECT_CALL()");
        }
        self.last_clause = Clause::With;
        self.extra_predicate = Some(extra);
        self
    }
    pub fn description(&mut self, name: &str) -> &mut Self {
        self.base.borrow_mut().description = name.to_owned();
        self
    }
    pub fn times(&mut self, cardinality: Cardinality) -> &mut Self {
        self.expect_clause(Clause::Times,
            ".Times() cannot appear after .InSequence(), .After(), \
             .WillOnce(), .WillRepeatedly(), or .RetiresOnSaturation()");
        self.base.borrow_mut().specify_cardinality(cardinality);
        self
    }
    pub fn times_exactly(&mut self, n: i32) -> &mut Self {
        self.times(Cardinality::exactly(n))
    }
    pub fn in_sequence(&mut self, sequence: &Sequence) -> &mut Self {
        self.expect_clause(Clause::InSequence,
            ".InSequence() cannot appear after .After(), .WillOnce(), \
             .WillRepeatedly(), or .RetiresOnSaturation()");
        sequence.add_expectation(&self.handle());
        self
    }
    pub fn after(&mut self, prerequisites: &ExpectationSet) -> &mut Self {
        self.expect_clause(Clause::After,
            ".After() cannot appear after .WillOnce(), \
             .WillRepeatedly(), or .RetiresOnSaturation()");
        for e in prerequisites.iter() {
            self.handle().add_prerequisite(e.clone());
        }
        self
    }
    pub fn will_once(&mut self, action: Action<Args, R>) -> &mut Self {
        self.expect_clause(Clause::WillOnce,
            ".WillOnce() cannot appear after .WillRepeatedly() or \
             .RetiresOnSaturation()");
        self.once_actions.push_back(action);
        let mut base = self.base.borrow_mut();
        base.once_action_count = self.once_actions.len();
        if !base.cardinality_specified() {
            base.set_cardinality(
                Cardinality::exactly(self.once_actions.len() as i32));
        }
        self
    }
    pub fn will_repeatedly(&mut self, action: Action<Args, R>) -> &mut Self {
        if self.last_clause == Clause::WillRepeatedly {
            self.spec_errors.push(
                ".WillRepeatedly() cannot appear more than once".to_owned());
        } else {
            self.expect_clause(Clause::WillRepeatedly,
                ".WillRepeatedly() cannot appear after \
                 .RetiresOnSaturation()");
        }
        self.last_clause = Clause::WillRepeatedly;
        self.repeated_action = Some(action);
        self.base.borrow_mut().repeated_action_specified = true;
        self
    }
    pub fn retires_on_saturation(&mut self) -> &mut Self {
        self.expect_clause(Clause::RetiresOnSaturation,
            ".RetiresOnSaturation() must be the last clause");
        self.base.borrow_mut().retires_on_saturation = true;
        self
    }
    pub fn matches(&self, args: &Args) -> bool {
        (self.predicate)(args)
            && self.extra_predicate.as_ref().is_none_or(|p| p(args))
    }
    pub fn is_retired(&self) -> bool { self.base.borrow().is_retired() }
    /// Take the action for the next call: queued `WillOnce` first, then
    /// `WillRepeatedly`.
    pub fn next_action(&mut self) -> Option<Action<Args, R>> {
        self.once_actions.pop_front()
            .or_else(|| self.repeated_action.clone())
    }
}

/// Shared handle returned by `EXPECT_CALL` construction, so clause
/// methods can be chained after registration with the mocker.
pub struct TypedExpectationHandle<Args, R>(
    pub Rc<RefCell<TypedExpectation<Args, R>>>,
);
impl<Args, R> Clone for TypedExpectationHandle<Args, R> {
    fn clone(&self) -> Self { Self(Rc::clone(&self.0)) }
}
impl<Args, R> TypedExpectationHandle<Args, R> {
    pub fn handle(&self) -> Expectation { self.0.borrow().handle() }
    pub fn with(self, p: ArgumentPredicate<Args>) -> Self {
        self.0.borrow_mut().with(p); self
    }
    pub fn description(self, name: &str) -> Self {
        self.0.borrow_mut().description(name); self
    }
    pub fn times(self, c: Cardinality) -> Self {
        self.0.borrow_mut().times(c); self
    }
    pub fn times_exactly(self, n: i32) -> Self {
        self.0.borrow_mut().times_exactly(n); self
    }
    pub fn in_sequence(self, s: &Sequence) -> Self {
        self.0.borrow_mut().in_sequence(s); self
    }
    pub fn after(self, set: &ExpectationSet) -> Self {
        self.0.borrow_mut().after(set); self
    }
    pub fn will_once(self, a: Action<Args, R>) -> Self {
        self.0.borrow_mut().will_once(a); self
    }
    pub fn will_repeatedly(self, a: Action<Args, R>) -> Self {
        self.0.borrow_mut().will_repeatedly(a); self
    }
    pub fn retires_on_saturation(self) -> Self {
        self.0.borrow_mut().retires_on_saturation(); self
    }
}

/// `UntypedFunctionMockerBase` contract.
pub trait UntypedFunctionMockerBase {
    fn name(&self) -> &str;
    fn verify_and_clear_expectations(&mut self) -> bool;
    fn clear_default_actions(&mut self);
}

/// `FunctionMocker<F>`: owns specs/expectations and dispatches calls.
pub struct FunctionMocker<Args, R> {
    name: String,
    owner: Option<usize>,
    on_call_specs: Vec<Rc<RefCell<OnCallSpec<Args, R>>>>,
    expectations: Vec<Rc<RefCell<TypedExpectation<Args, R>>>>,
    pub reaction: CallReaction,
    /// Recorded uninteresting calls / failures (gtest reporting in C++).
    pub uninteresting_calls: Vec<String>,
    pub failures: Vec<String>,
}
impl<Args, R> FunctionMocker<Args, R> {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(), owner: None,
            on_call_specs: Vec::new(), expectations: Vec::new(),
            reaction: CallReaction::Warn,
            uninteresting_calls: Vec::new(), failures: Vec::new(),
        }
    }
    pub fn set_owner_and_name(&mut self, owner: usize, name: &str) {
        self.owner = Some(owner);
        self.name = name.to_owned();
    }
    pub fn owner(&self) -> Option<usize> { self.owner }

    /// `AddNewOnCallSpec` (the `ON_CALL` path).
    pub fn add_new_on_call_spec(
        &mut self, file: &str, line: i32, predicate: ArgumentPredicate<Args>,
    ) -> Rc<RefCell<OnCallSpec<Args, R>>> {
        let spec = Rc::new(RefCell::new(OnCallSpec::new(file, line, predicate)));
        self.on_call_specs.push(Rc::clone(&spec));
        spec
    }
    /// `AddNewExpectation` (the `EXPECT_CALL` path).
    pub fn add_new_expectation(
        &mut self, file: &str, line: i32, source_text: &str,
        predicate: ArgumentPredicate<Args>,
    ) -> TypedExpectationHandle<Args, R> {
        let exp = Rc::new(RefCell::new(TypedExpectation::new(
            file, line, source_text, predicate)));
        register_expectation_for_in_sequence(&exp.borrow().handle());
        self.expectations.push(Rc::clone(&exp));
        TypedExpectationHandle(exp)
    }
    /// `With(matchers...)` entry point producing a `MockSpec`.
    pub fn with(
        self: &Rc<RefCell<Self>>, predicate: ArgumentPredicate<Args>,
    ) -> MockSpec<Args, R> {
        MockSpec { mocker: Rc::clone(self), predicate }
    }

    fn find_matching_expectation(
        &self, args: &Args,
    ) -> Option<Rc<RefCell<TypedExpectation<Args, R>>>> {
        // Newest first, skipping retired and prerequisite-blocked specs,
        // matching upstream's search over active expectations.
        self.expectations.iter().rev().find(|e| {
            let e = e.borrow();
            !e.is_retired()
                && e.base().borrow().all_prerequisites_are_satisfied()
                && e.matches(args)
        }).cloned()
    }
    fn perform_default_action(&self, args: &Args) -> Option<R> {
        // Most recently defined matching ON_CALL wins.
        for spec in self.on_call_specs.iter().rev() {
            let spec = spec.borrow();
            if spec.matches(args) {
                if let Some(action) = spec.get_action() {
                    return Some(action(args));
                }
            }
        }
        None
    }
    /// `Invoke(args...)` / `InvokeWith`.
    pub fn invoke(&mut self, args: &Args) -> Option<R> {
        if let Some(exp) = self.find_matching_expectation(args) {
            let action = {
                let mut exp = exp.borrow_mut();
                let base = Rc::clone(exp.base());
                {
                    let mut b = base.borrow_mut();
                    b.increment_call_count();
                    if b.is_over_saturated() {
                        self.failures.push(format!(
                            "{}: mock function {} called more times than expected ({})",
                            b.describe_location(), self.name,
                            b.describe_call_count()));
                    }
                    if b.retires_on_saturation && b.is_saturated() {
                        b.retire();
                        b.retire_all_prerequisites();
                    }
                }
                exp.next_action()
            };
            if let Some(action) = action {
                return Some(action(args));
            }
            return self.perform_default_action(args);
        }
        // Uninteresting call.
        match self.reaction {
            CallReaction::Allow => {}
            CallReaction::Warn => self.uninteresting_calls.push(format!(
                "uninteresting mock function call: {}", self.name)),
            CallReaction::Fail => self.failures.push(format!(
                "uninteresting mock function call: {}", self.name)),
        }
        self.perform_default_action(args)
    }
    pub fn expectation_count(&self) -> usize { self.expectations.len() }
}
impl<Args, R> UntypedFunctionMockerBase for FunctionMocker<Args, R> {
    fn name(&self) -> &str { &self.name }
    fn verify_and_clear_expectations(&mut self) -> bool {
        let mut ok = true;
        for exp in &self.expectations {
            let exp = exp.borrow();
            let base = exp.base().borrow();
            if !base.is_satisfied() {
                ok = false;
                self.failures.push(format!(
                    "{}: expectation not satisfied: {} ({})",
                    base.describe_location(), base.source_text,
                    base.describe_call_count()));
            }
            if let Some(err) = base.check_action_count() {
                ok = false;
                self.failures.push(err);
            }
        }
        self.expectations.clear();
        ok
    }
    fn clear_default_actions(&mut self) {
        self.on_call_specs.clear();
    }
}

/// `MockSpec<F>`: intermediate between `With(...)` and
/// `ON_CALL`/`EXPECT_CALL` clause chains.
pub struct MockSpec<Args, R> {
    mocker: Rc<RefCell<FunctionMocker<Args, R>>>,
    predicate: ArgumentPredicate<Args>,
}
impl<Args, R> MockSpec<Args, R> {
    pub fn on_call(
        self, file: &str, line: i32,
    ) -> Rc<RefCell<OnCallSpec<Args, R>>> {
        self.mocker.borrow_mut()
            .add_new_on_call_spec(file, line, self.predicate)
    }
    pub fn expect_call(
        self, file: &str, line: i32, source_text: &str,
    ) -> TypedExpectationHandle<Args, R> {
        self.mocker.borrow_mut()
            .add_new_expectation(file, line, source_text, self.predicate)
    }
}

/// `ReferenceOrValueWrapper<T>`.
pub enum ReferenceOrValueWrapper<'a, T> {
    Reference(&'a T),
    Value(T),
}
impl<T> ReferenceOrValueWrapper<'_, T> {
    pub fn get(&self) -> &T {
        match self {
            Self::Reference(r) => r,
            Self::Value(v) => v,
        }
    }
}

/// `Cleanup`: run a closure on drop (uninteresting-call / failure
/// cleanup handlers).
pub struct Cleanup<F: FnMut()> {
    f: Option<F>,
}
impl<F: FnMut()> Cleanup<F> {
    pub fn new(f: F) -> Self { Self { f: Some(f) } }
    pub fn cancel(&mut self) { self.f = None; }
}
impl<F: FnMut()> Drop for Cleanup<F> {
    fn drop(&mut self) {
        if let Some(mut f) = self.f.take() {
            f();
        }
    }
}

/// `Mock` registry: per-mock reaction and leak allowance, keyed by id
/// (the C++ registry keys by object address under a global mutex).
#[derive(Clone, Copy, Debug)]
struct MockState {
    reaction: CallReaction,
    leak_allowed: bool,
}
static MOCK_REGISTRY: Mutex<Option<HashMap<usize, MockState>>> =
    Mutex::new(None);

fn with_registry<R>(f: impl FnOnce(&mut HashMap<usize, MockState>) -> R) -> R {
    let mut guard = MOCK_REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
    f(guard.get_or_insert_with(HashMap::new))
}

/// `testing::Mock` utilities.
pub struct Mock;
impl Mock {
    pub fn register(mock_id: usize, reaction: CallReaction) {
        with_registry(|m| {
            m.insert(mock_id, MockState { reaction, leak_allowed: false });
        });
    }
    pub fn unregister(mock_id: usize) {
        with_registry(|m| { m.remove(&mock_id); });
    }
    pub fn allow_leak(mock_id: usize) {
        with_registry(|m| {
            m.entry(mock_id)
                .or_insert(MockState {
                    reaction: CallReaction::Warn, leak_allowed: false })
                .leak_allowed = true;
        });
    }
    pub fn is_leak_allowed(mock_id: usize) -> bool {
        with_registry(|m| m.get(&mock_id).is_some_and(|s| s.leak_allowed))
    }
    pub fn allow_uninteresting_calls(mock_id: usize) {
        Self::set_reaction(mock_id, CallReaction::Allow);
    }
    pub fn warn_uninteresting_calls(mock_id: usize) {
        Self::set_reaction(mock_id, CallReaction::Warn);
    }
    pub fn fail_uninteresting_calls(mock_id: usize) {
        Self::set_reaction(mock_id, CallReaction::Fail);
    }
    fn set_reaction(mock_id: usize, reaction: CallReaction) {
        with_registry(|m| {
            m.entry(mock_id)
                .or_insert(MockState { reaction, leak_allowed: false })
                .reaction = reaction;
        });
    }
    pub fn reaction_on_uninteresting_calls(mock_id: usize) -> CallReaction {
        with_registry(|m| m.get(&mock_id)
            .map_or(CallReaction::Warn, |s| s.reaction))
    }
    pub fn is_nice(mock_id: usize) -> bool {
        Self::reaction_on_uninteresting_calls(mock_id) == CallReaction::Allow
    }
    pub fn is_naggy(mock_id: usize) -> bool {
        Self::reaction_on_uninteresting_calls(mock_id) == CallReaction::Warn
    }
    pub fn is_strict(mock_id: usize) -> bool {
        Self::reaction_on_uninteresting_calls(mock_id) == CallReaction::Fail
    }
}

/// `MockFunction<F>`: a mock callable with `EXPECT_CALL`/`ON_CALL`
/// support, for callback-style interfaces.
pub struct MockFunction<Args, R> {
    mocker: Rc<RefCell<FunctionMocker<Args, R>>>,
}
impl<Args, R> MockFunction<Args, R> {
    pub fn new(name: &str) -> Self {
        Self { mocker: Rc::new(RefCell::new(FunctionMocker::new(name))) }
    }
    pub fn expect_call(
        &self, predicate: ArgumentPredicate<Args>,
    ) -> TypedExpectationHandle<Args, R> {
        self.mocker.borrow_mut()
            .add_new_expectation(file!(), line!() as i32,
                                 "EXPECT_CALL(mock_function, Call(...))",
                                 predicate)
    }
    pub fn on_call(
        &self, predicate: ArgumentPredicate<Args>,
    ) -> Rc<RefCell<OnCallSpec<Args, R>>> {
        self.mocker.borrow_mut()
            .add_new_on_call_spec(file!(), line!() as i32, predicate)
    }
    pub fn call(&self, args: &Args) -> Option<R> {
        self.mocker.borrow_mut().invoke(args)
    }
    pub fn verify_and_clear_expectations(&self) -> bool {
        self.mocker.borrow_mut().verify_and_clear_expectations()
    }
    pub fn mocker(&self) -> &Rc<RefCell<FunctionMocker<Args, R>>> {
        &self.mocker
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn always<Args: 'static>() -> ArgumentPredicate<Args> {
        Rc::new(|_| true)
    }
    #[test]
    fn expect_call_dispatch_and_verify() {
        let f = MockFunction::<i32, i32>::new("Call");
        f.expect_call(Rc::new(|a: &i32| *a > 0))
            .times_exactly(2)
            .will_once(Rc::new(|a: &i32| a * 10))
            .will_repeatedly(Rc::new(|a: &i32| a * 100));
        assert_eq!(f.call(&1), Some(10));
        assert_eq!(f.call(&2), Some(200));
        assert!(f.verify_and_clear_expectations());
    }
    #[test]
    fn on_call_default_and_uninteresting() {
        let f = MockFunction::<i32, i32>::new("Call");
        f.on_call(always()).borrow_mut()
            .will_by_default(Rc::new(|a: &i32| -a));
        assert_eq!(f.call(&5), Some(-5));
        assert_eq!(f.mocker().borrow().uninteresting_calls.len(), 1);
    }
    #[test]
    fn sequence_prerequisites() {
        let f = MockFunction::<i32, i32>::new("Call");
        let seq = Sequence::new();
        f.expect_call(Rc::new(|a: &i32| *a == 1))
            .in_sequence(&seq)
            .will_once(Rc::new(|_| 1));
        f.expect_call(Rc::new(|a: &i32| *a == 2))
            .in_sequence(&seq)
            .will_once(Rc::new(|_| 2));
        // Second is blocked until the first is satisfied: falls through
        // to uninteresting (no default), then order works.
        assert_eq!(f.call(&2), None);
        assert_eq!(f.call(&1), Some(1));
        assert_eq!(f.call(&2), Some(2));
        assert!(f.verify_and_clear_expectations());
    }
    #[test]
    fn clause_order_errors_recorded() {
        let f = MockFunction::<i32, i32>::new("Call");
        let h = f.expect_call(always())
            .will_once(Rc::new(|a: &i32| *a))
            .with(always());
        assert!(!h.0.borrow().spec_errors.is_empty());
        Mock::register(999_001, CallReaction::Allow);
        assert!(Mock::is_nice(999_001));
        Mock::fail_uninteresting_calls(999_001);
        assert!(Mock::is_strict(999_001));
        Mock::unregister(999_001);
    }
    #[test]
    fn cardinality_semantics() {
        let c = Cardinality::between(1, 2);
        assert!(!c.is_satisfied_by(0));
        assert!(c.is_satisfied_by(2));
        assert!(c.is_saturated_by(2));
        assert!(c.is_over_saturated_by(3));
    }
}
