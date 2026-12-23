# Modlattice 质量整改进度

## 完整 P0 现行实施进度

### 现行状态（2026-12-21 对齐，B12-0 治理项）

下方「历史下文的规范整改与阶段报告保留当时事实」的两段写于 B02 期间，其中
**「B03～B12 仍待实施」与「PG 17 连库／TLS／池耗尽…尚未全验收」两句已被后续交付与存储裁决推翻**，
现行事实以本小节与 `docs/adr/RISK-LEDGER.md` §现行实施事实为准：

- **批次完成度**：B01～B09 已交付；B10 整批 **SUPERSEDED**（存储收敛 SQLite-only，PostgreSQL 方案作废）；
  B11 三个切片已交付但**整批未完成**；B12 **已开工而未 VERIFIED**（原行写「未开始」属 2026-12-21
  B12-0 对齐当时的快照，已被后续推进推翻）：B12-0 治理对齐（A1）、实施项 3 GT 真实化（A4）、
  GP-E01～18 全量逐项证据＋`M8-evidence.md`（A6）与 Prototype Registry 接线（A7）已落，
  其余实施项见下方「余下项」，批次出口未评估。
- **环境预检**：`remote_mcp_lifecycle` 现由 `scripts/environment-check.py` 真实执行 B08 的
  `cargo test --locked -p modlattice-mcp --test remote_mcp_flow`（2026-12-21 实测 **PASSED，2 passed／0 failed**），
  不再写死 `NOT_EXECUTED`；预检总结果仍为 **BLOCKED**，构成是 `node22`（本机 v24.13.0）＋
  `linux_bwrap_namespace_mount`（非 Linux）＋ `tauri_native_window`（缺真窗口 smoke harness，需图形会话
  才能真跑）三项，**PG 不再参与判定**。
- **§十一 A 组已清空**（顺序与出口判据见交付计划 §十一 A 组）：A1 治理对齐＋A2～A7 **全部闭合**
  （A2～A7 见下面六行，A1 取证见 `modlattice/docs/implementation/B12-evidence.md` 开头节）。
  **但 A 组清空不等于本机可闭合缺口已清**：计划 §五 B12 的九个实施项已逐条对表（见
  `B12-evidence.md` 「实施项 1～9 逐条对表」节），实施项 1／2／3／4／9 已闭合，6 仅部分闭合，
  5 与 8 的后半句由对表后的补件闭合；对表暴露三处本机可闭合缺口（登记为 B12-T1～T3）：
  **T-1 已本日承接**——新增
  `functional_tests_gt.rs::gt_suite_is_rerun_after_the_real_tag_incremental`，真跑现场为增量前后各
  一轮、两轮退出码均 0 且 13／13 `PASSED`（门控下成立，默认核心门禁不产出结论）；
  **T-3 也已本日承接**——新增 `modlattice/scripts/acceptance-manifest.py`＋同名 JSON 清单
  （18 个必需 job／34 项必需资产）＋`scripts/tests/test_acceptance_manifest.py` 23 例自测，
  `scripts/check.sh` 逐步写 `target/gate/steps.tsv` 并在末尾出总验收判定：无记录时实测
  **BLOCKED／退出码 2**（`NOT_RECORDED 12／BLOCKED 6／OPEN_LEGACY 18／PASSED 16`），
  必需 job／资产缺失不再只是「不报错」；
  **T-2 也已本日承接**——23 条 rustdoc 警告逐条修除（19 条补全真实可达链接路径、4 条因目标
  本就不可达（feature 门控、两处链到私有项、一处 glob 链接）改为纯代码文本，无一处 `#[allow]` 静音），`check.sh` 第 5 步改为
  `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`，断链自此**阻断**而非仅记录；
  当日仍开的是
  **T-3b**（`B02`～`B11` 除 `B12`、`P2-1`／`2`／`4`／`5`／`6`／`7`、`P4`、`P5` 共 **18 份早期证据
  文档缺 `execution_id`／`commit_id` 绑定**，需逐批回补或明确归档豁免）；
  **T-3b 也在 2026-12-22 承接**——先逐份拿 `git cat-file -e <sha>^{commit}` 验证文档里的 SHA
  真伪，再分两路处置：**10 份**（B02～B09、B11、P2-1）确实记了可验证的基础 HEAD，按
  `declared`＋`execution_ref` 复补到新增的只追加运行台账 `RUN-LEDGER.md`（由 `scripts/run-ledger.py` 维护，
  已接进 `check.sh`）；**8 份**（B10、P2-2／4／5／6／7、P4、P5）原始工作树不可复原，按台账编号
  `B12-T3b-EX-1～EX-8` 归档豁免（文档标记＋台账编号两处齐全才判 `EXEMPT`，缺一即 FAILED）。
  接线后本轮完整门禁实测 `CHECK_EXIT=0`、总验收 `OPEN_LEGACY` 归零（`{PASSED 39, BLOCKED 6, EXEMPT 8}`）。
  **保留边界**：复补只重新锚定到一次可回读的新运行，当年那批运行的原始日志永久不可取证；
  8 份豁免为永久性，阶段 2～5 时期的实施细节自此不再拥有验收级证据——**豁免不等于过关**，
  它只是「不伪造绑定」前提下的唯一诚实处置；
  实施项 7（CI 按环境划分并真跑）归 B 组环境阻塞（Linux＋bubblewrap、Tauri 原生窗口、
  Node 22 基线、远端 CI）。A7 另登记**六条残余**（RISK-LEDGER「计划 §十一 A7」节）：发布无写侧治理端点、
  包正文不入内容寻址存储、`prototype-packages/` 落在 A6 快照范围之外、登记后包目录的外部改动未巡检、
  `PrototypeLoader` 未接远程拉取、测试一次性目录唯一性未收敛为共享夹具（A7-6 已修
  `taskflow::support::DataDir` 的跨进程争用，但约定仍是各测试自实现）。
