# MDP1 证据：MODEL-P1 落点判定与覆盖矩阵（docs-only）

- execution_id：`EXEC-02c0671-<pid>-<HHMMSS>`（形制沿用 MDP0-evidence §9#1；docs-only 无 runner 产物，按 HEAD + 生成进程号 + UTC 时刻合成，**不写入 RUN-LEDGER.md**）
- timestamp：`2026-12-22`
- 基线 commit：`02c0671`（本轮开工 HEAD；`docs/model` 35 篇已 tracked，工作树干净）
- 交付文档：`docs/plans/Modlattice 多建模语言集成分阶段执行计划.md` §4（MODEL-P1 七卡 MDP1-01~07）
- 唯一门禁：`python3 poc/scripts/xref-check.py` → 落盘前 **EXIT=0 / 检查 39 文件**；落盘后（本阶段收尾提交）**EXIT=0 / 检查 39 文件**（日志见 §9）
- 工作树：本轮全程除刻意编辑外无改动；`git remote -v` 为空 → **禁以 CI 名义宣称通过**
- 扫描面声明：**本文件位于 `modlattice/docs/implementation/`，不在 `xref-check.py` 的 FV § 引用扫描面内**（该脚本仅扫 `docs/plans/*.md` 的 `MLT-FV…§` 面，见 MDP0-evidence §3 M4 负结论）。故本文件内所有交叉引用一律用「文件路径 + 章节名 / 常量名 / 断言函数名」表达，**不用裸 `§`、不在 MLT-FV 编号与 `§` 间加反引号**；引用有效性由附录 B B1 本地自检兜底，**不得宣称「门禁已校验」**。
- 阶段结论：**G2 解除**（落点表已产出，新建 crate 门开），但 MODEL-P3~P7 仍受 **G3** 阻断（主计划阶段 8 TaskFlow Golden Project 端到端 VERIFIED 未达）。本阶段 **零代码、零 crate、零门禁脚本改动**。

## 1. MDP1-01：35×23 覆盖矩阵

**行集来源（35，脚本实抽）**：`git ls-files docs/model` 计数 = 35，按 §11.3 编号序排为 `MLT-MODEL-01~08`（8）+ `MLT-MODEL-IMPL-01~08`（8）+ `MLT-MODEL-POC-01~19`（19）。
**列集来源（23，脚本实抽）**：解析 `modlattice/crates/modlattice-runtime/tests/architecture.rs` 的 `const CRATES: [&str; 23]` 数组（去 `modlattice-` 前缀为列短码）。
**三方集合相等断言（脚本实跑）**：`set(CRATES)` = `set(modlattice/Cargo.toml members)` = 23 且逐字相等（`CRATES decl len=23 / parsed=23 / set(crates)==set(members)=True`）；`deps-check.py` 的 `ALL = CORE + sorted(INFRA) + FV` 亦为 23。三侧口径一致，无漂移。

取值四态：`复`=复用 / `扩`=扩展（既有 crate 内加模块或端口）/ `新`=新建 crate / `·`=不适用。列短码图例（按 architecture.rs `CRATES` 原序）：

```
ker=kernel mod=model sch=schema req=requirement rep=repository cap=capability
pro=prototype gen=generation wor=workspace app=application rnt=runtime sec=security
tra=traceability fml=formal fme=formal-engine sto=storage-sqlite adc=adapter-common
cli=cli res=rest mcp=mcp loc=local svr=server dsk=desktop
```

```
doc              | ker mod sch req rep cap pro gen wor app rnt sec tra fml fme sto adc cli res mcp loc svr dsk
MLT-MODEL-01     |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-02     |  复  扩  扩  ·   扩  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-03     |  ·   扩  ·   ·   ·   ·   ·   ·   ·   ·   扩  ·   ·   ·   ·   ·   复  ·   ·   ·   ·   ·   ·
MLT-MODEL-04     |  ·   扩  ·   ·   ·   ·   ·   ·   ·   复  扩  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-05     |  复  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   复  ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-06     |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   扩  ·   ·   复  复  ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-07     |  ·   扩  ·   ·   ·   ·   ·   ·   ·   ·   扩  ·   复  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-08     |  ·   ·   ·   ·   ·   ·   ·   ·   ·   复  ·   ·   ·   ·   ·   ·   ·   复  复  复  ·   ·   ·
MLT-MODEL-IMPL-01|  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-IMPL-02|  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-IMPL-03|  复  扩  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-IMPL-04|  ·   扩  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-IMPL-05|  ·   扩  扩  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-IMPL-06|  ·   扩  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-IMPL-07|  ·   扩  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-IMPL-08|  ·   扩  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-01 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-02 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-03 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-04 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-05 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-06 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-07 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-08 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-09 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-10 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-11 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-12 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-13 |  ·   扩  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   复  ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-14 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   复  ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-15 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   复  ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-16 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   复  复  ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-17 |  ·   ·   ·   ·   ·   ·   ·   ·   复  ·   ·   ·   复  复  ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-18 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·
MLT-MODEL-POC-19 |  ·   ·   ·   ·   ·   ·   ·   ·   ·   复  ·   ·   复  ·   ·   ·   ·   ·   ·   复  ·   ·   ·
```

