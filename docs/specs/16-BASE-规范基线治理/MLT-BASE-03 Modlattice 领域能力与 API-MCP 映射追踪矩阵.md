# MLT-BASE-03 Modlattice 领域能力与 API/MCP 映射追踪矩阵

- **文档编号**：MLT-BASE-03
- **文档名称**：Modlattice 领域能力与 API/MCP 映射追踪矩阵
- **所属体系**：Modlattice Specification Baseline
- **版本**：1.0.0
- **状态**：基线候选

---

## 1. 文档目的

本规范建立 Modlattice 领域能力与外部接口之间的统一映射关系。

核心目标：

1. 将领域对象映射为正式领域能力。
2. 明确每项能力对应的应用服务。
3. 明确 API、CLI 和 MCP 的接口覆盖情况。
4. 确保 Agent 可以通过 MCP 完成核心业务工作流。
5. 避免 API、CLI、MCP 重复实现领域规则。
6. 建立接口覆盖率和能力完整性检查机制。
7. 为后续 API 实现、MCP Server 开发和工程测试提供追踪依据。

本规范定义逻辑能力和接口映射，不代替 MLT-14 系列中的具体接口契约。

## 2. 统一映射模型

### 2.1 能力映射链

```text
Domain Object
     |
     v
Domain Capability
     |
     v
Application Service
     |
     +----------+----------+
     |          |          |
     v          v          v
    API        CLI        MCP
     |          |          |
     +----------+----------+
                |
                v
        Domain Services
                |
                v
        Domain Repository
```

### 2.2 职责定义

| 层级 | 职责 |
|---|---|
| Domain Object | 定义业务对象及其语义 |
| Domain Capability | 定义业务操作能力 |
| Application Service | 协调业务用例和领域服务 |
| API | 为外部应用提供访问接口 |
| CLI | 为用户和自动化脚本提供命令入口 |
| MCP | 为 Agent 提供标准化能力访问 |
| Domain Service | 执行领域规则 |
| Repository | 负责领域数据持久化 |

### 2.3 统一执行原则

API、CLI 和 MCP 必须调用相同的 Application Service。

禁止：

- 在 MCP Tool 中直接实现领域业务规则。
- 在 CLI 中直接操作数据库。
- 在 API Handler 中复制领域逻辑。
- 允许 Agent 直接修改数据库文件。
- 让不同入口对同一操作产生不同业务语义。

---

## 3. 能力分类体系

定义以下能力域：

| 能力域 | 编号 | 主要职责 |
|---|---|---|
| Requirement Management | CAP-REQ | 需求管理和理解 |
| Model Engineering | CAP-MOD | 模型创建、查询和修改 |
| Schema Management | CAP-SCH | Schema 管理和类型约束 |
| Mapping Engineering | CAP-MAP | 模型映射和转换 |
| Model Validation | CAP-VAL | 模型验证和质量分析 |
| Prototype Engineering | CAP-PRO | 原型管理和选择 |
| Project Engineering | CAP-PRJ | 工程项目管理 |
| Generation Management | CAP-GEN | 工程生成 |
| Verification Management | CAP-VER | 工程验证 |
| Formal Verification | CAP-FV | 形式化验证判定与证据（FV 轨道，承接 MLT-ADR-028） |
| Agent Management | CAP-AGT | Agent 管理和执行 |
| Workflow Management | CAP-WFL | 工作流管理 |
| Governance Management | CAP-GOV | 权限、审批和策略 |
| Audit Management | CAP-AUD | 审计查询和事件管理 |
| Integration Management | CAP-INT | 外部集成和扩展 |

---

