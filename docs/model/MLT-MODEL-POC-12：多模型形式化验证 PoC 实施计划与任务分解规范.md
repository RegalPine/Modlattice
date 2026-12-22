# MLT-MODEL-POC-12：多模型形式化验证 PoC 实施计划与任务分解规范

**文档编号**：MLT-MODEL-POC-12  
**所属体系**：Modlattice / MLT-MODEL-POC  
**文档类型**：工程实施计划规范  
**版本**：1.0  
**优先级**：P0  
**状态**：待实施

---

## 1. 建设目标

### 1.1 目标

将 MLT-MODEL-POC-02 至 POC-11 的技术方案转化为可执行的工程实施计划，形成：

1. 明确的工程任务树；
2. 可检查的任务依赖；
3. 可独立验收的工作包；
4. 统一的代码与测试交付标准；
5. Lean、SMT、TLA+ 的真实执行门禁；
6. 跨模型集成验证门禁；
7. Golden Project 最终验收计划。

### 1.2 实施原则

- **先内核，后语言**：先建立统一模型内核，再实施语言适配器。
- **先保真，后映射**：先确保原生模型完整保留，再建立跨语言映射。
- **先局部，后联合**：先完成单模型验证，再完成跨模型一致性。
- **先形式化定义，后证明**：不得跳过形式化语义直接生成证明。
- **先单后联**：Lean、SMT、TLA+ 分别验收，再进行联合验证。
- **先确定性能力，后 Agent 自动化**：Agent 不得成为领域规则和执行结果的权威来源。
- **证据先行**：每个工作包必须定义可检查的验收证据。

### 1.3 本阶段不做的事情

- 不以 Agent 自动生成大量代码代替工程实现；
- 不以模拟 Lean、SMT、TLA+ 输出代替真实执行；
- 不要求所有建模语言一次性支持完整标准；
- 不以 UI 展示效果作为核心技术验收标准；
- 不将 PoC 结果直接视为生产级能力。

---

## 2. 总体实施阶段

| 阶段 | 名称 | 核心目标 | 优先级 |
|---|---|---|---|
| P0-A | 工程基础 | Rust Workspace、CI、测试环境 | P0 |
| P0-B | 统一模型内核 | 身份、元模型、修订、存储 | P0 |
| P0-C | 原生语言适配 | UML、BPMN、C4 | P0 |
| P0-D | 跨模型工程 | 映射、一致性、冲突分析 | P0 |
| P0-E | 形式化验证 | Lean、SMT、TLA+ | P0 |
| P0-F | Agent/MCP | 工作流、权限、执行协调 | P0 |
| P0-G | 综合验收 | Golden Project、证据复现 | P0 |

建议按依赖关系推进，不强制所有阶段串行。可以并行开发独立语言适配器和形式化后端，但必须共享稳定的领域契约。

---

## 3. 工程任务树

### 3.1 P0-A：工程基础

**目标**：建立可持续集成的工程环境。

| 任务编号 | 任务 | 交付物 | 验收 |
|---|---|---|---|
| POC12-A01 | 创建 Rust Workspace | Cargo Workspace | 可构建 |
| POC12-A02 | 固定 Rust 工具链 | rust-toolchain.toml | 可复现 |
| POC12-A03 | 建立代码质量检查 | fmt、clippy | CI 通过 |
| POC12-A04 | 建立测试体系 | Unit/Integration Test | 自动执行 |
| POC12-A05 | 建立依赖锁定 | Cargo.lock | 依赖可复现 |
| POC12-A06 | 建立 CI 流程 | CI 配置 | 自动触发 |
| POC12-A07 | 建立证据目录 | evidence/ | 证据可归档 |

完成条件：

- Workspace 可以干净构建；
- 测试可以自动执行；
- 工具链版本明确；
- 失败日志可以保存；
- 代码和依赖版本可追踪。

### 3.2 P0-B：统一模型内核