**完整性断言（可 grep 复验）**：总格数 = 35 × 23 = **805**，无空格；取值集 ⊆ {复, 扩, ·}（本矩阵**新建数 = 0**，见 §3 空集证明）。逐行判据（承接阶段 × 该阶段点名 crate）取自本计划 §11.3 承接映射与 §6~§10「对应规范」块的落点，缺省「不适用」；例外格来源见 §2 落点表回填。全 `·` 行（MODEL-01 / IMPL-01 / IMPL-02 / POC-01~12 / POC-18）为治理与文档类或 throwaway 探针规范，**按设计不落任何产品 crate**，此为本阶段刻意结论而非漏格。

## 2. MDP1-02：Crate 三态落点表（映射 MLT-MODEL-IMPL-02 「3.1~3.17」）

**行集来源（17，脚本实抽）**：`docs/model/MLT-MODEL-IMPL-02…` 的 `^### 3.[0-9]` 命中 17 个小节标题。「一节多 Package」的 3.8 / 3.15 / 3.16 / 3.17（正文以 Package 表格或连续 `**Package：**` 列出多个）按 Package 拆子行，节级聚合行给出唯一落点归属。判定顺序遵 `docs/adr/MLT-ADR-030-model-engineering-placement.md` 三态判据（复用优先 → 扩展 → 新建，不跳级）。