## 4. Requirement Management 能力映射

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-REQ-01 | 创建需求 | RequirementService | POST /requirements | requirement create | create_requirement |
| CAP-REQ-02 | 查询需求 | RequirementService | GET /requirements/{id} | requirement get | get_requirement |
| CAP-REQ-03 | 搜索需求 | RequirementQueryService | GET /requirements | requirement search | search_requirements |
| CAP-REQ-04 | 导入需求来源 | RequirementImportService | POST /requirement-sources | requirement import | import_requirement_source |
| CAP-REQ-05 | 解析需求文档 | RequirementAnalysisService | POST /requirements/parse | requirement parse | parse_requirements |
| CAP-REQ-06 | 分析需求完整性 | RequirementAnalysisService | POST /requirements/analyze | requirement analyze | analyze_requirements |
| CAP-REQ-07 | 识别需求冲突 | RequirementAnalysisService | POST /requirements/conflicts | requirement conflicts | detect_requirement_conflicts |
| CAP-REQ-08 | 澄清需求 | RequirementClarificationService | POST /requirements/clarifications | requirement clarify | clarify_requirements |
| CAP-REQ-09 | 确认需求基线 | RequirementBaselineService | POST /requirement-baselines | requirement baseline create | create_requirement_baseline |
| CAP-REQ-10 | 追踪需求 | RequirementTraceService | GET /requirements/{id}/trace | requirement trace | trace_requirement |

### 能力约束

- 需求解析结果必须保留原始来源引用。
- 需求澄清不得静默替代用户决策。
- 需求基线必须记录确认主体和版本。
- 需求变更必须能够分析对下游模型的影响。

---

## 5. Model Engineering 能力映射

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-MOD-01 | 创建模型 | ModelCommandService | POST /models | model create | create_model |
| CAP-MOD-02 | 获取模型 | ModelQueryService | GET /models/{id} | model get | get_model |
| CAP-MOD-03 | 搜索模型 | ModelQueryService | GET /models | model search | search_models |
| CAP-MOD-04 | 修改模型 | ModelCommandService | PATCH /models/{id} | model update | update_model |
| CAP-MOD-05 | 删除模型 | ModelCommandService | DELETE /models/{id} | model delete | delete_model |
| CAP-MOD-06 | 创建模型元素 | ModelCommandService | POST /models/{id}/elements | model element create | create_model_element |
| CAP-MOD-07 | 创建模型关系 | ModelCommandService | POST /models/{id}/relationships | model relationship create | create_model_relationship |
| CAP-MOD-08 | 模型模块化 | ModelCompositionService | POST /models/{id}/modules | model module create | create_model_module |
| CAP-MOD-09 | 模型组合 | ModelCompositionService | POST /models/{id}/compose | model compose | compose_models |
| CAP-MOD-10 | 模型版本管理 | ModelVersionService | POST /models/{id}/versions | model version create | create_model_version |
| CAP-MOD-11 | 创建模型基线 | ModelBaselineService | POST /model-baselines | model baseline create | create_model_baseline |
| CAP-MOD-12 | 查询模型追踪关系 | ModelTraceService | GET /models/{id}/trace | model trace | trace_model |
| CAP-MOD-13 | 创建模型修订 | ModelCommandService | POST /models/{id}/revisions | model revision create | create_model_revision |

### 能力约束

- 所有模型操作必须遵守适用 Schema。
- 模型修改必须生成可追踪的 Revision。
- 基线冻结后不得静默修改。
- 模型组合必须检查跨模型引用和依赖完整性。
- **CAP-MOD-13 与 CAP-MOD-10 不得合用**：`ModelRevision`（创建即不可变）与
  `ModelVersion`（必须引用确定 `SourceRevisionId`）是两个对象，版本发布不得被读成
  「等价于追加一条修订」，反之也不行（MLT-IMPL-04 §9／§14，裁决见 MLT-ADR-023 §Decision 1）。
- CAP-MOD-03（搜索模型）只覆盖**模型实例检索**，不包含「已注册模型类型有哪些」；
  后者属 CAP-SCH-05（MLT-ADR-023 §Decision 2／§Decision 3）。

### 5.1 运行时映射与契约版本（B05／MLT-ADR-023）

本表前两列是能力身份，后四列是人读接口投影。**运行时点分 ID 不等于下表中的 CLI
命令名或 MCP Tool 名**：Executor 只认 `CapabilityId`（点分小写）+ 具体契约版本，
下表把两侧的对应关系固定下来，避免「拿 Tool 名当运行时 ID」的隐性约定（§18.8）。

