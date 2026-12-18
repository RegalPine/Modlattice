# MLT-14-01 统一 API 设计与接口契约规范

- **规范编号**：MLT-14-01
- **规范名称**：统一 API 设计与接口契约规范
- **所属系列**：MLT-14 API、CLI、MCP 与扩展规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 对外 API 的总体设计原则、接口分层、资源表达、请求响应结构、错误模型、版本兼容、认证授权、幂等、分页、异步任务、契约管理和接口治理要求。

核心目标：

1. 为 Web 工作台提供统一业务接口。
2. 为 CLI 提供稳定的服务访问能力。
3. 为 MCP Server 提供统一的领域应用能力入口。
4. 为第三方系统提供可集成的 API。
5. 保证接口契约与领域模型语义一致。
6. 保证接口变更可追踪、可兼容、可治理。
7. 避免不同接入方式重复实现业务规则。

本规范不定义每个领域资源的具体 API 清单。具体领域接口由 MLT-14-02 定义。

## 2. 核心设计原则

### 2.1 API as Application Boundary

API 是 Application Layer 的外部访问边界，不是领域规则的实现位置。

### 2.2 Contract First

接口必须先定义契约，再实现服务。

### 2.3 Domain Semantic Consistency

不同接口形式必须遵循相同的领域语义。

### 2.4 Unified Use Case

HTTP API、CLI 和 MCP 应复用统一的 Application Use Case。

### 2.5 Resource-Oriented

对于正式领域资产，优先采用资源导向的接口表达。

### 2.6 Explicit Versioning

接口版本、资源版本和领域资产版本必须区分。

### 2.7 Stable Error Contract

错误结构必须统一，便于 UI、CLI 和 Agent 理解和处理。

### 2.8 Secure by Default

每个受保护接口都必须执行身份认证、授权和输入验证。

### 2.9 Observable Execution

重要请求和长任务必须具有可追踪的执行标识。

### 2.10 Backward Compatibility

正式发布的 API 应优先保持向后兼容。

## 3. API 总体架构

### 3.1 逻辑架构

```text
        Web Workspace
             |
             v
        HTTP API Layer

CLI ---------+
             |
MCP Server --+--> Application Use Cases
             |          |
External ----+          v
Systems               Domain Modules
                        |
                        v
                  Infrastructure
```

所有接入层都必须遵循统一的业务用例和权限治理。

### 3.2 接口层职责

| 接入层 | 职责 |
|---|---|
| HTTP API | Web 和外部系统访问 |
| CLI | 人工及自动化命令行访问 |
| MCP Server | Agent 标准化能力访问 |
| Application Layer | 用例执行和事务协调 |
| Domain Layer | 正式领域规则 |

### 3.3 禁止重复实现

以下行为不允许：

- HTTP API 自己实现一套模型版本规则。
- CLI 绕过 Application Use Case 修改数据库。
- MCP Server 直接操作 Repository。
- 第三方 API 直接访问内部数据库表。
- 前端通过拼接请求绕过业务权限控制。

## 4. API 分类体系

### 4.1 按接口用途分类

| 类型 | 说明 |
|---|---|
| Resource API | 领域资源查询和管理 |
| Command API | 明确业务操作 |
| Query API | 查询和分析 |
| Workflow API | 工作流管理 |
| Execution API | 长任务执行管理 |
| Governance API | 审批、授权和治理 |
| Integration API | 外部系统接入 |
| Administration API | 系统管理 |

### 4.2 Resource API

用于管理具有稳定身份的正式资源。

例如：

- Requirements。
- Models。
- Schemas。
- Mappings。
- Prototypes。
- Projects。
- Verification Reports。

### 4.3 Command API

用于执行明确的领域操作。

例如：

- Validate Model。
- Publish Prototype。
- Generate Project。
- Create Baseline。
- Approve Change。

Command 应具有明确的输入、输出和副作用定义。

### 4.4 Query API

用于查询列表、详情、关系、状态、统计和分析结果。

Query 不应隐式修改正式领域资产。

### 4.5 Execution API

用于创建、查询、暂停、恢复、取消长时间运行任务。

执行请求与执行结果必须分离。

## 5. HTTP API 设计规范

### 5.1 协议

首期采用 HTTPS 上的 HTTP API。

推荐采用 REST 风格资源接口，并在必要时使用明确的 Command Endpoint。

### 5.2 路径规范

