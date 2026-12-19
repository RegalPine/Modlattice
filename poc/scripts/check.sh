#!/usr/bin/env bash
# 阶段 0 轻量本地门禁（完整 CI 属阶段 1 F1 / MLT-IMPL-02，此处不建 CI 以最小化变更面）。
set -euo pipefail
cd "$(dirname "$0")/.."
echo "== fmt ==";    cargo fmt --all -- --check
echo "== clippy =="; cargo clippy --workspace --all-targets -- -D warnings
echo "== test ==";   cargo test --workspace
# 治理侧交叉引用校验：报告 front-matter ↔ ADR ↔ 规范章节 ↔ crate/测试路径（计划 §D1）。
if command -v python3 >/dev/null 2>&1; then
  echo "== xref =="; python3 scripts/xref-check.py
else
  echo "== xref == 跳过（未安装 python3）"
fi
echo "门禁通过。"