| Capability ID | 运行时 `CapabilityId` | 契约版本 | 当前登记处 | 状态（§17） |
|---|---|---|---|---|
| CAP-MOD-01 | `model.create` | 1.0.0 | `examples/taskflow` 宿主 | Implemented（示例宿主，未经 REST 接线） |
| CAP-MOD-02 | `model.read` | 1.0.0 | `examples/taskflow` 宿主 | Implemented（同上） |
| CAP-MOD-03 | `model.discover` | 1.0.0 | `examples/taskflow` 宿主 | Implemented（同上） |
| CAP-MOD-13 | `model.revision.create` | 1.0.0 | `examples/taskflow` 宿主 | Implemented（同上） |
| CAP-VAL-04 | `model.validate` | 1.0.0 | `examples/taskflow` 宿主 | Implemented（同上） |

上表只记录**已存在的运行时能力入口**：REST 的 `GET /models`、CLI `model search`、
MCP `search_models` 是同一能力的对外投影形态，其中业务接线属 B08（当前 REST 模型
端点返回 `503`，不冒充已实现）。`taskflow.*` 与 `model.validate.semantic` 等实施专用
能力不进本表，按 `modlattice/docs/decisions/capability-mapping.md` 处置。

---

## 6. Schema Management 能力映射

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-SCH-01 | 创建 Schema | SchemaCommandService | POST /schemas | schema create | create_schema |
| CAP-SCH-02 | 查询 Schema | SchemaQueryService | GET /schemas/{id} | schema get | get_schema |
| CAP-SCH-03 | 搜索 Schema | SchemaQueryService | GET /schemas | schema search | search_schemas |
| CAP-SCH-04 | 检查 Schema 定义 | SchemaValidationService | POST /schemas/validate | schema validate | validate_schema |
| CAP-SCH-05 | 查询模型类型 | SchemaQueryService | GET /model-types | schema types | list_model_types |
| CAP-SCH-06 | 查询元素类型 | SchemaQueryService | GET /element-types | schema elements | list_element_types |
| CAP-SCH-07 | 查询约束 | SchemaQueryService | GET /schemas/{id}/constraints | schema constraints | list_schema_constraints |
| CAP-SCH-08 | 发布 Schema 版本 | SchemaVersionService | POST /schemas/{id}/versions | schema version create | create_schema_version |

### 能力约束

- Schema 变更必须具有版本管理。
- 已被正式模型引用的 Schema 不得被无记录地修改。
- Schema 查询必须支持模型建模所需的类型发现。
- 类型发现与模型实例搜索（CAP-MOD-03）**不得共用入口与返回形状**：两者的权限面、
  顶层键和条目字段集互不包含（MLT-02-03 交互面一致性 + MLT-ADR-023 §Decision 3），
  否则「能搜资产」会被读成「能读类型字典」。

### 6.1 运行时映射与契约版本（B05／MLT-ADR-023）

| Capability ID | 运行时 `CapabilityId` | 契约版本 | 当前登记处 | 状态（§17） |
|---|---|---|---|---|
| CAP-SCH-05 | `schema.types.discover` | 1.0.0 | `examples/taskflow` 宿主 | Implemented（示例宿主，未经 REST 接线） |

该入口返回类型字典（已登记 `ModelType` + 各自钉定的 Schema 坐标 + 类型系统词表与
判定引擎戳），**不返回资产实例**；分页、过滤与排序语义属资产侧，留在 CAP-MOD-03。
类型字典携带引擎戳是 MLT-ADR-024 §Decision 3 在发现面上的落点：对外回答「哪些类型
存在、按谁的规则判定」必须可核对。

---

## 7. Mapping Engineering 能力映射

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-MAP-01 | 创建 Mapping | MappingCommandService | POST /mappings | mapping create | create_mapping |
| CAP-MAP-02 | 查询 Mapping | MappingQueryService | GET /mappings/{id} | mapping get | get_mapping |
| CAP-MAP-03 | 搜索 Mapping | MappingQueryService | GET /mappings | mapping search | search_mappings |
| CAP-MAP-04 | 检查 Mapping | MappingValidationService | POST /mappings/validate | mapping validate | validate_mapping |
| CAP-MAP-05 | 执行模型转换 | ModelTransformationService | POST /model-transformations | model transform | transform_model |
| CAP-MAP-06 | 查询转换结果 | ModelTransformationService | GET /model-transformations/{id} | model transformation get | get_transformation_result |
| CAP-MAP-07 | 分析映射覆盖率 | MappingAnalysisService | POST /mappings/analyze | mapping analyze | analyze_mapping_coverage |