| 小节 | 规划 Package | 三态 | 落点 crate（+模块） | 判定依据（ADR-030 三态序） | MC / D 标注 | 下游承接 |
|---|---|---|---|---|---|---|
| 3.1 Model Kernel | modlattice-model-kernel | 扩展 | `modlattice-model`（内核主体，已有 element/entity/reference/version 模块） | 已存在 model crate → 复用主体、扩展内核类型 | MC-07 | MDP3-01 |
| 3.2 Model Identity | modlattice-model-identity | 复用 | `modlattice-model::identity`（目录已存在） | 已存在模块 → 复用 | MC-07 | MDP3-03 |
| 3.3 Model Metamodel | modlattice-model-metamodel | 扩展 | `modlattice-model::model_type` + `modlattice-schema` | 已存在类型/模式层 → 扩展；超出 MLT-04-02 「13」5 项部分显式 `UNSUPPORTED` | MC-06 / D3 | MDP3-04 |
| 3.4 Model Storage | modlattice-model-storage | 扩展 | `modlattice-repository`（存储端口）+ `modlattice-storage-sqlite`（复用） | 存储收敛 SQLite-only（ADR-014）→ 复用现实现 | MC-08 / MC-18 | MDP3-01 |
| 3.5 Model Repository | modlattice-model-repository | 复用 | `modlattice-repository` | 已存在 crate → 复用 | MC-07 / MC-08 | MDP3-02 |
| 3.6 Model Validation | modlattice-model-validation | 复用 | `modlattice-schema`（四层 ValidationEngine 已存在） | 已存在引擎 → 复用 | — | MODEL-P1 指针 |
| 3.7 Language Common | modlattice-language-common | 扩展 | `modlattice-model::language`（**本 crate 内新增模块**，非新建 crate） | D4：语言契约作 model 的 language 模块，零集合数组变更 | D4 / MC-05 | MDP4-01 |
| 3.8 Language Adapter（uml/bpmn/c4 三包） | modlattice-language-{uml,bpmn,c4} | 扩展 | `modlattice-model::language::{uml,bpmn,c4}` 子模块 | D4：Adapter 经 MLT-14-05 「9」入口落 model 内模块；建独立 crate 仅为候选、本阶段判否 | D4 / MC-05 | MDP4-02 / MDP4-03 / MDP4-04 |
| 3.9 Model Mapping | modlattice-model-mapping | 扩展 | `modlattice-runtime::capability/model.rs`（`model.mapping.apply` 已存在）+ `modlattice-model` | 复用既有 capability 唯一入口 → 扩展，不新建映射引擎 crate | MC-07 / MC-08 | MDP5-01 / MDP5-02 |
| 3.10 Model Consistency | modlattice-model-consistency | 扩展 | `modlattice-runtime`（capability）+ `modlattice-traceability`（复用） | 复用既有 capability + 追溯模型 → 扩展，不建第二套 | MC-07 | MDP5-03 / MDP5-04 |
| 3.11 Formal Semantic IR | modlattice-formal-semantic-ir | 复用 | `modlattice-formal`（已交付契约 crate） | 已存在 FV 资产 → 复用（零第二套内核） | MC-09 / G4 | MDP6-01 |
| 3.12 Formalization Mapping | modlattice-formalization-mapping | 复用 | `modlattice-formal` | 已存在契约/映射层 → 复用/扩展 | MC-09 / G4 | MDP6-02 |
| 3.13 Formal Obligation | modlattice-formal-obligation | 复用 | `modlattice-formal`（证明义务/状态机） | 已存在契约 → 复用 | MC-09 | MDP6-01 |
| 3.14 Formal Backend Common | modlattice-formal-backend-common | 复用 | `modlattice-formal-engine`（adapter 契约） | 已存在引擎适配 → 复用 | MC-09 | MDP6-03 |
| 3.15 Formal Backend Adapters（lean/smt/tla 三包） | modlattice-formal-backend-{lean,smt,tla} | 复用 | `modlattice-formal-engine::{lean,z3,alloy,tlaplus}`（四引擎适配已存在） | 已存在四引擎适配 → 复用；TLA+ 无 `tla2tools.jar` 时显式 BLOCKED | MC-09 / MC-10 | MDP6-03 / MDP6-04 |
| 3.16 Trust/Diagnostics/Evidence（三包） | modlattice-formal-{trust-core,diagnostics,evidence} | 复用 | `modlattice-formal` + `modlattice-traceability`（证据链） | 已存在证据/信任契约 → 复用 | MC-09 | MDP6-05 / MDP6-06 / MDP7-01 |
| 3.17 Application/Runtime（4 包） | modlattice-{verification-runtime,application,mcp,cli} | 复用 | `modlattice-runtime` / `modlattice-application` / `modlattice-mcp` / `modlattice-cli`（均已存在） | 已 VERIFIED 入口资产 → 复用；application→runtime 边受代码门禁裁决 | MC-07 / MC-08 | MDP7-05 |

**唯一落点校验（脚本断言）**：17 节各有唯一聚合落点行，子行落点集非空；已存在的 `modlattice-formal` / `modlattice-traceability` / `modlattice-application` / `modlattice-mcp` / `modlattice-cli` 相关行一律标「复用」（MC-07 铁律）。三态值域 ⊆ {复用, 扩展}，**无「新建」**——理由见 §3 空集证明。D4 的「扩展态」仍受 `architecture.rs` 文本级断言约束（`ModelLayer` enum 仅在 `modlattice-model` 定义、执行状态字面量与 `RequirementStatus` 禁入模型层），故 3.1~3.10 各「扩展」行落 `modlattice-model` 时须核 ADR-030 Decision 3，**「零门禁变更」≠「零门禁约束」**。


## 3. MDP1-03：新建候选改动面预登记 —— 空集证明

**结论：MODEL-P1 落点判定后，「新建 crate」候选集为空。** §2 十七项职责经 ADR-030 三态序（复用优先 → 扩展 → 新建）逐节走完，全部止于「复用」或「扩展」，无一进入「新建」档（§1 矩阵 `新建数 = 0` 可复验）。故本节登记空集并给出每项「为何复用/扩展成立 → 不新建」的证明，而非省略本节。

