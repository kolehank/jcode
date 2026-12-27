#!/usr/bin/env python3

"""串行运行基线已验证的纯 Python 与 Shell 自检测试。"""

from __future__ import annotations

import subprocess
import sys
import time
from pathlib import Path


COMMANDS = (
    ("Discord 发布通知", ("python3", "-m", "unittest", "-v", "scripts/test_post_discord_release.py")),
    ("CI 工作流约束", ("python3", "tests/test_ci_workflow_guards.py")),
    ("托管安装路由", ("python3", "tests/test_install_justrust_hosted_ci.py")),
    ("公开构建产物", ("python3", "tests/test_public_release_builds.py")),
    ("发布 CI 约束", ("python3", "tests/test_release_ci.py")),
    ("Shell 平台约束", ("python3", "tests/test_bash_platform_guards.py")),
    ("快速发布", ("python3", "scripts/test_quick_release.py")),
    ("预览发布 reconciliation", ("python3", "scripts/test_reconcile_preview_release.py")),
    ("Linux 托管预览", ("python3", "tests/test_preview_linux_hosted.py")),
    ("公开版本核验", ("python3", "tests/test_verify_public_release.py")),
    ("发布任务监视", ("python3", "tests/test_watch_release_run.py")),
    (
        "发布脚本语法",
        (
            "bash",
            "-n",
            "scripts/install_justrust_ci.sh",
            "scripts/build_linux_compat.sh",
            "scripts/quick-release.sh",
        ),
    ),
)


def main() -> int:
    timeout_runner = Path(__file__).with_name("run_with_timeout.py")
    results: list[tuple[str, bool, float]] = []

    for label, command in COMMANDS:
        print(f"\n=== {label} ===", flush=True)
        started = time.monotonic()
        completed = subprocess.run(
            [sys.executable, str(timeout_runner), "300", *command],
            check=False,
        )
        elapsed = time.monotonic() - started
        passed = completed.returncode == 0
        results.append((label, passed, elapsed))
        print(
            f"{'PASS' if passed else 'FAIL'} {label}: "
            f"exit={completed.returncode} elapsed={elapsed:.1f}s",
            flush=True,
        )

    print("\n=== 自检测试汇总 ===")
    for label, passed, elapsed in results:
        print(f"{'PASS' if passed else 'FAIL'} {label} ({elapsed:.1f}s)")
    failures = sum(not passed for _, passed, _ in results)
    print(f"总计={len(results)} 通过={len(results) - failures} 失败={failures}")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
