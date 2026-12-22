# MLT-MODEL-POC-18：形式化验证性能、规模与资源治理技术规范

**文档编号**：MLT-MODEL-POC-18  
**所属体系**：Modlattice / MLT-MODEL-POC  
**文档类型**：技术验证规范  
**版本**：1.0  
**优先级**：P1  
**状态**：设计待实施

---

## 1. 建设目标与范围

### 1.1 建设背景

Modlattice 的形式化验证体系需要同时处理：

- 多种建模语言；
- 大规模模型资产；
- 跨模型语义映射；
- FSIR 生成；
- 大量 Proof Obligations；
- Lean 4 定理证明；
- SMT 约束求解；
- TLA+ 状态空间检查；
- 增量验证；
- 证据采集和归档。

这些任务的资源特征不同。

| 技术组件 | 主要资源压力 |
|---|---|
| UML Adapter | XML 解析、对象数量、关系索引 |
| BPMN Adapter | 流程图分析、路径和行为状态 |
| C4 Adapter | 架构关系图和依赖分析 |
| Mapping Engine | 规则匹配、关系转换 |
| FSIR | 语义对象和约束规模 |
| Lean 4 | 类型检查、证明搜索、依赖构建 |
| SMT | 约束复杂度和求解空间 |
| TLA+ | 状态空间和状态转换数量 |
| Evidence Engine | 文件存储、哈希计算、归档 |

如果没有统一的资源治理体系，可能出现：

- 单个验证任务长期占用资源；
- TLA+ 状态空间迅速膨胀；
- SMT 求解任务无法结束；
- Lean 证明依赖导致构建时间增长；
- Agent 无限制发起重复验证；
- 多任务竞争造成系统整体响应下降；
- 证据存储快速增长。

### 1.2 建设目标

1. 建立统一性能指标体系；
2. 定义模型规模基准；
3. 建立各后端独立资源预算；
4. 建立验证任务调度；
5. 建立超时、取消和资源隔离；
6. 建立并发与队列治理；
7. 建立成本和容量评估；
8. 建立性能回归测试；
9. 建立增量验证与全量验证的资源策略；
10. 为本地版和服务端版提供统一治理接口。

### 1.3 设计原则

- Resource Limits Are Mandatory；
- Backend Resource Profiles Are Independent；
- No Unbounded Execution；
- Scheduling Must Be Fair；
- Timeout Is Not Proof Failure；
- Performance Must Be Measured；
- Optimization Must Preserve Semantics；
- Resource Exhaustion Must Be Auditable。

---

## 2. 性能治理总体架构

### 2.1 组件划分

```text
Verification Request
        |
        v
Verification Planner
        |
        v
Resource Estimator
        |
        v
Resource Policy Engine
        |
        v
Verification Scheduler
        |
        +---------------------+
        |          |          |
        v          v          v
      Lean       SMT        TLA+
    Executor   Executor   Executor
        |          |          |
        +----------+----------+
                   |
                   v
          Resource Monitor
                   |
                   v
          Execution Controller
                   |
                   v
          Evidence Collector
                   |
                   v
          Performance Metrics
```

### 2.2 核心组件

| 组件 | 职责 |
|---|---|
| Resource Estimator | 估算任务资源需求 |
| Resource Policy Engine | 应用资源政策 |
| Verification Scheduler | 调度验证任务 |
| Backend Executor | 执行具体后端任务 |
| Resource Monitor | 监控实际资源 |
| Execution Controller | 超时、取消、终止和回收 |
| Cost Analyzer | 计算任务资源成本 |
| Performance Registry | 保存性能基线 |

### 2.3 治理边界

Resource Governance 负责：

- 资源预算；
- 调度；
- 并发；
- 超时；
- 取消；
- 资源回收；
- 运行指标。

它不负责：

- 改写业务约束；
- 修改形式化性质；
- 删除证明义务；
- 通过降低验证强度制造成功；
- 替代形式化结果裁决。

---

## 3. 统一性能指标

### 3.1 执行指标

每个验证任务记录：

- Queue Duration；
- Initialization Duration；
- Execution Duration；
- Total Duration；
- CPU Time；
- Peak Memory；
- Memory Average；
- Disk Read Bytes；
- Disk Write Bytes；
- Network Bytes；
- Process Count；
- Exit Status。

### 3.2 验证规模指标