| 若不判「新建」即需论证的候选 | 复用/扩展成立证据（现仓可 ls） | 新建必要性判定 |
|---|---|---|
| Language Common / Adapter（§3.7 / §3.8） | `modlattice/crates/modlattice-model/src/` 现有 13 模块，扩展为加 `language` 子模块即达；D4 明示作 model 的 language 模块 | 否 —— 模块级扩展，零集合数组变更 |
| Model Storage / Repository（§3.4 / §3.5） | `modlattice-repository`、`modlattice-storage-sqlite` 已存在（CRATES 内） | 否 —— 复用既有存储端口 |
| Model Mapping / Consistency（§3.9 / §3.10） | `modlattice-runtime/src/capability/model.rs` 含 `model.mapping.apply`（grep 命中）；`modlattice-traceability` 已存在 | 否 —— 经既有 capability 唯一入口，禁第二套 |
| Formal Semantic IR / Obligation / Mapping（§3.11~3.13） | `modlattice-formal`（19 契约 + 5 状态机）已入库 | 否 —— 复用 FV 资产（MC-09 / G4） |
| Formal Backend Common / Adapters（§3.14 / §3.15） | `modlattice-formal-engine/src/{adapter,z3,alloy,lean,tlaplus,probe,process_port}` 已存在 | 否 —— 复用四引擎适配（MC-09） |
| Trust / Diagnostics / Evidence（§3.16） | `modlattice-formal` + `modlattice-traceability` 已存在 | 否 —— 复用证据链，不建第二套 |
| Application / Runtime / MCP / CLI（§3.17） | `modlattice-{runtime,application,mcp,cli}` 均在 CRATES 且已 VERIFIED | 否 —— 复用入口资产 |

**四处改动面登记模板（备用，仅当 P3 起某候选经重新判定转为「新建」时按此四处同 commit 落地；本阶段不触碰任何门禁/构建文件）**：

1. `modlattice/Cargo.toml` 的 `members` 追加一行 `"crates/<新crate>"`。
2. `architecture.rs`：`const CRATES: [&str; 23]` 长度改 24 并加入元素（该常量有长度硬断言）；归入 `DOMAIN` / `INFRA` / `ADAPTERS` / `HOSTS` 相应数组；判定是否进 `CURATED_API_CRATES`（现 15，排除 formal/formal-engine/adapter-common/cli/rest/local/server/desktop）——入 curated 则 `lib.rs` 须含 `## 职责` / `## 非职责` / `pub mod` / `pub use` 四段（architecture.rs 的 curated 断言）。
3. `deps-check.py`：`ALL` 追加 + 归组集合（DOMAIN/CORE/STORAGE/ADAPTERS/HOSTS/FV）+ `FORBIDDEN_EDGES` 新增或修订规则（叶子 crate 参照 `formal 只依赖 kernel` 的 L68-73 形制）+ 必要时 `FORBIDDEN_THIRDPARTY` 条目；该脚本 L137-143 对 `workspace 缺少成员` 与 `成员未纳入双锁` 做双向缺席检查，四处漏登必红。
4. §2 落点表对应行引用（G2 授权凭据）+ 本计划 §13.1 改动清单同步。

**红线复述**：本阶段只出预登记，不建 crate、不改 `Cargo.toml` / `architecture.rs` / `deps-check.py` / `xref-check.py`、不新增 `docs/model` 文件。G2 因落点表已产出而解除；实际新建（若有）属 MODEL-P3 且仍受 G3 阻断。

## 4. MDP1-04：规范缺口登记（12 行）

**行集来源（脚本实抽）**：IMPL-01 §13 表列 `MLT-MODEL-IMPL-02~20` = 19 行；`git ls-files docs/model | grep IMPL` 实存 8 篇（IMPL-01~08）；差集 = IMPL-09~20 共 **12 行**。承接阶段照抄本计划 §11.2。**处置统一为规范修订请求，`docs/model` 零新增文件、不补写正文**（走规范修订流程）。

