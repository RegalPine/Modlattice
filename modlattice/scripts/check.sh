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
# FVP5-06：门禁台账每轮由判定测试重写，先清空禁复用上期（本轮未重写即为空 → 审计判红，非静默放行）。
: > target/gate/fv-gate.json
# FVP5-07：基准现测每轮重写（仅 MODLATTICE_GATE_FV_BENCH=1 时产出），清空禁复用上期基准。
: > target/gate/bench.current.json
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
    # 修正（MLT-ADR-031）：environment-check.py 在缺图形窗口／Node22／Linux 等维度时总 status≠PASSED
    # 会返回非零，旧写法在 set -euo pipefail 下于 record 之前中断整条门禁 → p0-environment 永远无法被记录。
    # 改为捕获退出码、按其 JSON status 三态记录；FAILED 交由末尾 acceptance-manifest 收敛为总门禁失败。
    set +e
    python3 scripts/environment-check.py | tee target/gate/environment.json
    env_exit=${PIPESTATUS[0]}
    set -e
    env_status=$(python3 -c "import json;print(json.load(open('target/gate/environment.json'))['status'])" 2>/dev/null || echo UNKNOWN)
    case "${env_status}" in
        PASSED)
            # status 与退出码必须相互印证：预检自称全项通过却非零退出，说明它自己没跑成，
            # 不能只信 JSON 就记 PASSED（`test_gate_recorders.py` 对该矛盾行实测拦得住）。
            if [[ ${env_exit} -eq 0 ]]; then
                record p0-environment PASSED '完整 P0 环境预检全项通过'
            else
                record p0-environment FAILED "预检 status=PASSED 但退出码 ${env_exit}（自相矛盾，不予放行）"
            fi ;;
        FAILED) record p0-environment FAILED '完整 P0 环境预检存在失败项（详见 target/gate/environment.json）' ;;
        *) record p0-environment BLOCKED "完整 P0 环境预检存在未执行／阻塞项（status=${env_status}）" ;;
    esac
fi

echo "== 1/9 fmt =="
run_step fmt 'cargo fmt --all -- --check' cargo fmt --all -- --check

echo "== 2/9 clippy（-D warnings 把 workspace.lints 的 warn 全部阻断）=="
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
# desktop 开关由 scripts/desktop-gate.py 消费（MODLATTICE_GATE_DESKTOP=1 ⇒ 强制 status=EXECUTED）：
# 它强制的是「真去编译」而不是「算作通过」——声称具备桌面环境的 job 若实际缺依赖，下面
# 的 clippy 会真实失败并由 run_step 记 FAILED 退出，不会静默走 BLOCKED 分支变绿。
if [[ ${desktop_status} == EXECUTED ]]; then
    echo "-- desktop feature（Tauri）门禁：EXECUTED（${desktop_reason}）--"
    # 附带修正（MLT-ADR-031 / 主计划阶段 1）：Tauri feature 的 clippy、单测与文档**合并成一条**
    # desktop-feature 记录。旧写法把单测落在 `desktop-feature-test` 键上，而
    # acceptance-manifest.json 里没有该 job——结果单测「真跑了但总验收看不见」，
    # 与「每 key 单条」的跨 runner 合并规则也冲突。合并是收紧不是放宽：任一步退出码
    # 非 0 仍记 FAILED 并中断门禁，而 PASSED 的含义变成「feature 编译/lint ＋单测 ＋文档均退出码 0」。
    # 第三步（rustdoc）补 B12 对表项 6 的残余：5/9 的 `cargo doc --workspace` 只走默认 features，
    # 不加这一步则 desktop feature（Tauri 树）下的断链与私有项链接从不被 rustdoc 检。
    if cargo clippy -p modlattice-desktop --features desktop --all-targets -- -D warnings \
        && cargo test -p modlattice-desktop --features desktop \
        && env RUSTDOCFLAGS="-D warnings" cargo doc --locked -p modlattice-desktop --features desktop --no-deps; then
        record desktop-feature PASSED 'Tauri feature clippy -D warnings、cargo test 与 rustdoc 均退出码 0'
    else
        record desktop-feature FAILED "Tauri feature clippy／单测／文档退出码 $?（详见 gate.log）"
        exit 1
    fi
else
    echo "-- desktop feature（Tauri）门禁：BLOCKED（环境）— ${desktop_reason} --"
    echo "   核心门禁改用默认 features；未声称 Desktop 已构建或已验收。"
    record desktop-feature BLOCKED "环境不具备：${desktop_reason}"
fi

echo "== 3/9 test =="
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

