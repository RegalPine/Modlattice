/**
 * REST 契约类型（ARCH-014 §4.4／§8）。
 *
 * 字段与 `modlattice-rest` 的控制器视图逐字段对齐（`/api/v1` 前缀下的
 * `ApiResponse<T>` / `PaginatedResponse<T>` / `ErrorResponse`）。任何字段变更必须
 * 同步 Rust 侧视图，不得在前端另造平行词表。
 */

/** 统一成功响应包装（`error_handler::ApiResponse`）。 */
export interface ApiResponse<T> {
  data: T;
}

/** 统一错误响应（`adapter_common::error_response::ErrorResponse`）。 */
export interface ErrorResponse {
  error_code: string;
  message: string;
  context?: string[];
  details?: unknown;
  execution_id?: string;
  correlation_id?: string;
  retryable?: boolean;
}

/** 分页查询参数（`pagination::PaginationParams`）。 */
export interface PaginationParams {
  page?: number;
  page_size?: number;
  sort_by?: string;
  sort_order?: 'asc' | 'desc';
}

/**
 * 分页元数据。
 *
 * `total_count`/`total_pages` 可空：`null` 表示后端数据源未提供真实计数，
 * 协议层不推算（见 `pagination::PaginationMeta::unknown_total`）。UI 须区分
 * 「共 N 条」与「总数未知」，不得把 `null` 渲染成 0 —— 那是伪造计数。
 */
export interface PaginationMeta {
  page: number;
  page_size: number;
  total_count: number | null;
  total_pages: number | null;
  has_next: boolean;
  has_prev: boolean;
}

/** 分页响应包装。 */
export interface PaginatedResponse<T> {
  items: T[];
  pagination: PaginationMeta;
}

// ── 认证域 ────────────────────────────────────────────────────────────────

/** 会话签发请求（主体字段来自已认证宿主入口）。 */
export interface SessionRequest {
  principal_id: string;
  actor_id: string;
  tenant: string;
  roles: string[];
  ttl_secs: number;
}

/** 会话签发结果：一次性明文令牌，仅本次返回。 */
export interface SessionView {
  session_id: string;
  token: string;
  expires_at: string;
}

/** 校验后的可信身份。 */
export interface IdentityView {
  principal_id: string;
  actor_id: string;
  tenant: string;
  roles: string[];
  session_id: string;
}

/** 撤销结果。 */
export interface RevokeResult {
  session_id: string;
  revoked: boolean;
}

// ── 执行域（十一态，权威源 MLT-ARCH-014 §8.1）──────────────────────────────

/** 执行状态：统一 11 态。 */
export type ExecutionStatus =
  | 'ACCEPTED'
  | 'PENDING'
  | 'AUTHORIZED'
  | 'REJECTED'
  | 'RUNNING'
  | 'CANCEL_REQUESTED'
  | 'CANCELLED'
  | 'TIMED_OUT'
  | 'NEEDS_RECOVERY'
  | 'SUCCEEDED'
  | 'FAILED';

/** 终态集合（不可再迁移）。 */
export const TERMINAL_EXECUTION_STATUSES: readonly ExecutionStatus[] = [
  'SUCCEEDED',
  'FAILED',
  'CANCELLED',
  'REJECTED',
  'TIMED_OUT',
];

/** 是否终态。 */
export function isTerminalStatus(status: string): boolean {
  return (TERMINAL_EXECUTION_STATUSES as readonly string[]).includes(status);
}

/** 执行摘要。 */
export interface ExecutionSummary {
  id: string;
  capability_id: string;
  capability_version: string;
  status: string;
}

/** 执行详情（与 CLI／MCP 逐字段一致）。 */
export interface ExecutionDetail {
  execution_id: string;
  status: string;
  capability_id: string;
  capability_version: string;
  correlation_id: string;
  parent_execution_id: string | null;
  input_digest: string | null;
  output_digest: string | null;
  error_code: string | null;
}

/** 能力调用请求体。 */
export interface ExecuteRequest {
  capability_id: string;
  capability_version?: string;
  input: unknown;
  idempotency_key?: string;
}

/** 异步受理回执（202）。 */
export interface AcceptedReceipt {
  execution_id: string;
  status: string;
  capability_id: string;
  input_digest: string;
  location: string;
}

/** 日志条目。 */
export interface LogEntry {
  timestamp: string;
  level: string;
  message: string;
}

/** 业务结论（执行状态之外的工程语义）。 */
export type BusinessOutcome = 'PASSED' | 'FAILED' | 'PARTIAL' | 'NOT_EXECUTED' | 'NOT_APPLICABLE';

/** 同步能力执行结论的中立投影。 */
export interface ExecutionOutcome {
  execution_id: string;
  capability_id: string;
  capability_version: string;
  status: string;
  business_outcome: BusinessOutcome;
  output: unknown | null;
  output_digest: string | null;
  reused: boolean;
  error_code: string | null;
}

// ── 需求域 ────────────────────────────────────────────────────────────────

/** 需求资产回读视图（真实落库载荷 + 修订身份）。 */
export interface RequirementReadView {
  model_id: string;
  revision_id: string;
  spec: unknown;
}

// ── 项目域 ────────────────────────────────────────────────────────────────

export interface ProjectSummary {
  id: string;
  name: string;
  description: string | null;
  created_at: string;
  updated_at: string;
}

/** 项目详情（只投影 `ProjectRecord` 与其关联工作区里真实存在的列）。 */
export interface ProjectDetail {
  id: string;
  name: string;
  description: string | null;
  created_at: string;
  updated_at: string;
  /** 生命周期状态词表文本。 */
  lifecycle_status: string;
  /** 主模型身份，未绑定为 null。 */
  primary_model_id: string | null;
  /** 当前活跃基线，未冻结为 null。 */
  active_baseline_id: string | null;
  /** 工作区根目录，无工作区记录为 null（不填占位路径）。 */
  root_path: string | null;
}

