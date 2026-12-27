#!/usr/bin/env bash
set -euo pipefail

printf '%s\n' '=== runner 内存上限 ==='
if [ -r /sys/fs/cgroup/memory.max ]; then
  cat /sys/fs/cgroup/memory.max
else
  free -h || true
fi

probe_dir=$(mktemp -d /tmp/jcode-rust-preflight.XXXXXX)

probe_rustup() {
  local name="$1"
  local url="$2"
  local metrics
  if metrics=$(curl --noproxy '*' -fIL --connect-timeout 5 --max-time 15 \
    --silent --show-error --output /dev/null \
    --write-out '%{http_code} %{time_total}' "$url"); then
    printf '%s\n' "$metrics" > "$probe_dir/$name"
  fi
}

probe_rustup rsproxy \
  https://rsproxy.cn/rustup/dist/x86_64-unknown-linux-gnu/rustup-init &
rsproxy_pid=$!
probe_rustup tuna \
  https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup/dist/x86_64-unknown-linux-gnu/rustup-init &
tuna_pid=$!

(
  git config --global http.lowSpeedLimit 1000
  git config --global http.lowSpeedTime 120
  if timeout 60 git ls-remote https://github.com/1jehuang/agentgrep.git \
    > "$probe_dir/github.out" 2> "$probe_dir/github.err"; then
    printf 'ok\n' > "$probe_dir/github.status"
  else
    printf '%s\n' "$?" > "$probe_dir/github.status"
  fi
) &
github_pid=$!

for pid in "$rsproxy_pid" "$tuna_pid" "$github_pid"; do
  if wait "$pid"; then
    :
  else
    :
  fi
done

selected=""
best_elapsed=999
for candidate in rsproxy tuna; do
  if [ ! -s "$probe_dir/$candidate" ]; then
    printf '国内源预检失败：%s\n' "$candidate"
    continue
  fi
  read -r http_code elapsed < "$probe_dir/$candidate"
  printf '国内源预检：%s HTTP=%s 耗时=%ss\n' "$candidate" "$http_code" "$elapsed"
  if [ "$http_code" != "200" ]; then
    continue
  fi
  if awk -v current="$elapsed" -v best="$best_elapsed" \
    'BEGIN { exit !(current < best) }'; then
    selected="$candidate"
    best_elapsed="$elapsed"
  fi
done

if [ -z "$selected" ]; then
  printf '%s\n' '::error::RsProxy 与清华 TUNA 的 rustup-init 预检均未返回 HTTP 200。' >&2
  exit 1
fi

case "$selected" in
  rsproxy)
    rustup_dist_server=https://rsproxy.cn
    rustup_update_root=https://rsproxy.cn/rustup
    rustup_init_url=https://rsproxy.cn/rustup/dist/x86_64-unknown-linux-gnu/rustup-init
    selected_host=rsproxy.cn
    ;;
  tuna)
    rustup_dist_server=https://mirrors.tuna.tsinghua.edu.cn/rustup
    rustup_update_root=https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup
    rustup_init_url=https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup/dist/x86_64-unknown-linux-gnu/rustup-init
    selected_host=mirrors.tuna.tsinghua.edu.cn
    ;;
esac

{
  printf 'JCODE_RUSTUP_MIRROR=%s\n' "$selected"
  printf 'JCODE_CRATES_MIRROR=%s\n' "$selected"
  printf 'RUSTUP_DIST_SERVER=%s\n' "$rustup_dist_server"
  printf 'RUSTUP_UPDATE_ROOT=%s\n' "$rustup_update_root"
  printf 'JCODE_RUSTUP_INIT_URL=%s\n' "$rustup_init_url"
  printf 'NO_PROXY=%s,%s,.%s\n' "${NO_PROXY:-}" "$selected_host" "$selected_host"
  printf 'no_proxy=%s,%s,.%s\n' "${no_proxy:-}" "$selected_host" "$selected_host"
} >> "$GITHUB_ENV"
printf '选择国内源：%s\n' "$selected"

if [ "$(cat "$probe_dir/github.status")" != "ok" ]; then
  if [ -n "${http_proxy:-}${https_proxy:-}${HTTP_PROXY:-}${HTTPS_PROXY:-}" ]; then
    printf '%s\n' 'GitHub 预检失败：代理环境变量存在（凭据不输出）。' >&2
  else
    printf '%s\n' 'GitHub 预检失败：未检测到代理环境变量。' >&2
  fi
  sed -E 's#(https?://)[^/@[:space:]]+@#\1<redacted>@#g' \
    "$probe_dir/github.err" | tail -n 20 >&2
  printf '%s\n' '::error::GitHub git 依赖不可达，停止后续重型编译。' >&2
  exit 1
fi
printf '%s\n' 'GitHub git 依赖预检通过，保留 runner 原有代理设置。'