### 能力约束

- Model Mapping 与 Prototype Mapping 必须区分。
- 转换过程必须记录输入和输出版本。
- 转换结果必须经过适用的 Schema 验证。
- 失败的转换不得产生伪成功结果。

---

## 8. Model Validation 能力映射

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-VAL-01 | 验证模型结构 | ModelValidationService | POST /models/{id}/validate/structure | model validate structure | validate_model_structure |
| CAP-VAL-02 | 验证模型语义 | ModelValidationService | POST /models/{id}/validate/semantic | model validate semantic | validate_model_semantics |
| CAP-VAL-03 | 验证模型关系 | ModelValidationService | POST /models/{id}/validate/relationships | model validate relationships | validate_model_relationships |
| CAP-VAL-04 | 执行完整验证 | ModelValidationService | POST /models/{id}/validate | model validate | validate_model |
| CAP-VAL-05 | 查询验证结果 | ValidationQueryService | GET /validations/{id} | validation get | get_validation_result |
| CAP-VAL-06 | 查询验证问题 | ValidationQueryService | GET /validations/{id}/issues | validation issues | list_validation_issues |
| CAP-VAL-07 | 查询质量报告 | ValidationReportService | GET /validations/{id}/report | validation report | get_validation_report |

### 能力约束

- Validation 必须引用具体模型版本。
- Validation Result 必须可追踪。
- 验证规则必须具备版本或稳定标识。
- 不得将 Validation 结果等同于工程 Verification 结果。

---

## 9. Prototype Engineering 能力映射

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-PRO-01 | 注册 Prototype | PrototypeCommandService | POST /prototypes | prototype register | register_prototype |
| CAP-PRO-02 | 查询 Prototype | PrototypeQueryService | GET /prototypes/{id} | prototype get | get_prototype |
| CAP-PRO-03 | 搜索 Prototype | PrototypeQueryService | GET /prototypes | prototype search | discover_prototypes |
| CAP-PRO-04 | 检查 Manifest | PrototypeValidationService | POST /prototypes/validate-manifest | prototype validate manifest | validate_prototype_manifest |
| CAP-PRO-05 | 验证 Prototype | PrototypeValidationService | POST /prototypes/{id}/validate | prototype validate | validate_prototype |
| CAP-PRO-06 | 查询 Prototype 能力 | PrototypeQueryService | GET /prototypes/{id}/capabilities | prototype capabilities | inspect_prototype_capabilities |
| CAP-PRO-07 | 选择 Prototype | PrototypeSelectionService | POST /prototype-selections | prototype select | select_prototype |
| CAP-PRO-08 | 查询 Prototype Mapping | PrototypeMappingService | GET /prototypes/{id}/mappings | prototype mappings | list_prototype_mappings |

### 能力约束

- Prototype 必须具有正式 Manifest。
- Prototype 选择必须基于模型类型、技术栈和能力约束。
- 未验证的 Prototype 不得进入正式生成流程。
- Prototype 版本必须固定在生成计划中。

---

## 10. Generation Management 能力映射

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-GEN-01 | 创建生成计划 | GenerationPlanningService | POST /generation-plans | generation plan create | create_generation_plan |
| CAP-GEN-02 | 检查生成前置条件 | GenerationReadinessService | POST /generation-plans/{id}/check | generation check | check_generation_readiness |
| CAP-GEN-03 | 执行工程生成 | GenerationExecutionService | POST /generations | generation run | generate_project |
| CAP-GEN-04 | 查询生成状态 | GenerationQueryService | GET /generations/{id} | generation get | get_generation |
| CAP-GEN-05 | 取消生成任务 | GenerationExecutionService | POST /generations/{id}/cancel | generation cancel | cancel_generation |
| CAP-GEN-06 | 查询生成差异 | GenerationDiffService | GET /generations/{id}/diff | generation diff | get_generation_diff |
| CAP-GEN-07 | 查询生成结果 | GenerationResultService | GET /generations/{id}/result | generation result | get_generation_result |
| CAP-GEN-08 | 重试生成任务 | GenerationExecutionService | POST /generations/{id}/retry | generation retry | retry_generation |

### 能力约束

