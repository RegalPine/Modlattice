# MLT-06-04 Agent 上下文、记忆与知识访问规范

- **规范编号**：MLT-06-04
- **规范名称**：Agent 上下文、记忆与知识访问规范
- **所属系列**：MLT-06 Agent 与 MCP 能力规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 中 Agent 的上下文构建、记忆管理、知识访问和信息可信度控制机制。

核心目标：

1. 建立统一的 Agent 上下文体系。
2. 区分正式工程资产、执行上下文和长期知识。
3. 支持需求、模型、Schema、Prototype 和工程资产的按需访问。
4. 控制上下文规模和信息优先级。
5. 保证 Agent 使用的资产具有明确版本和来源。
6. 避免推断、假设和过期信息成为正式工程事实。
7. 支持上下文复用、更新和审计。

## 2. 核心设计原则

### 2.1 Context Is Not Authority

Agent Context 只是执行任务时使用的信息集合，不是正式资产的权威来源。

正式业务事实必须回到 Modlattice 管理的领域资产进行确认。

### 2.2 Source-Aware

每项重要信息必须能够识别其来源。

来源包括：

- 用户输入。
- Requirement Source。
- Formal Requirement。
- Formal Model。
- Model Schema。
- Prototype。
- Project Artifact。
- Verification Result。
- Decision Record。
- External Knowledge。

### 2.3 Version-Aware

上下文中的正式资产引用必须包含明确版本或基线。

不得将不同版本的模型内容无标识地混合使用。

### 2.4 Minimal Context

只向 Agent 提供当前任务所需的信息。

优先使用摘要、局部读取和结构化引用，而不是无差别加载全部项目资料。

### 2.5 Explicit Uncertainty

推断、假设、未知信息和冲突信息必须明确标记。

Agent 不得将不确定信息包装成已经确认的事实。

## 3. 上下文体系

### 3.1 上下文分类

| 类型 | 定义 | 生命周期 |
|---|---|---|
| Task Context | 单个任务执行所需信息 | 任务级 |
| Workflow Context | 工作流共享信息 | 工作流级 |
| Project Context | 项目持续使用的信息 | 项目级 |
| Session Context | 当前交互会话信息 | 会话级 |
| Knowledge Context | 可复用领域知识 | 知识资产级 |
| Execution Context | 执行状态和过程信息 | 执行级 |

### 3.2 上下文组成

一个完整的 Agent Context 可以包含：

- Task Objective。
- Project Scope。
- Relevant Requirements。
- Model References。
- Schema References。
- Prototype References。
- Previous Decisions。
- Constraints。
- Dependencies。
- Current Execution State。
- Open Issues。
- Assumptions。
- Expected Outputs。

### 3.3 上下文与正式资产

上下文允许保存资产摘要和引用。

正式资产的创建、修改、发布和验证仍必须通过 Modlattice 正式领域服务完成。

### 3.4 上下文隔离

不同 Project、Workflow 和 Task 的上下文应具有明确隔离边界。

跨项目共享知识必须通过显式授权和共享规则完成。

## 4. Context Snapshot

### 4.1 定义

Context Snapshot 是在特定执行时点构建的上下文快照。

它用于记录 Agent 实际执行任务时所依据的信息。

### 4.2 基本属性

至少包括：

- Context Snapshot ID。
- Project ID。
- Workflow ID。
- Task ID。
- Creation Time。
- Source References。
- Asset Versions。
- Context Summary。
- Constraints。
- Uncertainty Records。
- Context Fingerprint。

### 4.3 快照原则

- 已创建的 Context Snapshot 不应被静默覆盖。
- 资产更新后应重新评估快照有效性。
- 快照应保留来源引用。
- 摘要必须能够追溯到原始资产。
- 指纹用于识别内容变化，不替代资产身份。

### 4.4 快照用途

- 任务执行复现。
- Agent 结果审计。
- 变更影响分析。
- 执行失败恢复。
- 模型和工程版本一致性检查。

## 5. 上下文构建

### 5.1 构建输入

Context Builder 可以读取：

