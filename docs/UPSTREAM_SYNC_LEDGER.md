# 上游同步台账（Upstream sync ledger）

记录本 fork 通过 cherry-pick / 手工搬运纳入的上游提交，用来解释 GitHub 上的
`behind N`：`behind` 是按提交祖先关系算的，而本 fork 的所有同步都是 cherry-pick
（生成新 SHA）或手工搬运，因此这些已纳入的上游提交在提交图上依然计入 `behind`。

维护规则：每批同步完成后在本文件追加对应小节（按我方批次提交分组），然后运行
`python3 scripts/check_upstream_sync_ledger.py` 校验（重复项、失效 SHA、`sync:` 批次漏记）。

状态说明：

| 状态 | 含义 |
|---|---|
| `picked` | 整提交 cherry-pick |
| `adapted` | 只取部分 hunk 或手工重写，内容等价（备注说明） |
| `reverted` | 曾同步，后因依赖/测试原因撤回（备注说明） |
| `deferred` | 评估过但暂缓，留档以便跟踪 |
| `referenced` | 仅出现在 commit message 引用中，未同步 |

## 统计（136 条上游提交引用）

| 状态 | 数量 |
|---|---|
| `picked` | 90 |
| `adapted` | 39 |
| `reverted` | 2 |
| `deferred` | 4 |
| `referenced` | 1 |

> 说明：`picked` + `adapted` 才是真正进入本 fork 内容的上游提交；它们仍计入上游的 `behind`。

## 明细（按我方批次提交分组）

### `50d28a010` — cherry-pick upstream high-value fixes (122-commit sync window)（2026-11-20，5 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `39533c636` | 2026-11-18 | Extract OpenAI request construction and remove runtime input panics | picked |  |
| `da14e6cca` | 2026-11-18 | Keep GPT-6.2 stable instructions in the cacheable history | picked |  |
| `557173275` | 2026-11-19 | Fast-path single-edit ASCII words during fuzzy transcript search | picked |  |
| `6a30264f2` | 2026-11-19 | Keep passive screen heartbeat metadata out of the cached prompt | picked |  |
| `82bfe7615` | 2026-11-19 | Keep image attachments with queued TUI follow-ups | reverted | cherry-pick 后因配对测试缺失失败，58799d9ff 撤回 |

### `4d55c32ac` — cherry-pick standalone upstream fixes: screenshots, search keywords, menubar（2026-11-21，3 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `57fb2dce7` | 2026-11-18 | Preserve screenshot history until the inline byte budget is exceeded | picked |  |
| `286b8c4f3` | 2026-11-19 | Prefer short keyword sets found together in a user prompt | picked |  |
| `fd914bbe6` | 2026-11-19 | Render macOS session counts with native menu bar contrast, including 0/0 | picked |  |

### `4c071e832` — sync: bring the todo cancellation chain from upstream（2026-11-23，9 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `052acee83` | 2026-11-19 | Protect legacy item prerequisites when cancelling work | picked |  |
| `1801b33ea` | 2026-11-19 | Keep working sessions visible when the pinned todo band overflows | picked |  |
| `4b701c466` | 2026-11-19 | Document cancellation as a todo action | picked |  |
| `6cb787041` | 2026-11-19 | Explain pinned priority and how to find cancellation history | picked |  |
| `a97a450f9` | 2026-11-19 | Clear a linked worker plan when its last lane item is withdrawn | picked |  |
| `b2fb8563b` | 2026-11-19 | Hide legacy cancelled tasks in live TUI todo lists | picked |  |
| `bd837819f` | 2026-11-19 | Exclude retired todos from live picker and worker progress dots | picked |  |
| `d01e2c4f5` | 2026-11-19 | Withdraw todos by name with an archived reason and prerequisite checks | picked |  |
| `eb7720c49` | 2026-11-19 | Persist cancellation history separately from active todos | picked |  |

