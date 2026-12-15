#!/usr/bin/env python3
"""Mechanical fixes for DNA-style mirror modules (makesdna baseline
1,113 errors, CI 49576967820):

1. `fn bitorassign`/`fn bitandassign` -> `bitor_assign`/`bitand_assign`
   (writers dropped the underscore; 596 of the baseline errors).
2. `field: Default::default()` where the field type is `[T; N]`, N > 32
   (no Default impl for large arrays) -> `core::array::from_fn(|_| ...)`.
3. Remove `Clone`/`PartialEq`/`Eq` from derives of structs whose body
   contains `c_void` (Box<c_void> is neither Clone nor PartialEq).

Usage: fix_dna_mechanical.py <mirror_dir>
"""
import os
import re
import sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def fix_file(path):
    text = open(path, encoding="utf-8", errors="replace").read()
    orig = text
    text = text.replace("fn bitorassign", "fn bitor_assign")
    text = text.replace("fn bitandassign", "fn bitand_assign")

    # field name -> array length, only when unambiguous in this file
    field_len = {}
    ambiguous = set()
    for m in re.finditer(r"pub\s+(?:r#)?(\w+):\s*\[[^\]]+;\s*(\d+)\]", text):
        name, n = m.group(1), int(m.group(2))
        if name in field_len and field_len[name] != n:
            ambiguous.add(name)
        field_len[name] = n
    for name in ambiguous:
        field_len.pop(name, None)

    def repl_default(m):
        name = m.group(2)
        if field_len.get(name, 0) > 32:
            return f"{m.group(1)}{name}: core::array::from_fn(|_| Default::default()),"
        return m.group(0)

    text = re.sub(r"(?m)^(\s*)(?:r#)?(\w+): Default::default\(\),$", repl_default, text)

    # derives on structs containing c_void
    def repl_derive(m):
        derive, between, body = m.group(1), m.group(2), m.group(3)
        if "c_void" not in body:
            return m.group(0)
        traits = [t.strip() for t in derive.split(",")]
        traits = [t for t in traits if t not in ("Clone", "PartialEq", "Eq")]
        if not traits:
            return between + body
        return f"#[derive({', '.join(traits)})]" + between + body

    text = re.sub(
        r"#\[derive\(([^)]*)\)\]((?:\s|//[^\n]*\n|#\[[^\]]*\]\n)*pub struct \w+(?:<[^>]*>)?\s*\{)([^}]*\})",
        repl_derive,
        text,
    )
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
    print(f"mechanically fixed {n} files under {sys.argv[1]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