| 任务编号 | 任务 | 主要内容 |
|---|---|---|
| POC12-B01 | Model Identity | ModelId、ElementId |
| POC12-B02 | Language Identity | 语言与版本标识 |
| POC12-B03 | Metamodel Registry | 元模型注册和解析 |
| POC12-B04 | Model Element | 元素及其来源信息 |
| POC12-B05 | Model Relationship | 原生关系和跨模型关系 |
| POC12-B06 | Model Revision | 不可变修订 |
| POC12-B07 | Model Baseline | 多模型基线 |
| POC12-B08 | Native Artifact Storage | 原生文件内容存储 |
| POC12-B09 | Repository Transaction | 元数据与文件存储一致性 |
| POC12-B10 | Integrity Verification | Hash 和引用完整性 |

验收门禁：

1. 模型身份不依赖文件名；
2. 元素身份不依赖显示名称；
3. Revision 不可变；
4. Baseline 固定确切 Revision；
5. 原生模型可读取；
6. 内容 Hash 可验证；
7. 跨存储失败不会产生不可检测的不一致状态。

### 3.3 P0-C：原生语言适配

#### UML Adapter

| 任务编号 | 任务 | 交付物 |
|---|---|---|
| POC12-C01 | XMI 解析 | UML Parser |
| POC12-C02 | Class Model | 类、属性、操作、关联 |
| POC12-C03 | State Machine | 状态、转换、Guard |
| POC12-C04 | 身份映射 | XMI ID 与 ElementId |
| POC12-C05 | Canonical Projection | UML 语义投影 |
| POC12-C06 | 保真度检查 | Fidelity Report |

#### BPMN Adapter

| 任务编号 | 任务 | 交付物 |
|---|---|---|
| POC12-C07 | BPMN XML 解析 | BPMN Parser |
| POC12-C08 | Flow Elements | Task、Event、Gateway |
| POC12-C09 | Collaboration | Participant、Message Flow |
| POC12-C10 | BPMN DI 保留 | 图形信息 |
| POC12-C11 | 流程图分析 | Reachability Analysis |
| POC12-C12 | 安全输入检查 | XML 安全测试 |

#### C4 Adapter

| 任务编号 | 任务 | 交付物 |
|---|---|---|
| POC12-C13 | Structurizr DSL 解析 | C4 Parser |
| POC12-C14 | Context Model | System、Person |
| POC12-C15 | Container Model | Container、Relationship |
| POC12-C16 | Component Model | Component、Relationship |
| POC12-C17 | View Model | C4 View |
| POC12-C18 | Canonical Projection | C4 投影 |

验收门禁：

- 有效样例可导入；
- 无效样例有明确错误；
- 未知扩展不会被静默丢弃；
- 原生模型与投影可以分别读取；
- 身份映射可追踪；
- Adapter 版本可识别。

### 3.4 P0-D：跨模型工程

| 任务编号 | 任务 | 交付物 |
|---|---|---|
| POC12-D01 | Mapping Definition | 映射定义模型 |
| POC12-D02 | Mapping Rule | 映射规则 |
| POC12-D03 | Mapping Planner | 映射规划器 |
| POC12-D04 | Mapping Executor | 映射执行器 |
| POC12-D05 | Mapping Validator | 映射校验器 |
| POC12-D06 | Mapping Fidelity | 保真度评估 |
| POC12-D07 | Relationship Graph | 跨模型关系图 |
| POC12-D08 | Consistency Registry | 一致性规则注册 |
| POC12-D09 | Structural Validator | 结构检查 |
| POC12-D10 | Semantic Validator | 语义检查 |
| POC12-D11 | Behavioral Validator | 行为检查 |
| POC12-D12 | Conflict Analyzer | 冲突分析 |
| POC12-D13 | Impact Analyzer | 变化影响分析 |

验收门禁：

- 支持一对一、一对多、多对一映射；
- 映射执行记录绑定源和目标 Revision；
- 映射规则版本可追踪；
- 不支持的语义转换明确报告；
- 错误映射能够触发预期冲突；
- 模型变化后旧映射和验证证据能够被识别为过期。

### 3.5 P0-E：形式化验证

#### Lean 4