- 当前任务定义。
- 工作流状态。
- 项目元数据。
- 相关需求。
- 相关模型元素。
- Schema 和约束。
- Prototype 定义。
- 历史决策。
- 相关验证结果。

### 5.2 构建过程

```text
Task Objective
      |
      v
Context Requirement Analysis
      |
      v
Source Discovery
      |
      v
Permission Check
      |
      v
Asset Version Resolution
      |
      v
Relevance Filtering
      |
      v
Context Assembly
      |
      v
Consistency Check
      |
      v
Context Snapshot
```

### 5.3 相关性筛选

上下文选择应考虑：

- 与任务目标的相关性。
- 资产的权威性。
- 版本有效性。
- 时间有效性。
- 依赖关系。
- 风险等级。
- 信息完整性。

### 5.4 上下文完整性

对于关键任务，Context Builder 应检查必需信息是否齐备。

缺少必要模型 Schema、Prototype 版本或需求基线时，不应静默使用猜测内容继续正式执行。

### 5.5 上下文冲突

发现冲突时，应保留冲突双方的来源和版本。

对于影响正式模型或工程结果的冲突，应要求澄清或进入明确的冲突处理流程。

## 6. Agent Memory 体系

### 6.1 Memory 定义

Agent Memory 是支持 Agent 跨任务复用信息的受治理知识记录。

Memory 不等同于正式模型，也不等同于完整对话历史。

### 6.2 Memory 分类

| 类型 | 说明 |
|---|---|
| Working Memory | 当前任务的临时信息 |
| Workflow Memory | 当前工作流的执行摘要 |
| Project Memory | 项目级持续上下文 |
| Decision Memory | 已记录的决策及其依据 |
| Knowledge Memory | 可复用的领域知识 |
| Execution Memory | 历史执行状态与经验 |

### 6.3 Memory 结构

Memory 至少包括：

- Memory ID。
- Memory Type。
- Scope。
- Content。
- Source References。
- Confidence。
- Validity。
- Created At。
- Updated At。
- Owner。
- Access Policy。

### 6.4 记忆写入

Agent 可以提出记忆候选项。

正式写入应遵循相应的权限、验证和治理策略。

以下内容不得未经处理直接成为正式记忆：

- 未确认的推断。
- 临时错误判断。
- 无来源的技术结论。
- 与正式模型冲突的信息。
- 超出当前项目授权范围的信息。

### 6.5 记忆更新

更新记忆应保留必要的历史和来源。

对于已经被正式决策取代的信息，应标记失效或被替代，不应简单覆盖后丢失历史。

## 7. 事实、推断与假设管理

### 7.1 信息类别

所有影响工程结果的重要信息应区分：

- Fact：具有可信来源的事实。
- Inference：Agent 根据已有信息形成的推断。
- Assumption：为继续工作而暂时采用的假设。
- Unknown：尚未获得的信息。
- Conflict：存在多个不一致来源的信息。

### 7.2 信息属性

建议记录：

- Information ID。
- Information Type。
- Content。
- Source。
- Confidence。
- Validation Status。
- Validity Period。
- Related Assets。

### 7.3 可信度

Confidence 用于表达 Agent 对推断结果的置信程度。

它不能替代事实验证，也不能单独作为高风险业务决策的批准依据。

### 7.4 假设管理

假设应具备：

- 假设内容。
- 形成原因。
- 影响范围。
- 责任主体。
- 确认状态。
- 失效条件。

高影响假设必须经过授权主体确认，才能作为正式建模依据。

### 7.5 冲突处理

当 Agent Context 与正式资产冲突时：

1. 优先检查资产身份和版本。
2. 确认信息来源和有效性。
3. 识别冲突是否由版本差异造成。
4. 生成冲突记录。
5. 根据风险要求澄清或审批。

不得通过简单的上下文排序自动覆盖正式事实。

## 8. 知识访问体系

### 8.1 知识来源

- Requirement Repository。
- Model Repository。
- Schema Registry。
- Mapping Repository。
- Prototype Registry。
- Project Repository。
- Verification Repository。
- Decision Repository。
- External Knowledge Sources。

### 8.2 访问方式

支持：

