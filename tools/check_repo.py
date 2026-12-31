#!/usr/bin/env python3
"""Repository invariants: docs index coverage, prose budgets and source line ceiling."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"
INDEX = DOCS / "README.md"
TRUST = {"live", "reference", "proposal", "historical"}
LINE_CEILING = 500
ROW = re.compile(r"^\|\s*\[[^\]]+\]\(([^)]+)\)\s*\|\s*([a-z]+)\s*\|\s*([^|]+?)\s*\|")


def fail(message: str) -> None:
    print(f"FAIL: {message}", file=sys.stderr)


def check_docs() -> bool:
    ok = True
    if not INDEX.is_file():
        fail("missing docs/README.md")
        return False
    listed: dict[Path, tuple[str, str]] = {}
    for line in INDEX.read_text().splitlines():
        match = ROW.match(line)
        if not match:
            continue
        rel, trust, budget = (part.strip() for part in match.groups())
        target = (DOCS / rel).resolve()
        if not target.is_file() or DOCS not in target.parents:
            fail(f"docs/README.md lists missing doc: {rel}")
            ok = False
            continue
        if trust not in TRUST:
            fail(f"docs/README.md has invalid trust label for {rel}: {trust}")
            ok = False
        if target in listed:
            fail(f"docs/README.md lists {rel} more than once")
            ok = False
        listed[target] = (trust, budget)

    maintained = {p.resolve() for p in DOCS.rglob("*.md") if p.resolve() != INDEX.resolve()}
    for path in sorted(maintained - set(listed)):
        fail(f"doc is not listed in docs/README.md: {path.relative_to(DOCS)}")
        ok = False
    for path in sorted(set(listed) & maintained):
        _trust, budget = listed[path]
        if budget == "generated":
            continue
        if not budget.isdigit():
            fail(f"doc budget must be an integer or 'generated': {path.relative_to(DOCS)}")
            ok = False
            continue
        lines = len(path.read_text().splitlines())
        limit = int(budget)
        if lines > limit:
            fail(f"{path.relative_to(DOCS)} has {lines} lines, budget is {limit}")
            ok = False
    return ok


def check_sources() -> bool:
    ok = True
    for folder in ("src", "tests"):
        base = ROOT / folder
        if not base.exists():
            continue
        for path in sorted(base.rglob("*.rs")):
            lines = len(path.read_text().splitlines())
            if lines > LINE_CEILING:
                fail(f"{path.relative_to(ROOT)} has {lines} lines, ceiling is {LINE_CEILING}")
                ok = False
    return ok


def check_justfile() -> bool:
    ok = True
    recipes = {"install", "uninstall", "dist", "package"}
    for line in (ROOT / "justfile").read_text().splitlines():
        match = re.match(r"^([a-zA-Z][a-zA-Z0-9_-]*)\b[^:]*:", line)
        if match and match.group(1) in recipes:
            fail(
                f"justfile must not expose end-user distribution recipe `{match.group(1)}`; "
                "keep packaging/install.sh and packaging/package.sh standalone"
            )
            ok = False
    for script in ("packaging/install.sh", "packaging/package.sh"):
        text = (ROOT / script).read_text()
        if "just " in text:
            fail(f"{script} must not instruct users to run just")
            ok = False
    return ok


def main() -> int:
    ok = check_docs() and check_sources() and check_justfile()
    if ok:
        print("repository invariants OK")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
