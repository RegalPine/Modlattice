#!/usr/bin/env bash
# POC-04 模板引擎候选对比维度：单依赖探针 crate 的冷编译耗时与 target 体积。
# 方法：在 $TMPDIR 为每个候选建一个只含 `fn main(){}` 的探针 crate（--offline，
# 复用本地 registry 缓存），故数值含探针自身与 cargo 固定开销，仅用于候选间相对对比。
set -uo pipefail
root="${TMPDIR:-/tmp}/poc04-spikebuild"
rm -rf "$root"
for d in handlebars minijinja tera; do
  mkdir -p "$root/$d/src"
  printf 'fn main(){}\n' >"$root/$d/src/main.rs"
done
printf '[package]\nname="probe"\nversion="0.0.0"\nedition="2021"\n[dependencies]\nhandlebars="6"\n' >"$root/handlebars/Cargo.toml"
printf '[package]\nname="probe"\nversion="0.0.0"\nedition="2021"\n[dependencies]\nminijinja={version="2",features=["builtins","json"]}\n' >"$root/minijinja/Cargo.toml"
printf '[package]\nname="probe"\nversion="0.0.0"\nedition="2021"\n[dependencies]\ntera="1"\n' >"$root/tera/Cargo.toml"
for d in handlebars minijinja tera; do
  out="$root/target-$d"
  rm -rf "$out"
  s=$(date +%s)
  (cd "$root/$d" && CARGO_TARGET_DIR="$out" cargo build --offline --quiet >/dev/null 2>&1)
  e=$(date +%s)
  sz=$(du -sm "$out" 2>/dev/null | cut -f1)
  nodes=$(cd "$root/$d" && cargo tree -e normal --prefix none 2>/dev/null | awk 'NF' | sed 's/ .*//' | sort -u | wc -l | tr -d ' ')
  echo "COLD $d = $((e - s))s  target=${sz}MiB  nodes=$nodes"
done
