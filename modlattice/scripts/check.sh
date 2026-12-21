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
# 必需 job／资产缺失必须使总验收 BLOCKED／FAILED（计划 §五 B12 实施项 8）：
# 每一步的真实结果写进 steps.tsv，由 acceptance-manifest.py 判定，不拿「没跑」当通过。
STEPS=target/gate/steps.tsv
: > "$STEPS"
record() { printf '%s\t%s\t%s\n' "$1" "$2" "${3:-}" >> "$STEPS"; }
# run_step <job> <描述> <命令...>：失败时记 FAILED 并终止门禁。
run_step() {
    local job="$1" label="$2"
    shift 2
    if "$@"; then
        record "$job" PASSED "$label"
    else
        local code=$?
        record "$job" FAILED "${label}（退出码 ${code}）"
        exit 1
    fi
}

run_step fixtures-scripts 'scripts/tests 自测' python3 -m unittest discover -s scripts/tests -p 'test_*.py'
run_step fixtures-poc 'poc/scripts/tests 自测' python3 -m unittest discover -s ../poc/scripts/tests -p 'test_*.py'
run_step xref '四向交叉引用校验' python3 ../poc/scripts/xref-check.py
# 完整 P0 环境验收须显式启用；本地核心门禁不代表 Server／Desktop 已验证。
if [[ ${MODLATTICE_REQUIRE_P0_ENV:-0} == 1 ]]; then
    python3 scripts/environment-check.py | tee target/gate/environment.json
    record p0-environment PASSED 'MODLATTICE_REQUIRE_P0_ENV=1 显式启用'
fi

echo "== 1/6 fmt =="
run_step fmt 'cargo fmt --all -- --check' cargo fmt --all -- --check

echo "== 2/6 clippy（-D warnings 把 workspace.lints 的 warn 全部阻断）=="
# 核心门禁不得因 Desktop 的 Tauri 原生树失败（计划 §383：无图形环境仍能运行核心门禁）。
# 因此核心 lint 排除 desktop 并保持 --all-features；desktop 默认部分始终检查，
# desktop feature（Tauri）部分按环境门控，缺系统依赖时显式 BLOCKED，不伪报通过。
run_step clippy-core 'workspace clippy -D warnings' \
    cargo clippy --workspace --exclude modlattice-desktop --all-targets --all-features -- -D warnings
run_step clippy-desktop 'desktop 默认 features clippy -D warnings' \
    cargo clippy -p modlattice-desktop --all-targets -- -D warnings

desktop_status=$(python3 scripts/desktop-gate.py --field status)
desktop_reason=$(python3 scripts/desktop-gate.py --field reason)
python3 scripts/desktop-gate.py > target/gate/desktop-gate.json
if [[ ${desktop_status} == EXECUTED ]]; then
    echo "-- desktop feature（Tauri）门禁：EXECUTED（${desktop_reason}）--"
    run_step desktop-feature 'Tauri feature 编译与 lint 已执行' \
        cargo clippy -p modlattice-desktop --features desktop --all-targets -- -D warnings
else
    echo "-- desktop feature（Tauri）门禁：BLOCKED（环境）— ${desktop_reason} --"
    echo "   核心门禁改用默认 features；未声称 Desktop 已构建或已验收。"
    record desktop-feature BLOCKED "环境不具备：${desktop_reason}"
fi

echo "== 3/6 test =="
set +e
CARGO_TERM_COLOR=never cargo test --workspace 2>&1 | tee target/gate/test.log
pipeline_status=("${PIPESTATUS[@]}")
set -e
test_status=${pipeline_status[0]}
printf '%s\n' "$test_status" > target/gate/test.exit-code
if [[ "$test_status" == 0 ]]; then
    record test-workspace PASSED 'cargo test --workspace 退出码 0'
else
    record test-workspace FAILED "cargo test --workspace 退出码 $test_status"
fi
if python3 scripts/evidence.py --f CI --title "workspace gate" --log target/gate/test.log --exit-code "$test_status"; then
    record evidence PASSED 'CI-evidence.md 生成且自洽校验通过'
else
    record evidence FAILED 'evidence.py 判定日志与汇总不符或存在失败用例'
    exit 1
fi
if (( test_status != 0 || pipeline_status[1] != 0 )); then
    exit 1
fi

# 运行台账：`CI-evidence.md` 会被下一轮重写，故把本轮真实身份只追加进 RUN-LEDGER.md
# （台账 B12-T3b 的早期证据绑定复补引用该表里的编号）。
if python3 scripts/run-ledger.py; then
    record run-ledger PASSED '本轮运行身份已追加进 docs/implementation/RUN-LEDGER.md'
else
    record run-ledger FAILED '运行台账写入失败（CI-evidence 缺必需字段或台账末行畸形）'
    exit 1
fi

if [[ ${desktop_status} == EXECUTED ]]; then
    echo "-- desktop feature 单测（Tauri）--"
    cargo test -p modlattice-desktop --features desktop
fi

echo "== 4/6 check =="
run_step check 'cargo check --workspace --all-targets' cargo check --workspace --all-targets

echo "== 5/6 doc =="
# RUSTDOCFLAGS="-D warnings" 把 rustdoc 断链与私有项链接当作真缺陷拦下（台账 B12-T2 已闭合）。
run_step doc 'cargo doc --workspace --no-deps（RUSTDOCFLAGS=-D warnings）' \
    env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

echo "== 6/6 deps =="
run_step deps '依赖双锁与边界' python3 scripts/deps-check.py

if [[ ${desktop_status} == EXECUTED ]]; then
    echo "本地核心门禁通过：fixtures / xref / fmt / clippy / test / check / doc / deps；desktop feature 编译/lint/单测已执行；不等于完整 P0 验收，也不等于原生窗口验收。"
else
    echo "本地核心门禁通过：fixtures / xref / fmt / clippy / test / check / doc / deps；desktop feature 门禁 BLOCKED（环境：${desktop_reason}）；不等于完整 P0 验收。"
fi

# 总验收判定（不是核心门禁本身）：必需 job／资产缺失必须把结论压成 BLOCKED／FAILED。
# FAILED（退出码 1）使门禁失败；BLOCKED（退出码 2）只核心门禁仍绿，但绝不声称总验收已过。
set +e
python3 scripts/acceptance-manifest.py --write target/gate/acceptance.json | tee target/gate/acceptance.log
acceptance_exit=${PIPESTATUS[0]}
set -e
if (( acceptance_exit == 1 )); then
    echo "✗ 总验收判定 FAILED：必需 job 跑过但结论不成立，或必需资产内容不符。" >&2
    exit 1
elif (( acceptance_exit == 2 )); then
    echo "总验收判定 BLOCKED：存在未记录的必需 job／环境阻塞／未绑定的早期证据（明细见 target/gate/acceptance.log）。"
    echo "  核心六步全绿不等于总验收通过；以上 BLOCKED 项不得被当作已验收。"
fi
