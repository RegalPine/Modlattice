# MLT-ARCH-011：Artifact Traceability 与执行关联模型架构

**项目：** Modlattice  
**系列：** Architecture Refinement  
**文档编号：** MLT-ARCH-011  
**版本：** 1.0  
**状态：** Architecture Design  
**文档类型：** 技术架构规范  
**基线遗留承接：** CONS-004、CONS-006（定义见 MLT-BASE-05 §13 / 优先级见 MLT-BASE-06 §13.2）  

---

## 1. 设计目标

本规范定义 Modlattice 如何建立从需求、模型、映射规则、工程原型到最终工程产物的完整追踪关系，以及如何将这些资产与 Agent、Workflow、Generation、Validation、Verification 等执行活动关联起来。

Modlattice 的核心价值不仅是生成工程，还必须能够解释工程从何而来、经过了哪些处理、依据了哪些模型和规则，以及最终是否满足预期。

核心追踪链：

`Requirement → Model → Mapping → Prototype → Generation → Artifact → Verification`

完整追踪链还应覆盖：

- 需求来源与需求版本。
- 模型元素及其 Revision。
- Schema 和模型验证结果。
- 模型转换和映射规则。
- Prototype Package 和版本。
- Agent Session 与 Workflow。
- Generation Plan 和 Execution Record。
- 工程文件及其内容哈希。
- 构建、测试和验证结果。
- 用户修改及冲突处理记录。

本规范重点解决：

1. 建立统一的 Traceability Domain Model。
2. 建立模型元素与工程产物之间的关联。
3. 建立执行活动与输入输出资产之间的关联。
4. 支持正向和反向追踪。
5. 支持需求覆盖率和工程影响分析。
6. 支持工程问题定位和生成结果审计。
7. 为后续变更管理和工程演进提供可靠依据。

核心原则：

- Traceability by Design：追踪能力必须从架构设计阶段建立。
- Stable Identity：追踪关系基于稳定身份，而不是显示名称或文件路径。
- Version Aware：所有关键关联必须能够识别版本。
- Evidence Based：验证结论必须关联实际证据。
- Bidirectional Navigation：支持从需求追踪到产物，也支持从产物反查需求。
- Execution Linked：所有关键处理活动都应具备执行关联。
- Historical Integrity：历史追踪记录不得因后续模型变化而失效。

## 2. 追踪体系的边界

### 2.1 Traceability

Traceability 是不同领域资产之间的正式关联机制。

它回答：

- 某个工程文件由哪些模型元素产生？
- 某个需求是否已经映射到模型？
- 某个模型变更影响哪些工程文件？
- 某次生成使用了什么输入和规则？
- 某个测试结果验证了哪些需求或模型约束？

Traceability 不负责执行模型转换，也不负责生成工程。

### 2.2 Provenance

Provenance 描述某项资产或结果的来源和形成过程。

例如，一个 TypeScript 文件可能具有以下来源：

- 某个 Requirement。
- 某个 Domain Entity。
- 某个 Software Component。
- 某条 Prototype Mapping Rule。
- 某个模板。
- 某次 Generation。

Provenance 是追踪信息的重要组成部分，但不等于全部 Traceability。

### 2.3 Execution Association

Execution Association 描述一次执行活动与其输入、输出、参与者和结果之间的关系。

例如：

- Agent Task 调用了哪些 Capability。
- Workflow 执行了哪些步骤。
- Generation 使用了哪个 Baseline。
- Validation 检查了哪些模型。
- Verification 使用了哪些测试证据。

### 2.4 Evidence

Evidence 是支持某项判断或验证结论的客观记录。

例如：

- 模型验证报告。
- 构建日志。
- 测试结果。
- 文件哈希。
- 生成清单。
- 人工审批记录。

必须区分：

| 概念 | 核心问题 |
|---|---|
| Traceability | 对象之间有什么关联？ |
| Provenance | 对象从哪里来？ |
| Execution | 发生了什么活动？ |
| Evidence | 有什么证据支持结论？ |

## 3. 总体架构

### 3.1 逻辑架构