| 指标 | 说明 |
|---|---|
| Model Count | 模型数量 |
| Element Count | 元素数量 |
| Relationship Count | 关系数量 |
| Mapping Rule Count | 映射规则数量 |
| FSIR Entity Count | FSIR 对象数量 |
| Constraint Count | 约束数量 |
| Obligation Count | 证明义务数量 |
| State Variable Count | TLA+ 状态变量数量 |
| Transition Count | 状态转换数量 |
| Dependency Depth | 依赖深度 |

### 3.3 质量指标

性能优化必须同时记录：

- Verification Result；
- Semantic Coverage；
- Mapping Fidelity；
- Proof Coverage；
- Evidence Completeness；
- Reproducibility Level。

性能提升不能以降低语义覆盖率或证明可信性为代价。

### 3.4 统计要求

性能报告至少提供：

- P50；
- P90；
- P95；
- P99（样本量足够时）；
- 最小值；
- 最大值；
- 样本数。

不能只使用平均值评价性能。

---

## 4. 模型规模基准

### 4.1 规模分级

以下为 PoC 测试规模建议，不是生产容量承诺。

| 等级 | 模型元素数量 | 关系数量 | 用途 |
|---|---:|---:|---|
| S0 | 100 | 200 | 单元测试 |
| S1 | 1,000 | 3,000 | 小型工程 |
| S2 | 10,000 | 30,000 | 中型工程 |
| S3 | 50,000 | 150,000 | 大型工程 |
| S4 | 100,000 | 300,000 | 压力测试 |

### 4.2 多模型规模

需要分别记录：

- UML 模型规模；
- BPMN 流程规模；
- C4 架构规模；
- SysML 需求和结构规模；
- ArchiMate 架构元素规模。

不同语言的元素数量不代表相同计算成本。

例如，一个 BPMN 模型中的并行分支，可能比同等数量的普通 UML 类关系产生更高的行为分析成本。

### 4.3 规模组合

测试应包含：

1. 单模型；
2. 多模型；
3. 高连接度模型；
4. 深层嵌套模型；
5. 高并发流程模型；
6. 大量约束模型；
7. 高依赖深度模型。

---

## 5. Lean 4 资源治理

### 5.1 主要性能指标

- Module Build Duration；
- Type Checking Duration；
- Theorem Count；
- Dependency Count；
- Import Depth；
- Proof Term Size；
- Peak Memory；
- Build Cache Hit Rate。

### 5.2 优化方向

1. 按领域拆分 Lean Module；
2. 避免不必要的全局 Import；
3. 降低无关定义依赖；
4. 复用已经验证的定义；
5. 分离基础定义与业务定理；
6. 控制证明项复杂度；
7. 利用 Lake 构建缓存；
8. 对高成本定理进行独立调度。

### 5.3 证明任务分级

- L0：类型检查；
- L1：简单定义性质；
- L2：结构性定理；
- L3：复杂归纳证明；
- L4：大型依赖和联合定理。

分级仅用于资源规划，不代表证明可信等级。

### 5.4 超时策略

Lean 超时应产生：

- 执行状态 TIMEOUT；
- 原始错误和日志；
- 已完成的构建信息；
- 资源消耗；
- 证明义务状态 UNKNOWN 或 INCONCLUSIVE（根据实际情况）。

不得将 TIMEOUT 自动解释为 DISPROVED。

---

## 6. SMT 资源治理

### 6.1 主要性能指标

- Assertion Count；
- Variable Count；
- Theory Count；
- Quantifier Count；
- Solver Duration；
- Memory Consumption；
- SAT/UNSAT/UNKNOWN Distribution；
- Unsat Core Size；
- Model Size。

### 6.2 复杂度因素

需要重点关注：

- 非线性算术；
- 量词；
- 数组理论；
- 字符串理论；
- 位向量；
- 复杂布尔组合；
- 多理论组合；
- 大型约束集合。

实际求解复杂度不能简单由变量或约束数量推导。

### 6.3 资源策略

- 限制单任务执行时间；
- 限制最大内存；
- 限制求解器进程；
- 对不同理论使用不同资源配置；
- 支持取消；
- 保存完整输入；
- 保存求解器版本和配置。

### 6.4 求解器调度

根据约束特征选择后端和策略。

Z3、cvc5 等后端可以作为不同求解策略使用，但不得通过多个求解器投票替代结果可信性评估。

---

## 7. TLA+ 状态空间治理

### 7.1 主要性能指标