| 任务编号 | 任务 | 交付物 |
|---|---|---|
| POC12-E01 | Lean 工具链固定 | lean-toolchain |
| POC12-E02 | Lean 工程初始化 | Lake Project |
| POC12-E03 | Formal Definition Model | 形式化定义 |
| POC12-E04 | Definition Generator | 定义生成器 |
| POC12-E05 | Obligation Generator | 证明义务生成器 |
| POC12-E06 | Proof Candidate Interface | 候选证明接口 |
| POC12-E07 | Lean Execution Adapter | 执行适配器 |
| POC12-E08 | Kernel Result Collection | 检查结果采集 |
| POC12-E09 | Proof Evidence | 证明证据包 |

验收门禁：

- Lean 工程可以独立构建；
- 至少一个有效定理真实通过内核检查；
- 至少一个无效证明候选被拒绝；
- 编译失败与命题反驳正确区分；
- 定理、定义和源模型 Revision 有追踪关系；
- 证明环境和依赖可复现。

#### SMT

| 任务编号 | 任务 | 交付物 |
|---|---|---|
| POC12-E10 | SMT-LIB 生成 | Constraint Generator |
| POC12-E11 | 求解器适配 | Z3 或 cvc5 Adapter |
| POC12-E12 | SAT/UNSAT 分析 | Result Parser |
| POC12-E13 | 反例解析 | Counterexample Parser |
| POC12-E14 | SMT Evidence | 证据包 |

验收门禁：

- SAT 场景真实执行；
- UNSAT 场景真实执行；
- UNKNOWN 和 TIMEOUT 正确处理；
- 输入约束可追踪到模型元素；
- 求解器版本和输入 Hash 被记录。

#### TLA+

| 任务编号 | 任务 | 交付物 |
|---|---|---|
| POC12-E15 | TLA+ 模型 | TaskFlow.tla |
| POC12-E16 | 状态转换定义 | Next Relation |
| POC12-E17 | 不变量定义 | Safety Properties |
| POC12-E18 | TLC 执行 | Model Checking Result |
| POC12-E19 | 反例解析 | Trace Parser |
| POC12-E20 | TLA+ Evidence | 证据包 |

验收门禁：

- TLC 真实运行；
- 有效模型通过指定属性检查；
- 注入非法转换后发现预期反例；
- 状态空间和配置被记录；
- 模型检查范围和公平性假设明确。

### 3.6 P0-F：Agent/MCP 集成

| 任务编号 | 任务 | 交付物 |
|---|---|---|
| POC12-F01 | Capability Registry | 能力注册 |
| POC12-F02 | Capability Executor | 统一执行器 |
| POC12-F03 | MCP Gateway | MCP 适配 |
| POC12-F04 | Requirement Workflow | 需求分析工作流 |
| POC12-F05 | Modeling Workflow | 建模工作流 |
| POC12-F06 | Mapping Workflow | 映射工作流 |
| POC12-F07 | Consistency Workflow | 一致性工作流 |
| POC12-F08 | Formal Workflow | 形式化验证工作流 |
| POC12-F09 | Delegation | Agent 权限委托 |
| POC12-F10 | Workflow Recovery | 工作流恢复 |
| POC12-F11 | Execution Audit | 执行审计 |

验收门禁：

- Agent 通过 MCP 调用正式能力；
- MCP 与 CLI 共用领域执行入口；
- 无权限调用被拒绝；
- Agent 不直接操作 Repository；
- 执行记录可以恢复和审计；
- Agent 不能伪造后端验证结果。

### 3.7 P0-G：综合验收

| 任务编号 | 任务 | 交付物 |
|---|---|---|
| POC12-G01 | TaskFlow 需求基线 | Requirement Baseline |
| POC12-G02 | 多模型资产导入 | Model Assets |
| POC12-G03 | 多模型映射 | Mapping Results |
| POC12-G04 | 一致性验证 | Consistency Report |
| POC12-G05 | Lean 证明 | Lean Evidence |
| POC12-G06 | SMT 验证 | SMT Evidence |
| POC12-G07 | TLA+ 验证 | TLA+ Evidence |
| POC12-G08 | Agent/MCP 流程 | Workflow Execution |
| POC12-G09 | 故障注入 | Fault Injection Report |
| POC12-G10 | 证据复现 | Reproducibility Report |
| POC12-G11 | 综合验收 | Golden Project Report |