```text
              Requirement Assets
                      |
                      v
                 Model Assets
                      |
                      v
              Mapping / Prototype
                      |
                      v
                Generation
                      |
                      v
                 Artifacts
                      |
                      v
             Build / Test / Verify
                      |
                      v
                  Evidence
                      |
                      v
              Traceability Core
                      |
          +-----------+-----------+
          |           |           |
          v           v           v
       Trace       Provenance   Execution
      Registry     Registry    Registry
          |           |           |
          +-----------+-----------+
                      |
                      v
              Trace Query Engine
                      |
          +-----------+-----------+
          |           |           |
          v           v           v
       Impact      Coverage     Audit
      Analysis     Analysis    Reporting
```

### 3.2 核心组件

| 组件 | 职责 |
|---|---|
| Traceability Service | 追踪关系统一管理 |
| Trace Registry | 保存追踪关系 |
| Provenance Registry | 保存资产来源信息 |
| Execution Registry | 管理执行关联 |
| Evidence Registry | 管理验证证据引用 |
| Trace Query Engine | 提供追踪查询 |
| Impact Analyzer | 分析变化影响范围 |
| Coverage Analyzer | 计算需求和模型覆盖情况 |
| Trace Integrity Checker | 检查追踪关系完整性 |
| Audit Reporter | 输出追踪和审计报告 |

首期采用统一领域模块实现，不要求将这些组件部署为独立服务。

## 4. 追踪对象模型

### 4.1 Traceable Asset

Traceable Asset 是能够参与追踪关系的正式资产。

首期包括：

- Requirement。
- Model。
- Model Element。
- Schema。
- Model Revision。
- Model Baseline。
- Mapping。
- Mapping Rule。
- Prototype。
- Prototype Version。
- Generation。
- Artifact。
- Verification。
- Evidence。

建议统一资产引用：

```text
AssetReference
  asset_id
  asset_type
  version_ref
  revision_ref
  project_id
  workspace_id
```

并非每种资产都必须具有相同的版本字段。引用结构应允许不同资产类型使用各自的版本标识。

### 4.2 稳定身份

所有可追踪资产必须具有稳定标识。

例如：

- requirement_id。
- model_id。
- element_id。
- schema_id。
- mapping_id。
- rule_id。
- prototype_id。
- generation_id。
- artifact_id。
- evidence_id。

标识不能依赖：

- 显示名称。
- 文件路径。
- 数据库自增主键。
- 当前模型内容哈希。

内容哈希可以用于完整性检查，但不能替代资产身份。

### 4.3 资产版本引用

追踪关系必须明确关联的资产版本。

例如：

```text
ModelElementReference
  model_id
  element_id
  revision_id
  baseline_id
```

当模型元素在新 Revision 中发生变化时，历史追踪关系仍然指向原始 Revision。

不能因为当前模型已更新，就把历史 Generation 的输入解释为最新模型状态。

## 5. Trace Relationship

### 5.1 关系模型

追踪关系是两个或多个资产之间具有明确语义的关联。

建议定义：

```text
TraceRelationship
  relationship_id
  source_asset_ref
  target_asset_ref
  relationship_type
  relationship_status
  origin
  execution_id
  created_at
  created_by
```

其中：

- `source_asset_ref`：来源资产。
- `target_asset_ref`：目标资产。
- `relationship_type`：关系类型。
- `origin`：关系来源。
- `execution_id`：产生该关系的执行活动。

### 5.2 关系类型

首期建议支持：

| 类型 | 说明 |
|---|---|
| DERIVED_FROM | 来源于 |
| REFINED_FROM | 细化自 |
| IMPLEMENTS | 实现 |
| REALIZES | 落地实现 |
| MAPS_TO | 映射到 |
| GENERATED_BY | 由某次生成产生 |
| VALIDATED_BY | 由某项验证检查 |
| VERIFIED_BY | 由某项验证活动确认 |
| TESTED_BY | 由测试覆盖 |
| DEPENDS_ON | 依赖 |
| MODIFIES | 修改 |
| SUPERSEDES | 替代 |
| REFERENCES | 引用 |

关系类型必须具有明确语义，不能把所有关联统一记为 RELATED_TO。

### 5.3 关系来源

