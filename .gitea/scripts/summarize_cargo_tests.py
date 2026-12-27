#!/usr/bin/env python3

"""汇总 Cargo 测试结果，拒绝零通过或存在失败的假绿。"""

from __future__ import annotations

import os
import re
import sys
from pathlib import Path


RESULT_PATTERN = re.compile(
    r"^test result: .*\b(?P<passed>\d+) passed; "
    r"(?P<failed>\d+) failed; (?P<ignored>\d+) ignored;"
)


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print("usage: summarize_cargo_tests.py <log-directory>", file=sys.stderr)
        return 2

    log_dir = Path(argv[1])
    log_files = sorted(log_dir.glob("*.log"))
    totals = {"passed": 0, "failed": 0, "ignored": 0}
    suites = 0

    for log_file in log_files:
        for line in log_file.read_text(encoding="utf-8", errors="replace").splitlines():
            match = RESULT_PATTERN.match(line.strip())
            if match is None:
                continue
            suites += 1
            for key in totals:
                totals[key] += int(match.group(key))

    summary = (
        "Cargo 测试汇总："
        f"suites={suites} passed={totals['passed']} "
        f"failed={totals['failed']} ignored={totals['ignored']} "
        f"logs={len(log_files)}"
    )
    print(summary)

    summary_path = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary_path:
        with Path(summary_path).open("a", encoding="utf-8") as summary_file:
            summary_file.write("\n## Rust 核心测试\n\n")
            summary_file.write(f"- 测试套件：{suites}\n")
            summary_file.write(f"- 通过：{totals['passed']}\n")
            summary_file.write(f"- 失败：{totals['failed']}\n")
            summary_file.write(f"- 忽略：{totals['ignored']}\n")
            summary_file.write(f"- 日志文件：{len(log_files)}\n")

    if not log_files or suites == 0:
        print("::error::没有找到 Cargo 测试结果，拒绝假绿。", file=sys.stderr)
        return 1
    if totals["passed"] <= 0:
        print("::error::Cargo 测试通过数必须大于零。", file=sys.stderr)
        return 1
    if totals["failed"] != 0:
        print("::error::Cargo 测试存在失败项。", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