---

## 4. 任务依赖关系

### 4.1 关键依赖

```text
P0-A 工程基础
      |
      v
P0-B 统一模型内核
      |
      v
P0-C 原生语言适配
      |
      v
P0-D 跨模型工程
      |
      +----------------------+
      |                      |
      v                      v
P0-E 形式化验证        P0-F Agent/MCP
      |                      |
      +-----------+----------+
                  |
                  v
             P0-G 综合验收
```

说明：

- Lean、SMT、TLA+ 的工具链实验可以与语言适配器并行。
- 正式形式化集成依赖稳定的 Formal Definition Model。
- Agent/MCP 基础设施可以提前开发，但完整工作流依赖正式领域能力。
- 综合验收必须使用统一 Baseline。

### 4.2 关键路径

关键路径建议：

`Workspace → Model Kernel → Repository → Adapters → Mapping → Consistency → Formal Integration → Agent Workflow → Golden Project`

任何关键路径节点未通过验收，后续阶段不得宣称综合闭环完成。

---

## 5. 里程碑规划

| 里程碑 | 目标 | 完成标志 |
|---|---|---|
| M0 | 工程启动 | Workspace 与 CI 可运行 |
| M1 | 模型内核 | 模型身份、修订、存储通过测试 |
| M2 | 语言导入 | UML/BPMN/C4 有效样例导入 |
| M3 | 跨模型映射 | 核心映射和冲突检测可运行 |
| M4 | 单后端验证 | Lean、SMT、TLA+ 独立验收 |
| M5 | 联合验证 | 多模型验证任务可协调执行 |
| M6 | Agent 集成 | MCP 端到端流程可执行 |
| M7 | 综合验收 | Golden Project 证据链完整 |

时间安排不预设固定工期。每个里程碑的实际周期应根据开发资源、技术 PoC 结果和阻塞问题估算。

---

## 6. 工程质量门禁

### 6.1 代码门禁

- 格式化检查；
- 静态检查；
- 单元测试；
- 集成测试；
- 依赖安全检查；
- 关键模块覆盖率统计；
- 错误处理和日志检查。

覆盖率不作为唯一质量指标。核心身份、版本、权限、证明状态和证据逻辑必须有针对性测试。

### 6.2 模型门禁

- Schema 校验通过；
- 元模型版本可识别；
- 原生模型内容完整；
- 未知元素得到保留或明确报告；
- Revision 与 Baseline 一致；
- 映射关系有效；
- 一致性检查结果可追踪。

### 6.3 形式化门禁

| 场景 | 门禁要求 |
|---|---|
| Lean PROVED | 内核检查通过且证据完整 |
| Lean FAILED | 不得宣称命题为假 |
| SMT SAT | 保留满足模型 |
| SMT UNSAT | 保留求解器结果和约束输入 |
| SMT UNKNOWN | 不得升级为 UNSAT |
| TLA+ 反例 | 保留状态轨迹 |
| TLA+ 检查通过 | 明确模型和状态空间范围 |
| 环境不一致 | 证据标记不可复现 |

### 6.4 变更门禁

以下变更必须触发影响分析：

- Schema 版本变化；
- 元模型版本变化；
- Adapter 版本变化；
- Mapping Rule 变化；
- Consistency Rule 变化；
- Formalization 变化；
- Assumption 变化；
- Lean/SMT/TLA+ 工具链变化。

影响分析后决定是否重新映射、重新验证或重新建立 Baseline。

---

## 7. 失败处理与裁决机制

### 7.1 失败分类