// ── 模型域 ────────────────────────────────────────────────────────────────

/**
 * 模型摘要。
 *
 * 无 `version` 字段：仓储侧只有 `current_revision`（RevisionId 指针）与
 * `revision_count`（真实 JOIN 计数）。把 RevisionId 当版本号展示会误导调用方
 * 以为模型有 SemVer 语义，故两个真实字段分开给出。
 */
export interface ModelSummary {
  id: string;
  name: string;
  /** 模型类型键。 */
  model_type: string;
  schema_id: string;
  /** 生命周期状态（DRAFT／…／ARCHIVED）。 */
  status: string;
  /** 当前修订身份，无已提交修订为 null。 */
  current_revision_id: string | null;
  revision_count: number;
  created_at: string;
  updated_at: string;
}

export interface ModelDetail extends ModelSummary {
  content: unknown;
  validation_status: string;
  validation_result: unknown | null;
}

export interface ValidateModelRequest {
  content?: unknown;
  strict?: boolean;
}

export interface ValidationDiagnostic {
  severity: string;
  message: string;
  path: string | null;
}

export interface ValidationResult {
  valid: boolean;
  diagnostics: ValidationDiagnostic[];
  execution_id: string | null;
}

// ── Schema 域 ─────────────────────────────────────────────────────────────

/**
 * Schema 摘要（列表投影）。
 *
 * 注册表 `schemas` 表没有独立显示名列，故此处不给 `name`；显示名在详情视图里。
 */
export interface SchemaSummary {
  id: string;
  version: string;
  /** 绑定的模型类型键。 */
  category: string;
  status: string;
  /** 定义内容摘要（完整性凭据）。 */
  content_digest: string;
  created_at: string;
}

/**
 * Schema 详情。
 *
 * 与 [`SchemaSummary`] 不同形：详情来自 `SchemaDefinition` 聚合，有真实的
 * `metadata.name`/`description`，但没有列表才有的 `content_digest`/`created_at`。
 */
export interface SchemaDetail {
  id: string;
  name: string;
  version: string;
  category: string;
  status: string;
  description: string | null;
  definition: unknown;
}

export interface ValidateSchemaRequest {
  content: unknown;
}

export interface SchemaValidationResult {
  valid: boolean;
  errors: string[];
}

// ── Prototype 域 ──────────────────────────────────────────────────────────

/**
 * Prototype 摘要。
 *
 * 定义聚合上没有 `platform` 列（平台属版本记录的 Package 属性），故投影真实
 * 的 `category`；`GET /prototypes?platform=…` 会被后端显式拒 400，不静默忽略。
 */
export interface PrototypeSummary {
  id: string;
  name: string;
  /** 主分类。 */
  category: string;
  /** 最新版本，无发布版本时空串。 */
  version: string;
  status: string;
  created_at: string;
}

/** Prototype 版本条目（真实 `prototype_versions` 行投影）。 */
export interface PrototypeVersion {
  version: string;
  manifest_ref: string;
  /** Package 内容哈希（SHA-256）。 */
  package_hash: string;
  release_status: string;
  published_at: string | null;
}

/** Prototype 详情（摘要 + 版本行）。 */
export interface PrototypeDetail extends PrototypeSummary {
  description: string;
  updated_at: string;
  tags: string[];
  versions: PrototypeVersion[];
}

// ── 生成域 ────────────────────────────────────────────────────────────────

export interface GenerationSummary {
  id: string;
  project_id: string;
  /** 结果状态（SUCCEEDED／FAILED，来自真实落库的 success 位）。 */
  status: string;
  created_at: string;
}

/** 生成记录详情（补齐真实产物路径与失败原因）。 */
export interface GenerationDetail extends GenerationSummary {
  plan_hash: string;
  written_paths: string[];
  skipped_paths: string[];
  errors: string[];
  /** JSONL 主记录指针（DB 仅是索引）。 */
  journal_ref: string | null;
}

/** 生成差异（`GET /generations/{id}/diff`）。 */
export interface GenerationDiff {
  generation_id: string;
  plan_hash: string;
  files: GenerationFileEntry[];
  errors: string[];
}

export interface GenerationPlanRequest {
  project_id: string;
  prototype_id: string;
  options?: unknown;
}

export interface GenerationFileEntry {
  path: string;
  action: string;
}

export interface GenerationGuard {
  name: string;
  passed: boolean;
  message: string;
}

export interface GenerationPlan {
  plan_id: string;
  files: GenerationFileEntry[];
  guards: GenerationGuard[];
}

export interface GenerationRunRequest {
  plan_id: string;
  idempotency_key?: string;
}

// ── 追溯域 ────────────────────────────────────────────────────────────────

export interface TraceNode {
  reference: string;
  kind: string;
}

export interface TraceEdge {
  from: string;
  to: string;
  relation: string;
}

export interface TraceChainView {
  origin: string;
  nodes: TraceNode[];
  edges: TraceEdge[];
  complete: boolean;
  completeness: string;
}

export interface CoverageView {
  traced: number;
  total: number;
  ratio: number;
  untraced: string[];
}

// ── 审批域 ────────────────────────────────────────────────────────────────

/** 审批决定类型（SCREAMING_SNAKE_CASE）。 */
export type ApprovalDecisionKind = 'APPROVED' | 'REJECTED';

export interface ApprovalView {
  approval_id: string;
  operation: string;
  target_resource: string;
  input_digest: string;
  status: string;
  decided_by: string | null;
}

export interface DecisionRequest {
  decision: ApprovalDecisionKind;
  principal: string;
}