echo "== 4/9 check =="
run_step check 'cargo check --workspace --all-targets' cargo check --workspace --all-targets

echo "== 5/9 doc =="
# RUSTDOCFLAGS="-D warnings" 把 rustdoc 断链与私有项链接当作真缺陷拦下（台账 B12-T2 已闭合）。
run_step doc 'cargo doc --workspace --no-deps（RUSTDOCFLAGS=-D warnings）' \
    env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

echo "== 6/9 deps =="
run_step deps '依赖双锁与边界' python3 scripts/deps-check.py

echo "== 7/9 fv-contract =="
# FVP3-09 契约门禁：$ref 闭包 / YAML 可解析 / 正负例成对 / 状态词 ⊆ state-registry / §2.1 审计矩阵单元格非空。
# 唯一契约门禁入口（不产生第二门禁）；ci.yml 自动继承本步。
run_step fv-contract '契约门禁（fv-contract-check.py）' python3 scripts/fv-contract-check.py

echo "== 8/9 fv-gate =="
# FVP5-06：门禁台账审计。判定本体在 Rust 单一真源（crates/modlattice-formal/src/gate.rs），
# target/gate/fv-gate.json 由 step 3/9 的 cargo test（fv_gate_rules.rs）本轮重写；本步只审计
# 词表/无掩蔽（FAIL·BLOCKED→PASS）/关键安全自我豁免放行，不重跑 evaluate → 非第二套门禁（MLT-FV-014 §7.4）。
run_step fv-gate '门禁审计（fv-gate-check.py）' python3 scripts/fv-gate-check.py

echo "== 9/9 fv-bench =="
# FVP5-07：基准 diff 门禁（条件步）。默认 record BLOCKED（基准只测确定性平台成本，环境未开不当已执行）；
# MODLATTICE_GATE_FV_BENCH=1 时真跑 `cargo bench -p modlattice-formal` → aggregate → 与 tracked 基线 diff。
# diff 只比中位回退（>10% 且低方差确认才红），排除引擎墙钟噪声（R10/R12）。
if [[ ${MODLATTICE_GATE_FV_BENCH:-0} == 1 ]]; then
    run_step fv-bench 'cargo bench → aggregate → diff（vs tracked 基线）' \
        bash -c 'cargo bench -p modlattice-formal >/dev/null 2>&1 \
            && python3 scripts/fv-bench-aggregate.py --out target/gate/bench.current.json \
            && python3 scripts/fv-bench-diff.py --current target/gate/bench.current.json --baseline scripts/fv-bench-baseline.json'
else
    record fv-bench BLOCKED '默认不跑：需 MODLATTICE_GATE_FV_BENCH=1（基准 diff 属环境门控证据，缺位不伤核心绿）'
fi

# FV 真引擎端到端取证（常规记录步，非条件步；见 docs/implementation/FV-REAL-ENGINE-EVIDENCE.md §3/§5）。
# 背景：z3／lean／alloy 三个端到端用例（fv_engine_wiring.rs、fv_multi_engine_wiring.rs）不是
# `#[ignore]`，引擎在场就会真跑并把台账重写进 target/gate/（gitignored）。此前的缺口不是「没跑」，
# 而是「跑了也没人知道」：`MODLATTICE_REQUIRE_*` 断言位默认关，换台没装引擎的机器用例打印一句
# 「跳过（NOT_EXECUTED）」仍以退出码 0 通过，总验收里既看不见真跑、也看不见跳过。
# 本步把该事实抬进结构化记录，判定只认「本轮是否真的重写出三份台账」这一可回读证据：
#   三份齐 → PASSED；缺任一份（引擎未装／health_check 不可用／只有上期残留）→ BLOCKED 并列出清单；
#   用例本身退出码非 0 → FAILED 并中断门禁（引擎在场却跑挂是真缺陷，不许降级为跳过）。
# 开 MODLATTICE_GATE_FV_ENGINES=1 时额外注入三个 REQUIRE 位，把「声称具备引擎却没有」从 BLOCKED
# 抬成用例自己报红——供真具备三引擎的 runner 强取证用（托管 runner 默认不具备，三个 REQUIRE 位
# 只在 check.sh 内部注入，workflow 里按 internal 登记，见 ci.yml 开关消费矩阵）。
echo "-- FV 真引擎端到端取证 --"
# 空数组在 bash 3.2 + `set -u` 下展开会报 unbound variable（本机 /bin/bash 即 3.2），故用字符串
# 有意做词拆分；这里只可能有 `NAME=VALUE` 形态的若干个词，不含空格值。赋值写进 if 的两个分支，
# 是为了让 `test_gate_recorders.py` 抽出的区间（只含顶格 if 块及其上文注释）自身就是完整的。
if [[ ${MODLATTICE_GATE_FV_ENGINES:-0} == 1 ]]; then fv_require='MODLATTICE_REQUIRE_Z3=1 MODLATTICE_REQUIRE_LEAN=1 MODLATTICE_REQUIRE_ALLOY=1'; else fv_require=''; fi
mkdir -p target/gate
# 先清空上期台账再判定（与 `: > target/gate/fv-gate.json` 同一条「禁复用上期产物」纪律）：
# 本轮用例没重写就是空文件。判定只看「非空」这个无精度歧义的事实，不看 mtime——本机 bash 3.2
# 的 `-nt` 只比整秒，同一秒内重写的台账会被误判成上期残留（假灰正是本批要消除的那类失真）。
for engine in z3 lean alloy; do : > "target/gate/fv-${engine}.json"; done
set +e
# shellcheck disable=SC2086  # $fv_require 为空时必须词拆分成零个参数
env $fv_require CARGO_TERM_COLOR=never cargo test -p modlattice-runtime \
    --test fv_engine_wiring --test fv_multi_engine_wiring 2>&1 | tee target/gate/fv-real-engine.log