- State Count；
- Distinct State Count；
- Transition Count；
- State Exploration Rate；
- Queue Size；
- TLC Duration；
- Peak Memory；
- Worker Count；
- Depth Reached；
- Disk Spill。

### 7.2 状态空间爆炸

TLA+ 状态空间规模可能随着变量域、并发组件和状态组合快速增长。

不能仅依赖简单的状态变量数量估算状态空间。

### 7.3 优化策略

1. 缩小与目标性质无关的状态变量；
2. 评估常量域规模；
3. 使用适用的对称性约简；
4. 采用分层模型检查；
5. 对性质进行合理分解；
6. 分析不必要的状态表示；
7. 使用受控抽象；
8. 对有限范围和完整性作出明确区分。

### 7.4 抽象安全要求

任何状态空间约简必须记录：

- 约简规则；
- 适用性质；
- 语义假设；
- 状态空间覆盖范围；
- 可能遗漏的行为；
- 约简有效性依据。

不能因为缩小状态空间后模型检查通过，就声称原模型全部性质成立。

---

## 8. 统一资源预算

### 8.1 Resource Budget

```text
ResourceBudget
├── BudgetId
├── ExecutionId
├── CpuQuota
├── MemoryLimit
├── DiskLimit
├── NetworkPolicy
├── ProcessLimit
├── WallClockTimeout
├── CpuTimeLimit
├── Priority
├── CancellationPolicy
└── BudgetStatus
```

### 8.2 预算类型

- DEFAULT；
- INTERACTIVE；
- STANDARD；
- EXTENDED；
- BATCH；
- ADMINISTRATIVE。

### 8.3 初始资源配置建议

以下数值仅用于 PoC 起始测试，实际值必须通过目标运行环境测量确定。

| 任务类型 | CPU 并发 | 内存上限 | 超时建议 |
|---|---:|---:|---:|
| Lean 基础证明 | 1 | 2 GiB | 60 秒 |
| Lean 复杂证明 | 2 | 4 GiB | 300 秒 |
| SMT 常规约束 | 1 | 2 GiB | 60 秒 |
| SMT 复杂约束 | 2 | 4 GiB | 300 秒 |
| TLA+ 小规模检查 | 2 | 4 GiB | 120 秒 |
| TLA+ 大规模检查 | 4 | 8 GiB | 600 秒 |

实际资源上限还应受到机器总容量、租户配额和安全策略约束。上述配置不是每个任务都可以同时占用的固定资源。

### 8.4 预算申请

Agent 不得通过反复调用接口无限提高资源预算。

提高预算需要：

1. 提交任务资源分析；
2. 说明现有任务为何超限；
3. 生成资源升级请求；
4. 经过授权；
5. 创建新的执行记录。

---

## 9. 任务调度与并发控制

### 9.1 调度策略

首期建议：

- 有界任务队列；
- 优先级调度；
- 后端独立并发池；
- 租户配额；
- 任务超时；
- 取消和资源回收。

### 9.2 优先级

- P0：交互式关键验证；
- P1：普通工程验证；
- P2：批量验证；
- P3：后台性能分析和历史重跑。

优先级必须受到公平性限制，防止低优先级任务永久饥饿。

### 9.3 并发限制

必须分别控制：

- Lean 并发；
- SMT 并发；
- TLA+ 并发；
- Adapter 并发；
- FSIR 生成并发；
- 证据归档并发。

### 9.4 任务隔离

不可信模型和后端输入必须在受控执行环境中处理。

至少限制：

- CPU；
- 内存；
- 文件系统；
- 进程；
- 网络；
- 执行时间。

不得让一个验证任务直接影响宿主系统稳定性。

---

## 10. 超时、取消与恢复

### 10.1 终止原因

- WALL_CLOCK_TIMEOUT；
- CPU_LIMIT_EXCEEDED；
- MEMORY_LIMIT_EXCEEDED；
- DISK_LIMIT_EXCEEDED；
- USER_CANCELLED；
- POLICY_CANCELLED；
- BACKEND_FAILURE。

### 10.2 取消流程

```text
Running Execution
       |
       v
Cancellation Request
       |
       v
Stop Scheduling New Work
       |
       v
Signal Backend Process
       |
       v
Graceful Shutdown
       |
       +--> Successful
       |
       +--> Forced Termination
       |
       v
Collect Partial Evidence
       |
       v
Release Resources
       |
       v
Persist Execution Status
```