统一使用：

```text
/api/v1/{resource}
```

例如：

```text
GET    /api/v1/projects
POST   /api/v1/projects
GET    /api/v1/projects/{projectId}
PATCH  /api/v1/projects/{projectId}
DELETE /api/v1/projects/{projectId}
```

### 5.3 命名规则

- 路径使用复数名词。
- 使用 kebab-case 表达多词资源名称。
- 资源身份放在路径中。
- 不在路径中暴露数据库表名。
- 不使用不稳定的内部实现名称。

### 5.4 HTTP 方法

| 方法 | 语义 |
|---|---|
| GET | 查询资源 |
| POST | 创建资源或执行 Command |
| PUT | 完整替换资源表示 |
| PATCH | 局部更新资源 |
| DELETE | 删除或请求删除资源 |

DELETE 是否立即删除取决于领域生命周期和治理规则，不意味着绕过归档、保留或审计要求。

### 5.5 Command Endpoint

对明确业务操作使用独立路径。

示例：

```text
POST /api/v1/models/{modelId}/validation-runs
POST /api/v1/projects/{projectId}/generation-runs
POST /api/v1/prototypes/{prototypeId}/publication
```

Command Endpoint 必须有独立的输入和输出契约。

### 5.6 路由层级

建议采用：

```text
/api/v1/
  requirements/
  models/
  schemas/
  mappings/
  prototypes/
  projects/
  generations/
  verifications/
  workflows/
  agents/
  governance/
```

实际资源路径由领域 API 规范进一步定义。

## 6. 请求与响应契约

### 6.1 请求结构

请求应尽量采用清晰的 JSON 结构。

示例：

```json
{
  "name": "Order Management",
  "description": "Order management project",
  "configuration": {}
}
```

### 6.2 响应结构

成功响应应返回业务资源或明确的执行结果。

资源示例：

```json
{
  "data": {
    "id": "prj_...",
    "name": "Order Management",
    "status": "active"
  },
  "meta": {
    "requestId": "req_..."
  }
}
```

### 6.3 集合响应

```json
{
  "data": [],
  "meta": {
    "requestId": "req_...",
    "pagination": {
      "limit": 20,
      "nextCursor": null,
      "hasMore": false
    }
  }
}
```

### 6.4 字段命名

JSON 属性使用 lowerCamelCase。

枚举值使用稳定的语义标识，不使用数据库内部编码。

### 6.5 空值语义

必须区分：

- 字段不存在。
- 字段值为 null。
- 空字符串。
- 空集合。

PATCH 请求中字段缺失与显式 null 应具有明确且不同的语义。

### 6.6 时间

时间统一使用 ISO 8601 格式，并明确时区。

服务器内部统一采用 UTC 保存时间。

### 6.7 金额和高精度数值

需要精确表达的金额或高精度数值不得依赖不安全的浮点数表达。

应明确采用十进制或字符串等可保持精度的契约类型。

## 7. 资源身份、版本与并发控制

### 7.1 资源身份

每个正式资源使用稳定 ID。

资源名称、路径和显示编号不得作为唯一身份。

### 7.2 API Version

API Version 表示接口契约版本。

例如：

`/api/v1/`

### 7.3 Asset Version

Asset Version 表示领域资产的正式版本。

API Version 和 Asset Version 不可混淆。

### 7.4 Revision

草稿修订通过 Revision 表达。

正式发布版本和不可变基线遵循 MLT-04-05。

### 7.5 并发控制

更新接口必须支持并发冲突检测。

建议使用：

- ETag。
- If-Match。
- Revision Reference。

示例：

```http
PATCH /api/v1/models/mod_123
If-Match: "revision-7"
```

版本冲突应返回明确错误，不允许静默覆盖。

### 7.6 并发错误

并发冲突可使用 HTTP 409。

需要更强条件请求语义时，也可采用 HTTP 412。

## 8. 分页、排序与过滤

### 8.1 分页

集合接口必须限制单次返回数量。

建议使用 Cursor Pagination。

### 8.2 分页参数

```text
GET /api/v1/projects?limit=20&cursor=...
```

### 8.3 分页响应

必须返回：

- limit。
- nextCursor。
- hasMore。

不要求暴露数据库内部 Offset 或游标实现细节。

### 8.4 排序

采用明确的排序字段和方向。

例如：

```text
?sort=updatedAt&order=desc
```