fv_status=${PIPESTATUS[0]}
set -e
fv_present=''
fv_missing=''
for engine in z3 lean alloy; do
    if [[ -s "target/gate/fv-${engine}.json" ]]; then
        fv_present="${fv_present}${fv_present:+,}${engine}"
    else
        fv_missing="${fv_missing}${fv_missing:+,}${engine}"
    fi
done
if [[ "${fv_status}" != 0 ]]; then
    record fv-real-engine FAILED "真引擎端到端用例退出码 ${fv_status}（详见 target/gate/fv-real-engine.log）"
    exit 1
elif [[ -n "${fv_missing}" ]]; then
    record fv-real-engine BLOCKED "本轮只重写出台账 [${fv_present:-无}]，缺 [${fv_missing}]：引擎未装或 health_check 不可用即属未取证，跳过不得记 PASSED"
else
    # PASSED 的前提是 `fv_missing` 为空——真实前提就在上方判定行里，
    # `test_gate_recorders.py::unguarded_passed_records` 会核这条邻接关系。
    record fv-real-engine PASSED "z3/lean/alloy 三引擎端到端本轮均真跑并重写台账 [${fv_present}]"
fi

# 环境专项（台账 B12-T7a）：这三项属计划 §五 B12 实施项 7「CI 按真实环境划分」。
# 默认不跑也不记录 ⇒ 总验收保持 BLOCKED（不得拿「没跑」当通过）；CI 在对应 runner 上
# 显式开启开关。宿主不具备该能力时记 **BLOCKED 并给出原因**，绝不把跳过记成 PASSED。
if [[ ${MODLATTICE_GATE_LINUX_SANDBOX:-0} == 1 ]]; then
    echo "-- Linux 真隔离专项（MODLATTICE_GATE_LINUX_SANDBOX=1）--"
    if [[ "$(uname -s)" != Linux ]]; then
        record linux-sandbox BLOCKED "宿主非 Linux（uname=$(uname -s)），bwrap 隔离无从验证"
    else
        # 带 REQUIRE 开关跑：未就绪时用例直接报红，不接受「打印一句 NOT_EXECUTED 就算 ok」。
        run_step linux-sandbox 'Server＋bwrap 真隔离用例已执行' \
            env MODLATTICE_REQUIRE_LINUX_SANDBOX=1 cargo test -p modlattice-runtime --test linux_sandbox_isolation
    fi
fi
if [[ ${MODLATTICE_GATE_NODE22_BROWSER:-0} == 1 ]]; then
    echo "-- Node 22 浏览器基线专项（MODLATTICE_GATE_NODE22_BROWSER=1）--"
    node_major=$(node --version 2>/dev/null | sed -E 's/^v([0-9]+).*/\1/' || echo none)
    if [[ "${node_major:-none}" != 22 ]]; then
        record node22-browser-baseline BLOCKED "基线是 Node 22，当前 node 为 ${node_major:-未安装}"
    else
        run_step node22-browser-baseline '生成工程前端四步＋浏览器维度在 Node 22 下真跑' \
            env MODLATTICE_TASKFLOW_REAL_BUILD=1 MODLATTICE_TASKFLOW_REAL_FRONTEND=1 \
                MODLATTICE_TASKFLOW_REAL_UI=1 cargo test -p taskflow --test phase5_frontend_dimension
    fi
