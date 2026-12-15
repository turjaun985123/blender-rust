//! Rust port of `source/blender/nodes/intern/geometry_nodes_closure.cc`
//! (upstream 7d892b4e). Closure signatures (from closure-output /
//! evaluate-closure / closure-to-list nodes and builtins), linked
//! signature merging, and the multi-function-backed closure lazy
//! function layout. Node storage is a stand-in item list; merging rules
//! (type conflict -> none, structure conflict -> Dynamic) and the
//! usage-socket layout mirror upstream.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/geometry_nodes_closure.cc";
pub const ORIGINAL_LINES: u32 = 372;
pub const STATUS: &str =
    "written-partial: real lazy-function/multi-function execution omitted (layout and value stand-ins)";

pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_VECTOR: i32 = 1;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_INT: i32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum StructureType {
    Auto = 0,
    Single = 1,
    Dynamic = 2,
    Field = 3,
    Grid = 4,
    List = 5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosureSocketValueType {
    None,
    FloatCurve,
    VectorCurves,
    RgbCurves,
    ColorRamp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignatureItem {
    pub key: String,
    pub socket_type: i32,
    pub structure_type: StructureType,
}

impl SignatureItem {
    pub fn new(key: impl Into<String>, socket_type: i32) -> Self {
        Self { key: key.into(), socket_type, structure_type: StructureType::Auto }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClosureSignature {
    pub inputs: Vec<SignatureItem>,
    pub outputs: Vec<SignatureItem>,
}

fn add_unique(items: &mut Vec<SignatureItem>, item: SignatureItem) -> bool {
    if items.iter().any(|i| i.key == item.key) {
        return false;
    }
    items.push(item);
    true
}

impl ClosureSignature {
    pub fn find_input_index(&self, key: &str) -> Option<usize> {
        self.inputs.iter().position(|i| i.key == key)
    }
    pub fn find_output_index(&self, key: &str) -> Option<usize> {
        self.outputs.iter().position(|i| i.key == key)
    }
    pub fn set_auto_structure_types(&mut self) {
        for item in self.inputs.iter_mut().chain(self.outputs.iter_mut()) {
            item.structure_type = StructureType::Auto;
        }
    }

    /// Items are (name, socket_type, stored structure, inferred structure);
    /// unknown socket types (None) are skipped, as upstream.
    pub fn from_node_items(
        inputs: &[(String, Option<i32>, StructureType, StructureType)],
        outputs: &[(String, Option<i32>, StructureType, StructureType)],
        allow_auto: bool,
    ) -> ClosureSignature {
        let resolve = |stored: StructureType, inferred: StructureType| {
            if stored != StructureType::Auto {
                stored
            } else if allow_auto {
                StructureType::Auto
            } else {
                inferred
            }
        };
        let mut signature = ClosureSignature::default();
        for (name, ty, stored, inferred) in inputs {
            if let Some(ty) = ty {
                add_unique(
                    &mut signature.inputs,
                    SignatureItem {
                        key: name.clone(),
                        socket_type: *ty,
                        structure_type: resolve(*stored, *inferred),
                    },
                );
            }
        }
        for (name, ty, stored, inferred) in outputs {
            if let Some(ty) = ty {
                add_unique(
                    &mut signature.outputs,
                    SignatureItem {
                        key: name.clone(),
                        socket_type: *ty,
                        structure_type: resolve(*stored, *inferred),
                    },
                );
            }
        }
        signature
    }

    /// Closure-output node: inputs come from the paired input node (none
    /// when it is missing), outputs from the output node itself.
    pub fn from_closure_output_node(
        input_items: Option<&[(String, Option<i32>, StructureType, StructureType)]>,
        output_items: &[(String, Option<i32>, StructureType, StructureType)],
        allow_auto: bool,
    ) -> ClosureSignature {
        Self::from_node_items(input_items.unwrap_or(&[]), output_items, allow_auto)
    }

    /// Evaluate-closure node: input sockets are offset by one upstream
    /// (closure socket first); the item lists already reflect that here.
    pub fn from_evaluate_closure_node(
        input_items: &[(String, Option<i32>, StructureType, StructureType)],
        output_items: &[(String, Option<i32>, StructureType, StructureType)],
        allow_auto: bool,
    ) -> ClosureSignature {
        Self::from_node_items(input_items, output_items, allow_auto)
    }

    /// Closure-to-list: implicit single "Index" int input plus outputs
    /// with their stored structure types verbatim.
    pub fn from_closure_to_list_node(
        output_items: &[(String, Option<i32>, StructureType)],
    ) -> ClosureSignature {
        let mut signature = ClosureSignature::default();
        signature.inputs.push(SignatureItem {
            key: "Index".to_string(),
            socket_type: SOCK_INT,
            structure_type: StructureType::Single,
        });
        for (name, ty, structure) in output_items {
            if let Some(ty) = ty {
                add_unique(
                    &mut signature.outputs,
                    SignatureItem {
                        key: name.clone(),
                        socket_type: *ty,
                        structure_type: *structure,
                    },
                );
            }
        }
        signature
    }

    pub fn from_builtin(ty: ClosureSocketValueType) -> Option<ClosureSignature> {
        let item = |socket_type| SignatureItem::new("Value", socket_type);
        let mut signature = ClosureSignature::default();
        match ty {
            ClosureSocketValueType::None => return None,
            ClosureSocketValueType::FloatCurve => {
                signature.inputs.push(item(SOCK_FLOAT));
                signature.outputs.push(item(SOCK_FLOAT));
            }
            ClosureSocketValueType::VectorCurves => {
                signature.inputs.push(item(SOCK_VECTOR));
                signature.outputs.push(item(SOCK_VECTOR));
            }
            ClosureSocketValueType::RgbCurves => {
                signature.inputs.push(item(SOCK_RGBA));
                signature.outputs.push(item(SOCK_RGBA));
            }
            ClosureSocketValueType::ColorRamp => {
                signature.inputs.push(item(SOCK_FLOAT));
                signature.outputs.push(item(SOCK_RGBA));
            }
        }
        Some(signature)
    }
}

#[derive(Clone, Debug, Default)]
pub struct LinkedClosureSignatures {
    /// (signature, defines the signature)
    pub items: Vec<(ClosureSignature, bool)>,
}

impl LinkedClosureSignatures {
    pub fn has_type_definition(&self) -> bool {
        self.items.iter().any(|(_, defines)| *defines)
    }

    pub fn get_merged_signature(&self) -> Option<ClosureSignature> {
        fn merge_into(dst: &mut Vec<SignatureItem>, src: &[SignatureItem]) -> Option<()> {
            for item in src {
                if !add_unique(dst, item.clone()) {
                    let existing = dst.iter_mut().find(|i| i.key == item.key)?;
                    if existing.socket_type != item.socket_type {
                        return None;
                    }
                    if existing.structure_type != item.structure_type {
                        existing.structure_type = StructureType::Dynamic;
                    }
                }
            }
            Some(())
        }
        let mut signature = ClosureSignature::default();
        for (src, _) in &self.items {
            merge_into(&mut signature.inputs, &src.inputs)?;
            merge_into(&mut signature.outputs, &src.outputs)?;
        }
        Some(signature)
    }
}

/// Layout of the multi-function closure lazy function: main inputs and
/// outputs first (in multi-function param order), then one "Usage" input
/// per output and one "Usage" output per input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosureFunctionIndices {
    pub inputs_main: std::ops::Range<usize>,
    pub inputs_output_usages: std::ops::Range<usize>,
    pub outputs_main: std::ops::Range<usize>,
    pub outputs_input_usages: std::ops::Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosureLazyFunctionLayout {
    pub debug_name: &'static str,
    pub input_names: Vec<String>,
    pub output_names: Vec<String>,
    pub indices: ClosureFunctionIndices,
}

/// `params` are (name, is_output) for single-input/single-output params;
/// other categories are unsupported upstream (assert).
pub fn closure_lazy_function_layout(params: &[(&str, bool)]) -> ClosureLazyFunctionLayout {
    let mut input_names = Vec::new();
    let mut output_names = Vec::new();
    for (name, is_output) in params {
        if *is_output {
            output_names.push(name.to_string());
        } else {
            input_names.push(name.to_string());
        }
    }
    let inputs_main = 0..input_names.len();
    let outputs_main = 0..output_names.len();
    for _ in params.iter().filter(|(_, is_output)| *is_output) {
        input_names.push("Usage".to_string());
    }
    for _ in params.iter().filter(|(_, is_output)| !*is_output) {
        output_names.push("Usage".to_string());
    }
    let indices = ClosureFunctionIndices {
        inputs_output_usages: inputs_main.end..input_names.len(),
        outputs_input_usages: outputs_main.end..output_names.len(),
        inputs_main,
        outputs_main,
    };
    ClosureLazyFunctionLayout {
        debug_name: "Closure Multi Function",
        input_names,
        output_names,
        indices,
    }
}

/// Execute stand-in: input usages are all true; on multi-function failure
/// outputs fall back to the signature's default values.
pub fn execute_closure_multi_function(
    signature: &ClosureSignature,
    inputs: &[f64],
    run: &dyn Fn(&[f64]) -> Option<Vec<f64>>,
    defaults: &[f64],
) -> (Vec<f64>, Vec<bool>) {
    let input_usages = vec![true; signature.inputs.len()];
    let outputs = match run(inputs) {
        Some(values) => values,
        None => defaults.to_vec(),
    };
    (outputs, input_usages)
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClosureFromMultiFunction {
    pub signature: ClosureSignature,
    pub layout: ClosureLazyFunctionLayout,
    pub default_input_values: Vec<f64>,
    pub has_source_location: bool,
    pub has_eval_log: bool,
}

pub fn closure_from_multi_function(
    signature: ClosureSignature,
    params: &[(&str, bool)],
    default_input_values: Vec<f64>,
    has_source_location: bool,
    has_eval_log: bool,
) -> ClosureFromMultiFunction {
    ClosureFromMultiFunction {
        layout: closure_lazy_function_layout(params),
        signature,
        default_input_values,
        has_source_location,
        has_eval_log,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_signatures() {
        let ramp = ClosureSignature::from_builtin(ClosureSocketValueType::ColorRamp)
            .expect("signature");
        assert_eq!(ramp.inputs[0].key, "Value");
        assert_eq!(ramp.inputs[0].socket_type, SOCK_FLOAT);
        assert_eq!(ramp.outputs[0].socket_type, SOCK_RGBA);
        assert!(ClosureSignature::from_builtin(ClosureSocketValueType::None).is_none());
    }

    #[test]
    fn closure_to_list_has_index_input() {
        let signature = ClosureSignature::from_closure_to_list_node(&[(
            "Value".into(),
            Some(SOCK_FLOAT),
            StructureType::Field,
        )]);
        assert_eq!(signature.find_input_index("Index"), Some(0));
        assert_eq!(signature.inputs[0].structure_type, StructureType::Single);
        assert_eq!(signature.outputs[0].structure_type, StructureType::Field);
    }

    #[test]
    fn merged_signature_rules() {
        let mut a = ClosureSignature::default();
        a.inputs.push(SignatureItem::new("x", SOCK_FLOAT));
        let mut b = ClosureSignature::default();
        b.inputs.push(SignatureItem {
            key: "x".into(),
            socket_type: SOCK_FLOAT,
            structure_type: StructureType::Single,
        });
        let linked = LinkedClosureSignatures { items: vec![(a.clone(), true), (b, false)] };
        assert!(linked.has_type_definition());
        let merged = linked.get_merged_signature().expect("merged");
        assert_eq!(merged.inputs[0].structure_type, StructureType::Dynamic);
        let mut c = ClosureSignature::default();
        c.inputs.push(SignatureItem::new("x", SOCK_INT));
        let linked = LinkedClosureSignatures { items: vec![(a, false), (c, false)] };
        assert!(linked.get_merged_signature().is_none());
    }

    #[test]
    fn lazy_layout_usage_sockets() {
        let layout = closure_lazy_function_layout(&[("Input", false), ("Output", true)]);
        assert_eq!(layout.debug_name, "Closure Multi Function");
        assert_eq!(layout.input_names, vec!["Input", "Usage"]);
        assert_eq!(layout.output_names, vec!["Output", "Usage"]);
        assert_eq!(layout.indices.inputs_output_usages, 1..2);
    }
}