- **A2 已闭合（2026-12-21）**：Local 宿主的 `GET /executions`、`/executions/{id}/logs`、projects／models／schemas／
  prototypes／generations 列表与详情、approvals 均已接真实读侧端口（不再回 503），非法查询参数改走统一
  `ErrorResponse`；取证见 `modlattice/docs/implementation/B11-evidence.md` §1。**出口判据的浏览器那一半由 A4 闭合**，
  因此 B11 整批仍记为未完成。
- **A3 已闭合（2026-12-21）**：SQLite 单库跨租户逐路径越权负例门禁（`tenant_scope_gate` 7 例）与业务饱和下的
  控制路径可用性（`control_path_under_saturation` 5 例）已落，并进 `0015_tenant_scope` 迁移与读作用域强制；
  取证见 `modlattice/docs/implementation/B10-evidence.md` 追加节。三项 B10 残余中的 `VACUUM INTO` 备份恢复
  取证当时移交 A6，**现已由 A6 闭合**（见下面 A6 行与其残余范围）。
- **A4 已闭合（2026-12-21）**：`examples/taskflow/tests/functional_tests_gt.rs` 不再检查模板
  字面量，而是经 Worker 受控执行真跑生成工程并消费其落盘运行事实（JSONL 观测＋Playwright JSON），
  13 条 GT 的 API／DB 维度与其中 11 条的浏览器回读维度有逐条证据（双维度 **13/13 PASSED**、
  `stats.expected=9`）；取证见 `modlattice/docs/implementation/B12-evidence.md` 追加节。
  **诚实保留**：真跑靠环境开关驱动（默认核心门禁只产 NOT_EXECUTED 口径），且取证一度被本机磁盘写满
  （ENOSPC）卡住，需先清理可再生 `target` 才能复跑。
- **A5 已闭合（2026-12-21）**：生成工程前端四步（`tsc --noEmit`／`vitest run`／`vite build`／`playwright test`）
  已经 `LocalWorker` 受控执行，VERIFIED 改为**后端＋前端全维度**判定（缺任一步即不产 VERIFIED／Project Baseline）；
  旧摘要的权威来源换成平台持久 `GenerationJournal`（JSONL 主记录 ＋ `generation_records` DB 索引），
  驱动侧 `.render-record.json` 摘要通道退役；真跑已取得四步全 0 ＋ Playwright `stats.expected=9` ＋
  Journal 26→52 行与三类拒绝现场（取证目录已移到任何 cargo workspace 之外的仓库根 `.verify-taskflow/`）；
  取证见 `modlattice/docs/implementation/B12-evidence.md` 追加节。**诚实保留**：前端真跑仍靠环境开关驱动，
  且 Playwright 自提的 `cargo run`／`npm run dev` 属策略外孙进程。
