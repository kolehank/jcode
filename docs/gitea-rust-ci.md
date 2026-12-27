# Gitea Rust CI

本文档说明 `huang.ke/jcode` 在国内 Gitea runner 上运行的 Rust CI。实现范围仅限新增 `.gitea/` 工作流、自包含辅助脚本与本文档，不修改源码、测试、构建配置、锁文件或既有自动化文件。本任务属于纯 CI 基建新增，architect 门禁豁免，不适用业务架构评审。

## 触发方式与串行约束

工作流名为 `Rust CI`，在以下事件触发：

- 目标分支为 `master` 的 pull request；
- `master` 分支 push；
- 手动 `workflow_dispatch`。

并发组使用工作流名与 PR 编号或 Git ref，新的同组运行会取消过期运行。三个必过 job 按“静态质量与预算门禁 → TypeScript SDK 与脚本自检测试 → Rust 核心编译与测试”串行执行，避免多个冷编译同时争抢 runner CPU 与内存。手动全量审计排在核心测试之后。

## 必过门禁

| Job | 主要内容 | 时间上限 |
| --- | --- | --- |
| `静态质量与预算门禁` | 模块声明、六类代码预算、警告预算契约测试、`cargo metadata --locked --no-deps`、锁文件无漂移、`cargo fmt --check` | 35 分钟 |
| `TypeScript SDK 与脚本自检测试` | Node.js 22.22.0、SDK 依赖锁定安装、类型检查与测试、发布版本测试、本地发布包消费测试、基线通过的 Python/Shell 自检测试 | 25 分钟 |
| `Rust 核心编译与测试` | SDK parity、app-core 定向测试、base 定向测试、telemetry-core、单线程 TUI、provider matrix | 120 分钟 |

所有测试命令都有硬超时。Cargo 测试通过 `tee` 保留日志，shell 启用 `pipefail`；汇总脚本解析 `test result:` 行，硬性要求至少一个测试通过且失败数为零，避免编译失败、空过滤或日志缺失造成假绿。

## 国内源与网络方案

- Rustup 在 RsProxy 与清华 TUNA 间实测 HTTP 200 和响应耗时并择优，安装失败时允许切换另一个源重试一次。选中域名加入 `NO_PROXY`，国内下载直连。
- Rustup 与 crates 镜像独立选择：crates.io 固定使用 RsProxy sparse，避免 TUNA `config.json` 将 crate 下载重定向到 `static.crates.io` 导致冷缓存过慢。Cargo 配置写入容器 `$HOME/.cargo/config.toml`，仓库内 `.cargo/config.toml` 不变。
- 全局固定 `RUSTUP_TOOLCHAIN=stable`，禁用仓库 rustc wrapper，限制为两个编译 job，并关闭 incremental，避免工具链抢切、峰值内存和缓存不一致。
- 两个 GitHub git 依赖保持 `Cargo.lock` 原始 rev/tag 与 URL。预检通过 `git ls-remote` 验证可达性，Cargo 与 Git 保留 runner 原有代理环境，不改哈希、不使用第三方 GitHub 代理。
- Node.js 22.22.0 与 npm 包使用 npmmirror；Node 归档通过官方 `SHASUMS256.txt` 校验。npm 超时为 300 秒、重试五次，SDK 发布包测试只执行本地 `npm pack` 和临时目录消费，不发布包。
- 可选 clang/mold 通过清华 TUNA Ubuntu noble 源安装，使用独立 `/tmp/cn.sources` 和直连参数，不修改系统 apt 配置。五分钟内不可用时回退系统默认 cc。

预检打印 cgroup 内存上限，并在 GitHub 不可达时于重型编译前失败。错误输出会脱敏代理用户信息，不打印代理凭据。

## 手动全量审计边界

`Rust 全量质量审计（手动）` 只在 `workflow_dispatch` 运行，额外执行：

- `cargo check --locked --all-targets --all-features`；
- `cargo clippy --locked --all-targets --all-features -- -D warnings`；
- `cargo test --locked --workspace --all-targets`，覆盖未过滤的 base、e2e、TUI 跳过项及其他未进必过队列的测试；
- 本地 macOS 基线未全过的四项脚本测试。

以下存量测试没有进入 PR 必过队列，原因均已本地复现并保留在手动审计中：

- `tests/test_install_justrust_ci.py`：macOS `/var` 与 `/private/var` 路径表示不同，10 项中 1 项失败；
- `scripts/test_safety_budgets.py`：重命名路径夹具在本地文件系统上的行为差异，6 项中 2 项失败；
- `scripts/test_preview_release.py`：macOS 归档出现 `._` AppleDouble 成员，54 项中 1 项失败；
- `tests/test_package_preview_linux_hosted.py`：同类 AppleDouble 归档成员差异，4 项中 1 项失败。

macOS 上 Node.js 22.22.0 的 SDK 基线为 97 项通过 96 项，`login inheritance creates file links, never credential directory links` 因平台凭据目录布局断言失败。SDK 检查是既定 Linux 必过项，其最终门禁结果以 Linux Gitea runner 为准，不通过跳过或放宽断言掩盖。

全量审计可能耗时较长，也可能暴露存量测试、外部网络或可选系统依赖问题；这些结果必须如实报告，不能通过 `|| true`、缩小断言或删除失败用例制造绿色结果。HuggingFace 大模型下载、`cargo audit` 与 `cargo-machete` 的额外工具编译未加入 PR 必过队列。

## 与既有自动化的关系

本次对 `.github` 目录零改动，也不调用其中的辅助脚本；Gitea 工作流所需超时与汇总逻辑均在 `.gitea/scripts/` 自包含。`.gitea/workflows/` 合入 `master` 后，Gitea 只读取该目录，因此既有 `.github` schedule 在 Gitea 上产生的定时失败或取消任务会自然停止，同时上游文件仍原样保留。

## 后续分支保护 context

仅列出候选项，不在本任务中配置分支保护。实际配置前应以最新成功运行的 commit status API 为准：

- `静态质量与预算门禁`
- `TypeScript SDK 与脚本自检测试`
- `Rust 核心编译与测试`
