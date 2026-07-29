#!/usr/bin/env python3
"""Reject outward Rust dependencies between clean-architecture layers."""

from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1] / "src"
RULES = {
    "domain": (r"crate::application(?:\b|::)", r"crate::infrastructure(?:\b|::)"),
    "application": (r"crate::infrastructure(?:\b|::)",),
}


def violations() -> list[str]:
    found: list[str] = []
    for layer, patterns in RULES.items():
        layer_root = ROOT / layer
        for path in sorted(layer_root.rglob("*.rs")):
            text = path.read_text(encoding="utf-8")
            for line_number, line in enumerate(text.splitlines(), start=1):
                for pattern in patterns:
                    if re.search(pattern, line):
                        relative = path.relative_to(ROOT.parent)
                        found.append(f"{relative}:{line_number}: forbidden dependency: {line.strip()}")
    return found


def main() -> int:
    found = violations()
    if found:
        print("Clean-architecture dependency violations:", file=sys.stderr)
        print("\n".join(found), file=sys.stderr)
        return 1

    print("Clean-architecture dependency direction is valid.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