- **A6 已闭合（2026-12-21）**：十八份 GP-E01～18 证据不再只看「文件齐全」，而是由新增的
  `examples/taskflow/src/e2e/evidence_audit.rs` 做**三层独立门禁**（逐份内容、跨证据引用、可回读对象），
  新增 `golden_evidence_matrix.rs`（4 例）＋ `golden_backup_restore.rs`（2 例）；真跑取得 **18/18**
  （交付入口 bin 与矩阵双现场），备份侧证到「恢复到事先为空的独立实例、主实例退役后仍解析 66 个资产坐标
  ＋ Journal 26/26 ＋ Baseline `frozen_digest` ＋ 10/10 追溯边」与篡改内容对象的 `DIGEST_MISMATCH` 负控；
  取证见 `modlattice/docs/implementation/M8-evidence.md`（本批新建）与 `B12-evidence.md` 追加节。
  **本批修出的真实缺陷**：`phase2_modeling`／`incremental` 读不存在的 `skeleton["elements"]` 键，
  骨架字段长期为空壳却判通过（现按平台类型反序列化并 fail-closed）；备份范围不含 Journal 主记录所在
  状态目录（现加 `STATE_DIRS = [".modlattice"]`，ADR-014 追加 **AMEND-2026-12** 修订记录）。
  **诚实保留**：18/18 只在 `MODLATTICE_TASKFLOW_REAL_BUILD=1` 下成立（默认核心门禁 15/18 判失败）；
  十八份 GP 证据**未入平台 `execution_evidence` 表**；备份恢复是同机不同目录（跨主机／跨 SQLite
  版本／跨结构版本未验）；A6 闭合 **≠ M8 达成 ≠ B12 可判 VERIFIED**。
- **A7 已闭合（2026-12-21）**：装载不再从源码 `prototype/` 目录取资产，而是先把包正文入库、
  由版本记录 `package_ref` 解析资产根，拿 **Registry 登记摘要**做比对基线（阶段 3 记「比对通过」
  而不是自算）；新增 `publish_version` 端口作为进入 `PUBLISHED` 的唯一入口，权威链为
  「八层验证落定义行 → 推 `VALIDATED` → 发布版本行 → 定义行升 `PUBLISHED`」，Manifest 自述仍单列
  `validated` 以保留反差（MLT-08-02 §12.3）；REST 新增 `GET /prototypes/:id/versions/:version/package`。
  现场：交付入口 bin **18/18**（`.verify-taskflow/a7-e2e-real`）＋审计矩阵 **4 passed**
  （不同宿主不同临时目录，包摘要与 bin 现场逐字相等）＋只读连接回读库内两行均为 `PUBLISHED`；
  新增 `examples/taskflow/tests/prototype_registry.rs`（4 例，含篡改包内容即拒装与未验证不得发布两反例），
  GP-E09 审计新增 `registry` 必填与 `audit_registry_package` 取值核验（**证据 ID 不扩容**）。
  取证见 `modlattice/docs/implementation/B12-evidence.md` 与 `B11-evidence.md` 的 A7 追加节。
  **诚实保留**：发布只有仓库端口（无 `POST /prototypes/{id}/publications`），包正文无受控内容接口／
  内容寻址存储（`package_ref` 仍是本地相对路径）；首轮审计矩阵因本机磁盘写满（ENOSPC）而 RED，
  清理可再生 `target` 后**不改断言直接复跑**才转绿——属环境事件而非代码回归，已逐字登记。
  A7 闭合 **≠ B11 整批完成 ≠ B12 可判 VERIFIED**。
- **证据文件**：`B01-evidence.md` 与 `B03-evidence.md` 已于 2026-12-21 补建为**汇总索引**
  （归档既有结论的落点与用例，不新造证据）；`B12-evidence.md` 已于 2026-12-21 建档并随 A2／A3／A4／A5／A6／A7 追加；
  `M8-evidence.md` 已于 2026-12-21（A6）建档，只登记 A6 出口判据，不宣称 M8 达成。

### 历史段落（B02 期间事实，保留不回写）

历史下文的规范整改与阶段报告保留当时事实，不作为当前 P0 完成证据。B01 已完成假成功止血、安全写盘及可信证据门禁；B02 正在收口治理和预检：根 index 唯一登记双目录 ADR，根 019／020 保留，实施重号改 021／022，023／024 预留；历史 PoC 分级不改为后续 ACCEPTED。声明侧覆盖全部 23 个 workspace 成员，源码侧覆盖 22 个平台 crate；协议不能绕过 application，核心不能引入直接 SDK。同步 PG 池已替换假 connect，并有 TLS、预算、坏配置和坏服务端负例。