生成前必须确认：

1. 输入模型存在。
2. 模型版本已经固定。
3. 模型验证通过。
4. Prototype 已注册且验证通过。
5. Prototype 版本已经固定。
6. Prototype Mapping 完整。
7. 目标工程和生成配置明确。
8. 当前主体具有生成权限。
9. 必要审批已经完成。

`generate_project` 不得接受任意 Prompt 并绕过上述前置条件直接生成正式项目。

---

## 11. Project Engineering 能力映射

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-PRJ-01 | 创建工程 | ProjectCommandService | POST /projects | project create | create_project |
| CAP-PRJ-02 | 查询工程 | ProjectQueryService | GET /projects/{id} | project get | get_project |
| CAP-PRJ-03 | 搜索工程 | ProjectQueryService | GET /projects | project search | search_projects |
| CAP-PRJ-04 | 获取工程结构 | ProjectStructureService | GET /projects/{id}/structure | project structure | get_project_structure |
| CAP-PRJ-05 | 查询工程资产 | ProjectArtifactService | GET /projects/{id}/artifacts | project artifacts | list_project_artifacts |
| CAP-PRJ-06 | 创建工程基线 | ProjectBaselineService | POST /projects/{id}/baselines | project baseline create | create_project_baseline |
| CAP-PRJ-07 | 分析模型影响 | ProjectImpactService | POST /projects/{id}/impact-analysis | project impact | analyze_project_impact |
| CAP-PRJ-08 | 查询工程变更 | ProjectChangeService | GET /projects/{id}/changes | project changes | list_project_changes |
| CAP-PRJ-09 | 同步工程 | ProjectSynchronizationService | POST /projects/{id}/synchronize | project sync | synchronize_project |
| CAP-PRJ-10 | 归档工程 | ProjectLifecycleService | POST /projects/{id}/archive | project archive | archive_project |

### 能力约束

- Project 是持续演进的工程资产。
- Project Artifact 必须能够追踪来源。
- 人工修改与自动生成内容必须具有可识别的变更来源。
- 同步操作必须执行冲突检测。

---

## 12. Verification Management 能力映射

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-VER-01 | 创建验证计划 | VerificationPlanningService | POST /verification-plans | verification plan create | create_verification_plan |
| CAP-VER-02 | 执行构建验证 | VerificationExecutionService | POST /verifications/build | verification build | verify_project_build |
| CAP-VER-03 | 执行测试验证 | VerificationExecutionService | POST /verifications/tests | verification test | verify_project_tests |
| CAP-VER-04 | 执行静态检查 | VerificationExecutionService | POST /verifications/static-analysis | verification static | verify_project_static_analysis |
| CAP-VER-05 | 执行完整验证 | VerificationExecutionService | POST /verifications | verification run | verify_project |
| CAP-VER-06 | 查询验证结果 | VerificationQueryService | GET /verifications/{id} | verification get | get_verification |
| CAP-VER-07 | 生成验证报告 | VerificationReportService | GET /verifications/{id}/report | verification report | get_verification_report |

### 能力约束

- Verification 必须关联 Project 和具体工程版本。
- 验证过程必须记录环境和工具版本。
- 通过结果必须有对应证据。
- 未执行的验证不能标记为通过。

### Formal Verification 能力映射（CAP-FV，FV-P4 承接）

> 本域由 `MLT-ADR-028` 确立的引擎适配落点承接。三入口（REST/CLI/MCP）**同源**于唯一平台能力 `model.verify.formal`（R0 / Model / Synchronous / 契约 `1.0.0`），经既有 `CapabilityExecutionService` 自动投影，**不新增 AppState 字段、不新建第二条服务链**（见 `MLT-ADR-028 §Decision 6`）。

| Capability ID | FV 侧语义 | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|---|
| CAP-FV-01 | `fv.verification.evaluate` | 执行形式化验证判定 | VerificationService | POST /models/{id}/validate | model validate | model.verify.formal |
| CAP-FV-02 | `fv.evidence.retrieve` | 查询验证基线与证据 | VerificationService | GET /models/{id}/baseline | —（读侧无独立子命令） | —（非能力投影） |

**能力约束（CAP-FV）**：