### 10.3 部分证据

即使任务超时，也可以保留：

- 输入文件；
- 部分日志；
- 已完成模块；
- 已完成证明义务；
- 已完成状态探索；
- 资源消耗。

部分证据不能自动提升为完整验证证据。

### 10.4 重试

只对适合重试的瞬时异常进行自动重试。

例如：

- 临时存储故障；
- 短暂进程启动失败；
- 可恢复的基础设施异常。

对于确定性反例、语义错误和固定输入下重复出现的证明失败，不应盲目重试。

---

## 11. 成本与容量分析

### 11.1 成本指标

- CPU Core Seconds；
- Memory GB Seconds；
- Storage Bytes；
- Storage Growth Rate；
- Execution Count；
- Backend Utilization；
- Queue Wait Time；
- Cost Per Verified Obligation。

### 11.2 成本模型

可采用：

\[
C =
w_c T_c +
w_m T_m +
w_s S +
w_e N_e
\]

其中：

- \(T_c\)：CPU 消耗；
- \(T_m\)：内存资源时间；
- \(S\)：存储占用；
- \(N_e\)：执行次数；
- \(w_c,w_m,w_s,w_e\)：根据实际部署环境确定的成本权重。

这是资源分析模型，不代表实际云服务价格。

### 11.3 容量规划

本地版重点关注：

- 单机资源限制；
- SQLite 读写；
- 本地进程管理；
- 文件系统增长；
- 用户交互响应。

服务端版重点关注：

- 多租户隔离；
- 工作队列；
- 后端执行集群；
- 容量弹性；
- 任务公平性；
- 存储生命周期。

### 11.4 证据存储治理

建议：

- 原始证据不可覆盖；
- 内容寻址去重；
- 大文件分块；
- 元数据与文件分离；
- 支持归档和导出；
- 受保留策略约束的归档管理。

历史证据的清理必须服从审计、合规和保留政策，不能为节省存储而静默删除。

---

## 12. 增量验证与性能优化

### 12.1 优化优先级

1. 避免无关重复计算；
2. 使用可靠依赖图；
3. 增量生成 FSIR；
4. 增量更新 Proof Obligation；
5. 合法复用证明缓存；
6. 后端任务并行；
7. 控制状态空间；
8. 优化执行环境。

### 12.2 缓存要求

缓存必须绑定：

- 输入内容哈希；
- Model Baseline；
- Mapping Version；
- FSIR Version；
- Assumption；
- Property；
- Backend Version；
- Backend Configuration；
- Trust Policy。

缓存命中不代表产生新的独立验证证据。

### 12.3 性能优化安全边界

不允许通过以下方式制造性能提升：

- 删除验证性质；
- 放宽业务约束；
- 降低模型语义覆盖；
- 省略关键假设；
- 缩小状态空间但不披露；
- 忽略失败任务；
- 把超时当作成功。

---

## 13. TaskFlow 性能实验

### 13.1 测试数据集

准备：

- 100 Elements；
- 1,000 Elements；
- 10,000 Elements；
- 50,000 Elements；
- 100,000 Elements。

每个规模需要生成不同类型的模型组合。

### 13.2 实验项目

| 实验 | 目标 |
|---|---|
| P01 | UML 解析性能 |
| P02 | BPMN 流程分析性能 |
| P03 | C4 关系图性能 |
| P04 | Mapping 性能 |
| P05 | FSIR 生成性能 |
| P06 | Lean 类型检查与证明 |
| P07 | SMT 约束求解 |
| P08 | TLA+ 状态空间探索 |
| P09 | 增量验证效率 |
| P10 | 多后端并发调度 |
| P11 | 证据采集和归档 |
| P12 | 资源超限与恢复 |

### 13.3 实验记录

每次实验记录：

- 硬件配置；
- 操作系统；
- 工具版本；
- 输入规模；
- 执行参数；
- 资源预算；
- 实际资源；
- 验证结果；
- 错误和超时；
- 证据完整性；
- 重复实验次数。

### 13.4 性能验收

性能目标必须在实际 PoC 测量后确定。

禁止在没有基准数据时宣称：

- 支持某个生产级模型规模；
- 支持某个并发任务数量；
- 能够在固定时间内完成全部证明；
- 具备确定的吞吐能力。

---

## 14. Rust 模块建议