建议区分：

- SYSTEM_GENERATED：系统自动建立。
- RULE_DERIVED：由正式规则推导。
- AGENT_PROPOSED：Agent 提出，尚待确认。
- USER_CONFIRMED：用户确认。
- IMPORTED：从外部数据导入。
- MANUALLY_CREATED：人工创建。

Agent Proposed 关系不能直接作为已确认的正式追踪关系。

### 5.4 关系状态

建议定义：

- PROPOSED。
- ACTIVE。
- INVALIDATED。
- SUPERSEDED。
- ARCHIVED。

关系失效时，应保留历史记录和失效原因，不应直接物理删除。

## 6. 端到端追踪模型

### 6.1 需求到模型

需求与模型之间至少需要支持：

`Requirement → Domain Model → Software Model → Implementation Model`

关系可包括：

- DERIVED_FROM。
- REFINED_FROM。
- REALIZES。
- DEPENDS_ON。

必须能够识别：

- 尚未映射的需求。
- 只有部分模型实现的需求。
- 已被废弃的需求。
- 模型中缺少来源依据的关键元素。

### 6.2 模型到工程产物

追踪链：

`Model Element → Mapping Rule → Prototype Asset → Generation → Artifact`

需要记录：

- 输入模型元素。
- 输入模型 Revision。
- Mapping Rule。
- Mapping Version。
- Prototype Version。
- Template 或 Generator。
- Generation ID。
- 输出 Artifact ID。
- 输出内容哈希。

### 6.3 工程产物到验证证据

追踪链：

`Artifact → Build/Test → Verification → Evidence`

例如：

- 某个 API 实现文件由哪个模型操作产生。
- 哪项测试验证该 API。
- 测试使用了哪个工程版本。
- 测试执行是否成功。
- 是否存在对应的需求覆盖关系。

验证通过必须有实际执行证据，不能仅依据模型中存在测试定义就认定已经通过。

## 7. Execution Association 模型

### 7.1 Execution Record

Execution Record 是一次能力执行活动的正式记录。

建议结构：

```text
ExecutionRecord
  execution_id
  execution_type
  execution_status
  actor_id
  actor_type
  parent_execution_id
  correlation_id
  project_id
  input_refs
  output_refs
  started_at
  completed_at
  error_ref
```

### 7.2 执行类型

首期覆盖：

- REQUIREMENT_ANALYSIS。
- MODEL_TRANSFORMATION。
- MODEL_VALIDATION。
- PROTOTYPE_VALIDATION。
- GENERATION。
- SYNCHRONIZATION。
- BUILD。
- TEST。
- VERIFICATION。
- DELIVERY。

执行类型用于分类和查询，不应替代 Capability ID。

### 7.3 执行状态

统一建议：

| 状态 | 含义 |
|---|---|
| PENDING | 等待执行 |
| RUNNING | 正在执行 |
| SUCCEEDED | 成功 |
| FAILED | 失败 |
| CANCELLED | 已取消 |
| PARTIAL | 部分完成 |
| RECOVERING | 正在恢复 |
| RECOVERED | 已恢复 |

对于复杂 Workflow，子执行失败不一定意味着整个 Workflow 已经失败，必须保留父子执行状态。

### 7.4 父子执行关系

例如：

```text
Workflow Execution
  |
  +-- Requirement Analysis
  |
  +-- Model Transformation
  |
  +-- Model Validation
  |
  +-- Prototype Resolution
  |
  +-- Generation
  |
  +-- Build
  |
  +-- Test
  |
  +-- Verification
```

通过 `parent_execution_id` 和 `correlation_id` 建立执行上下文。

### 7.5 Actor 关联

执行主体可以是：

- USER。
- AGENT。
- SYSTEM。
- SERVICE。
- CLI。
- MCP_CLIENT。

必须记录实际执行主体，不能将 Agent 的决策和系统自动执行混为一谈。

## 8. Provenance 模型

### 8.1 Provenance Record

建议结构：

```text
ProvenanceRecord
  provenance_id
  target_asset_ref
  source_asset_refs
  transformation_ref
  execution_id
  provenance_type
  created_at
```