- `POST /models/{id}/validate` 返回既有 `ValidationResult{valid,diagnostics,execution_id}` 形状冻结（`REV-008`）；`valid` 只反映工程/契约符合性（无 ERROR 级诊断），**绝不等于 PROVED**；Z3 结论（SATISFIABLE/UNSATISFIABLE/UNKNOWN/TIMEOUT）与 T 级只出现在 `diagnostics` 行与 `model.verify.formal` 能力输出/证据工件中，不折叠进 `valid`。
- 未装配执行服务时两端点仍诚实回 `503 RESOURCE_UNAVAILABLE`（`execution_id=null`），不合成成功。
- 缺 Z3 环境时装配期 `probe` 返回 None → 注入 `UnavailableEngine` → 判定诚实 `NOT_EXECUTED`/`NOT_EVALUATED`（`MLT-FV-005 §10.3`），**保留全部义务行不删**；状态词只取 §1.3 三套且划域。
- 同一 Revision 两次调用 `decision_digest` 必须相等（canonical 投影排除 elapsed_ms/pgid/pid/wall-clock/引擎自报版本）。
- FV 侧规范文档（`docs/fv/`）**不新增 CAP 编号**——CAP-FV 仅登记于本能力矩阵（平台侧），保持 `grep "CAP-" docs/fv` 为空。

---

## 13. Agent Management 能力映射

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-AGT-01 | 查询 Agent | AgentQueryService | GET /agents | agent list | list_agents |
| CAP-AGT-02 | 获取 Agent 定义 | AgentQueryService | GET /agents/{id} | agent get | get_agent |
| CAP-AGT-03 | 创建 Agent 任务 | AgentTaskService | POST /agent-tasks | agent task create | create_agent_task |
| CAP-AGT-04 | 查询 Agent 任务 | AgentTaskQueryService | GET /agent-tasks/{id} | agent task get | get_agent_task |
| CAP-AGT-05 | 执行 Agent 任务 | AgentExecutionService | POST /agent-tasks/{id}/execute | agent execute | execute_agent_task |
| CAP-AGT-06 | 取消 Agent 任务 | AgentExecutionService | POST /agent-tasks/{id}/cancel | agent cancel | cancel_agent_task |
| CAP-AGT-07 | 查询执行状态 | AgentExecutionQueryService | GET /agent-executions/{id} | agent execution get | get_agent_execution |
| CAP-AGT-08 | 查询执行结果 | AgentExecutionQueryService | GET /agent-executions/{id}/result | agent execution result | get_agent_execution_result |

### 能力约束

- Agent 任务必须具有明确目标和执行范围。
- Agent Runtime 必须使用受控身份和上下文。
- Agent 不能绕过 Gateway 直接调用受保护工具。
- Agent 输出进入正式领域资产之前必须经过校验。

---

## 14. Workflow Management 能力映射

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-WFL-01 | 创建工作流 | WorkflowCommandService | POST /workflows | workflow create | create_workflow |
| CAP-WFL-02 | 查询工作流 | WorkflowQueryService | GET /workflows/{id} | workflow get | get_workflow |
| CAP-WFL-03 | 启动工作流 | WorkflowExecutionService | POST /workflows/{id}/runs | workflow run | start_workflow |
| CAP-WFL-04 | 查询工作流实例 | WorkflowQueryService | GET /workflow-instances/{id} | workflow instance get | get_workflow_instance |
| CAP-WFL-05 | 暂停工作流 | WorkflowExecutionService | POST /workflow-instances/{id}/pause | workflow pause | pause_workflow |
| CAP-WFL-06 | 恢复工作流 | WorkflowExecutionService | POST /workflow-instances/{id}/resume | workflow resume | resume_workflow |
| CAP-WFL-07 | 取消工作流 | WorkflowExecutionService | POST /workflow-instances/{id}/cancel | workflow cancel | cancel_workflow |

### 能力约束

- Workflow Definition 与 Workflow Instance 必须区分。
- Workflow 必须明确状态转换。
- 人工审批必须具有独立记录。
- Workflow 不能将失败的 Agent Execution 视为成功。

---

## 15. Governance、Audit 与 Integration 能力映射

