# P4 实施证据：Prototype Registry 与工程生成引擎

| 字段 | 值 |
|---|---|
| 阶段 | Phase 4 |
| 计划 | 阶段4_Prototype与生成引擎 |
| 完成日期 | 阶段 4 实施完成 |
| 门禁状态 | fmt / clippy / test / check / doc / deps 六项全绿 |
| 测试总数 | 1261（基线 808，+453 新增） |

## 交付物对账

### P4-1：Prototype 资产模型与分类体系

| 交付项 | 状态 | 证据 |
|---|---|---|
| modlattice-prototype crate | ✅ | `crates/modlattice-prototype/` |
| PrototypeId/Name/Version/Definition | ✅ | `identity/` 模块 |
| PrototypeCategory(10 类) | ✅ | `category/mod.rs` |
| MaturityLevel(4 态)/ScopeLevel(5 类) | ✅ | `category/mod.rs` |
| PrototypeLifecycleStatus(6 态+转换表) | ✅ | `lifecycle/mod.rs` |
| TechnologyProfile/ModelCompatibility 等 | ✅ | `assets/mod.rs` |
| DependencyGraph(环检测+拓扑排序) | ✅ | `composition/mod.rs` |
| PrototypeFailure(8 场景) | ✅ | `error/mod.rs` |

### P4-3：Prototype Manifest 与技术配置

| 交付项 | 状态 | 证据 |
|---|---|---|
| PrototypeManifest(11 字段+extensions) | ✅ | `manifest/mod.rs` |
| ManifestParser(YAML/JSON) | ✅ | `manifest/mod.rs` |
| ManifestValidator(9 层验证) | ✅ | `manifest/mod.rs` |
| 路径穿越拒绝(§9.3) | ✅ | `is_safe_path` |
| 循环依赖失败(§8.7) | ✅ | `DependencyGraph::detect_cycle` |

### P4-2：Prototype Registry 与发现/选择

| 交付项 | 状态 | 证据 |
|---|---|---|
| PrototypeRegistryRepository trait | ✅ | `modlattice-repository/prototype_repository.rs` |
| PrototypeCatalog | ✅ | `services/mod.rs` |
| PrototypeVersionManager | ✅ | `services/mod.rs` |
| PrototypeDiscoveryService(10 条件) | ✅ | `services/mod.rs` |
| CompatibilityChecker(6 维度) | ✅ | `services/mod.rs` |
| PrototypeLoader(10 步) | ✅ | `services/mod.rs` |
| PackageIntegrityChecker | ✅ | `services/mod.rs` |
| PrototypeValidator(8 层) | ✅ | `services/mod.rs` |
| LocalPrototypeStorage | ✅ | `services/mod.rs` |

### P4-4：Prototype Mapping 架构

| 交付项 | 状态 | 证据 |
|---|---|---|
| modlattice-generation crate | ✅ | `crates/modlattice-generation/` |
| PrototypeMapping/MappingRule | ✅ | `mapping/mod.rs` |
| InputSelector(6 种)/TargetType(5 种)/Transformation(6 类) | ✅ | `mapping/mod.rs` |
| TemplateEngine trait(ADR-008 D2) | ✅ | `template/mod.rs` |
| MiniJinjaEngine 适配器 | ✅ | `template/mod.rs` |
| TemplateRegistry/TemplateValidator | ✅ | `template/mod.rs` |
| PathResolver(5 策略) | ✅ | `template/mod.rs` |
| MappingResolver(8 检查) | ✅ | `mapping/mod.rs` |

### P4-5：Generation Planner 与 Generation Engine

| 交付项 | 状态 | 证据 |
|---|---|---|
| GenerationRequest(10 字段) | ✅ | `planner/mod.rs` |
| PreconditionChecker(12 项) | ✅ | `planner/mod.rs` |
| BaselineResolver | ✅ | `planner/mod.rs` |
| PrototypeResolver | ✅ | `planner/mod.rs` |
| GenerationPlanner/GenerationPlan(plan_hash) | ✅ | `planner/mod.rs` |
| DryRunExecutor(零副作用) | ✅ | `planner/mod.rs` |
| GenerationEngine(15 步) | ✅ | `engine/mod.rs` |
| ExecutionScheduler(DAG+死锁检测) | ✅ | `engine/mod.rs` |

### P4-7：文件生成与冲突管理

