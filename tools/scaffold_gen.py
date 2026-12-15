#!/usr/bin/env python3
"""Generate the 1:1 file-by-file, folder-by-folder scaffold mirror of Blender.

Reads `git ls-files` from an upstream Blender checkout and writes, for every
tracked upstream file, exactly one scaffold counterpart at the same folder:

- code files (.cc .cpp .c .h .hh .hpp .py .glsl .osl .mm .cmake and
  CMakeLists.txt) -> Rust stub `<stem>_<ext>.rs` with a doc header, the
  original path/line-count constants, STATUS = "stub", and a TODO checklist
  of up to 30 declared symbol *names* regex-extracted from the original.
  No upstream code bodies are copied.
- everything else (binary/data/text assets) -> `<original_name>.stub`
  placeholder recording original path, byte size and category. Binary/data
  content is not copied; it stays an upstream / Git LFS reference.

Also writes docs/manifest.tsv and docs/scaffold-stats.json, asserts that the
scaffold count equals the upstream tracked-file count, and asserts zero
target-path collisions.

Usage:
    python3 tools/scaffold_gen.py [--upstream ~/workspace/blender] [--out .]
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

CODE_EXTS = {".cc", ".cpp", ".c", ".h", ".hh", ".hpp", ".py", ".glsl", ".osl", ".mm", ".cmake"}
TEXT_EXTS = {
    ".txt", ".md", ".json", ".po", ".rst", ".yml", ".yaml", ".toml", ".xml",
    ".svg", ".diff", ".bat", ".cmd", ".sh", ".in", ".cfg", ".ini",
}
MAX_SYMBOLS = 30

# Declared symbol *names* only. These patterns intentionally capture just an
# identifier, never a signature or a body.
SYMBOL_PATTERNS = [
    re.compile(r"^\s*(?:class|struct|enum(?:\s+class)?|union|namespace)\s+([A-Za-z_][A-Za-z0-9_]*)", re.M),
    re.compile(r"^\s*def\s+([A-Za-z_][A-Za-z0-9_]*)", re.M),
    re.compile(r"^\s*class\s+([A-Za-z_][A-Za-z0-9_]*)", re.M),
    # C/C++/GLSL/OSL function definitions at line start: `ret name(` and not
    # ending in a semicolon on the same line (rough declaration filter).
    re.compile(
        r"^[A-Za-z_][\w:<>,*& ]*?\b([A-Za-z_][A-Za-z0-9_]*)\s*\([^;{}]*\)\s*(?:const\s*)?\{?\s*$",
        re.M,
    ),
]
SYMBOL_DENYLIST = {
    "if", "for", "while", "switch", "return", "sizeof", "else", "do", "case",
    "public", "private", "protected", "static", "inline", "void", "int",
    "float", "double", "bool", "char", "auto", "template", "typename",
}


def git_ls_files(upstream: Path) -> list[str]:
    out = subprocess.run(
        ["git", "-C", str(upstream), "ls-files", "-z"],
        check=True, capture_output=True,
    ).stdout
    return [p for p in out.decode("utf-8", "surrogateescape").split("\0") if p]


def git_head(upstream: Path) -> str:
    return subprocess.run(
        ["git", "-C", str(upstream), "rev-parse", "--short", "HEAD"],
        check=True, capture_output=True, text=True,
    ).stdout.strip()


def scaffold_path_for(original: str) -> tuple[str, str]:
    """Return (scaffold relative path, category) for an upstream path."""
    folder, _, name = original.rpartition("/")
    stem, dot, ext = name.rpartition(".")
    suffix = f".{ext}" if dot else ""
    if suffix.lower() in CODE_EXTS or name == "CMakeLists.txt":
        if name == "CMakeLists.txt":
            stub_name = "CMakeLists_txt.rs"
        else:
            stub_name = f"{stem}_{ext}.rs"
        category = "code"
    else:
        stub_name = f"{name}.stub"
        category = "data"
    return (f"{folder}/{stub_name}" if folder else stub_name), category


def extract_symbols(text: str) -> list[str]:
    seen: list[str] = []
    for pattern in SYMBOL_PATTERNS:
        for match in pattern.finditer(text):
            name = match.group(1)
            if name in SYMBOL_DENYLIST or name in seen:
                continue
            seen.append(name)
            if len(seen) >= MAX_SYMBOLS:
                return seen
    return seen


def rust_escape(value: str) -> str:
    return value.replace("\\", "\\\\").replace('"', '\\"')


def code_stub(original: str, commit: str, lines: int, symbols: list[str]) -> str:
    todo = "\n".join(f"// - [ ] {name}" for name in symbols) or "// - [ ] (no declared symbols extracted)"
    return (
        f"//! Scaffold stub for upstream Blender file `{original}`.\n"
        f"//!\n"
        f"//! Upstream commit: {commit}. Status: stub — 0% converted.\n"
        f"//! This file mirrors the upstream folder layout 1:1. It contains no\n"
        f"//! copied upstream code, only the original path, its line count, and\n"
        f"//! a checklist of declared symbol names to convert.\n"
        f"\n"
        f"/// Path of the original file in the upstream Blender repository.\n"
        f'pub const ORIGINAL_PATH: &str = "{rust_escape(original)}";\n'
        f"\n"
        f"/// Line count of the original file at the scaffolded upstream commit.\n"
        f"pub const ORIGINAL_LINES: u32 = {lines};\n"
        f"\n"
        f"/// Conversion status of this file.\n"
        f'pub const STATUS: &str = "stub";\n'
        f"\n"
        f"// TODO(convert): declared symbols in the original, to be implemented in Rust:\n"
        f"{todo}\n"
    )


def data_stub(original: str, commit: str, size: int, category: str) -> str:
    return (
        f"Scaffold placeholder for upstream Blender file: {original}\n"
        f"Upstream commit: {commit}\n"
        f"Category: {category}\n"
        f"Original bytes: {size}\n"
        f"Status: stub - 0% converted\n"
        f"\n"
        f"Binary/data content is not copied into this repository. The original\n"
        f"file remains an upstream / Git LFS reference at the path above; this\n"
        f"placeholder exists so the scaffold mirrors the upstream tree 1:1.\n"
    )


def remove_previous_mirror(out: Path) -> None:
    manifest = out / "docs" / "manifest.tsv"
    if not manifest.is_file():
        return
    for line in manifest.read_text(encoding="utf-8").splitlines()[1:]:
        parts = line.split("\t")
        if len(parts) < 2:
            continue
        target = (out / parts[1]).resolve()
        if str(target).startswith(str(out.resolve()) + os.sep) and target.is_file():
            target.unlink()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream", default=os.path.expanduser("~/workspace/blender"))
    parser.add_argument("--out", default=str(Path(__file__).resolve().parent.parent))
    args = parser.parse_args()

    upstream = Path(os.path.expanduser(args.upstream)).resolve()
    out = Path(os.path.expanduser(args.out)).resolve()
    if not (upstream / ".git").exists():
        print(f"error: upstream is not a git checkout: {upstream}", file=sys.stderr)
        return 1

    commit = git_head(upstream)
    originals = git_ls_files(upstream)

    remove_previous_mirror(out)

    rows: list[tuple[str, str, str, int, int]] = []
    seen_targets: dict[str, str] = {}
    case_insensitive: dict[str, str] = {}
    ci_collisions = 0
    categories: Counter[str] = Counter()
    top_folders: Counter[str] = Counter()
    extensions: Counter[str] = Counter()
    directories: set[str] = set()

    for original in originals:
        scaffold_rel, category = scaffold_path_for(original)
        if scaffold_rel in seen_targets:
            print(
                f"error: target collision: {original} and {seen_targets[scaffold_rel]}"
                f" both map to {scaffold_rel}",
                file=sys.stderr,
            )
            return 1
        seen_targets[scaffold_rel] = original
        lowered = scaffold_rel.lower()
        if lowered in case_insensitive and case_insensitive[lowered] != scaffold_rel:
            ci_collisions += 1
        case_insensitive[lowered] = scaffold_rel

        source = upstream / original
        # Submodule gitlinks (lib/linux_x64 etc.) are directories / absent.
        if source.is_file():
            raw = source.read_bytes()
            size = len(raw)
        else:
            raw = b""
            size = 0

        suffix = Path(original).suffix.lower()
        if category == "code" or suffix in TEXT_EXTS or Path(original).name == "CMakeLists.txt":
            lines = raw.count(b"\n") + (1 if raw and not raw.endswith(b"\n") else 0)
        else:
            lines = 0

        target = out / scaffold_rel
        target.parent.mkdir(parents=True, exist_ok=True)
        if category == "code":
            symbols = extract_symbols(raw.decode("utf-8", "ignore"))
            target.write_text(code_stub(original, commit, lines, symbols), encoding="utf-8")
        else:
            target.write_text(data_stub(original, commit, size, category), encoding="utf-8")

        rows.append((original, scaffold_rel, category, lines, size))
        categories[category] += 1
        top_folders[original.split("/", 1)[0] if "/" in original else "(root)"] += 1
        extensions[suffix.lstrip(".") or "(none)"] += 1
        folder = original.rpartition("/")[0]
        while folder:
            directories.add(folder)
            folder = folder.rpartition("/")[0]

    assert len(rows) == len(originals), (len(rows), len(originals))
    assert len(seen_targets) == len(originals), "scaffold target count mismatch"

    docs = out / "docs"
    docs.mkdir(parents=True, exist_ok=True)
    with (docs / "manifest.tsv").open("w", encoding="utf-8", newline="\n") as fh:
        fh.write("original_path\tscaffold_path\tcategory\toriginal_lines\toriginal_bytes\n")
        for row in rows:
            fh.write("\t".join(str(field) for field in row) + "\n")

    stats = {
        "upstream_repo": "https://projects.blender.org/blender/blender",
        "upstream_commit": commit,
        "original_files": len(originals),
        "scaffold_files": len(rows),
        "code_stubs": categories["code"],
        "data_stubs": categories["data"],
        "directories": len(directories),
        "converted_files": 0,
        "converted_percent": 0,
        "by_top_folder": dict(sorted(top_folders.items())),
        "by_extension": dict(sorted(extensions.items(), key=lambda kv: (-kv[1], kv[0]))),
    }
    (docs / "scaffold-stats.json").write_text(
        json.dumps(stats, indent=2) + "\n", encoding="utf-8"
    )

    print(f"upstream commit: {commit}")
    print(f"original files:  {len(originals)}")
    print(f"scaffold files:  {len(rows)} (code stubs {categories['code']}, data stubs {categories['data']})")
    print(f"directories:     {len(directories)}")
    print(f"target collisions: 0 exact, {ci_collisions} case-insensitive")
    print("count equality asserted: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