### 8.5 过滤

支持经过定义的过滤字段。

例如：

```text
?status=active&ownerId=user_123
```

### 8.6 查询约束

服务端必须限制：

- 最大分页大小。
- 可用排序字段。
- 可用过滤字段。
- 查询复杂度。
- 查询超时。

不得允许用户任意提交数据库表达式。

## 9. 统一错误模型

### 9.1 错误目标

错误必须让：

- 人类用户能够理解。
- UI 能够展示。
- CLI 能够处理。
- Agent 能够根据结构化信息决定下一步动作。

### 9.2 错误结构

采用统一 Problem Details 风格，并增加 Modlattice 扩展字段。

```json
{
  "type": "https://example.invalid/problems/validation-failed",
  "title": "Validation Failed",
  "status": 422,
  "detail": "The model does not satisfy the required constraints.",
  "code": "MODEL_VALIDATION_FAILED",
  "requestId": "req_123",
  "traceId": "trace_123",
  "retryable": false,
  "violations": []
}
```

以上 URL 仅为契约结构示例，不代表真实服务地址。

### 9.3 错误分类

本节是全系统错误分类（Error Category）的唯一权威定义，共十一类。API、CLI、MCP 与 Agent 适配层不得另行定义分类集合，只能在分类之下登记稳定错误代码（Error Code）。

| 分类 | 说明 |
|---|---|
| Authentication Error | 身份认证失败 |
| Authorization Error | 无权执行 |
| Validation Error | 输入或领域验证失败 |
| Conflict Error | 状态或版本冲突 |
| Compatibility Error | Schema、Prototype 或 Mapping 之间不兼容 |
| Not Found | 资源不存在或不可见 |
| Rate Limit | 请求频率或资源配额受限 |
| Dependency Error | 外部依赖失败或不可用 |
| Execution Error | 任务执行失败 |
| Protocol Error | 协议层错误，请求或响应不符合协议约定 |
| Internal Error | 服务内部异常 |

错误分类描述错误的语义性质，与 MLT-13-02 §14.4 按错误来源划分的方式属于两个正交维度：同一错误同时具有一个分类和一个来源层，不得相互替代。

每个错误必须携带稳定 Error Code。Error Code 是分类下的细化标识，采用 `SCREAMING_SNAKE_CASE`，其统一基线见 MLT-ARCH-014 §8.3。

### 9.4 HTTP 状态码

| 状态码 | 使用场景 |
|---|---|
| 200 | 查询或更新成功 |
| 201 | 资源创建成功 |
| 202 | 异步任务已接受 |
| 204 | 无响应主体的成功操作 |
| 400 | 请求格式错误 |
| 401 | 未认证 |
| 403 | 无权限 |
| 404 | 资源不存在或不可见 |
| 409 | 资源状态或并发冲突 |
| 412 | 条件请求失败 |
| 413 | 请求体过大 |
| 415 | 不支持的媒体类型 |
| 422 | 语义验证失败 |
| 429 | 请求过多 |
| 500 | 内部错误 |
| 502 | 上游服务错误 |
| 503 | 服务暂不可用 |
| 504 | 上游超时 |

### 9.5 错误处理

错误响应不能泄露：

- 数据库结构。
- Secret。
- 内部文件路径。
- 堆栈中的敏感信息。
- 其他用户或项目的数据。

### 9.6 Agent 可处理错误

对于 Agent 使用的接口，错误应明确提供：

- Error Code。
- Retryable。
- Required Action（如适用）。
- Validation Violations。
- Resource Reference（如适用）。

不能让 Agent 仅依赖自然语言错误消息判断执行结果。

## 10. 幂等性与重试

### 10.1 幂等原则

创建、生成、发布和其他可能产生副作用的请求应明确幂等策略。

### 10.2 Idempotency Key

对于支持幂等的 Command，可使用：

```http
Idempotency-Key: <unique-key>
```

### 10.3 幂等范围

幂等记录至少绑定：

- Principal。
- Organization。
- Operation。
- Idempotency Key。
- Request Fingerprint。
- Result Reference。

### 10.4 重复请求

相同幂等键和相同请求内容应返回原有执行结果或执行引用。

相同幂等键对应不同请求内容，应返回冲突。

### 10.5 重试策略

接口必须区分：

- 可安全重试。
- 条件重试。
- 不可自动重试。

非幂等操作不得因为网络超时而盲目重复执行。