| 类别 | 处理 |
|---|---|
| MODEL_INVALID | 修正模型或 Schema |
| MAPPING_INVALID | 修正映射规则 |
| CONSISTENCY_CONFLICT | 分析冲突来源 |
| ASSUMPTION_GAP | 补充或确认假设 |
| FORMALIZATION_GAP | 修正形式化映射 |
| PROOF_GAP | 改进证明策略 |
| COUNTEREXAMPLE_FOUND | 分析反例 |
| SOLVER_UNKNOWN | 更换策略或后端 |
| RESOURCE_TIMEOUT | 调整资源或范围 |
| BACKEND_ERROR | 检查执行环境 |
| VERSION_CONFLICT | 恢复一致版本或重新执行 |

### 7.2 裁决优先级

1. 检查输入模型和 Baseline 是否一致；
2. 检查形式化映射是否完整；
3. 检查假设是否充分且已批准；
4. 检查后端环境和版本；
5. 检查证明义务是否正确生成；
6. 检查是否存在有效反例；
7. 根据问题性质选择修复、重新验证或人工裁决。

### 7.3 裁决原则

- 有效反例优先触发模型或规范问题调查；
- 证明失败不能直接判定模型错误；
- UNKNOWN 不得通过 Agent 解释升级为 PROVED；
- 假设变化必须形成新版本；
- 不能解决的冲突必须保留为未决事项；
- 人工裁决必须记录责任主体、依据和影响范围。

---

## 8. 交付物标准

每个工作包必须提交：

1. 源代码；
2. 测试代码；
3. 输入样例；
4. 执行命令；
5. 实际执行日志；
6. 测试报告；
7. 已知限制；
8. 未解决问题；
9. ADR 变更记录；
10. 对应证据引用。

交付物目录建议：

```text
deliverables/
├── source/
├── fixtures/
├── tests/
├── reports/
├── evidence/
├── adr/
├── environment/
└── known-issues/
```

不得只提交截图或人工整理的结论而缺少原始执行证据。

---

## 9. 实施完成定义

### 9.1 单项完成

一个工作包只有同时满足以下条件才能标记 DONE：

- 代码已提交；
- 测试已执行；
- 验收条件已满足；
- 证据已归档；
- 依赖版本已记录；
- 已知问题已登记。

### 9.2 阶段完成

阶段只有在其全部强制任务完成后才能标记 COMPLETE。

延期、跳过或降级任务必须记录原因和批准结果。

### 9.3 综合 PoC 完成

必须具备：

- 可构建 Rust Workspace；
- 可导入的 UML/BPMN/C4 样例；
- 可执行跨模型映射；
- 可运行一致性验证；
- 真实 Lean 证明检查；
- 真实 SMT 求解；
- 真实 TLA+ 模型检查；
- 可执行 Agent/MCP 工作流；
- 可追溯的 Golden Project Baseline；
- 可独立检查和复现的证据包。

---

## 10. ADR 候选

| ADR | 决策主题 | 候选方向 |
|---|---|---|
| ADR-MODEL-POC-078 | 实施阶段划分 | A-G 七阶段 |
| ADR-MODEL-POC-079 | 任务完成定义 | 代码、测试、证据三者齐备 |
| ADR-MODEL-POC-080 | 关键路径 | 内核优先 |
| ADR-MODEL-POC-081 | 后端验收 | 三种后端独立验收 |
| ADR-MODEL-POC-082 | Agent 集成门禁 | 领域能力优先 |
| ADR-MODEL-POC-083 | 变更失效管理 | 版本变化触发影响分析 |
| ADR-MODEL-POC-084 | 综合验收 | Golden Project 证据闭环 |

上述 ADR 为候选决策，正式登记前应与 ADR 注册表进行去重和状态核对。

---

## 11. 最终结论

MLT-MODEL-POC-12 将多模型形式化验证综合 PoC 从技术设计转化为可执行工程计划。

实施过程应遵循：

**工程基础 → 统一模型内核 → 原生语言适配 → 跨模型映射 → 一致性验证 → 形式化后端 → Agent/MCP → 综合验收。**

本规范冻结的是实施任务结构和质量门禁建议，不代表任何代码已经实现或任何测试已经通过。

下一阶段应优先完成 P0-A 和 P0-B，建立真实代码、测试和证据基础，再逐步扩展语言和验证能力。

**文档状态：待实施。**