Provenance 用于说明资产的来源和形成过程。

### 8.2 Provenance Chain

一个工程文件可以拥有多个来源。

例如：

```text
Requirement R-001
       |
       v
Domain Entity Customer
       |
       v
Software Entity Customer
       |
       v
Implementation Type Customer
       |
       v
Mapping Rule M-001
       |
       v
Prototype Template T-001
       |
       v
Generation G-001
       |
       v
Artifact A-001
```

必须支持多来源关系，不能假设每个文件只能由一个模型元素生成。

### 8.3 来源不完整

如果某个产物缺少模型来源，必须明确标记：

- UNTRACED。
- PARTIALLY_TRACED。
- FULLY_TRACED。

不得根据文件名或目录结构自动宣称追踪完整。

## 9. Evidence Registry

### 9.1 证据定义

Evidence 是支持某项工程判断的记录。

建议结构：

```text
Evidence
  evidence_id
  evidence_type
  project_id
  execution_id
  target_asset_refs
  evidence_location
  content_hash
  result_status
  created_at
```

### 9.2 证据类型

- MODEL_VALIDATION_REPORT。
- PROTOTYPE_VALIDATION_REPORT。
- GENERATION_REPORT。
- BUILD_REPORT。
- TEST_REPORT。
- VERIFICATION_REPORT。
- SECURITY_SCAN_REPORT。
- APPROVAL_RECORD。
- MANUAL_REVIEW_RECORD。

### 9.3 证据完整性

Evidence 应具备：

- 稳定身份。
- 明确来源。
- 关联执行活动。
- 内容完整性校验。
- 产生时间。
- 结果状态。

日志可以作为证据的一部分，但不能将任意日志文本直接等同于正式验证结论。

### 9.4 证据存储

建议：

- 证据元数据存储在结构化数据库。
- 大型报告和附件存储在 Artifact Storage。
- 内容哈希用于完整性校验。
- 证据引用通过稳定 ID 管理。

首期不需要建立独立的复杂证据数据库。

## 10. Trace Query Engine

### 10.1 查询目标

Trace Query Engine 提供统一追踪查询能力。

首期支持：

1. 需求追踪到模型。
2. 需求追踪到工程产物。
3. 模型元素追踪到生成文件。
4. 工程文件反查来源模型。
5. 生成活动查询输入和输出。
6. 验证结果查询相关证据。
7. 查询模型变更影响范围。

### 10.2 正向追踪

示例：

`Requirement → Model → Mapping → Artifact → Test`

用于回答：

- 某项需求是否已落地？
- 是否有工程实现？
- 是否有测试？
- 是否有验证证据？

### 10.3 反向追踪

示例：

`Artifact → Generation → Mapping → Model → Requirement`

用于回答：

- 某个文件为什么存在？
- 文件来源于哪个模型？
- 哪项需求推动了它的生成？
- 如果需求变化，哪些文件可能受到影响？

### 10.4 查询结果

建议返回：

```text
TraceQueryResult
  query_id
  root_asset_ref
  related_assets
  relationships
  completeness_status
  warnings
  execution_context
```

查询结果必须保留版本信息和关系状态。

## 11. Impact Analysis

### 11.1 设计目标

Impact Analysis 用于分析模型、需求、Prototype 或 Mapping 发生变化时，可能影响哪些工程资产和验证结果。

它是增量生成、工程同步和变更治理的基础。

### 11.2 影响传播

示例：

```text
Requirement Changed
       |
       v
Affected Model Elements
       |
       v
Affected Mapping Rules
       |
       v
Affected Artifacts
       |
       v
Affected Tests
       |
       v
Required Verification
```

### 11.3 影响类型

建议分类：

- DIRECT：直接关联。
- TRANSITIVE：传递关联。
- DEPENDENCY：依赖影响。
- POTENTIAL：潜在影响。
- UNKNOWN：无法确定。

### 11.4 影响分析结果

建议结构：

```text
ImpactAnalysisResult
  analysis_id
  change_source
  affected_assets
  affected_artifacts
  affected_tests
  affected_evidence
  confidence
  unresolved_dependencies
```

影响分析只能给出有依据的关联结果。