### `d1ab93b73` — sync: TUI search, queue, streaming and MCP fixes from upstream（2026-11-23，9 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `0e3b5fde4` | 2026-11-19 | Hide routine swarm wait receipts from the transcript | picked |  |
| `4f8cc434c` | 2026-11-19 | Deliver queued input before retrying an empty post-tool answer | picked |  |
| `1ffb5bba6` | 2026-11-21 | Model picker: rank literal name matches above usage-boosted loose matches | picked |  |
| `34ebfed13` | 2026-11-21 | mcp: announce late MCP tools by name and short description; fetch schemas via mcp search | picked |  |
| `3c2a26677` | 2026-11-21 | Fuzzy: literal substring matches outrank typo matches (gemini neon vs (none)) | picked |  |
| `e7f770f2d` | 2026-11-21 | tui: show late MCP tool announcement as a one-line summary | picked |  |
| `2e8684ec7` | 2026-11-23 | fix(tui): keep streaming label during paced reveal and reset stream_message_ended after tools/local phase | picked |  |
| `4644e663a` | 2026-11-23 | fix(tui): reset stream_message_ended when next stream or connection phase starts | picked |  |
| `4f874c9ea` | 2026-11-23 | fix(tui): show streaming/finalizing activity label and hide stale websocket detail | picked |  |

### `436bda08a` — sync: url security bump and reload-loop fix from upstream（2026-11-23，2 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `21d8122cb` | 2026-11-21 | fix(reload): prevent infinite client/server reload loops on Termux and duplicate installs | picked |  |
| `9991542cc` | 2026-11-22 | fix(deps): update url to 2.5.9 for RUSTSEC-2026-0592 | picked |  |

### `b3f1cdfe0` — test(tui): split the todo lane display tests to stay under the size budget（2026-11-23，1 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `5bce12755` | 2026-11-19 | Extract capture loop, argument normalization and focused regression test modules | adapted | 按其拆分手工拆出 `ui_todo_lane_display_tests.rs`（b3f1cdfe0） |

### `6ebdfeee7` — test(tui): expect hidden swarm await receipts, matching the synced behavior（2026-11-23，1 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `86cd1203a` | 2026-11-19 | Check image queue round trips and hidden routine await receipts | adapted | 只搬配对的 swarm-receipt 断言（6ebdfeee7） |

### `2395f96be` — sync: ambient title error handling and debug-event fixes from upstream（2026-11-23，3 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `579be79df` | 2026-11-18 | Handle ambient terminal title errors without interrupting the session | adapted | 上游已拆出 `commands/ambient.rs`，本 fork 手工改到 `src/cli/commands.rs`（2395f96be） |
| `59ef2fbe6` | 2026-11-18 | Stream debug event query payloads through the pretty formatter | picked |  |
| `e6ab9efab` | 2026-11-18 | Count diagnostic swarm event bytes without buffering Debug output | picked |  |