## 11. 长任务与异步执行接口

### 11.1 适用范围

以下操作通常应采用异步执行：

- 大型模型验证。
- 模型转换。
- 工程生成。
- 增量演进。
- 构建。
- 集成测试。
- 安全扫描。
- 复杂 Agent Workflow。

### 11.2 创建任务

示例：

```http
POST /api/v1/projects/prj_123/generation-runs
```

响应：

```http
HTTP/1.1 202 Accepted
```

```json
{
  "data": {
    "executionId": "exec_123",
    "status": "accepted",
    "statusUrl": "/api/v1/executions/exec_123"
  }
}
```

### 11.3 执行查询

```http
GET /api/v1/executions/{executionId}
```

### 11.4 执行控制

按任务类型和权限支持：

- Pause。
- Resume。
- Cancel。
- Retry。

不支持的操作必须明确拒绝。

### 11.5 执行结果

执行状态和业务结果分离。

任务 Completed 不必然代表业务验收通过。

### 11.6 事件通知

可通过 WebSocket、Server-Sent Events 或轮询提供进度更新。

首期可先实现轮询，后续根据实时性需求扩展。

## 12. 认证与授权接口要求

### 12.1 认证

受保护 API 必须使用正式身份认证机制。

支持的认证方式由 MLT-11-02 定义。

### 12.2 授权

授权在服务端执行。

不能依赖前端隐藏按钮或 Agent 自我约束。

### 12.3 资源级权限

访问资源时必须检查：

- Organization Scope。
- Project Scope。
- Resource Scope。
- Action Permission。
- Delegation Scope（Agent 场景）。

### 12.4 Service-to-Service

服务间调用必须具有独立身份和授权凭证。

### 12.5 API Key

如果提供 API Key，应明确：

- 作用域。
- 过期时间。
- 撤销方式。
- 使用记录。
- 最小权限。

API Key 不应成为无限权限的长期凭证。

## 13. OpenAPI 与契约管理

### 13.1 契约优先

HTTP API 必须提供机器可读契约。

首期采用 OpenAPI。

### 13.2 契约内容

至少包括：

- Paths。
- Operations。
- Parameters。
- Request Schemas。
- Response Schemas。
- Error Schemas。
- Authentication。
- Authorization Requirements。
- Examples。
- Deprecation Metadata。

### 13.3 契约与实现一致性

应通过自动化测试验证实现与 OpenAPI 契约一致。

### 13.4 契约版本

每个 API 发布版本必须保留对应契约。

历史客户端应能够查阅其所依赖的契约版本。

### 13.5 SDK 生成

允许根据 OpenAPI 生成客户端 SDK。

生成 SDK 不得成为领域模型的唯一表达。

### 13.6 Schema Reuse

通用对象和错误 Schema 应复用。

但不能因为减少重复而把所有资源设计成无语义的通用 JSON 对象。

## 14. API 版本与兼容治理

### 14.1 版本策略

采用主版本路径策略：

`/api/v1/`

### 14.2 向后兼容变更

通常可接受：

- 新增可选字段。
- 新增独立资源接口。
- 新增不影响既有客户端的可选查询参数。
- 新增明确的错误代码。

### 14.3 破坏性变更

通常属于破坏性变更：

- 删除字段。
- 修改字段语义。
- 修改必填条件。
- 修改枚举值语义。
- 改变操作副作用。
- 改变认证或授权要求。
- 修改已有响应结构使客户端无法解析。

### 14.4 弃用

弃用接口应提供：

- Deprecated 标记。
- 弃用时间。
- 替代接口。
- 迁移说明。
- 计划移除版本。

### 14.5 领域版本独立

API Version 不替代 Model Schema Version、Model Version、Prototype Version 或 Tool Contract Version。

## 15. API 安全与流量治理

### 15.1 输入验证

所有输入都必须经过结构、类型、长度和领域约束验证。

### 15.2 请求限制

应设置：

- Request Body Size。
- Query Complexity。
- Pagination Limit。
- Request Timeout。
- Rate Limit。
- Concurrent Request Limit。

### 15.3 防护要求

重点防护：

- SQL Injection。
- Path Traversal。
- SSRF。
- Unauthorized Resource Access。
- Mass Assignment。
- Replay。
- Resource Exhaustion。

### 15.4 敏感信息

请求和响应不得无必要返回 Secret、访问凭证或内部敏感配置。

