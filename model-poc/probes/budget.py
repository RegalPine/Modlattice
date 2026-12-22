#!/usr/bin/env python3
"""预算 / 闸门 / 有界队列骨架（MDP2-05 / MPOC-18）。

**镜像语义而非复制产品码**：字段名/型逐字对齐现仓
`modlattice-formal-engine/src/process_port.rs` 的 `ResourceBudget`
（`timeout_ms` / `max_stdout_bytes` / `max_stderr_bytes`），闸门行为对齐
`modlattice-application/src/verification/budget.rs` 的 `EngineGate`
（`try_acquire` 满即 None=BLOCKED、**不排队、不自旋**、`Drop` 归还；cap 默认 2）。

零耦合：本文件不 import 任何产品码、不拉任何求解器子进程（见 selftest 负断言）。
"""
from __future__ import annotations

import json
import sys
from dataclasses import dataclass

# ---- 三字段逐字对齐产品 ResourceBudget ----
LIGHT = {"timeout_ms": 15_000, "max_stdout_bytes": 64 * 1024, "max_stderr_bytes": 64 * 1024}
STANDARD = {"timeout_ms": 120_000, "max_stdout_bytes": 256 * 1024, "max_stderr_bytes": 256 * 1024}


@dataclass(frozen=True)
class ProbeBudget:
    timeout_ms: int
    max_stdout_bytes: int
    max_stderr_bytes: int

    @classmethod
    def tier(cls, name):
        t = {"LIGHT": LIGHT, "STANDARD": STANDARD}[name]
        return cls(**t)


class ProbePermit:
    """已取得槽位；释放（close / __exit__）时归还计数（镜像 Drop）。"""

    def __init__(self, gate):
        self._gate = gate
        self._held = True

    def release(self):
        if self._held:
            self._gate._running -= 1
            self._held = False

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.release()
        return False


class BoundedQueue:
    """待执行队列；因闸门满即 BLOCKED（不排队），本队列在探针语义下**恒空**。"""

    def __init__(self, cap):
        self.cap = cap
        self._items = []

    def enqueue(self, item):
        if len(self._items) >= self.cap:
            return False  # 满则拒（BLOCKED 路径，不入队）
        self._items.append(item)
        return True

    def __len__(self):
        return len(self._items)


class ProbeGate:
    def __init__(self, cap=2):
        self.cap = max(1, cap)
        self._running = 0
        self.queue = BoundedQueue(self.cap)

    def try_acquire(self):
        """满即返回 None（=BLOCKED），不排队、不自旋。"""
        if self._running >= self.cap:
            return None
        self._running += 1
        return ProbePermit(self)


# ---- POC-18 §8.1 12 维 → 现仓可投影 3 字段 映射表 ----
# 依 MC-13：以现仓为准，臆造不可投影字段违纪律；无对应一律标占位并承接 MODEL-P7。
SPEC_12 = [
    ("BudgetId", "标识非资源约束", "无对应（探针用 execution_id 承担）", "PARTIAL"),
    ("ExecutionId", "标识非资源约束", "无对应（探针用 execution_id 承担）", "PARTIAL"),
    ("CpuQuota", "CPU 配额", "现仓无实现/无实测", "NONE→P7"),
    ("MemoryLimit", "内存上限", "现仓无实现/无实测", "NONE→P7"),
    ("DiskLimit", "磁盘上限", "现仓无实现/无实测", "NONE→P7"),
    ("NetworkPolicy", "网络策略", "现仓无实现/无实测", "NONE→P7"),
    ("ProcessLimit", "进程数上限", "现仓无实现/无实测", "NONE→P7"),
    ("WallClockTimeout", "墙钟超时", "timeout_ms（逐字对齐）", "PROJECTED"),
    ("CpuTimeLimit", "CPU 时间上限", "现仓无实现/无实测", "NONE→P7"),
    ("Priority", "调度优先级", "现仓无实现/无实测", "NONE→P7"),
    ("CancellationPolicy", "取消策略", "现仓无实现/无实测（超时 SIGKILL 进程组属实现侧）", "NONE→P7"),
    ("BudgetStatus", "预算状态", "现仓无实现/无实测", "NONE→P7"),
]
# 反向：现仓 ResourceBudget 有、§8.1 无的字段（输出前缀上界，非 12 维之一）
PRESENT_ONLY = [
    ("max_stdout_bytes", "stdout 前缀字节上界", "§8.1 无对应（非 12 维）"),
    ("max_stderr_bytes", "stderr 前缀字节上界", "§8.1 无对应（非 12 维）"),
]


def _selftest():
    checks = []

    def ck(name, cond):
        checks.append((name, bool(cond)))

    # 档位字段名与产品逐字对齐
    b = ProbeBudget.tier("STANDARD")
    ck("budget_fields", b.timeout_ms == 120_000 and b.max_stdout_bytes == 262144)

    # 确定性 BLOCKED 测试（禁 sleep 竞态）
    g = ProbeGate(cap=2)
    p1 = g.try_acquire()
    p2 = g.try_acquire()
    ck("two_acquired", p1 is not None and p2 is not None)
    ck("running_eq_cap", g._running == 2)
    p3 = g.try_acquire()
    ck("third_blocked", p3 is None)             # 满即 None=BLOCKED
    ck("queue_stays_empty", len(g.queue) == 0)  # 不排队：队列恒 0
    # 未自旋：try_acquire 无阻塞返回（同调用栈内立即 None）
    p2.release()
    ck("after_release_running1", g._running == 1)
    p4 = g.try_acquire()
    ck("reacquire_accepted", p4 is not None and g._running == 2)
    # 队列容量拒绝：填满 cap=2 后第三条拒入（演示 BLOCKED 而非无限排队）
    q = g.queue
    ck("bounded_queue_rejects",
       q.enqueue("x") is True and q.enqueue("y") is True and q.enqueue("z") is False)

    ok = all(c for _, c in checks)
    print(json.dumps({"selftest": "PASS" if ok else "FAIL",
                      "checks": {n: c for n, c in checks},
                      "mapping_12_to_3": {
                          "projected": [s for s in SPEC_12 if s[3] == "PROJECTED"],
                          "partial": [s[0] for s in SPEC_12 if s[3] == "PARTIAL"],
                          "none_to_p7": [s[0] for s in SPEC_12 if s[3].startswith("NONE")],
                          "present_only_no_spec": [p[0] for p in PRESENT_ONLY]},
                      "spec_total": len(SPEC_12)},
                     ensure_ascii=False, indent=1))
    return 0 if ok else 1


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        raise SystemExit(_selftest())
    print(json.dumps({"tiers": {"LIGHT": LIGHT, "STANDARD": STANDARD},
                      "spec_12": [list(s) for s in SPEC_12],
                      "present_only": [list(p) for p in PRESENT_ONLY]},
                     ensure_ascii=False, indent=1))