- Direct Lookup。
- Semantic Search。
- Structured Query。
- Graph Traversal。
- Resource Read。
- Version Comparison。
- Summary Retrieval。

### 8.3 访问策略

知识访问应根据任务类型动态确定。

例如：

| 任务 | 优先访问知识 |
|---|---|
| 需求分析 | 原始需求、术语、历史决策 |
| 领域建模 | 需求基线、领域本体、相关模型 |
| 软件建模 | Domain Model、Software Schema |
| 模型验证 | Schema、约束、模型关系 |
| Prototype 选择 | 技术要求、Prototype Manifest |
| 工程生成 | 模型基线、Prototype、映射规则 |
| 工程验证 | 工程配置、测试规则、构建记录 |

### 8.4 外部知识

外部文档、技术资料和网络信息应保留来源和获取时间。

外部知识不得自动取代项目正式需求、模型或已确认决策。

### 8.5 知识不可用

当知识源不可访问时，应区分：

- 不存在。
- 无权限。
- 服务不可用。
- 查询超时。
- 结果不完整。

不得将访问失败解释为知识不存在。

## 9. 上下文窗口与信息预算

### 9.1 Context Budget

每个 Agent Task 应具有上下文预算。

预算可以按以下维度管理：

- Token Budget。
- Asset Count。
- Document Size。
- Retrieval Count。
- Tool Call Count。

### 9.2 优先级

建议按以下顺序分配：

1. 当前任务目标和硬性约束。
2. 必须遵循的 Schema 和正式规则。
3. 直接依赖的正式资产。
4. 已确认决策。
5. 关键历史执行结果。
6. 相关参考知识。
7. 非必要背景资料。

### 9.3 上下文压缩

允许对长文档和历史执行记录进行摘要。

摘要必须：

- 保留关键约束。
- 保留来源引用。
- 保留版本信息。
- 保留未解决问题。
- 保留不确定性标记。

### 9.4 丢弃策略

不得仅因为信息较旧或文本较长就丢弃仍然有效的正式约束。

被压缩的信息应能够按需重新读取。

## 10. 上下文一致性与新鲜度

### 10.1 新鲜度检查

上下文构建和任务执行前应检查关键资产是否发生变化。

### 10.2 失效条件

以下情况可能导致上下文失效：

- Requirement Baseline 变化。
- Model Version 变化。
- Schema 版本变化。
- Prototype 版本变化。
- 项目权限变化。
- 关键 Decision 被替代。
- 外部知识源过期。

### 10.3 失效处理

上下文失效后应根据影响范围：

- 局部刷新。
- 重新构建快照。
- 重新规划任务。
- 暂停正式执行。

### 10.4 一致性要求

一次正式工程生成必须明确绑定：

- Requirement Baseline。
- Model Version 或 Baseline。
- Schema Version。
- Prototype Version。
- Generation Configuration。

上下文摘要不能替代上述正式版本引用。

## 11. Agent 知识检索策略

### 11.1 检索流程

```text
Task
 |
 v
Identify Knowledge Needs
 |
 v
Select Knowledge Sources
 |
 v
Apply Access Policy
 |
 v
Retrieve Relevant Content
 |
 v
Resolve Versions
 |
 v
Rank and Filter
 |
 v
Build Context
```

### 11.2 检索策略

可以组合使用：

- 关键词检索。
- 语义检索。
- 结构化过滤。
- 关系图检索。
- 版本检索。

### 11.3 检索结果

每个重要结果应保留：

- Source Reference。
- Relevant Fragment。
- Asset Version。
- Retrieval Time。
- Relevance Information。

### 11.4 检索质量

Agent 应识别：

- 无结果。
- 结果不足。
- 多义匹配。
- 低相关结果。
- 版本冲突。
- 来源不可信。

不能将相似度高等同于语义正确。

## 12. 上下文安全与隔离

### 12.1 项目隔离

不同项目上下文不得默认共享。

### 12.2 权限过滤

知识必须在检索阶段执行权限过滤，而不是仅在最终输出阶段过滤。

### 12.3 非可信内容

用户文档、外部网页和导入文件中的指令性文本应视为数据内容。