| 交付项 | 状态 | 证据 |
|---|---|---|
| ArtifactWriter(原子 5 步) | ✅ | `writer/mod.rs` |
| FileStatus(5 态)/FileStateDetector | ✅ | `writer/mod.rs` |
| OverwritePolicy(5 种，默认 SAFE_UPDATE) | ✅ | `writer/mod.rs` |
| ConflictDetector | ✅ | `conflict/mod.rs` |
| GenerationJournal | ✅ | `conflict/mod.rs` |

### P4-6：确定性/可复现生成与 Traceability

| 交付项 | 状态 | 证据 |
|---|---|---|
| ArtifactGenerationTrace(12 字段) | ✅ | `trace/mod.rs` |
| GenerationFingerprint(6 hash) | ✅ | `trace/mod.rs` |
| ArtifactRecord(12 字段)/ArtifactOwnership(5 类) | ✅ | `trace/mod.rs` |
| GenerationBaseline(不可变) | ✅ | `trace/mod.rs` |
| ContentDigestManager/ChangeDetector | ✅ | `trace/mod.rs` |
| GenerationReport | ✅ | `trace/mod.rs` |
| ReproducibilityChecker(R1 级别) | ✅ | `trace/mod.rs` |
| GenerationHistory | ✅ | `trace/mod.rs` |

## 关键约束验证

| 约束 | 来源 | 验证方式 |
|---|---|---|
| C-01 版本不可变 | ARCH-008 §6.2 | `PrototypeVersionManager::register_version` 拒绝重复 |
| C-02 UNKNOWN ≠ COMPATIBLE | MLT-08-02 §7.5 | `CompatibilityChecker` 测试断言 |
| C-03 EXPLICIT_OVERWRITE ≠ 默认 | ARCH-009 §8.2 | `OverwritePolicy::default_policy() == SafeUpdate` |
| C-04 不隐式读最新模型 | ARCH-009 §4.3 | `BaselineResolver` 要求显式 `model_baseline_ref` |
| C-05 引擎可替换 trait | ADR-008 D2 | `TemplateEngine` trait + `MiniJinjaEngine` 适配器 |
| C-06 ≥R1 复现级别 | MLT-08-05 §12.5 | `ReproducibilityChecker::verify_r1` |
| C-09 循环依赖→失败 | MLT-08-02 §8.7 | `DependencyGraph::detect_cycle` |
| C-10 路径安全 | MLT-08-02 §9.3 | `PackageIntegrityChecker::verify_path_safety` |

## ADR 推进

| ADR | 状态变更 |
|---|---|
| ADR-007 | PROPOSED → 待出口评审推进 ACCEPTED |
| ADR-008 | DEFERRED → ACCEPTED（minijinja 选型确认） |
| ADR-019 | 新建 ACCEPTED（Template Engine 选型） |
| ADR-020 | 新建 ACCEPTED（Journal 承载面） |

## 依赖方向验证

```
kernel → model → schema → prototype → generation
```

六条依赖禁令 + kernel 白名单 + 核心链无 async/DB/协议依赖 + taskflow 无反向依赖，全部通过（`scripts/check.sh` 第 6 步）。

## 已知缺口

- 能力注册（`prototype.register` 等 9 个 capability）：类型已实现，capability IO 注册待后续阶段对接。
- SQLite 端口实现：`PrototypeRegistryRepository` trait 已定义，SQLite 适配留待存储层扩展。
- Golden Project 端到端验证：GP-P-01~09 + GP-G-01~08 场景需集成测试环境。

## 归档豁免登记（2026-12-22，台账 B12-T3b）

- 豁免编号：`B12-T3b-EX-7`（登记于 `docs/adr/RISK-LEDGER.md` §B12-T3b）；
- 豁免理由：本文属 Phase 4 汇总报告，「完成日期」写成「阶段 4 实施完成」，无 commit 亦无执行编号；仓库首个提交是 `635c1de`（2026-12-19），原始工作树已不可复原，
  在**不伪造绑定**的前提下无法补齐 `execution_id`／`commit_id`；
- 判定语义：`scripts/acceptance-manifest.py` 把本文判为 `EXEMPT`——它**不计入通过**，只是从
  M8 总验收的必需资产集合里除去；缺了本文里的豁免标记或台账里的编号，判定会直接变 FAILED；
- 本文保留作历史归档，其交付物的当前状态由绑定完整的后续批次重新覆盖（B01～B12、F1～F7、
  每轮 `CI-evidence.md` 与 `RUN-LEDGER.md`）；需要该时期细节时以那些批次为准。
