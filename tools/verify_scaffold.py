#!/usr/bin/env python3
"""Verify the scaffold mirror: manifest rows == scaffold files == expected.

Checks that docs/manifest.tsv has exactly the expected number of rows, that
every scaffold_path is unique, and that every scaffold file exists on disk.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    parser.add_argument("--expected", type=int, default=None,
                        help="expected scaffold file count (defaults to stats json)")
    args = parser.parse_args()
    root = Path(args.root).resolve()

    stats = json.loads((root / "docs" / "scaffold-stats.json").read_text(encoding="utf-8"))
    expected = args.expected if args.expected is not None else stats["original_files"]

    lines = (root / "docs" / "manifest.tsv").read_text(encoding="utf-8").splitlines()
    header, rows = lines[0], [line.split("\t") for line in lines[1:] if line]
    assert header == "original_path\tscaffold_path\tcategory\toriginal_lines\toriginal_bytes", header

    scaffold_paths = [row[1] for row in rows]
    assert len(rows) == expected, f"manifest rows {len(rows)} != expected {expected}"
    assert len(set(scaffold_paths)) == len(scaffold_paths), "duplicate scaffold paths in manifest"
    assert stats["original_files"] == expected, "stats original_files != expected"
    assert stats["scaffold_files"] == expected, "stats scaffold_files != expected"

    missing = [p for p in scaffold_paths if not (root / p).is_file()]
    assert not missing, f"{len(missing)} scaffold files missing, first: {missing[:5]}"

    code = sum(1 for row in rows if row[2] == "code")
    data = sum(1 for row in rows if row[2] == "data")
    assert code + data == expected
    assert code == stats["code_stubs"] and data == stats["data_stubs"]

    print(f"scaffold verification OK: {expected} files "
          f"({code} code stubs, {data} data stubs), 0 collisions, 0 missing")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except AssertionError as exc:
        print(f"scaffold verification FAILED: {exc}", file=sys.stderr)
        raise SystemExit(1)
