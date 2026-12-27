#!/usr/bin/env bash
set -euo pipefail

if ! command -v clang >/dev/null 2>&1 || ! command -v mold >/dev/null 2>&1; then
  cat > /tmp/cn.sources <<'EOF'
deb https://mirrors.tuna.tsinghua.edu.cn/ubuntu noble main universe
deb https://mirrors.tuna.tsinghua.edu.cn/ubuntu noble-updates main universe
deb https://mirrors.tuna.tsinghua.edu.cn/ubuntu noble-security main universe
EOF
  apt_prefix=()
  if [ "$(id -u)" -ne 0 ]; then
    apt_prefix=(sudo)
  fi
  export DEBIAN_FRONTEND=noninteractive
  "${apt_prefix[@]}" apt-get \
    -o Dir::Etc::sourcelist=/tmp/cn.sources \
    -o Dir::Etc::sourceparts=- \
    -o Acquire::http::Proxy=DIRECT \
    -o Acquire::https::Proxy=DIRECT \
    update
  "${apt_prefix[@]}" apt-get \
    -o Dir::Etc::sourcelist=/tmp/cn.sources \
    -o Dir::Etc::sourceparts=- \
    -o Acquire::http::Proxy=DIRECT \
    -o Acquire::https::Proxy=DIRECT \
    install -y --no-install-recommends clang mold
fi

if command -v clang >/dev/null 2>&1 && command -v mold >/dev/null 2>&1; then
  {
    printf '%s\n' 'CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=clang'
    printf '%s\n' 'RUSTFLAGS=-C link-arg=-fuse-ld=mold'
  } >> "$GITHUB_ENV"
  printf '%s\n' '使用 clang 与 mold 链接器。'
else
  printf '%s\n' 'clang 或 mold 不可用，使用系统默认 cc。'
fi
