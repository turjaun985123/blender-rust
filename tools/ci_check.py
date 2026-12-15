#!/usr/bin/env python3
"""CI check runner: run a cargo command with JSON messages, count compiler
errors/warnings, print a ledger-ready summary plus the first errors in
human form, and exit with cargo's exit code.

Usage: ci_check.py <label> -- <cargo args...>
Example: ci_check.py blenlib -- check --manifest-path crates/blenlib/Cargo.toml
"""
import collections
import json
import subprocess
import sys

MAX_SHOWN = 40


def main() -> int:
    label = sys.argv[1]
    assert sys.argv[2] == "--"
    rest = sys.argv[3:]
    if "--" in rest:  # libtest args after second --
        i = rest.index("--")
        cargo_args, test_args = rest[:i], rest[i:]
    else:
        cargo_args, test_args = rest, []
    cmd = ["cargo"] + cargo_args + ["--message-format=json"] + test_args
    print("+", " ".join(cmd), flush=True)
    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            text=True)
    errors, warnings = [], 0
    tests_passed = tests_failed = tests_ignored = 0
    by_file = collections.Counter()
    by_code = collections.Counter()
    for line in proc.stdout:
        line = line.strip()
        if not line.startswith("{"):
            if line:
                print(line)
            m = __import__("re").match(
                r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", line)
            if m:
                tests_passed += int(m.group(1))
                tests_failed += int(m.group(2))
                tests_ignored += int(m.group(3))
            continue
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            print(line)
            continue
        if msg.get("reason") != "compiler-message":
            continue
        m = msg["message"]
        level = m.get("level", "")
        if level == "error":
            errors.append(m)
            spans = m.get("spans") or []
            primary = next((s for s in spans if s.get("is_primary")), None)
            if primary:
                by_file[primary["file_name"]] += 1
            code = (m.get("code") or {}).get("code")
            if code:
                by_code[code] += 1
        elif level == "warning":
            warnings += 1
    rc = proc.wait()

    print(f"\n=== {label}: cargo exit {rc}, {len(errors)} errors, {warnings} warnings ===")
    if by_code:
        print("errors by code:", dict(by_code.most_common(15)))
    if by_file:
        print(f"files with errors: {len(by_file)}")
        for f, n in by_file.most_common():
            print(f"  {n:5d}  {f}")
    print("compact error list (file:line:col code message):")
    for m in errors:
        spans = m.get("spans") or []
        primary = next((s for s in spans if s.get("is_primary")), None)
        loc = (f"{primary['file_name']}:{primary['line_start']}:{primary['column_start']}"
               if primary else "?")
        code = (m.get("code") or {}).get("code", "-")
        print(f"  {loc} {code} {m.get('message', '')}")
    for m in errors[:MAX_SHOWN]:
        rendered = (m.get("rendered") or m.get("message", "")).rstrip()
        print(rendered)
        print("---")
    if len(errors) > MAX_SHOWN:
        print(f"... and {len(errors) - MAX_SHOWN} more errors (see counts above)")
    # Machine-readable line for the ledger.
    print(f"LEDGER {label} exit={rc} errors={len(errors)} warnings={warnings} "
          f"files_with_errors={len(by_file)} tests_passed={tests_passed} "
          f"tests_failed={tests_failed} tests_ignored={tests_ignored}")
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
