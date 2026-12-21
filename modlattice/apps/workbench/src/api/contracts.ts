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

/** 分页元数据。 */
export interface PaginationMeta {
  page: number;
  page_size: number;
  total_count: number;
  total_pages: number;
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

export interface ProjectDetail extends ProjectSummary {
  root_path: string;
  model_count: number;
  schema_count: number;
}

// ── 模型域 ────────────────────────────────────────────────────────────────

export interface ModelSummary {
  id: string;
  name: string;
  schema_id: string;
  version: string;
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

export interface SchemaSummary {
  id: string;
  name: string;
  version: string;
  category: string;
  status: string;
  created_at: string;
}

export interface SchemaDetail extends SchemaSummary {
  definition: unknown;
  description: string | null;
}

export interface ValidateSchemaRequest {
  content: unknown;
}

export interface SchemaValidationResult {
  valid: boolean;
  errors: string[];
}

// ── Prototype 域 ──────────────────────────────────────────────────────────

export interface PrototypeSummary {
  id: string;
  name: string;
  version: string;
  platform: string;
  status: string;
  created_at: string;
}

export interface PrototypeDetail extends PrototypeSummary {
  description: string | null;
  metadata: unknown;
}

// ── 生成域 ────────────────────────────────────────────────────────────────

export interface GenerationSummary {
  id: string;
  project_id: string;
  status: string;
  created_at: string;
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