### `c8a9b20d8` — sync: five upstream bug fixes (background tasks, stamps, Claude thinking, remote switches, paced flush)（2026-11-25，5 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `18132de30` | 2026-11-23 | fix(tui): flush paced stream buffer immediately on Done instead of deferring | picked |  |
| `03ae4ebc8` | 2026-11-24 | Deduplicate remote model/reasoning switch transcript messages | picked |  |
| `85175729c` | 2026-11-24 | fix: write non-empty payload to throttle and activity stamp files (fixes #2286) | picked |  |
| `b7d775769` | 2026-11-24 | fix: publish BackgroundTaskCompleted when cancelling background tasks (fixes #2270) | picked |  |
| `f4c3d0ebb` | 2026-11-24 | fix: replay signed thinking for Claude provider route (fixes #2265) | picked |  |

### `b3a4573bd` — sync: fourteen upstream fixes from the v1.1.3 window (tier 1)（2026-12-01，14 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `aa000108f` | 2026-11-25 | fix: distinguish context overflows from byte and rate limits (fixes #2375) | picked |  |
| `d99051c67` | 2026-11-25 | compaction: preserve actual token count on context-limit recovery | picked |  |
| `f3f11ab74` | 2026-11-25 | Apply --provider/--model when attaching to a running shared server | picked |  |
| `4e1860309` | 2026-11-27 | Show approximate token count in late MCP tools notice | picked |  |
| `d816e96db` | 2026-11-27 | fix(tui): avoid duplicating attached File diff in edit diff rendering | picked |  |
| `f04e8d7f4` | 2026-11-27 | fix(tui): live-update todo completion 'finished Xs ago' timestamp | picked |  |
| `fda340a18` | 2026-11-27 | Avoid re-announcing overflow MCP tools after session restore | picked |  |
| `4aab60656` | 2026-11-28 | fix: retain DeepSeek vision chat models in the picker (fixes #2300) | picked |  |
| `50f24da65` | 2026-11-28 | fix: preserve UTF-8 across SDK NDJSON chunks (fixes #2417) | picked |  |
| `595e73296` | 2026-11-28 | fix: quote release executable paths during identity checks (fixes #2340) | picked |  |
| `68b0e7fbe` | 2026-11-28 | Start standalone jcode --resume picker in search mode | picked |  |
| `732314bf5` | 2026-11-28 | tui: apply /thinking-display immediately and fix current mode help text | picked |  |
| `ad1226613` | 2026-11-28 | Fix session picker footer clipping Ctrl+Enter at narrow widths | picked |  |
| `c0a8d0797` | 2026-11-28 | fix(session_search): prefer todo plan title over raw prompt fallback title | picked |  |

### `a4c73caee` — fix(ci): bring in the reasoning_transcript refactor and drop an unused mut（2026-12-01，1 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `5a98c5cfe` | 2026-11-19 | Organize TUI helpers and fixtures within existing file-size budgets | picked |  |

### `d57dc6351` — fix(tui): sync session picker search-match and footer-hint polish（2026-12-01，2 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `0208a1a59` | 2026-11-21 | feat(tui): prefix phrase search, single-word intent rank, and match-reason hints | picked |  |
| `5295069c9` | 2026-11-28 | Polish session picker footer hints and crash banner title | picked |  |

### `8168690d1` — fix(tui): add SessionInfo.user_intention for session picker search hints（2026-12-01，1 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `9bb9c4302` | 2026-11-21 | fix(tui): index and rank todo-plan user_intention in session picker search | adapted | 只取 `SessionInfo.user_intention` API 面与测试字面量（8168690d1），todo 填充侧跳过 |

### `3c3689de7` — fix(tui): align copy-shortcut footer test with the resume-card width cap（2026-12-01，1 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `fa9fbd4c0` | 2026-11-29 | voice: adaptive noise floor and click rejection in continuous Segmenter | referenced | 仅在上游修复分支名中出现，未同步 |

### `93a5ad049` — sync: upstream live-session, ACP fork, prompt and /id changes (tier 2)（2026-12-01，10 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `d7d315f48` | 2026-11-22 | fix(tui): omit redundant effort suffix on effort-named Gemini models | deferred | effort 后缀前置字段，级联冲突，暂缓 |
| `6248728ce` | 2026-11-27 | feat(tui): show last response age in idle status line after 1 minute | deferred | 同上，暂缓 |
| `714275789` | 2026-11-27 | fix(tui): publish inline image previews on soft-interrupted messages | deferred | soft-interrupt 内嵌图片预览，级联冲突，暂缓 |
| `19a93ba8e` | 2026-11-28 | tui: show last response age inline on turn stats footer | deferred | last-response-age 显示，级联冲突，暂缓 |
| `2a0953a46` | 2026-11-28 | prompt: tighten system prompt autonomy and coding guidance | picked |  |
| `3ab9606a3` | 2026-11-28 | fix: preserve unpersisted live sessions across reload and expose their working_dir | picked |  |
| `5209851fc` | 2026-11-28 | Add /id slash command to display and copy server/client/session identity | picked |  |
| `7ec9c989a` | 2026-11-28 | feat(acp): advertise and handle session/fork | picked |  |
| `420921c23` | 2026-11-29 | test(acp): prove forked sessions accept prompts | picked |  |
| `a26a6495c` | 2026-11-29 | fix(acp): preserve plan and clear worker ownership on fork | picked |  |

### `a9a36a882` — fix(session-types): add StoredMessage::has_context_display_role helper（2026-12-01，1 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `2dc5b56f7` | 2026-11-19 | Keep Jarvis requests in historical turn counts, search and response statistics | adapted | 手工搬入 `StoredMessage::has_context_display_role`（a9a36a882），其余 Jarvis 链跳过 |

### `6cb03a586` — fix(deps): bump serde_json to 1.0.157 for two audited vulnerabilities（2026-12-16，1 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `1e8962033` | 2026-12-07 | Update serde_json to fix two audited vulnerabilities | picked |  |

### `ec92eee26` — sync: server/session, install, SDK and fallback fixes from the v1.4-v1.9 window（2026-12-16，11 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `a66ef9ce8` | 2026-12-01 | fix: prefer discovered future GPT frontier models in fallback ranking | picked |  |
| `2dca3c0a2` | 2026-12-03 | fix(menubar): start the macOS menu bar helper from the daemon so Desktop-only users get it | picked |  |
| `45c0bb77f` | 2026-12-04 | Withdraw restored failed prompt when server resumes the turn | adapted | cherry-pick 后删掉不属于本 fork 的 `mod onboarding_serverless;` 行（ec92eee26） |
| `41d261b81` | 2026-12-05 | fix: preserve execution mode across hot reexec paths | reverted | 依赖 `jcode-env` crate 与 `crate::serverless_client`，编译失败，15774205f 撤回 |
| `a58f9af85` | 2026-12-06 | Refresh Windows current channel on PowerShell install and repair | picked |  |
| `a7d300cc8` | 2026-12-06 | Keep Windows offline installs local and preserve working binaries on validation failure | picked |  |
| `fced79915` | 2026-12-06 | Make onboarding login repair commands safe to paste in PowerShell | picked |  |
| `03a8f6cfb` | 2026-12-12 | Keep cloud runtime self-exec pointing at Jcode when bundling glibc | picked |  |
| `14561cd63` | 2026-12-13 | Only block recovery turns when this server owns the starting reload | picked |  |
| `2e2c5b677` | 2026-12-15 | fix: release SDK event streams and acceptance timers on send failure (fixes #2711) | picked |  |
| `9eb0a454e` | 2026-12-15 | fix: skip background updates for the Unix API bridge (fixes #2667) | picked |  |

### `9210879ae` — sync: TUI and terminal stability fixes from the v1.4-v1.9 window（2026-12-16，7 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `cc86f20b7` | 2026-11-28 | fix: isolate Linux preview fixtures from the caller platform (fixes #2324) | picked |  |
| `5a8fb8589` | 2026-12-03 | fix(tui): stop requesting urxvt 1015 mouse mode on Windows | picked |  |
| `ac83777a9` | 2026-12-05 | fix(cli): keep startup notices out of the active TUI screen | picked |  |
| `d828595c1` | 2026-12-06 | Prevent native Windows key releases from inserting Kitty escape sequences | picked |  |
| `4dcdb136b` | 2026-12-13 | Release failed TUI request ownership so server wakes can settle running tools | picked |  |
| `34f55da57` | 2026-12-15 | fix: isolate picker writes and flicker state in parallel TUI tests (fixes #2623) | picked |  |
| `48353583c` | 2026-12-15 | fix: test hibernation notices with optional memory samples (fixes #2619) | picked |  |

### `216c85236` — fix(ci): adapt two synced items to this fork's wiring（2026-12-16，2 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `c4bfcbb10` | 2026-12-06 | Check the channel-based PowerShell marker in installer scorecard | picked |  |
| `cdcb93de9` | 2026-12-14 | Make terminal recovery receipts override UI resends, fallback and compaction; scope rollback to the live turn | adapted | 只补两个 resume 测试的 tokio runtime guard（216c85236） |

### `f71c68aba` — fix(deps): bump lettre and p521 for the 2026-12-16 audit advisories（2026-12-17，1 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `63a260839` | 2026-12-10 | ci: restore green CI | adapted | 只取 lockfile 版本（lettre/p521/ecdsa/email-encoding，f71c68aba） |

### `8e32308c2` — sync: TUI frame-render optimizations from the v1.9.x window（2026-12-17，4 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `2fa21b533` | 2026-12-16 | Skip ANSI copies and redundant wrapper scans for plain tool results | picked |  |
| `bef58b3ea` | 2026-12-16 | Skip todo failure scans for unrelated transcript tools | picked |  |
| `d78c9efc3` | 2026-12-16 | Paint attached history before remote deep idle and wake on dirty frame deadlines | picked |  |
| `dec006abc` | 2026-12-16 | Share raw tool failure status across row rendering and copy targeting | picked |  |

### `5b758b3f2` — sync: model picker placeholder guard, provider setup defaults and tool guidance（2026-12-18，5 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `d336d269a` | 2026-12-17 | Guard gateway and catalog routes against model picker loading text | adapted | 只取 provider-core `models.rs`/`lib.rs` 与 `route_builders` 委托；丢弃新增的 `serverless_client`/`serverless_runtime` 两个 `exact_route.rs` |
| `371f994cb` | 2026-12-17 | fix(tui): render loading status outside selectable model rows | picked |  |
| `9af1892f7` | 2026-12-17 | Validate newly added provider profiles with their configured model and auth-test defaults | adapted | 去掉测试里本地缺失的 `on_cli_parser_stack` 包裹，保留 provider_setup 行为 |
| `36df51ffb` | 2026-12-17 | Prefer AgentGrep for repository searches and filter large results in Code Mode | picked |  |
| `78c18a2a7` | 2026-12-17 | test(tui): isolate live batch layout checks from release headlines | picked |  |

### `a454ad25a` — PR #2 同步 A1：QuickJS RUSTSEC-2026-0709 升级与台账窗口校验（2026-12-27，2 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `2c7d17de4` | 2026-12-24 | fix(codemode): upgrade QuickJS bindings for RUSTSEC-2026-0709 | picked |  |
| `647ceb86e` | 2026-12-25 | Handle QuickJS queued-job errors after the 0.15 bindings upgrade | adapted | fork 旧 engine.rs 只补 queued-job 错误包装，未含上游 host_tasks 排空逻辑（5fe7f2f6a） |

### `81a9e4751` — PR #3 同步 A2：禁止递归 shell 搜索私有 agent state（2026-12-27，1 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `5ac921b87` | 2026-12-23 | Refuse recursive shell grep and rg over agent state before dispatch | adapted | 用 `dirs::home_dir()`/`std::env::var_os` 替代 fork 未引入的 `jcode_env` API（3f7247379） |

### `3a21b2a56` — PR #4 同步 A6：OpenAI-compatible URL query 与模型目录（2026-12-27，1 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `2e1f90972` | 2026-12-26 | Join compatible chat and catalog routes before URL query values | adapted | 冲突解决仅空白行差异，语义按整提交落盘（be99db852） |

### `fd9422b8f` — PR #5 同步 A10：OpenAI 工具调用链保留与 strict schema 可空枚举（2026-12-27，2 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `8ae96f8ae` | 2026-12-18 | Keep completed OpenAI tool calls after commentary on the warm response chain | picked |  |
| `0f4bb6e26` | 2026-12-22 | Allow JSON null for optional enums in strict OpenAI tool schemas | picked |  |

### `01e094e20` — PR #6 同步 B8 clean 子集：模型 fallback 与 transient access（2026-12-27，2 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `1d6a3e5b5` | 2026-12-04 | Keep selected model on transient model-access check failures | adapted | B8 干净子集；`is_transient_model_access_message` 按文件预算拆到 `model_access.rs`（a32fc4043），跳过冲突的 routing/catalog 两条 |
| `b765cb66b` | 2026-12-12 | Rank newer GPT flagships ahead of the catalog default on fallback | adapted | B8 干净子集；测试中 serverless 场景改为 OpenAI 路由（d6ed6a58b） |

### `8fe702d21` — PR #7 同步 B5 clean 子集：会话负载共享与终端/搜索内存边界（2026-12-27，3 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `8e8bd8e41` | 2026-12-19 | Share repeated local session payloads across fork reloads and bound raw parsing memory | adapted | B5 干净子集；fork 以 `WeakSharedContent` 弱引用索引实现共享并补 `PartialEq`（9a92e3145），跳过冲突两条 |
| `d0872825e` | 2026-12-22 | Bound retained terminal frame capacity across resizes | adapted | B5 干净子集；用 `terminal.buffers[1 - terminal.current]` 替代 fork ratatui 缺失的 `previous_buffer()`（472022afe） |
| `d5221c994` | 2026-12-24 | Stream search-index warmup instead of retaining entire lowercase transcripts | adapted | B5 干净子集；UTF-8/tail 写法改为 fork 兼容的 match/`unwrap_or("")`（8b1ccdb27） |

### `116530122` — PR #8 同步 A7：OpenRouter 配额失败与输出预留（2026-12-27，4 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `880253acd` | 2026-12-17 | Distinguish provider quota failures and bound OpenRouter output reservations | adapted | 用本地 `terminal_error_body_marker` 替代尚未引入的 `recovery::turn_stop`，保留首 POST 402 保守重试（93ae2afbc） |
| `412f97eec` | 2026-12-21 | Bound unquoted OpenRouter credit reservations and explain input rejections | adapted | 适配本地 terminal marker 与 match 解析，配额测试改用 fork 的 `ConnectionPhase`/本地 marker 断言（025e56d59） |
| `575531fd1` | 2026-12-21 | Honor explicit OpenRouter token quotes with credit-source metadata | picked |  |
| `fb20af00f` | 2026-12-23 | Keep compatible provider server-error hints accurate for a single attempt | picked |  |

### `4ccc50a20` — PR #9 同步 A12：compaction soft cap 与模型硬窗口分离（2026-12-27，1 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `8c6f90238` | 2026-12-04 | compaction: treat max_context_tokens as soft cap; hard compact only near model window | adapted | 为满足文件预算把 context usage 拆到 `compaction_context_usage.rs`，测试挪到 `compaction_tests_additional_tests.rs`（dc0f01040） |

### `dcd4cac2d` — PR #10 同步 A11：Code Mode receipts 排空与用户输入分 session 唤醒（2026-12-27，3 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `36d3928b5` | 2026-12-01 | End blocking bg waits early when the user sends a message | picked |  |
| `bf443343f` | 2026-12-01 | fix(wait): preserve user input notifications independently per session | picked |  |
| `0f34586af` | 2026-12-17 | fix(codemode): drain pending tool receipts when promises settle early | adapted | 手工重写 Dispatch 计数/状态与 receipts 排空，`UnknownToolOutcome` 落到 fork `remote_exec.rs`（8b2da540e） |

### `9090732b7` — PR #11 同步 A8：Anthropic pre-header H2 回退与 HTTP/1 压缩（2026-12-27，2 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `f8f34fb98` | 2026-12-02 | Retry Anthropic pre-header H2 keepalive failures over HTTP/1.1 | adapted | 发送失败分支改为 `drop(tx.send(...).await)` 适配 fork 写法（4bf9bc2a0） |
| `c9d6ea1a2` | 2026-12-03 | Compress eligible Anthropic HTTP/1 fallback retries in auto mode | picked |  |

### `b45e52bfa` — PR #12 同步 A9：reload env overlay 与 runtime mode 固定（2026-12-27，2 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `aa4993e52` | 2026-12-04 | reload: exec'd replacement process inherits env overlay (JCODE_RESUMING was dropped, causing 'No session found' after reload) | adapted | fork 无 `jcode_env` overlay，改为遍历 `std::env::vars_os` 并调整 env 测试隔离（58603e32f） |
| `f90aa0237` | 2026-12-05 | fix: pin runtime mode during rebuild and hibernation | adapted | 去掉 serverless_client 依赖，改为固定本地 daemon `JCODE_SOCKET` 并补测试（b43eebc30） |

### `967ce936f` — PR #13 同步 A4：后台 Bash 退出状态、任务 ID 与 reload 生命周期（2026-12-27，6 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `1a14f2c95` | 2026-11-27 | Deliver reload-interrupted background task wakes and surface terminal status in bg tail/poke | adapted | 手工接入 `background/reload.rs`、server pending completions 与 bg 终态头（7e7fc37f1） |
| `2e023ff4f` | 2026-12-05 | Give in-process background tasks a grace period before reload aborts them | adapted | 适配 fork reload pending 读写与错误日志，保留 2s 宽限与去重（cb89316af） |
| `4b0dd7350` | 2026-12-23 | Require complete task snapshots before reporting multi-wait completion | adapted | 把快照等待落在 `bg.rs` 的 `wait_snapshot`/`outcome_unknown`，测试适配 polling wait（f0553ef05） |
| `264c08055` | 2026-12-23 | Distinguish output-only Bash completion from a successful exit | adapted | 状态渲染拆到 `bg_status.rs`，补 `TaskResult::adopted` 处理无 exit 输出（94d7d00a8） |
| `f059b0cc7` | 2026-12-25 | Keep one Bash task and its exit receipt across agent handoffs | adapted | 语义合并 A11/A5：拆 `bash_handoff.rs`、保留分 session 唤醒与 handoff 流程，测试拆分（ebe8da938） |
| `85cf65b92` | 2026-12-26 | Publish background completions from the final status snapshot | adapted | 把 `completion_preview` 移入 `background/model.rs`，保留 fork wake/outcome_unknown 语义（4e2b7179d） |

### `070109e01` — PR #14 同步 A3：provider 流式终止原因与消费者取消语义（2026-12-27，4 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `e4e6e28b5` | 2026-12-13 | Preserve the OpenAI SSE transport cause instead of repeating Stream error | adapted | 失败类型拆到 `stream_failure.rs`，补 `truncated_transport_cause.rs` 并保留 stream cause 包装（e9ba110f3） |
| `522fc7241` | 2026-12-14 | Carry terminal causes through escaped provider errors and share cancellation at transport waits | adapted | recovery 契约落在 `jcode-message-types/recovery.rs`（无新 `jcode-tool-types` crate），手工适配 retry_after/attempt_tracker/failover/transport（58682cd53） |
| `e25fbfb4b` | 2026-12-14 | Preserve terminal OpenAI causes across HTTP, handshake, control frames and persistent continuations | adapted | 适配 `stream_failure.rs`/`retry_after_body`，测试拆分并省略日志正文（d01ef567b） |
| `d74247567` | 2026-12-14 | Honor shared terminal envelopes and consumer cancellation in OpenRouter and Azure streams | adapted | 改用 `jcode_message_types::recovery`，补齐 `wait_to_retry` 与 Azure 嵌套 stop 测试（9bd7592c4） |

### `616758607` — PR #15 同步 A5：禁止旧 retry、5xx 与多 viewer 触发重复 turn（2026-12-28，4 条）

| 上游提交 | 上游日期 | 主题 | 状态 | 备注 |
|---|---|---|---|---|
| `7243e9163` | 2026-12-18 | Cancel outstanding model retries when a peer starts a new turn | adapted | 扩展到 fork harness API/SDK 的 `peer_user_message` 协议并升 API minor 12，BridgeState 翻译拆到 `translate_peer.rs`（2a889715b） |
| `019768acf` | 2026-12-21 | Keep typed provider overloads out of network rollback after output | adapted | 剥离 serverless-only 测试与 native transport 改动，网络恢复测试拆到独立模块（c83fa8290） |
| `402689883` | 2026-12-23 | Give only one simultaneous viewer the saved composer on reload | adapted | 认领逻辑抽到 `state_ui_storage::claim_reload_input_file`，测试挪到 `remote_startup_input_03/part_02.rs`（8660abeee） |
| `1797b6750` | 2026-12-23 | Stop automatic whole-turn resends on terminal worker provider 5xx responses | adapted | 自动 reload loop guard 拆到 `server_events_autoreload.rs`，新增 stop/resend 辅助并拆测试模块（3887adadc） |

## 快照

- 台账更新：2026-12-28（新增方案二 14 个同步 PR：#2–#15）
- fork 最新同步批次：`616758607`（PR #15，A5）
- 上游 `upstream/master`：`f1258d1c3`（2026-12-27 报告实时快照）
- `master..upstream/master` = 2352（其中 129 条是上表 `picked`/`adapted` 的上游提交，其余为未同步的功能链）
