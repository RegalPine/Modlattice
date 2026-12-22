#!/usr/bin/env python3
"""依赖方向与依赖白名单检查（MLT-IMPL-02 §5.2/§5.3 + §11 门禁末步）。

与 `crates/modlattice-runtime/tests/architecture.rs` 形成双锁：

* architecture.rs 扫**源码引用**（`use modlattice_x::`），能抓到 feature 开关与
  dev-dependency 造成的「声明面 ≠ 使用面」差异；
* 本脚本读 **`cargo metadata` 的声明边**，能抓到「声明了但暂未使用」的越界依赖，
  以及 architecture.rs 看不到的第三方依赖（async runtime、DB、协议 SDK）。

任一条禁令失败即以非零码退出，`scripts/check.sh` 因此阻断。
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# 完整 P0 成员：新增成员必须同步进入声明侧和源码侧双锁。
KERNEL = "modlattice-kernel"
DOMAIN = ["modlattice-kernel", "modlattice-model", "modlattice-schema", "modlattice-requirement", "modlattice-prototype", "modlattice-generation", "modlattice-workspace", "modlattice-security", "modlattice-traceability"]
CORE = DOMAIN + ["modlattice-repository", "modlattice-capability", "modlattice-application"]
STORAGE = {"modlattice-storage-sqlite"}
ADAPTERS = {"modlattice-adapter-common", "modlattice-cli", "modlattice-rest", "modlattice-mcp"}
HOSTS = {"modlattice-local", "modlattice-server", "modlattice-desktop"}
INFRA = STORAGE | ADAPTERS | HOSTS | {"modlattice-runtime"}
# FV 轨道（FV-P2）：modlattice-formal 是叶子契约 crate，独立成组只并入 ALL，
# 不并入 DOMAIN/CORE——避免激活 infrastructure_sdks / 禁令 8 等 CORE 专属约束
# 或扰动 DOMAIN 的禁令 2/3 迭代（MLT-PLAN-FV-001 §5 / §11）。
FV = ["modlattice-formal", "modlattice-formal-engine"]
ALL = CORE + sorted(INFRA) + FV
# runtime → generation/workspace/prototype 为已批准的共享装配边；不得倒向 application。
ASSEMBLY_EDGES = {"modlattice-generation", "modlattice-workspace", "modlattice-prototype"}

# Golden Project 示例工程（MLT-IMPL-08）：它是依赖图的叶子，不得被任何核心 crate 引用。
TASKFLOW = "taskflow"
# 示例工程允许出现的第三方依赖（序列化与错误派生，不含任何基础设施）。
TASKFLOW_ALLOWED_THIRDPARTY = {"serde", "serde_json", "thiserror", "tempfile"}

# 六条禁令（MLT-IMPL-02 §5.3），逐条给出不允许出现的被依赖方。
FORBIDDEN_EDGES = {
    "禁令 1 kernel 不依赖任何下层/上层模块": {KERNEL: set(ALL) - {KERNEL}},
    "禁令 2 领域 crate 不依赖基础设施 crate": {
        crate: INFRA for crate in DOMAIN
    },
    "禁令 3 领域模块不直接依赖协议入口": {
        crate: ADAPTERS | HOSTS | {"modlattice-application", "modlattice-runtime"} for crate in DOMAIN
    },
    "禁令 4 不得通过 common 绕过领域边界": {crate: {"modlattice-common"} for crate in ALL},
    "禁令 5 入口层不复制领域业务规则（runtime 不得被 application 依赖）": {
        "modlattice-application": INFRA
    },
    "禁令 6 Port 与 Adapter 不混合定义": {
        "modlattice-repository": INFRA | {"modlattice-generation", "modlattice-workspace"},
        **{crate: ADAPTERS | HOSTS | {"modlattice-application", "modlattice-runtime"} for crate in STORAGE},
    },
    "协议适配器必须经过 application，不能直接持业务仓储或引擎": {
        crate: (set(DOMAIN) | STORAGE | HOSTS | {"modlattice-repository", "modlattice-runtime"}) - {KERNEL}
        for crate in ADAPTERS
    },
    "security 只依赖 kernel": {"modlattice-security": set(ALL) - {KERNEL, "modlattice-security"}},
    "traceability 只依赖 kernel/repository": {"modlattice-traceability": set(ALL) - {KERNEL, "modlattice-repository", "modlattice-traceability"}},
    # FV-P2（MLT-ADR-026）：modlattice-formal 为叶子契约 crate，只依赖 kernel。
    "formal 只依赖 kernel（FV 叶子纪律）": {"modlattice-formal": set(ALL) - {KERNEL, "modlattice-formal"}},
    # FV-P4（MLT-ADR-028）：modlattice-formal-engine 为叶子适配 crate，只依赖 kernel + formal；
    # 绝不可依赖 runtime/application（否则 application → formal-engine → runtime → application 编译环）。
    "formal-engine 只依赖 kernel/formal（FV 叶子纪律）": {
        "modlattice-formal-engine": set(ALL) - {KERNEL, "modlattice-formal", "modlattice-formal-engine"}
    },
    # 阶段 3 新增（ARCH-007 §2.1）：核心 crate 不得依赖 MCP 适配层。
    "禁令 8 核心 crate 不得依赖 MCP 适配层": {
        crate: {"modlattice-mcp"} for crate in CORE
    },
}

# kernel 依赖白名单（ADR-002 + ADR-017 §Decision 8）。
KERNEL_WHITELIST = {
    "serde",
    "serde_json",
    "uuid",
    "thiserror",
    "sha2",
    "time",
    "unicode-normalization",
    "modlattice-kernel",
}

# 核心链一律禁止出现的运行时/基础设施第三方 crate（ADR-016 同步端口、ADR-001 依赖纪律）。
FORBIDDEN_THIRDPARTY = {
    "modlattice-kernel": {
        "tokio", "async-std", "futures", "sqlx", "diesel", "rusqlite", "axum",
        "reqwest", "rmcp", "jsonschema", "chrono", "tauri", "schemars",
    },
    "modlattice-model": {"rusqlite", "sqlx", "diesel", "jsonschema", "axum", "rmcp", "tokio", "schemars"},
    "modlattice-schema": {"rusqlite", "sqlx", "diesel", "axum", "rmcp", "tokio", "schemars"},
    "modlattice-requirement": {"rusqlite", "sqlx", "diesel", "axum", "rmcp", "tokio", "jsonschema", "schemars"},
    "modlattice-prototype": {"rusqlite", "sqlx", "diesel", "axum", "rmcp", "tokio", "jsonschema", "schemars"},
    "modlattice-generation": {"rusqlite", "sqlx", "diesel", "axum", "rmcp", "tokio", "jsonschema", "schemars"},
    "modlattice-workspace": {"rusqlite", "sqlx", "diesel", "axum", "rmcp", "tokio", "jsonschema", "schemars"},
    "modlattice-repository": {"rusqlite", "sqlx", "diesel", "axum", "rmcp", "tokio", "schemars"},
    "modlattice-capability": {"rusqlite", "axum", "rmcp", "tokio", "jsonschema", "schemars"},
    "modlattice-application": {"rusqlite", "axum", "rmcp", "tokio", "schemars"},
    # FV-P2/P3：formal 允许复用 jsonschema/serde_yaml（FVP3-01 起为生产校验栈）；禁求解器绑定 /
    # 进程库 / 网络 / 异步 / DB 驱动 / 协议 SDK（MLT-PLAN-FV-001 §11 FV 禁令明细）。
    "modlattice-formal": {
        "z3-solver", "smtparse", "lean4", "tokio", "reqwest", "sqlx", "rusqlite",
        "diesel", "axum", "rmcp", "schemars", "futures", "async-std",
    },
    # FV-P4（MLT-ADR-028）：formal-engine 是叶子适配 crate，零 FFI / 零异步 / 零进程库 / 零 DB。
    # Z3 以受控子进程在 runtime 侧执行（经 EngineProcess 端口），本 crate 绝不声明 command-group；
    # 禁求解器绑定 / 异步运行时 / 进程库 / 网络 / DB 驱动 / 协议 SDK（MLT-PLAN-FV-001 §7 C3 / §11）。
    "modlattice-formal-engine": {
        "z3-solver", "smtparse", "lean4", "alloy", "command-group", "tokio", "futures",
        "async-std", "sqlx", "rusqlite", "diesel", "axum", "rmcp", "reqwest", "schemars",
    },
}


def metadata() -> dict:
    proc = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        sys.exit("cargo metadata 失败：\n" + proc.stderr)
    return json.loads(proc.stdout)


def validate(meta: dict) -> list[str]:
    pkgs = {p["name"]: p for p in meta["packages"] if p["id"] in meta["workspace_members"]}
    missing = sorted((set(ALL) | {TASKFLOW}) - set(pkgs))
    unknown = sorted(set(pkgs) - (set(ALL) | {TASKFLOW}))
    problems: list[str] = []
    if missing:
        problems.append(f"workspace 缺少成员 crate: {missing}")
    if unknown:
        problems.append(f"workspace 成员未纳入双锁: {unknown}")
    edges = {
        name: {d["name"] for d in pkgs[name]["dependencies"]}
        for name in pkgs
    }
    # 检查全部直接生产/dev/build/target 声明；不将同步驱动的传递 Tokio 误算为核心 async API。
    declared = {name: {d["name"] for d in pkgs[name]["dependencies"]} for name in pkgs}

    for rule, pairs in FORBIDDEN_EDGES.items():
        for crate, banned in pairs.items():
            hit = sorted(banned & edges.get(crate, set()))
            if hit:
                problems.append(f"{rule} → {crate} 依赖了 {hit}")

    extra = sorted(declared.get(KERNEL, set()) - KERNEL_WHITELIST)
    if extra:
        problems.append(f"kernel 依赖白名单被突破（ADR-017 §Decision 8）: {extra}")

    for crate, banned in FORBIDDEN_THIRDPARTY.items():
        hit = sorted(banned & declared.get(crate, set()))
        if hit:
            problems.append(f"{crate} 声明了被禁第三方依赖（ADR-016 同步端口 / ADR-001 依赖纪律）: {hit}")

    # IMPL-08 §12 末段反向禁令：TaskFlow 业务类型不得进核心 crate，等价于
    # 「任何核心/基础设施 crate 都不得依赖 taskflow」——从依赖边上锁死，
    # 比靠人盯 src 更可靠（dev-dependency 也会被算进来）。
    reverse = sorted(crate for crate in ALL if TASKFLOW in edges.get(crate, set()))
    if reverse:
        problems.append(f"taskflow 被核心 crate 反向依赖（IMPL-08 §12 末段）: {reverse}")
    # 示例工程只应引用 Modlattice Core + 序列化/错误派生，不得自带基础设施。
    taskflow_extra = sorted(
        d for d in declared.get(TASKFLOW, set()) if not d.startswith("modlattice-")
    )
    leaked = sorted(set(taskflow_extra) - TASKFLOW_ALLOWED_THIRDPARTY)
    if leaked:
        problems.append(f"taskflow 引入了核心之外的基础设施依赖（IMPL-08 §12）: {leaked}")

    infrastructure_sdks = {"async-std", "futures", "sqlx", "diesel", "rusqlite", "axum",
                           "reqwest", "tauri", "r2d2", "native-tls"}
    for crate, dependencies in declared.items():
        if crate in CORE and dependencies & infrastructure_sdks:
            problems.append(f"{crate}: 核心不得直接声明基础设施 SDK {sorted(dependencies & infrastructure_sdks)}")
        if "rmcp" in dependencies and crate != "modlattice-mcp":
            problems.append(f"{crate}: rmcp 只能位于 MCP 边缘")
        if "schemars" in dependencies and crate != "modlattice-mcp":
            problems.append(f"{crate}: schemars 只能位于 MCP 边缘")
        if "tokio" in dependencies and crate not in {"modlattice-mcp", "modlattice-rest"} | HOSTS:
            problems.append(f"{crate}: 直接 Tokio 依赖只能位于协议边缘或宿主")
        if dependencies & {"postgres", "r2d2_postgres", "postgres-native-tls"}:
            # 存储层已收敛为 SQLite-only：同步 PostgreSQL 驱动不得在任何 crate 出现。
            problems.append(f"{crate}: 存储层 SQLite-only，禁止 PostgreSQL 驱动")
    return problems


def main() -> int:
    meta = metadata()
    problems = validate(meta)
    pkgs = {p["name"]: p for p in meta["packages"] if p["id"] in meta["workspace_members"]}
    declared = {name: {d["name"] for d in p["dependencies"]} for name, p in pkgs.items()}
    print(f"依赖检查：{len(pkgs)} 个成员 crate，声明边如下")
    for crate in sorted(pkgs):
        internal = sorted(d for d in declared[crate] if d.startswith("modlattice-"))
        external = sorted(d for d in declared[crate] if not d.startswith("modlattice-"))
        print(f"  {crate}: 内部 {internal or '—'} / 外部 {external or '—'}")

    if problems:
        print(f"\n✗ 发现 {len(problems)} 项违例：")
        for p in problems:
            print("  ✗", p)
        return 1
    for edge in sorted(ASSEMBLY_EDGES):
        print(f"  已登记装配边：modlattice-runtime → {edge}")
    print("\n✓ 完整成员依赖禁令 + kernel 白名单 + 核心直接 SDK 边界 + taskflow 无反向依赖，全部通过。")
    return 0


if __name__ == "__main__":
    sys.exit(main())