fi
if [[ ${MODLATTICE_GATE_TASKFLOW_REAL_RUN:-0} == 1 ]]; then
    echo "-- TaskFlow 真实构建链专项（MODLATTICE_GATE_TASKFLOW_REAL_RUN=1）--"
    run_step taskflow-real-run 'golden-project E2E 入口 bin 带真实构建跑通' \
        env MODLATTICE_TASKFLOW_REAL_BUILD=1 cargo run -p taskflow --bin taskflow-golden-project-e2e
fi

# MLT-ADR-031：补齐 remote-ci／tauri-native-window 的记录入口。此前二者在 check.sh 无任何 record
# 分支，属门禁设计缺口（即便具备真环境也无把「真跑过」写成结构化记录的合法入口 → 总验收恒不可达
# PASSED）。本块与 linux-sandbox 同构、严格 fail-closed：默认不开不记录、开而无真实前提记 BLOCKED、
# 唯有真实执行（CI 运行标志／真窗口 smoke 用例退出码 0）才记 PASSED，绝不在本机冒充通过、不改判定语义。
if [[ ${MODLATTICE_GATE_REMOTE_CI:-0} == 1 ]]; then
    echo "-- 远端 CI 记录专项（MODLATTICE_GATE_REMOTE_CI=1，MLT-ADR-031）--"
    if [[ "${GITHUB_ACTIONS:-false}" == "true" ]]; then
        record remote-ci PASSED "远端 CI 真实运行：run=${GITHUB_RUN_ID:-?} repo=${GITHUB_REPOSITORY:-?} head=${GITHUB_SHA:-?}"
    else
        record remote-ci BLOCKED '非 CI 环境（GITHUB_ACTIONS≠true）：本机门禁不得冒充远端 CI 已运行'
    fi
fi
if [[ ${MODLATTICE_GATE_TAURI_WINDOW:-0} == 1 ]]; then
    echo "-- 原生窗口记录专项（MODLATTICE_GATE_TAURI_WINDOW=1，MLT-ADR-031）--"
    # 用例路径留一个覆盖入参：记录器行为用例要跑「缺 harness ⇒ BLOCKED」分支，又不能去改仓库里的
    # 真文件。默认值仍是唯一合法落点（与 `environment-check.py` 的 WINDOW_HARNESS 同一路径）。
    tauri_smoke="${MODLATTICE_TAURI_SMOKE_PATH:-crates/modlattice-desktop/tests/native_window_smoke.rs}"
    # 真窗口用例带 `#[ignore]`（默认门禁不许弹用户桌面窗口），所以必须显式 `-- --ignored`。
    # 漏掉它时 cargo 以「0 passed; 1 ignored」退出 0——一条都没跑不等于窗口验过，故除了退出码
    # 还核到真实执行行（`test_gate_recorders.py::TauriWindowRecorderTests` 拿桩 cargo 钉住这条）。
    tauri_window_smoke() {
        mkdir -p target/gate
        local log=target/gate/tauri-window-smoke.log
        cargo test -p modlattice-desktop --features desktop --test native_window_smoke -- --ignored 2>&1 | tee "${log}"
        local code=${PIPESTATUS[0]}
        if [[ ${code} -ne 0 ]]; then
            return "${code}"
        fi
        if grep -qE '^test [A-Za-z0-9_:]+ \.\.\. ok$' "${log}"; then
            return 0
        fi
        echo "tauri-native-window：退出码 0 却没有任何用例真实执行（0 executed ≠ 真窗口验过）" >&2
        return 3
    }
    if [[ -f "${tauri_smoke}" ]] && [[ -n "$(command -v cargo-tauri || true)" ]] \
        && { [[ "$(uname -s)" == Darwin ]] || [[ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]]; }; then
        run_step tauri-native-window 'desktop 原生窗口 smoke 用例真实执行（创建／连接／操作／退出）' \
            tauri_window_smoke
    else
        record tauri-native-window BLOCKED '缺真窗口 smoke 用例（native_window_smoke.rs）／tauri CLI／图形会话：不以 feature 编译冒充真实窗口'
    fi
fi

if [[ ${desktop_status} == EXECUTED ]]; then
    echo "本地核心门禁通过：fixtures / xref / fmt / clippy / test / check / doc / deps / fv-contract / fv-gate；desktop feature 编译/lint/单测已执行；不等于完整 P0 验收，也不等于原生窗口验收。"
else
    echo "本地核心门禁通过：fixtures / xref / fmt / clippy / test / check / doc / deps / fv-contract / fv-gate；desktop feature 门禁 BLOCKED（环境：${desktop_reason}）；不等于完整 P0 验收。"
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