### 15.1 Governance

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-GOV-01 | 查询权限 | PermissionQueryService | GET /permissions | governance permissions | list_permissions |
| CAP-GOV-02 | 查询策略 | PolicyQueryService | GET /policies | governance policies | list_policies |
| CAP-GOV-03 | 评估操作授权 | AuthorizationService | POST /authorization/evaluate | governance evaluate | evaluate_authorization |
| CAP-GOV-04 | 创建审批请求 | ApprovalService | POST /approvals | approval create | request_approval |
| CAP-GOV-05 | 查询审批状态 | ApprovalQueryService | GET /approvals/{id} | approval get | get_approval_status |
| CAP-GOV-06 | 提交审批决策 | ApprovalService | POST /approvals/{id}/decision | approval decide | submit_approval_decision |

### 15.2 Audit

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-AUD-01 | 查询审计记录 | AuditQueryService | GET /audit-events | audit search | search_audit_events |
| CAP-AUD-02 | 查询资源操作历史 | AuditQueryService | GET /audit-events/resource/{id} | audit resource | get_resource_audit_history |
| CAP-AUD-03 | 查询安全事件 | SecurityIncidentService | GET /security-incidents | audit incidents | list_security_incidents |
| CAP-AUD-04 | 导出审计证据 | AuditExportService | POST /audit-exports | audit export | export_audit_evidence |

### 15.3 Integration

| Capability ID | 领域能力 | Application Service | API | CLI | MCP Tool |
|---|---|---|---|---|---|
| CAP-INT-01 | 注册 MCP Server | MCPServerRegistryService | POST /mcp/servers | mcp server register | register_mcp_server |
| CAP-INT-02 | 查询 MCP Server | MCPServerRegistryService | GET /mcp/servers | mcp server list | list_mcp_servers |
| CAP-INT-03 | 发现 MCP Tool | MCPCapabilityService | GET /mcp/tools | mcp tool discover | discover_mcp_tools |
| CAP-INT-04 | 检查 MCP Tool | MCPCapabilityService | POST /mcp/tools/inspect | mcp tool inspect | inspect_mcp_tool |
| CAP-INT-05 | 调用 MCP Tool | MCPInvocationService | POST /mcp/invocations | mcp invoke | invoke_mcp_tool |
| CAP-INT-06 | 查询扩展 | ExtensionRegistryService | GET /extensions | extension list | list_extensions |
| CAP-INT-07 | 安装扩展 | ExtensionManagementService | POST /extensions | extension install | install_extension |

### 安全约束

- 权限管理接口必须严格授权。
- 审批决策必须验证实际审批主体。
- 审计导出必须记录导出主体和范围。
- 外部 MCP Server 注册不得自动赋予业务数据访问权限。
- 扩展安装必须执行来源和权限检查。

---

## 16. 端到端核心能力链

### 16.1 Requirement to Project

```text
Requirement
    |
    v
parse_requirements
    |
    v
analyze_requirements
    |
    v
clarify_requirements
    |
    v
create_requirement_baseline
    |
    v
create_model
    |
    v
update_model
    |
    v
validate_model
    |
    v
create_model_baseline
    |
    v
discover_prototypes
    |
    v
validate_prototype
    |
    v
select_prototype
    |
    v
create_generation_plan
    |
    v
check_generation_readiness
    |
    v
generate_project
    |
    v
verify_project
    |
    v
create_project_baseline
```

### 16.2 主链原则

- 每一步必须具有明确输入和输出。
- 下游操作必须引用上游正式资产。
- 模型验证不通过时不得进入正式生成。
- Prototype 验证不通过时不得进入正式生成。
- 生成计划必须固定模型和 Prototype 版本。
- 工程验证失败必须保留失败证据。
- 项目基线只能在满足相应验收条件后建立。

### 16.3 Agent 协作

Agent 可以根据任务规划调用上述能力，但不能跳过必要业务规则。

Agent 应通过能力发现确定可用 Tool，而不是依赖硬编码工具名称作为唯一依据。

---

## 17. 能力覆盖与实现状态

定义统一能力状态：

| 状态 | 含义 |
|---|---|
| Defined | 能力已经定义 |
| Contracted | 接口契约已经定义 |
| Implemented | 接口和应用服务已经实现 |
| Tested | 已通过规定测试 |
| Released | 已在正式版本中发布 |
| Deprecated | 已废弃 |