对于缺失追踪关系的资产，应提示潜在盲区，不能直接认定没有影响。

### 11.5 与增量生成的关系

Impact Analysis 提供影响范围，Generation Planner 决定具体生成操作。

两者职责不同：

- Impact Analysis：分析可能受到影响的资产。
- Generation Planner：决定需要执行哪些工程操作。

不得把影响分析结果直接当作文件覆盖授权。

## 12. Coverage Analysis

### 12.1 需求覆盖

Coverage Analysis 用于检查需求是否具备完整实现和验证路径。

建议划分：

- UNMAPPED：尚未映射到模型。
- MODELED：已有模型表达。
- IMPLEMENTED：已有工程实现。
- TESTED：已有测试覆盖。
- VERIFIED：已有有效验证证据。

这些状态是覆盖阶段，不是简单的单一布尔值。

### 12.2 覆盖率计算

可以计算：

\[
Requirement\ Coverage =
\frac{已建立有效模型关联的需求数}
{纳入统计的需求总数}
\]

也可以分别计算实现覆盖率、测试覆盖率和验证覆盖率。

统计时必须明确：

- 统计对象范围。
- 需求版本。
- 被排除的需求。
- 关系有效性。
- 证据有效性。

### 12.3 防止虚假覆盖

以下情况不能认定为 VERIFIED：

- 只有测试定义，没有测试执行记录。
- 测试结果已经过期。
- 测试对应的工程版本与当前工程不一致。
- 证据内容无法校验。
- 验证结果关联关系无效。

覆盖率是诊断指标，不应替代实际工程质量判断。

## 13. 存储与查询架构

### 13.1 存储分层

首期建议采用 SQLite 结构化存储。

| 数据 | 存储方式 |
|---|---|
| Trace Relationship | 关系表 |
| Provenance Record | 关系表及来源表 |
| Execution Record | 执行记录表 |
| Evidence Metadata | 证据元数据表 |
| Evidence Content | 文件存储 |
| Artifact Metadata | Artifact Registry |
| Snapshot Metadata | 快照元数据 |
| Query Index | 普通索引与辅助索引 |

### 13.2 关系存储

首期使用关系型数据库，不需要引入独立图数据库。

关系可以通过：

- Asset Reference。
- Relationship Type。
- Source Asset ID。
- Target Asset ID。
- Version Reference。

建立可查询的关联结构。

当追踪规模和复杂查询需求增长后，再评估图索引或专用图数据库。

### 13.3 索引建议

至少考虑：

- source_asset_id。
- target_asset_id。
- relationship_type。
- project_id。
- execution_id。
- generation_id。
- artifact_id。
- evidence_id。
- created_at。

### 13.4 历史保留

历史追踪关系、执行记录和证据引用必须遵循统一保留策略。

模型或工程资产归档后，历史追踪仍应可查询。

删除策略不得导致已完成交付的追踪链无故断裂。

## 14. API 与 Capability 设计

建议提供以下领域能力：

| Capability | 用途 |
|---|---|
| trace.create_relationship | 创建追踪关系 |
| trace.query_forward | 正向追踪 |
| trace.query_backward | 反向追踪 |
| trace.inspect_provenance | 查询来源 |
| trace.inspect_execution | 查询执行关联 |
| trace.analyze_impact | 分析变更影响 |
| trace.analyze_coverage | 计算覆盖情况 |
| trace.check_integrity | 检查追踪完整性 |
| evidence.register | 登记证据 |
| evidence.inspect | 查询证据 |

上述能力应通过统一 Capability Executor 执行。

REST、CLI 和 MCP 是不同访问适配器，不应各自实现追踪规则。

## 15. 安全与治理

### 15.1 权限控制

建议区分：

- TRACE_READ。
- TRACE_WRITE。
- TRACE_ADMIN。
- EXECUTION_READ。
- EVIDENCE_READ。
- EVIDENCE_REGISTER。
- AUDIT_READ。

### 15.2 数据保护

Evidence 可能包含源代码、构建日志、环境信息或敏感配置。

必须：