### 15.5 审计

对正式资产变更、审批、生成、发布和权限管理操作记录审计事件。

## 16. API 可观测性

### 16.1 请求标识

每个请求应有 Request ID。

跨服务调用应传播 Trace ID 和 Correlation ID。

### 16.2 指标

至少监控：

- Request Count。
- Request Latency。
- Error Rate。
- Rate Limit Count。
- Authentication Failure。
- Authorization Denial。
- Async Execution Duration。

### 16.3 审计与日志分离

普通应用日志不能替代正式审计记录。

审计记录必须具备独立保留和访问控制策略。

### 16.4 关联执行

API 请求创建的 Workflow、Agent Execution、Generation 和 Verification 应保留关联标识。

## 17. API 实施优先级

### P0

- API Versioning。
- Resource API。
- Command API。
- Query API。
- 统一请求响应。
- 统一错误模型。
- 认证和授权。
- 分页、过滤和排序。
- 并发控制。
- OpenAPI 契约。
- Request ID 和基础审计。

### P1

- 幂等请求。
- 异步 Execution API。
- 实时执行通知。
- SDK 生成。
- API Deprecation。
- 高级查询。
- 完整 Tracing。

### P2

- API Gateway 高级策略。
- 外部开发者门户。
- Webhook。
- 订阅式事件接口。
- 高级 API Analytics。
- 企业级流量治理。

## 18. 验收标准

| 编号 | 验收项 | 要求 |
|---|---|---|
| AC-01 | Unified Application Boundary | 所有接入方式复用正式用例 |
| AC-02 | API Versioning | API 主版本明确 |
| AC-03 | Resource Semantics | 资源接口符合领域语义 |
| AC-04 | Contract First | 提供机器可读契约 |
| AC-05 | Request Validation | 输入具有统一验证 |
| AC-06 | Response Consistency | 成功响应结构统一 |
| AC-07 | Error Consistency | 错误结构统一 |
| AC-08 | Pagination | 集合接口支持受控分页 |
| AC-09 | Concurrency | 更新接口支持并发冲突检测 |
| AC-10 | Idempotency | 副作用操作具有明确幂等策略 |
| AC-11 | Async Execution | 长任务具有执行资源和状态接口 |
| AC-12 | Authentication | 受保护 API 具备认证 |
| AC-13 | Authorization | 服务端执行资源级授权 |
| AC-14 | Compatibility | API 变更具备兼容性治理 |
| AC-15 | Observability | 请求具有关联标识和监控 |
| AC-16 | Auditability | 重要业务操作具有审计记录 |
| AC-17 | Security | API 具备输入、流量和敏感信息保护 |
| AC-18 | Client Integration | Web、CLI、MCP 可以复用业务能力 |

## 19. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-14-01-D01 | HTTP API 采用 REST 风格资源接口为主。 |
| MLT-14-01-D02 | 正式 API 采用契约优先设计。 |
| MLT-14-01-D03 | HTTP API、CLI 和 MCP 复用 Application Use Case。 |
| MLT-14-01-D04 | API 主版本采用路径版本策略。 |
| MLT-14-01-D05 | JSON 属性使用 lowerCamelCase。 |
| MLT-14-01-D06 | 资源身份与资源版本独立。 |
| MLT-14-01-D07 | 更新接口采用并发冲突检测。 |
| MLT-14-01-D08 | 集合接口采用受控分页。 |
| MLT-14-01-D09 | 使用统一 Problem Details 风格错误契约。 |
| MLT-14-01-D10 | 长时间运行操作采用异步执行接口。 |
| MLT-14-01-D11 | 副作用操作必须明确幂等和重试语义。 |
| MLT-14-01-D12 | OpenAPI 作为 HTTP API 的标准机器可读契约。 |
| MLT-14-01-D13 | API 版本与领域资产版本分别管理。 |
| MLT-14-01-D14 | 所有受保护 API 在服务端执行授权。 |
| MLT-14-01-D15 | API 请求、执行任务和正式资产变更建立追踪关联。 |
| MLT-14-01-D16 | API 破坏性变更必须经过弃用和迁移治理。 |
| MLT-14-01-D17 | 首期优先实现核心业务 API，不提前引入复杂 API Gateway 架构。 |
| MLT-14-01-D18 | API 具体实现技术服从 MLT-13 技术架构和 PoC 结果。 |

---

**规范结束**