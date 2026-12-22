# MLT-FV 轨道冻结候选清单（FREEZE-CANDIDATES）

> 状态：工作态登记（非冻结）。本文件按 `MLT-BASE-06 §14 基线变更治理`（L490 起）流程维护。
> 依据 `MLT-BASE-06` §15 附注：**MLT-FV（形式化验证）不在 Baseline 1.0 冻结范围内，作为独立轨道
> 按 §14 走独立冻结候选流程**；权威口径裁决见 MLT-ADR-025。本文件只做「候选登记 + 证据指向」，
> 不复述规范正文、不回写规范、不冒充已冻结。
>
> 措辞红线：全部证据为**本地 `modlattice/scripts/check.sh` 九步全绿** + `commit_id` + `execution_id` 口径，
> 本仓无远端、无 CI；每条判据可由 `modlattice/docs/implementation/_raw/fvp*-*.log|json` 机器回读。
> 状态词只用 `docs/fv/registries/state-registry.yaml` 既有命名空间，不造新词。

## 1. 冻结候选判据（§14.3 对齐）

一个 FV 工件进入冻结候选，须同时满足：

1. **规范锚点明确**：指向 `docs/fv/**` 具体条款行号（禁泛化引用）。
2. **实现闭环**：`modlattice` 有对应 `pub` 能力 + 恒计数测试（非门控即绿）。
3. **证据可回读**：FVP0–P5 证据链 `FVP{n}-evidence.md` + `_raw/` 工件逐条支撑。
4. **契约成对**：涉及机器契约的项，`contracts` 正/负例成对（`fv-contract-check` 校验）。
5. **无红线违例**：双锁（零新 crate / 零异步 / SQLite-only）、摘要唯一口径（ADR-017）、
   措辞纪律、状态词划域，全部零违例。

## 2. 候选清单（FV-P0 → FV-P5 累计）

| # | 冻结候选项 | 权威规范锚点 | 实现落点 | 证据链 | 建议变更类型(§14.1) | 状态 |
|---|---|---|---|---|---|---|
| FC-01 | 统一元模型与核心契约 | MLT-FV-CORE-001 | `modlattice-formal::kernel` | FVP0/FVP1 | Compatible | 候选（FVP0-10 已登记独立轨道） |
| FC-02 | 统一状态机与结果语义 | MLT-FV-CORE-002 §结果语义 | `formal::result_semantics`/`aggregation`/`Tally` | FVP2/FVP3 | Compatible | 候选 |
| FC-03 | 公共契约与 FormalProperty Schema | MLT-FV-CORE-IMPL-002 | `contracts/`（19 份 Schema） | FVP1/FVP3 | Clarification | 候选 |
| FC-04 | 证明义务与验证执行对象 Schema | MLT-FV-CORE-IMPL-003 | `formal` 义务输入/回执 | FVP3/FVP4 | Compatible | 候选 |
| FC-05 | 验证结果与证据 Schema | MLT-FV-CORE-IMPL-004 | `ContentDigest`+`canonical`（ADR-014/017） | FVP4 | Compatible | 候选 |
| FC-06 | 引擎集成：适配契约语言中立化 | MLT-FV-005 §8.2/§4.2 | `formal-engine::adapter`（`EngineLanguage/Goal/Program`） | **FVP5** `bc5771e` | Compatible | 候选（Alloy/Lean 真跑已闭合） |
| FC-07 | 多引擎组合语义（禁多数投票） | MLT-FV-005 §12.4 / FV-012:845-871 | `formal::multi_engine`（复用 aggregation） | **FVP5** | Compatible | 候选 |
| FC-08 | 依赖图消费 FV 追溯边（不加 ImpactType 变体） | MLT-FV-010 §7.3 / ARCH-011 §17.8 | `traceability::impact`（`relation`+BFS 分类） | **FVP5** `a9ebf29` | Clarification | 候选（忠实读法见 Findings F-3） |
| FC-09 | 语义指纹（缓存地基） | MLT-FV-010 §13 / ADR-017 | `formal::fingerprint` | **FVP5** `cf07b57` | Compatible | 候选 |
| FC-10 | 验证缓存 CacheKey（五元组≠回执五元组） | MLT-FV-010 §13.2–13.5 | `formal::cache` + `application::verification::cache` | **FVP5** `6749593` | Compatible | 候选 |
| FC-11 | 覆盖率与充分性四维度量 | MLT-FV-011 §8.3:382 / §14 | `formal::metrics`（落 extensions，19 Schema 不变） | **FVP5** `18dc986` | Compatible | 候选 |
| FC-12 | 生命周期门禁 VerificationGate | MLT-FV-014 §7.2–7.4:573/574/576 | `formal::gate` + `scripts/fv-gate-check.py` | **FVP5** `ed6ad70` | Compatible | 候选 |
| FC-13 | 基准 diff 门禁（确定性平台成本） | MLT-FV-009 可信 / R10/R12 | `scripts/fv-bench-diff.py` + tracked baseline | **FVP5** `d88d63b` | Editorial/Compatible | 候选（conditional 步） |
| FC-14 | 结果可信度与证据治理 | MLT-FV-009 §20 | `verification-result` 四字段组合 | FVP4/**FVP5** | Clarification | 候选（无独立 trust 字段，F-5） |

## 3. 明确不纳入本轮冻结（DEFERRED，带理由）

| 项 | 理由 | 续期条件 |
|---|---|---|
| TLA+ 适配器真跑（FV-005 §8） | 本机无 `tlc`，诚实走 `UnavailableEngine`→NOT_EXECUTED（D9，与 POC-09 No-Go 同源） | 具备 TLC 环境后补真跑台账再评估 |
| 异步 poll/cancel（FV-005 §6.2） | ADR-016/027 全同步栈，deps-check 锁死 formal-engine/runtime 零 tokio | 与异步栈决策解绑后另立卡 |
| 多引擎批量合并 spawn | 会改台账逐义务行形状，trait 已收 `&[EngineGoal]` 预留但不实现 | 独立设计评审 |
| 持久化缓存表 | 违 SQLite-only 复用面；本轮进程内有界缓存 | 需要跨进程缓存另议 |
| 契约 `smt2Body` 字段更名 | JSON 契约字段名保留避免连锁（F-4） | 契约版本升级窗口统一处理 |
| T3/T4 可信层次（独立证书/可信基审计） | FVP5 诚实上限 = T2 | 证明工件可重放/签名基达成后 |

## 4. §14.2 变更流程占位（每候选进入正式冻结前须走）

`Change Proposal → Impact Analysis → Affected Specification Identification → Architecture Review →
Approval → Specification Update → Baseline Version Update → Implementation Synchronization`。

本文件停在 **Change Proposal** 阶段：FVP5 已把八卡证据齐备并登记为「候选」，
是否升为「正式冻结」由架构评审（§14.1 Breaking/Strategic 走正式评审）与基线版本决策裁定，
**不由编码会话自行宣布冻结**。

## 5. 关联证据索引

- 阶段证据：`modlattice/docs/implementation/FVP0-evidence.md` … `FVP5-evidence.md`。
- 原始工件：`modlattice/docs/implementation/_raw/fvp5-*`（引擎版本、逐义务台账、gate、bench、回滚链、check.log）。
- 计划正文：`docs/plans/Modlattice 形式化验证分阶段执行计划.md` §8 卡状态、§9.3 覆盖自检表。
- 状态词权威：`docs/fv/registries/state-registry.yaml`（`gate_decision` 六值见 :192-205）。
