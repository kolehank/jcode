#!/usr/bin/env bash
set -euo pipefail

: "${JCODE_RUSTUP_MIRROR:?missing selected rustup mirror}"
: "${GITHUB_ENV:?missing GITHUB_ENV}"
: "${GITHUB_PATH:?missing GITHUB_PATH}"

install_rustup() {
  local mirror="$1"
  local dist_server update_root init_url selected_host
  case "$mirror" in
    rsproxy)
      dist_server=https://rsproxy.cn
      update_root=https://rsproxy.cn/rustup
      init_url=https://rsproxy.cn/rustup/dist/x86_64-unknown-linux-gnu/rustup-init
      selected_host=rsproxy.cn
      ;;
    tuna)
      dist_server=https://mirrors.tuna.tsinghua.edu.cn/rustup
      update_root=https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup
      init_url=https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup/dist/x86_64-unknown-linux-gnu/rustup-init
      selected_host=mirrors.tuna.tsinghua.edu.cn
      ;;
    *)
      printf '未知国内源：%s\n' "$mirror" >&2
      return 1
      ;;
  esac

  local install_dir
  install_dir=$(mktemp -d /tmp/jcode-rustup-install.XXXXXX)
  printf '尝试安装 Rust stable：%s\n' "$mirror"
  if ! RUSTUP_DIST_SERVER="$dist_server" RUSTUP_UPDATE_ROOT="$update_root" \
    curl --noproxy '*' --fail --location --retry 2 --retry-all-errors \
    --connect-timeout 10 --max-time 120 "$init_url" \
    --output "$install_dir/rustup-init"; then
    return 1
  fi
  chmod +x "$install_dir/rustup-init"
  if ! RUSTUP_DIST_SERVER="$dist_server" RUSTUP_UPDATE_ROOT="$update_root" \
    RUSTUP_TOOLCHAIN=stable "$install_dir/rustup-init" -y \
    --default-toolchain stable --profile minimal \
    --component rustfmt,clippy,rust-src; then
    return 1
  fi

  export RUSTUP_DIST_SERVER="$dist_server"
  export RUSTUP_UPDATE_ROOT="$update_root"
  export PATH="$HOME/.cargo/bin:$PATH"
  {
    printf 'JCODE_RUSTUP_MIRROR=%s\n' "$mirror"
    printf 'RUSTUP_DIST_SERVER=%s\n' "$dist_server"
    printf 'RUSTUP_UPDATE_ROOT=%s\n' "$update_root"
    printf 'NO_PROXY=%s,%s,.%s\n' "${NO_PROXY:-}" "$selected_host" "$selected_host"
    printf 'no_proxy=%s,%s,.%s\n' "${no_proxy:-}" "$selected_host" "$selected_host"
  } >> "$GITHUB_ENV"

  local crates_mirror crates_registry crates_host
  crates_mirror="${JCODE_CRATES_MIRROR:-rsproxy}"
  case "$crates_mirror" in
    rsproxy)
      crates_registry='sparse+https://rsproxy.cn/index/'
      crates_host=rsproxy.cn
      ;;
    tuna)
      crates_registry='sparse+https://mirrors.tuna.tsinghua.edu.cn/crates.io-index/'
      crates_host=mirrors.tuna.tsinghua.edu.cn
      ;;
    *)
      printf '未知 crates 国内源：%s\n' "$crates_mirror" >&2
      return 1
      ;;
  esac
  {
    printf 'JCODE_CRATES_MIRROR=%s\n' "$crates_mirror"
    printf 'NO_PROXY=%s,%s,.%s\n' "${NO_PROXY:-}" "$crates_host" "$crates_host"
    printf 'no_proxy=%s,%s,.%s\n' "${no_proxy:-}" "$crates_host" "$crates_host"
  } >> "$GITHUB_ENV"

  mkdir -p "$HOME/.cargo"
  if [ "$crates_mirror" = rsproxy ]; then
    cat > "$HOME/.cargo/config.toml" <<EOF
[source.crates-io]
replace-with = 'rsproxy-sparse'

[source.rsproxy-sparse]
registry = "$crates_registry"

[net]
git-fetch-with-cli = true
EOF
  else
    cat > "$HOME/.cargo/config.toml" <<EOF
[source.crates-io]
replace-with = 'tuna-sparse'

[source.tuna-sparse]
registry = "$crates_registry"

[net]
git-fetch-with-cli = true
EOF
  fi
  printf '%s\n' "$HOME/.cargo/bin" >> "$GITHUB_PATH"
  rustup show active-toolchain
  rustc --version
  cargo --version
}

selected="$JCODE_RUSTUP_MIRROR"
fallback=rsproxy
if [ "$selected" = rsproxy ]; then
  fallback=tuna
fi

if ! install_rustup "$selected"; then
  printf '首选国内源安装失败，重试一次：%s\n' "$fallback" >&2
  install_rustup "$fallback"
fi
