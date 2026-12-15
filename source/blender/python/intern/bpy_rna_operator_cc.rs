//! Rust port of `source/blender/python/intern/bpy_rna_operator.cc`.
//!
//! `Operator.poll_message_set(message, *args)`: a static method storing
//! either a fixed string or a callable (plus extra args) that produces the
//! tooltip shown when an operator poll fails. Argument validation mirrors
//! the original exactly, including its error messages.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_operator.cc";
pub const ORIGINAL_LINES: u32 = 150;
pub const STATUS: &str = "written-partial";
// Omitted: CPython callable invocation and bContext poll-message storage
// (C-API runtime / window-manager state); validation + resolution ported.

#[derive(Clone, Debug, PartialEq)]
pub enum PollMessageArg { Str(String), Callable(u64), Other(&'static str) }

#[derive(Clone, Debug, PartialEq)]
pub enum PollMessage {
    Fixed(String),
    /// Callable id plus the extra positional args forwarded to it.
    Dynamic { callable: u64, args: Vec<PollMessageArg> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PollMessageError { pub kind: &'static str, pub message: String }

/// Validate `poll_message_set` arguments as upstream does.
pub fn poll_message_set(args: &[PollMessageArg]) -> Result<PollMessage, PollMessageError> {
    let Some(first) = args.first() else {
        return Err(PollMessageError { kind: "ValueError",
            message: "poll_message_set(message, ...): requires a message argument".into() });
    };
    match first {
        PollMessageArg::Str(s) => {
            if args.len() > 1 {
                return Err(PollMessageError { kind: "ValueError",
                    message: "poll_message_set(message): does not support additional arguments".into() });
            }
            Ok(PollMessage::Fixed(s.clone()))
        }
        PollMessageArg::Callable(id) =>
            Ok(PollMessage::Dynamic { callable: *id, args: args[1..].to_vec() }),
        PollMessageArg::Other(type_name) => Err(PollMessageError { kind: "TypeError",
            message: format!("poll_message_set(message, ...): expected at least 1 string or \
                              callable argument, got {type_name}") }),
    }
}

/// Resolve the stored message; the callable may return `None` (no tooltip).
pub fn poll_message_resolve<F: Fn(u64, &[PollMessageArg]) -> Option<String>>(
    msg: &PollMessage, call: F) -> Option<String> {
    match msg {
        PollMessage::Fixed(s) => Some(s.clone()),
        PollMessage::Dynamic { callable, args } => call(*callable, args),
    }
}

pub const POLL_MESSAGE_SET_METHOD: (&str, &str) = ("poll_message_set", "METH_VARARGS|METH_STATIC");

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation_matches_original() {
        assert_eq!(poll_message_set(&[]).unwrap_err().kind, "ValueError");
        assert!(poll_message_set(&[PollMessageArg::Str("no".into()),
                                   PollMessageArg::Str("x".into())]).is_err());
        assert_eq!(poll_message_set(&[PollMessageArg::Other("int")]).unwrap_err().kind, "TypeError");
        let m = poll_message_set(&[PollMessageArg::Callable(3), PollMessageArg::Str("a".into())]).unwrap();
        assert_eq!(poll_message_resolve(&m, |id, a| Some(format!("{id}:{}", a.len()))),
                   Some("3:1".into()));
        assert_eq!(poll_message_resolve(&PollMessage::Fixed("hi".into()), |_, _| None),
                   Some("hi".into()));
    }
}