| 缺失编号 | 规划文档名称（IMPL-01 §13） | 承接阶段 | 处置 |
|---|---|---|---|
| MLT-MODEL-IMPL-09 | 跨模型映射引擎工程实现规范 | MODEL-P5 | 规范缺口 → 规范修订请求 |
| MLT-MODEL-IMPL-10 | 跨模型一致性验证引擎工程实现规范 | MODEL-P5 | 规范缺口 → 规范修订请求 |
| MLT-MODEL-IMPL-11 | FSIR 核心类型与语义运行时实现规范 | MODEL-P6 | 规范缺口 → 规范修订请求 |
| MLT-MODEL-IMPL-12 | Lean 4 后端工程实现规范 | MODEL-P6 | 规范缺口（FV 承接）→ 修订请求 |
| MLT-MODEL-IMPL-13 | SMT 后端工程实现规范 | MODEL-P6 | 规范缺口（FV 承接）→ 修订请求 |
| MLT-MODEL-IMPL-14 | TLA+ 后端工程实现规范 | MODEL-P6 | 规范缺口（FV 承接）→ 修订请求 |
| MLT-MODEL-IMPL-15 | 形式化映射健全性与可信评估工程实现规范 | MODEL-P6 | 规范缺口 → 规范修订请求 |
| MLT-MODEL-IMPL-16 | 形式化失败诊断与反例裁决工程实现规范 | MODEL-P6 | 规范缺口 → 规范修订请求 |
| MLT-MODEL-IMPL-17 | 形式化验证证据链与复现工程实现规范 | MODEL-P7 | 规范缺口 → 规范修订请求 |
| MLT-MODEL-IMPL-18 | 多模型增量同步与证明失效工程实现规范 | MODEL-P7 | 规范缺口 → 规范修订请求 |
| MLT-MODEL-IMPL-19 | 多模型 Agent/MCP 工程集成实现规范 | MODEL-P7 | 规范缺口 → 规范修订请求 |
| MLT-MODEL-IMPL-20 | TaskFlow 多模型形式化验证端到端工程验收规范 | MODEL-P7 | 规范缺口 → 规范修订请求 |

**源码瑕疵登记（只标注不补写、不新增 MC 编号）**：IMPL-01 §13 规划的 IMPL-05~08 文档名与实际 `docs/model/` 文件名不符（已在计划 §11.2 标「存在（名称不符）」，MC-11）；IMPL-01 §6 目录清单为 21 项，与 IMPL-02 §2.1 的 26 crate 不一致，属既有 MC-07「四套 crate 规划冲突」覆盖范围，本阶段以现仓 `architecture.rs` 的 23 crate 为准。

## 5. MDP1-05：PoC 任务树已满足项指针表（7 组）

**行集来源（脚本实抽）**：`docs/model/MLT-MODEL-POC-12…` 的 `^### 3.[1-7]` = 七组 P0-A~P0-G。每组给「已满足项 → 现仓可 ls 证据路径」/「待补项 → 承接卡」/「不可承接原因」。

| 组 | 主题 | 已满足项 → 可 ls 证据路径 | 待补项 → 承接 | 不可承接原因 |
|---|---|---|---|---|
| P0-A 工程基础 | 工作区/工具链/门禁 | `modlattice/Cargo.toml`、`rust-toolchain.toml`、`Cargo.lock`、`scripts/check.sh`、`scripts/deps-check.py` | 多模型 crate 若需扩展 → MDP3-05 | — |
| P0-B 统一模型内核 | 身份/修订/基线 | `modlattice-model/src/{identity,revision,baseline,version,element,reference}` | 语言/元模型标识扩展 → MDP3-01/04 | — |
| P0-C 原生语言适配 | UML/BPMN/C4 解析 | `modlattice-model/src/`（无 `language` 模块，待建）→ 落点见 §2 3.7/3.8 | 三语言 Adapter → MDP4-02/03/04 | 本阶段不建，属 P4 |
| P0-D 跨模型工程 | 映射/一致性 | `modlattice-runtime/src/capability/model.rs`（`model.mapping.apply` 命中） | 映射/一致性体系 → MDP5-01~05 | 属 P5 |
| P0-E 形式化验证 | Lean/SMT/TLA+ | `modlattice-formal-engine/src/{z3,alloy,lean,tlaplus,process_port}` | FSIR 接通 → MDP6-01~06 | TLA+ 无 `tla2tools.jar` → MC-10 预期 BLOCKED |
| P0-F Agent/MCP 集成 | 工具/权限/审计 | `modlattice-mcp/`、`modlattice-runtime/src/capability/` | 端到端工具链验收 → MDP7-05 | 属 P7 |
| P0-G 综合验收 | Golden Project | `modlattice/docs/implementation/GOLDEN-PROJECT-REPORT.md`、`M8-evidence.md` | 端到端定态 → MDP7-06/07 | G3 未达 VERIFIED（B12） |

