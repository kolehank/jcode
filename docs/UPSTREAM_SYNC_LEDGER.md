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

## 统计（99 条上游提交引用）

| 状态 | 数量 |
|---|---|
| `picked` | 82 |
| `adapted` | 10 |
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

## 快照

- 台账更新：2026-12-18（新增批次 `5b758b3f2`）
- fork 最新同步批次：`5b758b3f2`
- 上游 `upstream/master`：`517fc6656`
- `master..upstream/master` = 1414（其中 92 条是上表 `picked`/`adapted` 的上游提交，其余为未同步的功能链）
