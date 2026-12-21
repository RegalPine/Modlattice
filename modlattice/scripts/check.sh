#!/usr/bin/env bash
# 阶段 1 统一门禁（MLT-IMPL-02 §11 八项检查 + §12 统一命令，收口 IMPL-01 §7.1「CI 可重复」）。
# 本脚本是 CI 的唯一事实来源：.github/workflows/ci.yml 只调用它，不重复实现步骤。
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")/.."

mkdir -p target/gate
exec > >(tee target/gate/gate.log) 2>&1
# 未运行测试的门禁不能复用上一次成功日志。
: > target/gate/test.log
printf '125\n' > target/gate/test.exit-code
python3 -m unittest discover -s scripts/tests -p 'test_*.py'
python3 -m unittest discover -s ../poc/scripts/tests -p 'test_*.py'
python3 ../poc/scripts/xref-check.py
# 完整 P0 环境验收须显式启用；本地核心门禁不代表 Server／Desktop 已验证。
if [[ ${MODLATTICE_REQUIRE_P0_ENV:-0} == 1 ]]; then
    python3 scripts/environment-check.py | tee target/gate/environment.json
fi

echo "== 1/6 fmt =="
cargo fmt --all -- --check

echo "== 2/6 clippy（-D warnings 把 workspace.lints 的 warn 全部阻断）=="
# 核心门禁不得因 Desktop 的 Tauri 原生树失败（计划 §383：无图形环境仍能运行核心门禁）。
# 因此核心 lint 排除 desktop 并保持 --all-features；desktop 默认部分始终检查，
# desktop feature（Tauri）部分按环境门控，缺系统依赖时显式 BLOCKED，不伪报通过。
cargo clippy --workspace --exclude modlattice-desktop --all-targets --all-features -- -D warnings
cargo clippy -p modlattice-desktop --all-targets -- -D warnings

desktop_status=$(python3 scripts/desktop-gate.py --field status)
desktop_reason=$(python3 scripts/desktop-gate.py --field reason)
python3 scripts/desktop-gate.py > target/gate/desktop-gate.json
if [[ ${desktop_status} == EXECUTED ]]; then
    echo "-- desktop feature（Tauri）门禁：EXECUTED（${desktop_reason}）--"
    cargo clippy -p modlattice-desktop --features desktop --all-targets -- -D warnings
else
    echo "-- desktop feature（Tauri）门禁：BLOCKED（环境）— ${desktop_reason} --"
    echo "   核心门禁改用默认 features；未声称 Desktop 已构建或已验收。"
fi

echo "== 3/6 test =="
set +e
CARGO_TERM_COLOR=never cargo test --workspace 2>&1 | tee target/gate/test.log
pipeline_status=("${PIPESTATUS[@]}")
set -e
test_status=${pipeline_status[0]}
printf '%s\n' "$test_status" > target/gate/test.exit-code
python3 scripts/evidence.py --f CI --title "workspace gate" --log target/gate/test.log --exit-code "$test_status"
if (( test_status != 0 || pipeline_status[1] != 0 )); then
    exit 1
fi

if [[ ${desktop_status} == EXECUTED ]]; then
    echo "-- desktop feature 单测（Tauri）--"
    cargo test -p modlattice-desktop --features desktop
fi

echo "== 4/6 check =="
cargo check --workspace --all-targets

echo "== 5/6 doc =="
cargo doc --workspace --no-deps

echo "== 6/6 deps =="
python3 scripts/deps-check.py

if [[ ${desktop_status} == EXECUTED ]]; then
    echo "本地核心门禁通过：fixtures / xref / fmt / clippy / test / check / doc / deps；desktop feature 编译/lint/单测已执行；不等于完整 P0 验收，也不等于原生窗口验收。"
else
    echo "本地核心门禁通过：fixtures / xref / fmt / clippy / test / check / doc / deps；desktop feature 门禁 BLOCKED（环境：${desktop_reason}）；不等于完整 P0 验收。"
fi
