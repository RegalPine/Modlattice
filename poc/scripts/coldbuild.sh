#!/usr/bin/env bash
# POC-03 选型矩阵维度：冷编译耗时（依赖体积/构建成本证据）。
set -uo pipefail
cd "$(dirname "$0")/.."
for p in poc03-repo-rusqlite poc03-repo-sqlx poc03-repo-diesel; do
  out=/tmp/poc03ct-$p
  rm -rf "$out"
  s=$(date +%s)
  CARGO_TARGET_DIR="$out" cargo build -p "$p" --quiet >/dev/null 2>&1
  e=$(date +%s)
  sz=$(du -sm "$out" 2>/dev/null | cut -f1)
  echo "COLD $p = $((e - s))s  target=${sz}MiB"
done