```text
crates/
├── resource-core/
├── resource-budget/
├── resource-estimator/
├── resource-policy/
├── verification-scheduler/
├── backend-executor/
├── execution-controller/
├── resource-monitor/
├── concurrency-manager/
├── timeout-manager/
├── cancellation-manager/
├── performance-metrics/
├── cost-analyzer/
└── capacity-planner/
```

### 14.1 核心接口示意

```rust
trait ResourceEstimator {
    fn estimate(
        &self,
        task: VerificationTask,
    ) -> Result<ResourceEstimate>;
}

trait ResourcePolicy {
    fn authorize(
        &self,
        estimate: ResourceEstimate,
        budget: ResourceBudget,
    ) -> Result<ResourceDecision>;
}

trait ExecutionController {
    fn cancel(
        &self,
        execution_id: ExecutionId,
    ) -> Result<CancellationResult>;
}
```

接口设计应保持后端无关，具体资源监控能力由不同执行适配器实现。

---

## 15. 测试与验收

### 15.1 P0

- 统一资源预算；
- Lean 独立资源限制；
- SMT 独立资源限制；
- TLA+ 独立资源限制；
- 执行超时；
- 用户取消；
- 资源回收；
- 执行日志采集；
- 资源指标采集；
- 任务队列；
- 有界并发；
- 资源超限测试。

### 15.2 P1

- 资源自动估算；
- 动态调度；
- 多租户配额；
- 增量缓存；
- 复杂后端并发；
- 性能回归；
- 成本分析；
- 容量预测。

### 15.3 P2

- 自适应资源分配；
- 历史执行数据驱动的调度；
- 大规模验证集群；
- 高可用任务调度；
- 跨节点资源优化。

### 15.4 验收标准

1. 所有正式验证任务具有明确资源预算；
2. 所有后端均有独立资源限制；
3. 任务超时能够终止并释放资源；
4. 用户取消能够生成完整执行记录；
5. 资源超限不会导致宿主系统失控；
6. 超时不会被解释为命题错误；
7. 部分证据不会冒充完整证据；
8. 性能指标可采集和分析；
9. 增量优化不改变语义；
10. 性能基准能够重复执行。

---

## 16. ADR 候选

| ADR | 决策主题 | 候选方向 |
|---|---|---|
| ADR-MODEL-POC-131 | 资源治理 | 统一 Resource Budget |
| ADR-MODEL-POC-132 | 后端资源隔离 | 独立资源池 |
| ADR-MODEL-POC-133 | 任务调度 | 有界优先级队列 |
| ADR-MODEL-POC-134 | 超时语义 | Timeout 与失败分离 |
| ADR-MODEL-POC-135 | 任务取消 | 受控取消和资源回收 |
| ADR-MODEL-POC-136 | TLA+ 规模 | 状态空间治理 |
| ADR-MODEL-POC-137 | Lean 性能 | 模块化和构建缓存 |
| ADR-MODEL-POC-138 | SMT 性能 | 理论感知资源策略 |
| ADR-MODEL-POC-139 | 性能基准 | 标准化实验数据集 |
| ADR-MODEL-POC-140 | 证据存储 | 内容寻址和生命周期治理 |

以上为 ADR 候选，正式登记前需核对现有注册表。

---

## 17. 交付物

1. Resource Governance Architecture；
2. Resource Budget Schema；
3. Resource Policy Engine；
4. Verification Scheduler；
5. Backend Execution Controller；
6. Resource Monitor；
7. Performance Metrics Registry；
8. Cost Analyzer；
9. Model Scale Dataset；
10. Lean Benchmark；
11. SMT Benchmark；
12. TLA+ Benchmark；
13. Incremental Verification Benchmark；
14. Performance Baseline Report。

---

## 18. 结论

MLT-MODEL-POC-18 建立 Modlattice 形式化验证的性能、规模与资源治理机制。

核心链路：

**Verification Task → Resource Estimation → Budget Authorization → Scheduling → Isolated Execution → Monitoring → Result Collection → Performance Evidence**

必须坚持：

- 资源预算是验证任务的强制属性；
- Lean、SMT、TLA+ 需要不同资源策略；
- 超时不等于命题为假；
- 资源优化不得改变形式化语义；
- 增量验证必须保持结果正确性；
- 性能指标必须由真实实验产生；
- 不能用未经测量的性能目标替代技术验证。

**文档状态：设计待实施，尚未形成实际性能基准和容量验证结果。**