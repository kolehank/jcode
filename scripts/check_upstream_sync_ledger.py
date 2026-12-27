#!/usr/bin/env python3
"""Check the upstream sync ledger against git history.

The fork syncs upstream with cherry-pick instead of merging, so GitHub keeps
reporting `behind N` even for content that is already in the tree. The ledger
(`docs/UPSTREAM_SYNC_LEDGER.md`) records which upstream commits were actually
carried over so that number stays explainable.

This check catches the two ways the ledger can drift:

- a listed SHA that no longer resolves to an upstream commit (typo, or a SHA
  from a different repository);
- an upstream SHA referenced in a fork commit message that is missing from the
  ledger (someone synced a batch and forgot to add its rows).

It requires the `upstream/master` remote-tracking ref for the ancestry checks;
without it only the duplicate/format checks run, so it stays usable from a
plain clone of the fork.
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEDGER = ROOT / "docs" / "UPSTREAM_SYNC_LEDGER.md"
SHA9 = re.compile(r"`([0-9a-f]{9})`")


def git(*args: str, check: bool = True) -> str:
    result = subprocess.run(
        ["git", *args],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if check and result.returncode != 0:
        raise SystemExit(f"git {' '.join(args)} failed:\n{result.stderr}")
    return result.stdout


def ledger_rows(text: str) -> list[tuple[str, str]]:
    """Return (sha, status) for every table row that names a 9-char SHA."""
    rows: list[tuple[str, str]] = []
    for line in text.splitlines():
        if not line.startswith("|") or "`" not in line:
            continue
        m = SHA9.search(line)
        if not m:
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        status = cells[3].strip("`") if len(cells) > 3 else "?"
        rows.append((m.group(1), status))
    return rows


def main() -> int:
    if not LEDGER.exists():
        print(f"missing ledger: {LEDGER}", file=sys.stderr)
        return 1

    rows = ledger_rows(LEDGER.read_text())
    if not rows:
        print("ledger has no entries", file=sys.stderr)
        return 1

    errors: list[str] = []
    seen: dict[str, int] = {}
    for sha, _status in rows:
        seen[sha] = seen.get(sha, 0) + 1
    for sha, count in seen.items():
        if count > 1:
            errors.append(f"duplicate ledger entry: {sha} ({count}x)")

    has_upstream = (
        subprocess.run(
            ["git", "rev-parse", "--verify", "--quiet", "upstream/master^{commit}"],
            cwd=ROOT,
            capture_output=True,
        ).returncode
        == 0
    )

    if has_upstream:
        upstream_commits = set(git("rev-list", "upstream/master").split())
        for sha, _status in rows:
            full = git("rev-parse", "--verify", "--quiet", sha + "^{commit}", check=False).strip()
            if not full:
                errors.append(f"ledger SHA does not resolve: {sha}")
            elif full not in upstream_commits:
                errors.append(f"ledger SHA is not in upstream/master ancestry: {sha}")

        base = git("merge-base", "master", "upstream/master").strip()
        # Only `sync:` batch commits must record their upstream picks. Other
        # commits (docs, fixes, release prep) may legitimately mention an
        # upstream SHA without carrying its content, e.g. a fetch HEAD pointer.
        log = git("log", f"{base}..master", "--format=%H%x1f%s%x1f%B%x1e")
        referenced = set()
        for record in log.split("\x1e"):
            record = record.strip()
            if not record:
                continue
            sha, subject, body = (record.split("\x1f") + ["", ""])[:3]
            if not subject.strip().lower().startswith("sync:"):
                continue
            body = re.sub(r"\b[0-9a-f]{7,40}\.{2,3}[0-9a-f]{7,40}\b", "", body)
            for token in re.findall(r"\b([0-9a-f]{9})\b", body):
                if token in seen:
                    continue
                full = git("rev-parse", "--verify", "--quiet", token + "^{commit}", check=False).strip()
                if full and full in upstream_commits:
                    referenced.add((sha[:9], token))
        for commit, token in sorted(referenced):
            errors.append(
                f"upstream commit in sync batch {commit} missing from ledger: {token}"
            )
    else:
        print("note: upstream/master ref absent; skipping ancestry checks")

    if errors:
        print("Upstream sync ledger problems:")
        for err in errors:
            print(f"  - {err}")
        return 1

    counts: dict[str, int] = {}
    for _sha, status in rows:
        counts[status] = counts.get(status, 0) + 1
    summary = ", ".join(f"{k}={v}" for k, v in sorted(counts.items()))
    print(f"Upstream sync ledger OK: entries={len(rows)} ({summary})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
