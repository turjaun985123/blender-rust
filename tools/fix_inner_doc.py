#!/usr/bin/env python3
"""Convert `//!` inner doc comments to plain `//` comments under a mirror
module directory, and report uncommented prose lines in file headers
(before ORIGINAL_PATH) that are not `use` lines.

Writers placed `//!` blocks after the header consts, which rustc rejects
(E0753) when the file is wired as a module. Text is preserved.

Usage: fix_inner_doc.py <mirror_dir>
"""
import os
import re
import sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def main() -> int:
    mirror = os.path.join(REPO, sys.argv[1])
    n_files = n_lines = 0
    prose = []
    for root, dirs, names in os.walk(mirror):
        dirs.sort()
        for name in sorted(names):
            if not name.endswith(".rs"):
                continue
            path = os.path.join(root, name)
            text = open(path, encoding="utf-8", errors="replace").read()
            new, n = re.subn(r"(?m)^(\s*)//!", r"\1//", text)
            # Inner attributes (#![allow...]) placed mid-file are also
            # rejected when wired as a module; crate lib.rs carries the
            # allows. Comment them out, preserving the text.
            new, n2 = re.subn(r"(?m)^(\s*)#!\[", r"\1// #![", new)
            n += n2
            if n:
                open(path, "w", encoding="utf-8").write(new)
                n_files += 1
                n_lines += n
                text = new
            for i, line in enumerate(text.splitlines(), 1):
                if "ORIGINAL_PATH" in line:
                    break
                s = line.strip()
                if s and not s.startswith("//") and not s.startswith("use "):
                    prose.append((os.path.relpath(path, REPO), i, s[:100]))
    print(f"converted {n_lines} //! lines in {n_files} files under {sys.argv[1]}")
    for p, i, s in prose:
        print(f"PROSE {p}:{i}: {s}")
    print(f"prose header lines: {len(prose)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