当前所有映射属于规范设计状态，不代表已经完成代码实现。例外只限于已按 §5.1／§6.1
登记的运行时入口：那些能力在 TaskFlow 示例宿主上已注册并经真实 Executor 调用（状态
读到 Implemented），但**不因此升为 Tested／Released**——协议侧接线与验收属 B08。

首期实现应优先保证：

1. Requirement 核心能力。
2. Model 与 Schema 核心能力。
3. Model Validation。
4. Prototype Discovery 与 Validation。
5. Generation Planning 与 Execution。
6. Project Management。
7. Verification。
8. Agent Runtime 与 MCP Gateway 基础能力。

### 17.1 Coverage Metrics

应持续统计：

- Domain Capability Coverage。
- Application Service Coverage。
- API Coverage。
- CLI Coverage。
- MCP Coverage。
- Test Coverage。
- End-to-End Workflow Coverage。

### 17.2 Coverage Rules

核心 Agent 工作流所需能力必须具有 MCP 映射。

所有正式领域能力必须具有 Application Service 映射。

对外暴露的 API、CLI 和 MCP Tool 必须具有统一的领域能力标识。

---

## 18. 接口治理规则

### 18.1 Contract First

接口必须先定义契约，再进行实现。

### 18.2 Stable Capability ID

能力 ID 必须稳定，不因 URL 或 Tool Name 修改而改变。

### 18.3 Idempotency

创建、生成、导入和执行等可能产生副作用的操作应明确幂等策略。

### 18.4 Long-running Operations

长时间运行的操作应返回任务或执行标识，允许后续查询状态。

### 18.5 Error Semantics

不同入口必须保持一致的业务错误语义。

### 18.6 Authorization

接口层不得替代领域服务的必要业务规则检查。

### 18.7 Observability

API、CLI 和 MCP 调用必须能够关联同一执行上下文和审计记录。

### 18.8 Runtime Identity Separation

矩阵中的 Capability ID、REST 路径、CLI 命令名、MCP Tool 名与运行时的点分
`CapabilityId` 是**四个独立命名空间**，映射必须显式登记（如 §5.1／§6.1），不得由命名
相似度推断。同理，契约版本不接受 `latest` 一类软版本：调用方必须解析到具体版本，
未登记的 `(id, version)` 直接拒绝，不回落同 ID 的其它版本（MLT-IMPL-05 §6.2／
MLT-ADR-023 §Decision 4）。

---

## 19. 设计决策

| 编号 | 决策 |
|---|---|
| BASE-03-D01 | 建立统一 Domain Capability Registry。 |
| BASE-03-D02 | 每项正式能力具有稳定 Capability ID。 |
| BASE-03-D03 | Application Service 是 API、CLI 和 MCP 的统一用例入口。 |
| BASE-03-D04 | 三种接口入口不得重复实现领域规则。 |
| BASE-03-D05 | 核心 Agent 工作流必须具有 MCP 能力映射。 |
| BASE-03-D06 | 能力状态统一使用 Defined、Contracted、Implemented、Tested、Released、Deprecated。 |
| BASE-03-D07 | 接口变更必须进行能力追踪和兼容性分析。 |
| BASE-03-D08 | 生成能力必须执行正式前置条件检查。 |
| BASE-03-D09 | 长时间运行操作必须具有可查询的执行标识。 |
| BASE-03-D10 | 所有正式能力必须具有测试覆盖要求。 |
| BASE-03-D11 | MCP Tool 不得绕过 Domain Services。 |
| BASE-03-D12 | 当前映射表属于设计基线，不代表代码已经实现。 |
| BASE-03-D13 | 修订创建与版本发布分属两个能力（CAP-MOD-13 / CAP-MOD-10），不得互相代称（B05／MLT-ADR-023）。 |
| BASE-03-D14 | 模型实例搜索与模型类型发现分属两个能力（CAP-MOD-03 / CAP-SCH-05），权限面与返回形状不得混用（B05／MLT-ADR-023）。 |
| BASE-03-D15 | 运行时点分 `CapabilityId`、契约版本与 API／CLI／MCP 投影名必须显式映射，不得按名称相似度推断或接受 `latest`（B05／§18.8）。 |

---

**文档结束**