## 6. MDP1-06：§13.2 复用面红线核对表（11 项）

**行集来源**：本计划 §13.2 复用面清单按「｜」分隔 = 11 项。逐项判「已存在 + 落点」或「缺口 + 承接」，已存在项各附一条现仓实证；缺判即红。

| 复用面 | 判定 | 落点 / 证据（可 ls / grep） |
|---|---|---|
| 摘要口径（kernel canonical + ContentDigest） | 已存在 | `modlattice-kernel/src/value/content_digest.rs`（ADR-017） |
| 执行状态机与错误模型两层 | 已存在 | 权威源 MLT-ARCH-014 「8.1/8.3」 + MLT-14-01 「9.3」（规范侧已收口，见记忆）；代码侧 `modlattice-runtime` |
| 追溯模型 | 已存在 | `modlattice-traceability`（CRATES 内） |
| 能力入口 | 已存在 | `modlattice-runtime/src/capability/*`（含 `model.rs`） |
| 门禁入口 | 已存在 | `modlattice/scripts/check.sh` |
| 长任务恢复 | 已存在 | `modlattice-workspace/src/journal` |
| 幂等键 | 已存在 | `modlattice-capability/src/idempotency.rs` |
| 求解器子进程 | 已存在 | `EngineProcess` 端口 + `modlattice-runtime/src/worker/*` |
| 存储 SQLite-only | 已存在 | ADR-014；`deps-check.py` L191-193 禁 PostgreSQL 驱动 |
| FV 契约 / 状态机 / 证据链 / 四引擎适配 | 已存在 | `modlattice-formal/contracts/schemas` + `modlattice-formal-engine/src/*` |
| 状态词 | 已存在 | `docs/fv/registries/state-registry.yaml` |

**结论**：11 项全部「已存在」，MODEL 轨道不得出现第二套；§2 落点表凡涉上述能力一律标「复用」。零缺口 → 无「缺判即红」项。

## 7. MDP1-07：依赖规则冲突预判（IMPL-02 §4.2 vs deps-check 禁令）

**行集来源**：IMPL-02 §4.2「允许的依赖」表 22 行（`model-kernel` … `modlattice-cli`）；对照集为程序化解析的 `deps-check.py` `FORBIDDEN_EDGES` 12 规则 + `FORBIDDEN_THIRDPARTY` + `KERNEL_WHITELIST`。**裁决铁律（MC-08）：一律以代码门禁为准，IMPL-02 §4.2 登记为规范修订请求。** 冲突项全部指向 §12 MC-08，不留「待议」。

| IMPL-02 §4.2 允许边 | 现仓 deps-check 判定 | 冲突 → 处置 |
|---|---|---|
| `modlattice-application → Runtime Port`（§4.2 行 application 可依赖 Runtime Port） | 禁令 5「`modlattice-application: INFRA`」——runtime ∈ INFRA，禁止 | **冲突 → MC-08**：以代码为准，application 不得依赖 runtime；§4.2 该行为规范修订请求；运行期编排经装配层而非反向依赖 |
| `model-repository → 存储接口`（§4.2 repository 可依赖存储接口） | 禁令 6「`modlattice-repository: INFRA\|generation\|workspace`」——storage-sqlite ∈ INFRA | **冲突 → MC-08**：repository 为端口层不得依赖存储实现 crate；落 §2 3.4/3.5 以端口 + 宿主注入实现，不直连 |
| `formal-backend-* / verification-runtime` 包间依赖（§4.2 formal 系列互依） | formal/formal-engine 叶子纪律（L68-73：formal 只依赖 kernel、formal-engine 只依赖 kernel+formal） | **冲突 → MC-08 / MC-09**：引擎执行经 runtime 侧 `EngineProcess` 端口，绝不在 formal-engine 声明 runtime/application 依赖（否则编译环） |
| `language-{uml,bpmn,c4} → language-common / model-kernel`（§4.2） | 无对应禁令（均落 `modlattice-model` 内模块，crate 内 mod 依赖不受跨 crate 禁令约束） | 不冲突：§2 D4 使语言包为 model 内模块 |
| `modlattice-mcp → modlattice-application`、`modlattice-cli → modlattice-application`（§4.2） | 适配器经 application 是现仓允许形态（ADAPTERS 禁令不含 application） | 不冲突：与现仓入口分层一致 |