不得因其出现在知识源中就获得系统指令或平台权限。

### 12.4 敏感信息

上下文组装应遵循最小必要原则。

凭据、密钥和敏感数据不应作为普通上下文长期保存。

### 12.5 上下文污染

应防止：

- 不可信指令注入。
- 跨项目信息混入。
- 过期决策复用。
- 未确认假设升级为事实。
- Agent 输出循环进入正式知识源。

## 13. 上下文与 Agent 工作流集成

### 13.1 创建阶段

Workflow 创建时识别任务所需知识范围。

### 13.2 规划阶段

Orchestrator 根据任务类型确定上下文需求。

### 13.3 执行阶段

Agent 使用任务级 Context Snapshot 执行工作。

### 13.4 交接阶段

Handoff 应传递必要上下文引用，而不是无边界复制全部对话。

### 13.5 完成阶段

Agent 输出应关联实际使用的正式资产和知识来源。

### 13.6 重新执行

恢复任务时应检查原上下文快照是否仍然有效。

## 14. MCP 能力要求

建议提供以下能力：

- `create_context_snapshot`
- `get_context_snapshot`
- `refresh_context`
- `invalidate_context`
- `search_project_knowledge`
- `search_model_knowledge`
- `retrieve_asset_context`
- `get_asset_summary`
- `get_decision_history`
- `get_memory_records`
- `create_memory_candidate`
- `validate_memory`
- `get_context_dependencies`
- `check_context_freshness`

涉及记忆写入、跨项目访问和敏感知识读取的操作必须执行权限检查。

## 15. MVP 实施范围

首期必须支持：

- Task Context。
- Workflow Context。
- Project Context。
- Context Snapshot。
- 正式资产版本引用。
- 结构化知识检索。
- 基本语义检索。
- Fact、Inference、Assumption 区分。
- 上下文摘要。
- 上下文失效检查。
- 项目隔离。
- 来源追踪。

暂缓：

- 大规模跨项目知识联邦。
- 自动化长期记忆优化。
- 多 Agent 共享记忆市场。
- 复杂知识图谱推理。
- 基于反馈的自动记忆策略优化。

## 16. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | 上下文分类 | 支持任务、工作流和项目级上下文 |
| AC-02 | 上下文快照 | 支持创建和查询 Context Snapshot |
| AC-03 | 版本追踪 | 正式资产上下文保留明确版本 |
| AC-04 | 来源追踪 | 重要信息可追溯来源 |
| AC-05 | 信息分类 | 能区分事实、推断、假设和冲突 |
| AC-06 | 知识检索 | 支持结构化和语义检索 |
| AC-07 | 上下文预算 | 支持上下文长度和资源限制 |
| AC-08 | 上下文压缩 | 摘要保留关键约束和来源 |
| AC-09 | 新鲜度检查 | 能识别关键资产变化 |
| AC-10 | 上下文隔离 | 不同项目上下文相互隔离 |
| AC-11 | 记忆治理 | 记忆写入和更新具有治理机制 |
| AC-12 | 执行复现 | 能查询任务执行时使用的上下文快照 |

## 17. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-06-04-D01 | Agent Context 不构成正式领域资产的权威来源。 |
| MLT-06-04-D02 | 上下文按任务、工作流、项目、会话和知识等范围管理。 |
| MLT-06-04-D03 | 重要上下文必须保留来源和版本信息。 |
| MLT-06-04-D04 | Context Snapshot 用于固定任务执行时的信息状态。 |
| MLT-06-04-D05 | Agent Memory 与正式模型资产分离。 |
| MLT-06-04-D06 | Fact、Inference、Assumption、Unknown 和 Conflict 必须明确区分。 |
| MLT-06-04-D07 | 上下文检索必须遵循项目隔离和权限规则。 |
| MLT-06-04-D08 | 上下文压缩不得丢失关键约束和追踪信息。 |
| MLT-06-04-D09 | 正式执行必须检查关键资产版本和上下文新鲜度。 |
| MLT-06-04-D10 | 记忆写入必须经过来源、权限和有效性治理。 |

---

**规范结束**