`modlattice/scripts/check.sh` 已纳入两组 Python fixtures 与真实 xref；完整环境预检由 `MODLATTICE_REQUIRE_P0_ENV=1` 显式要求，缺环境／未执行非零退出。当前 Rust／rmcp feature 编译有证据；PG 17 连库／TLS／池耗尽、Linux bwrap 有效隔离、Node 22、Tauri 原生窗口与 Remote MCP 生命周期尚未全验收。B03～B12 仍待实施，不以本地核心门禁通过称完整 M8。

当前证据索引：`modlattice/docs/implementation/B01-evidence.md`～`B11-evidence.md`（批次证据）、
`modlattice/docs/implementation/CI-evidence.md`（门禁）、`docs/adr/RISK-LEDGER.md` §现行实施事实（权威台账）。
历史提到的 `scripts/check_spec_consistency.py` 当前不存在，不能作为可复跑命令或本轮验证结果；现行治理使用 `poc/scripts/xref-check.py`，该脚本也不替代完整语义／产品测试。未提交、推送或修改 git remote。

## 第三批已处理

- 03-02 增加领域对象到 DOM 注册项的对照，区分模型验证与工程符合性确认，并修正 Prototype 映射属性描述。Generated Artifact 的注册归属待评审。
- 02-06 与 15-02 增加验收项、能力和 TRACE-01 至 TRACE-08 测试场景的追踪表。部分能力映射仅覆盖验收项的一部分，表中已注明。
- 15-02 补充五层模型的测试覆盖范围，15-04 补充 Project Baseline 测试场景。
- 一致性脚本增加 DOM、能力 ID、验收项和测试场景引用检查。运行结果见下方验证说明。
- 01-03 增加六个子系统的代表性能力映射，脚本检查目录编号和 CAP 引用是否存在。未列出的细分能力仍待映射。

## 验证说明

运行 `python3 scripts/check_spec_consistency.py` 和 `git diff --check`。脚本检查文档引用及选定映射，测试场景仍为设计记录，尚未执行产品测试。新增属性名称和映射候选需在实现评审中确认兼容性。

## 当前待办

1. 确认部分覆盖的能力映射及未定义契约，补全剩余需求与测试链。
2. 完成 01–05 系列逐篇语义精审，核对其他状态族和接口的历史引用。
3. 将文档检查接入实际 CI，待工程实现后关联真实用例和执行结果。

## 第二批已处理

- 将 03-01 的领域分组编号改为 `DOMAIN-`，保留 `DOM-` 给领域对象。
- 以 BASE-03 作为能力到接口名称的映射来源，14-04 引用该矩阵并保留契约规则。原示例中未映射的操作需重新评审。
- 在 BASE-02 增加文档权威分工表，区分 Schema 领域语义、运行时细化和技术实现。
- ARCH-011 的 Execution 状态引用 ARCH-014 §8.1，历史恢复信息保留为事件或结果信息。
- 新增 `scripts/check_spec_consistency.py`。运行 `python3 scripts/check_spec_consistency.py` 可检查文档编号引用、代码围栏、领域编号和选定能力映射。

本批检查覆盖 108 份文档、109 行能力矩阵，运行结果为 0 个错误。该检查未验证所有语义映射，也尚未接入 CI。

权威分工与历史状态映射为本次采用的设计方案，仍需结合实际实现评审。接口名称变更需要评估既有消费者。

## 第一批已处理

- 按 BASE-02 §5.4 对齐 03-04、07-03、09-05 的 Validation / Verification 定义，并调整 10-05、14-02、14-03 的相关组件和资源描述。
- 更新 15 系列规划状态，区分规划文件与五份分篇规范。
- 在 IMPL-08 增加能力映射候选及待裁决项，补充 TaskFlow 基础闭环与完整案例的范围对照。

14-02 的工程问题资源路径调整为 `verification-issues`。如已有外部消费者使用旧路径，需另行评估兼容和迁移。能力映射表仍需实施评审确认。

## 统计校正

原汇总报告 §2 的批次表逐列求和为高 6、中 83、低 84，共 173 条。汇总行的 7、72、94 与批次表不符。此处仅校正算术，原始条目的去重和重新定级尚未完成。

## 后续工作

1. 复核其余文档中的术语用法，尤其是示例、状态名及既有接口引用。
2. 确认能力编号、Tool 契约及架构文档权威分工，随后建立完整映射。
3. 逐篇审查 01–05 系列并补充需求到测试的追踪。
4. 在工程落地后运行构建和测试，保存实际执行证据。

本批仅修改规范文档。已执行 `git diff --check`，未发现空白错误。尚无产品工程可运行测试。