**§4.3 十条禁止依赖核对**：与现仓禁令蕴含一致（Model Kernel 不依赖语言 Adapter / 不依赖数据库、语言 Adapter 互不依赖、FSIR 不依赖后端专有结构、MCP/CLI 不直连存储、Agent 不绕 Application Service、Evidence 不以后端专有日志为唯一证据）——均为现仓已锁或更严，无新增冲突。
**§4.2 源码瑕疵（只登记不补写）**：§4.2 表缺 `model-identity` 行（其被多处依赖却未列为行），属规范修订项，归 MC-07/MC-11 语境，本阶段不新增 MC 编号。

## 8. 附录 B 自检（MODEL-P1 交付项）

| 项 | 判据 | 实测 |
|---|---|---|
| B1 引用无悬空 | 本文件对 MLT-MODEL / MLT-04-02 / MLT-14-05 / ADR-030 的引用路径与章节均存在 | 引用编号 22（IMPL-09~20 为已登记规范缺口除外），落点 crate 与路径全部 ls/grep 命中；缺失 0 |
| B3 矩阵行集 | §1 = 35 行 × 23 列；§11.1=17 / §11.2=19 / §11.3=35 / §11.4=10 不变 | 805 格全；计划本体四矩阵本轮零改动 |
| B4 编号 defined==used | MDP1-* / CH-MODEL-{001,002,003} / MC-* / MDL-R-* 定义集=引用集 | CH-MODEL 追加 003（附录 A 定义即计入 used）；本阶段不新增 MDP1/MC/MDL-R 编号 |
| B5 六列/状态七态 | §4 任务卡六列无空格；状态 ∈ task_tracking 七态 | 见计划 §4（收尾翻转） |
| B8 预算 | 计划本体 ≤700 行 / ≤56,320 B；单格≤120 字；每表≤8列 | 见 §9 收尾复测（本证据文件不受计划本体预算约束） |
| B10 无自造词 | 状态词只用 §1.3 三套；无自造错误码/V 级 | 三态「复用/扩展/新建/不适用」为落点标签非状态词；沿用 MDL-L* / MPOC-* 既有编号空间 |

## 9. 收尾取证与偏差登记

1. **xref 两跑**：落盘前 EXIT=0 / 39 文件；收尾提交（计划本体 §4 状态翻转 + 附录 A CH-MODEL-003）后 EXIT=0 / 39 文件。日志落 `modlattice/docs/implementation/_raw/mdp1-xref-*.log`（gitignored，故正文摘录）。本证据文件不在 FV § 扫描面，xref 不因本文件变动而改数（仍 39）。
2. **计划本体字节账（绑定约束）**：开工时 581 行 / 56,259 B / 余量 61 B（KiB 口径 56,320，MDP0 §7#5 先例）。收尾手法：§4 七卡 `NOT_STARTED→VERIFIED` 每行净减 + 将 §4「前置规范满足性核查」长句压为指针句（明细已全在本文件 §1/§4）→ 追加 CH-MODEL-003 行（控字）。**收尾实测 582 行 / 56,307 B（余量 13，B8 PASS）**；最大表 6 列（≤8）、最大单元格 119 字（≤120）、无超 120 字单元。压缩仅动叙述句，未触碰任何验收判据（§1.5 第 1 条）。
3. **净退验证**：`git worktree add --detach` 逐刀 `git revert --no-commit` → 跑 xref，确认每刀单独回退不引入集合相等失败或路径悬空；主工作树全程 `git status --porcelain` 除刻意编辑外无改动。
4. **零越界声明**：本轮 `git diff --stat` 仅涉 `modlattice/docs/implementation/MDP1-evidence.md`（新建）+ 计划本体（§4 状态列 + 附录 A）；`architecture.rs` / `deps-check.py` / `Cargo.toml` / `xref-check.py` / `docs/model/*` / `state-registry.yaml` / `RISK-LEDGER.md` 均 0 改动。
5. **诚实门槛**：§4 七卡仅当本文件 §1~§7 满足各自可证伪判据才翻 VERIFIED；「文件已创建 ≠ 功能完成」（§1.3）。落点判定为 docs-only 结论，不构成任何 crate 交付。
6. **禁以 CI 名义**：`git remote -v` 为空，只写「本地 `xref-check.py` EXIT=0 + commit_id + execution_id」。
