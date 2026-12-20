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

# 阶段 1 成员 crate。
KERNEL = "modlattice-kernel"
DOMAIN = ["modlattice-kernel", "modlattice-model", "modlattice-schema", "modlattice-requirement", "modlattice-prototype", "modlattice-generation", "modlattice-workspace"]
CORE = DOMAIN + ["modlattice-repository", "modlattice-capability", "modlattice-application"]
ALL = CORE + ["modlattice-storage-sqlite", "modlattice-runtime", "modlattice-mcp"]

# Golden Project 示例工程（MLT-IMPL-08）：它是依赖图的叶子，不得被任何核心 crate 引用。
TASKFLOW = "taskflow"
# 示例工程允许出现的第三方依赖（序列化与错误派生，不含任何基础设施）。
TASKFLOW_ALLOWED_THIRDPARTY = {"serde", "serde_json", "thiserror", "tempfile"}

# 六条禁令（MLT-IMPL-02 §5.3），逐条给出不允许出现的被依赖方。
FORBIDDEN_EDGES = {
    "禁令 1 kernel 不依赖任何下层/上层模块": {KERNEL: set(ALL) - {KERNEL}},
    "禁令 2 领域 crate 不依赖基础设施 crate": {
        crate: {"modlattice-storage-sqlite", "modlattice-runtime", "modlattice-mcp"} for crate in DOMAIN
    },
    "禁令 3 领域模块不直接依赖协议入口": {
        crate: {"modlattice-application", "modlattice-runtime", "modlattice-mcp"} for crate in DOMAIN
    },
    "禁令 4 不得通过 common 绕过领域边界": {crate: {"modlattice-common"} for crate in ALL},
    "禁令 5 入口层不复制领域业务规则（runtime 不得被 application 依赖）": {
        "modlattice-application": {"modlattice-runtime"}
    },
    "禁令 6 Port 与 Adapter 不混合定义": {
        "modlattice-repository": {"modlattice-storage-sqlite"},
        "modlattice-storage-sqlite": {"modlattice-application", "modlattice-runtime"},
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


def main() -> int:
    meta = metadata()
    pkgs = {p["name"]: p for p in meta["packages"]}

    missing = [c for c in ALL if c not in pkgs]
    if missing:
        print(f"✗ workspace 缺少成员 crate: {missing}")
        return 1
    # 示例工程必须在 members 内：只在 exclude 里的话，GP-01~GP-10 与 `cargo test
    # --workspace` 脱钩，门禁就验不到端到端闭环（MLT-IMPL-08 §11.3）。
    if TASKFLOW not in pkgs:
        print(f"✗ {TASKFLOW} 不在 workspace members（Golden Project 必须参与门禁）")
        return 1

    problems: list[str] = []
    edges = {
        name: {d["name"] for d in pkgs[name]["dependencies"] if d.get("kind") in (None, "runtime", "dev")}
        for name in pkgs
    }
    # 完整第三方面（含 dev/normal 与 workspace 传递来源），供禁词表比对。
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

    print(f"依赖检查：{len(pkgs)} 个成员 crate，声明边如下")
    for crate in ALL + [TASKFLOW]:
        internal = sorted(d for d in declared[crate] if d.startswith("modlattice-"))
        external = sorted(d for d in declared[crate] if not d.startswith("modlattice-"))
        print(f"  {crate}: 内部 {internal or '—'} / 外部 {external or '—'}")

    if problems:
        print(f"\n✗ 发现 {len(problems)} 项违例：")
        for p in problems:
            print("  ✗", p)
        return 1
    print("\n✓ 六条依赖禁令 + kernel 白名单 + 核心链无 async/DB/协议依赖 + taskflow 无",
          "反向依赖，全部通过。")
    return 0


if __name__ == "__main__":
    sys.exit(main())