- 限制证据读取权限。
- 避免将密钥和敏感变量写入日志。
- 控制证据导出。
- 支持证据访问审计。
- 遵循 Workspace 和 Project 的访问边界。

### 15.3 追踪关系治理

自动生成的追踪关系应明确来源。

Agent 提议的关系应先进入待确认状态。

对于重要需求、关键模型和工程交付，应能够检查追踪链是否完整。

## 16. P0 / P1 实施范围

### 16.1 P0

| 能力 | 要求 |
|---|---|
| Asset Reference | 统一资产引用 |
| Trace Relationship | 基础追踪关系 |
| Provenance Record | 资产来源记录 |
| Execution Record | 执行活动关联 |
| Evidence Registry | 证据登记 |
| Forward Trace | 正向追踪 |
| Backward Trace | 反向追踪 |
| Generation Trace | 生成产物追踪 |
| Basic Impact Analysis | 基础影响分析 |
| Requirement Coverage | 基础需求覆盖分析 |
| Trace Integrity Check | 追踪完整性检查 |

首期重点是建立可靠的数据关系和查询能力，不追求复杂的图计算平台。

### 16.2 P1

- 高级影响分析。
- 多项目追踪。
- 复杂依赖传播。
- 高级覆盖分析。
- 证据生命周期治理。
- 可视化追踪图。
- 图查询优化。
- 追踪关系自动修复建议。
- 外部测试平台证据集成。
- 高级审计报告。

## 17. Golden Project 验收标准

以 TaskFlow 为验证案例，至少验证：

1. Requirement 可以关联到 Domain Model。
2. Domain Model 可以关联到 Software Model。
3. Software Model 可以关联到 Implementation Model。
4. Implementation Model 可以关联到 Mapping Rule。
5. Mapping Rule 可以关联到 Prototype 资产。
6. Generation 可以记录完整输入版本。
7. 生成文件可以关联到模型元素。
8. 工程文件可以反向追踪到原始需求。
9. 构建和测试执行能够关联到对应工程状态。
10. 验证结果能够关联实际 Evidence。
11. 模型变更能够查询受影响工程文件。
12. 用户修改文件后仍然保留原始生成来源。
13. Agent 提议但未确认的关系不能被统计为正式覆盖。
14. 不存在验证证据的需求不能标记为 VERIFIED。
15. 历史 Generation 仍能查询当时使用的模型和 Prototype 版本。

以上均为待执行验收标准，当前架构文档不代表已完成实际验证。

## 18. 与其他架构规范的关系

| 文档 | 关系 |
|---|---|
| MLT-ARCH-003 | 提供模型身份和 Revision |
| MLT-ARCH-005 | 提供模型版本与 Baseline |
| MLT-ARCH-006 | 提供 Capability 执行记录 |
| MLT-ARCH-007 | 提供 Agent、MCP 和 Workflow 执行上下文 |
| MLT-ARCH-008 | 提供 Prototype 身份和版本 |
| MLT-ARCH-009 | 提供 Mapping 与 Generation 产物信息 |
| MLT-ARCH-010 | 提供 Project、Workspace 和 Artifact 状态 |
| MLT-ARCH-012 | 提供身份、权限与审计治理 |
| MLT-ARCH-014 | 提供对外查询和执行接口 |

## 19. 架构决策摘要

| 决策项 | 当前决策 |
|---|---|
| 追踪主体 | 统一 Traceable Asset |
| 资产身份 | 稳定 ID |
| 版本关联 | 显式版本引用 |
| 关系模型 | 显式 Trace Relationship |
| 来源记录 | Provenance Record |
| 执行关联 | Execution Record |
| 验证依据 | Evidence Registry |
| 查询方式 | 正向与反向追踪 |
| 影响分析 | 基于有效追踪关系传播 |
| 覆盖分析 | 分阶段覆盖状态 |
| 首期存储 | SQLite |
| 首期查询 | 关系型查询 |
| 独立图数据库 | 暂不引入 |
| 历史追踪 | 保留并可查询 |

**最终架构原则：Modlattice 必须能够解释每一个重要工程产物的来源、形成过程和验证依据。Traceability 不应成为事后补充的文档功能，而应成为模型工程、工程生成和项目演进的基础设施。**