#!/usr/bin/env python3
"""Manual Clone/PartialEq for DNA structs containing `c_void` fields.

Box<c_void> is neither Clone nor PartialEq, so writers' derives fail;
removing the derives cascades into every parent struct (CI 49577510643:
818 errors, 68 files). Instead generate manual impls:

- Clone: every field cloned, except `Option<Box<...c_void>>` runtime
  pointers become None (upstream DNA copy resets runtime data; the
  pointee type is unknown so it cannot be cloned honestly).
  Raw `*mut c_void` fields copy the pointer, as C struct copy does.
- PartialEq: every field compared; runtime pointers compare by
  identity (both None, or same allocation), raw pointers by value.

Also fixes remaining large-array `Default::default()` in
`impl Default for X` blocks using X's own field types (ambiguous
field names across structs defeated the first mechanical pass).

Usage: fix_dna_clone_eq.py <mirror_dir>
"""
import os
import re
import sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MARKER = "// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py"

STRUCT_RE = re.compile(
    r"(?P<attrs>(?:#\[[^\]]*\]\s*|//[^\n]*\n)*)"
    r"pub struct (?P<name>\w+)(?P<gen><[^>]*>)?\s*\{(?P<body>[^}]*)\}",
    re.S,
)
FIELD_RE = re.compile(r"pub\s+(?P<name>r#\w+|\w+):\s*(?P<type>[^,]+?)(?:,|$)")


def fields_of(body):
    return [(m.group("name"), m.group("type").strip()) for m in FIELD_RE.finditer(body)]


def fix_file(path):
    text = open(path, encoding="utf-8", errors="replace").read()
    orig = text
    structs = {}
    for m in STRUCT_RE.finditer(text):
        structs[m.group("name")] = (m.group("attrs"), m.group("gen") or "", fields_of(m.group("body")))

    # large-array Default inside impl Default for X
    def repl_impl(m):
        name, body = m.group(1), m.group(2)
        if name not in structs:
            return m.group(0)
        ftypes = dict(structs[name][2])

        def repl_field(fm):
            fname = fm.group(2)
            ftype = ftypes.get(fname, ftypes.get("r#" + fname, ""))
            am = re.match(r"\[[^\]]+;\s*(\d+)\]", ftype)
            if am and int(am.group(1)) > 32:
                return f"{fm.group(1)}{fname}: core::array::from_fn(|_| Default::default()),"
            return fm.group(0)

        body = re.sub(r"(?m)^(\s*)(?:r#)?(\w+): Default::default\(\),$", repl_field, body)
        return f"impl Default for {name} {{{body}}}"

    text = re.sub(r"impl Default for (\w+) \{((?:[^{}]|\{[^{}]*\})*)\}", repl_impl, text)

    # manual Clone/PartialEq for c_void structs lacking them
    impls = []
    for name, (attrs, gen, fields) in structs.items():
        if gen:
            continue  # generic structs handled by their own impls
        if not any("c_void" in t for _, t in fields):
            continue
        derive = ""
        dm = re.search(r"#\[derive\(([^)]*)\)\]", attrs)
        if dm:
            derive = dm.group(1)
        has_clone = "Clone" in derive or re.search(rf"impl Clone for {name}\b", text)
        has_eq = "PartialEq" in derive or re.search(rf"impl PartialEq for {name}\b", text)
        if has_clone and has_eq:
            continue
        if not has_clone:
            parts = []
            for fname, ftype in fields:
                if "c_void" in ftype and "Box" in ftype:
                    parts.append(f"{fname}: None")
                elif "c_void" in ftype:
                    parts.append(f"{fname}: self.{fname}")
                else:
                    parts.append(f"{fname}: self.{fname}.clone()")
            impls.append(
                f"impl Clone for {name} {{\n    fn clone(&self) -> Self {{\n"
                f"        Self {{ {', '.join(parts)} }}\n    }}\n}}"
            )
        if not has_eq:
            cmps = []
            for fname, ftype in fields:
                if "c_void" in ftype and "Box" in ftype:
                    cmps.append(
                        f"(match (&self.{fname}, &other.{fname}) "
                        f"{{ (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }})"
                    )
                else:
                    cmps.append(f"self.{fname} == other.{fname}")
            impls.append(
                f"impl PartialEq for {name} {{\n    fn eq(&self, other: &Self) -> bool {{\n"
                f"        {' && '.join(cmps) if cmps else 'true'}\n    }}\n}}"
            )
    if impls and MARKER not in text:
        text = text.rstrip() + "\n\n" + MARKER + "\n" + "\n".join(impls) + "\n"
    if text != orig:
        open(path, "w", encoding="utf-8").write(text)
        return 1
    return 0


def main() -> int:
    mirror = os.path.join(REPO, sys.argv[1])
    n = 0
    for root, dirs, names in os.walk(mirror):
        dirs.sort()
        for name in sorted(names):
            if name.endswith(".rs"):
                n += fix_file(os.path.join(root, name))
    print(f"clone/eq fixed {n} files under {sys.argv[1]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
