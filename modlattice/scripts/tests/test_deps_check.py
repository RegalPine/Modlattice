"""B02：完整成员与声明边界不能被未使用、dev/build/target 或别名绕过。"""
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location("deps_check", Path(__file__).parents[1] / "deps-check.py")
GATE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GATE)


class DependencyGateTests(unittest.TestCase):
    def setUp(self):
        names = sorted(set(GATE.ALL) | {GATE.TASKFLOW})
        self.meta = {"packages": [{"id": name, "name": name, "dependencies": []}
                                 for name in names], "workspace_members": names}

    def add(self, crate, dependency, kind=None, target=None, rename=None):
        package = next(p for p in self.meta["packages"] if p["name"] == crate)
        package["dependencies"].append({"name": dependency, "kind": kind,
                                        "target": target, "rename": rename})

    def problems(self):
        return "\n".join(GATE.validate(self.meta))

    def test_complete_workspace_and_approved_assembly_edges(self):
        for edge in GATE.ASSEMBLY_EDGES:
            self.add("modlattice-runtime", edge)
        self.assertEqual(self.problems(), "")

    def test_every_delivery_member_is_required(self):
        for name in ["modlattice-adapter-common", "modlattice-rest", "modlattice-cli",
                     "modlattice-security", "modlattice-traceability", "modlattice-local",
                     "modlattice-server", "modlattice-storage-sqlite", "modlattice-desktop",
                     "modlattice-formal", "modlattice-formal-engine"]:
            with self.subTest(name=name):
                meta = {**self.meta, "workspace_members": [n for n in self.meta["workspace_members"] if n != name]}
                self.assertIn(name, "\n".join(GATE.validate(meta)))

    def test_unknown_member_cannot_escape_gate(self):
        self.meta["packages"].append({"id": "new-host", "name": "new-host", "dependencies": []})
        self.meta["workspace_members"].append("new-host")
        self.assertIn("成员未纳入双锁", self.problems())

    def test_protocol_bypass_all_dependency_kinds_and_targets(self):
        for kind, target in [(None, None), ("dev", None), ("build", None), (None, "cfg(windows)")]:
            with self.subTest(kind=kind, target=target):
                self.setUp()
                self.add("modlattice-rest", "modlattice-repository", kind, target, "hidden_repository")
                self.assertIn("不能直接持业务仓储", self.problems())

    def test_core_cannot_import_any_delivery_surface(self):
        for dependency in GATE.INFRA:
            with self.subTest(dependency=dependency):
                self.setUp()
                self.add("modlattice-schema", dependency)
                self.assertIn(dependency, self.problems())

    def test_repository_cannot_reverse_depend_on_generation(self):
        self.add("modlattice-repository", "modlattice-generation")
        self.assertIn("Port 与 Adapter", self.problems())

    def test_adapter_cannot_use_sdk_even_when_renamed(self):
        self.add("modlattice-adapter-common", "rmcp", rename="protocol")
        self.assertIn("rmcp 只能位于 MCP", self.problems())

    def test_sync_driver_never_enters_core(self):
        for dependency in ["postgres", "r2d2_postgres", "postgres-native-tls"]:
            with self.subTest(dependency=dependency):
                self.setUp()
                self.add("modlattice-application", dependency)
                self.assertIn("PostgreSQL 驱动", self.problems())

    def test_hosts_allow_tokio_but_not_rmcp_types(self):
        for host in GATE.HOSTS:
            self.add(host, "tokio")
        self.assertEqual(self.problems(), "")
        self.add("modlattice-server", "rmcp")
        self.assertIn("rmcp 只能位于 MCP", self.problems())

    def test_all_core_members_reject_direct_infrastructure_sdks(self):
        for crate in GATE.CORE:
            for dependency in ["async-std", "futures", "sqlx", "diesel", "rusqlite", "axum",
                               "reqwest", "tauri", "r2d2", "native-tls"]:
                with self.subTest(crate=crate, dependency=dependency):
                    self.setUp()
                    self.add(crate, dependency, "build", "cfg(unix)", "hidden_sdk")
                    self.assertIn("核心不得直接声明基础设施 SDK", self.problems())

    def test_taskflow_remains_leaf(self):
        self.add("modlattice-runtime", "taskflow", "dev")
        self.assertIn("反向依赖", self.problems())

    # FV-P2 门禁自变异（MLT-PLAN-FV-001 §12③：门禁自身也要变异）：
    def test_formal_is_leaf_and_rejects_solvers(self):
        # 空依赖的 formal 必须绿（叶子契约 crate 基线）。
        self.assertEqual(self.problems(), "")
        # 向 formal 注入被禁求解器绑定必须红（§11 FV 禁令）。
        self.setUp()
        self.add("modlattice-formal", "z3-solver")
        self.assertIn("被禁第三方依赖", self.problems())
        # formal 越界依赖上层 crate 必须被叶子纪律拦下。
        self.setUp()
        self.add("modlattice-formal", "modlattice-application")
        self.assertIn("formal 只依赖 kernel", self.problems())

    # FV-P4 门禁自变异（MLT-PLAN-FV-001 §7 C3）：formal-engine 叶子 + 零进程库/零异步。
    def test_formal_engine_is_leaf_and_rejects_process_libs(self):
        # 空依赖的 formal-engine 必须绿（叶子适配 crate 基线）。
        self.assertEqual(self.problems(), "")
        # 声明 command-group（进程库）必红：Z3 只能在 runtime 侧受控执行。
        self.setUp()
        self.add("modlattice-formal-engine", "command-group")
        self.assertIn("被禁第三方依赖", self.problems())
        # 声明 tokio（异步）必红（§11 / ADR-016 同步叶子）。
        self.setUp()
        self.add("modlattice-formal-engine", "tokio")
        self.assertIn("被禁第三方依赖", self.problems())
        # 越界依赖 runtime/application 必被叶子纪律拦下（破编译环）。
        self.setUp()
        self.add("modlattice-formal-engine", "modlattice-runtime")
        self.assertIn("formal-engine 只依赖 kernel/formal", self.problems())
        # formal（kernel）仍为允许的内部依赖，注入 kernel+formal 不得报错。
        self.setUp()
        self.add("modlattice-formal-engine", "modlattice-kernel")
        self.add("modlattice-formal-engine", "modlattice-formal")
        self.assertNotIn("formal-engine 只依赖", self.problems())


if __name__ == "__main__":
    unittest.main()
