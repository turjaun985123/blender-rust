//! Numeric input for modal operators: typed values, units and increment handling.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_numinput.hh";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written-partial: numeric parsing/apply logic over stand-ins; unit-system conversion recorded as actions";

/// Preprocessor constants declared by the header (name, value text).
pub const DEFINES: &[(&str, &str)] = &[
    ("NUM_STR_REP_LEN", "64"),
    ("NUM_MAX_ELEMENTS", "3"),
    ("NUM_MODAL_INCREMENT_UP", "18"),
    ("NUM_MODAL_INCREMENT_DOWN", "19"),
];
pub fn define_value(name: &str) -> Option<&'static str> {
    DEFINES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}
pub const NUM_STR_REP_LEN: i64 = 64;
pub const NUM_MAX_ELEMENTS: i64 = 3;
pub const NUM_MODAL_INCREMENT_UP: i64 = 18;
pub const NUM_MODAL_INCREMENT_DOWN: i64 = 19;

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "bContext"),
    ("struct", "wmEvent"),
    ("struct", "UnitSettings"),
    ("struct", "NumInput"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_numinput_double_is_int", signature: "bool ED_numinput_double_is_int(double value)", category: "editor" },
    FunctionSpec { name: "initNumInput", signature: "void initNumInput(NumInput *n)", category: "editor" },
    FunctionSpec { name: "outputNumInput", signature: "void outputNumInput(NumInput *n, char *str, const UnitSettings &unit_settings)", category: "editor" },
    FunctionSpec { name: "hasNumInput", signature: "bool hasNumInput(const NumInput *n)", category: "editor" },
    FunctionSpec { name: "applyNumInput", signature: "bool applyNumInput(NumInput *n, float *vec)", category: "editor" },
    FunctionSpec { name: "handleNumInput", signature: "bool handleNumInput(bContext *C, NumInput *n, const wmEvent *event)", category: "editor" },
    FunctionSpec { name: "user_string_to_number", signature: "bool user_string_to_number(bContext *C, const char *str, const UnitSettings &unit, int type, double *r_value, double *r_value_no_units, bool use_single_line_error, char **r_error)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug, Default)]
pub struct NumInput { pub values: [f64; 3], pub count: usize, pub text: String,
    pub active_index: usize, pub increment: f64 }
impl NumInput {
    pub fn init(values: &[f64]) -> Self {
        let mut input = NumInput { count: values.len().min(NUM_MAX_ELEMENTS as usize),
            increment: 0.1, ..Default::default() };
        for (i, v) in values.iter().take(3).enumerate() { input.values[i] = *v; }
        input
    }
    pub fn has_input(&self) -> bool { !self.text.is_empty() }
    pub fn handle_char(&mut self, ch: char) -> bool {
        if ch.is_ascii_digit() || matches!(ch, '.' | '-' | '+' | '/' | '*' | '(' | ')') {
            if self.text.len() < NUM_STR_REP_LEN as usize { self.text.push(ch); return true; }
        }
        false
    }
    pub fn backspace(&mut self) { self.text.pop(); }
    /// Evaluate the typed expression for the active element (simple
    /// left-to-right arithmetic over + - * /).
    pub fn apply(&mut self) -> Option<f64> {
        let value = user_string_to_number(&self.text)?;
        if self.active_index < self.count { self.values[self.active_index] = value; }
        Some(value)
    }
    pub fn modal_increment(&mut self, up: bool, precise: bool) {
        let step = self.increment * if precise { 0.1 } else { 1.0 };
        if self.active_index < self.count {
            self.values[self.active_index] += if up { step } else { -step };
        }
    }
    pub fn output(&self) -> Vec<f64> { self.values[..self.count].to_vec() }
}
pub fn user_string_to_number(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.is_empty() { return None; }
    let mut total: Option<f64> = None;
    let mut op = '+';
    let mut current = String::new();
    let mut chars: Vec<char> = text.chars().collect();
    chars.push('+');
    for ch in chars {
        if matches!(ch, '+' | '-' | '*' | '/') && !current.is_empty() {
            let value: f64 = current.parse().ok()?;
            total = Some(match (total, op) {
                (None, _) => value,
                (Some(t), '+') => t + value,
                (Some(t), '-') => t - value,
                (Some(t), '*') => t * value,
                (Some(t), '/') => if value == 0.0 { return None } else { t / value },
                (Some(t), _) => t,
            });
            op = ch; current.clear();
        } else { current.push(ch); }
    }
    total
}
pub fn double_is_int(value: f64) -> bool { value.fract() == 0.0 && value.abs() < 9.0e15 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_numinput_double_is_int").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
