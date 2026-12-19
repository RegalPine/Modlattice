#!/usr/bin/env bash
# 阶段 1 统一门禁（MLT-IMPL-02 §11 八项检查 + §12 统一命令，收口 IMPL-01 §7.1「CI 可重复」）。
# 本脚本是 CI 的唯一事实来源：.github/workflows/ci.yml 只调用它，不重复实现步骤。
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== 1/6 fmt =="
cargo fmt --all -- --check

echo "== 2/6 clippy（-D warnings 把 workspace.lints 的 warn 全部阻断）=="
cargo clippy --workspace --all-targets --all-features -- -D warnings

echo "== 3/6 test =="
cargo test --workspace

echo "== 4/6 check =="
cargo check --workspace --all-targets

echo "== 5/6 doc =="
cargo doc --workspace --no-deps

echo "== 6/6 deps =="
python3 scripts/deps-check.py

echo "门禁通过：fmt / clippy / test / check / doc / deps 六项全绿。"
