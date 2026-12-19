#!/usr/bin/env bash
# POC-02 大文档「流式 vs 全量」内存峰值对比（计划 §B2 性能证据项）。
# 每种模式必须独立进程运行：ru_maxrss 是进程内单调峰值，混跑会互相污染。
# 用法：bash scripts/memprobe.sh [元素数]（默认 50000）
set -euo pipefail
cd "$(dirname "$0")/.."
N="${1:-50000}"

cargo build --release -p poc02-model-schema --example memprobe
BIN="target/release/examples/memprobe"

echo "== 等价性断言（同进程判错，不取内存读数） =="
"$BIN" parity "$N"

echo
echo "== 内存峰值（各自独立进程，N=${N}） =="
for m in floor full stream; do
  "$BIN" "$m" "$N"
done
