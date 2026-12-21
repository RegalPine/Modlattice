/**
 * REST 客户端（ARCH-014 §4.4／§8）。
 *
 * - 统一前缀 `/api/v1`；成功响应解包 `{ data }`，列表端点直接返回分页结构。
 * - 失败一律抛 {@link ApiError}，保留 HTTP 状态码与稳定 `error_code`，
 *   页面据此区分「未接线（503）／无权限（401/403）／不存在（404）／冲突（409）」。
 * - 令牌只放在内存并经 `Authorization: Bearer` 发送；不写 localStorage、不打日志。
 */

import type {
  AcceptedReceipt,
  ApiResponse,
  ApprovalView,
  CoverageView,
  DecisionRequest,
  ErrorResponse,
  ExecuteRequest,
  ExecutionDetail,
  ExecutionOutcome,
  ExecutionSummary,
  GenerationDetail,
  GenerationDiff,
  GenerationPlan,
  GenerationPlanRequest,
  GenerationRunRequest,
  GenerationSummary,
  IdentityView,
  LogEntry,
  ModelDetail,
  ModelSummary,
  PaginatedResponse,
  PaginationParams,
  ProjectDetail,
  ProjectSummary,
  PrototypeDetail,
  PrototypeSummary,
  RequirementReadView,
  RevokeResult,
  SchemaDetail,
  SchemaSummary,
  SchemaValidationResult,
  SessionRequest,
  SessionView,
  TraceChainView,
  ValidateModelRequest,
  ValidateSchemaRequest,
  ValidationResult,
} from './contracts';

/** API 前缀（与 `modlattice_rest::routes` 一致）。 */
export const API_PREFIX = '/api/v1';

/** REST 调用错误：保留状态码与统一错误体，绝不降级为「空结果」。 */
export class ApiError extends Error {
  readonly status: number;
  readonly body: ErrorResponse | null;

  constructor(status: number, body: ErrorResponse | null, fallbackMessage: string) {
    super(body?.message ?? fallbackMessage);
    this.name = 'ApiError';
    this.status = status;
    this.body = body;
  }

  /** 稳定错误码（缺失时为 `UNKNOWN`）。 */
  get errorCode(): string {
    return this.body?.error_code ?? 'UNKNOWN';
  }

  /** 端点未接线／依赖不可用（503）：不得当作空数据展示。 */
  get isUnavailable(): boolean {
    return this.status === 503;
  }

  get isUnauthorized(): boolean {
    return this.status === 401;
  }

  get isForbidden(): boolean {
    return this.status === 403;
  }

  get isNotFound(): boolean {
    return this.status === 404;
  }

  get isConflict(): boolean {
    return this.status === 409;
  }
}

/** 请求选项。 */
export interface RequestOptions {
  query?: Record<string, string | number | boolean | undefined>;
  body?: unknown;
  headers?: Record<string, string>;
  signal?: AbortSignal;
}

function buildQuery(query: RequestOptions['query']): string {
  if (!query) return '';
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(query)) {
    if (value === undefined) continue;
    params.append(key, String(value));
  }
  const text = params.toString();
  return text ? `?${text}` : '';
}

/** 分页参数 → 查询串字段。 */
export function paginationQuery(params: PaginationParams = {}): RequestOptions['query'] {
  return {
    page: params.page,
    page_size: params.page_size,
    sort_by: params.sort_by,
    sort_order: params.sort_order,
  };
}

/** REST 客户端。 */
export class ApiClient {
  private baseUrl: string;
  private token: string | null;

  constructor(baseUrl: string, token: string | null = null) {
    this.baseUrl = baseUrl.replace(/\/+$/, '');
    this.token = token;
  }

  /** 当前基地址。 */
  get base(): string {
    return this.baseUrl;
  }

  setBaseUrl(baseUrl: string): void {
    this.baseUrl = baseUrl.replace(/\/+$/, '');
  }

  setToken(token: string | null): void {
    this.token = token;
  }

  private async request<T>(method: string, path: string, options: RequestOptions = {}): Promise<T> {
    const url = `${this.baseUrl}${API_PREFIX}${path}${buildQuery(options.query)}`;
    const headers: Record<string, string> = { Accept: 'application/json', ...options.headers };
    if (options.body !== undefined) headers['Content-Type'] = 'application/json';
    if (this.token) headers.Authorization = `Bearer ${this.token}`;

    const init: RequestInit = { method, headers };
    if (options.body !== undefined) init.body = JSON.stringify(options.body);
    if (options.signal) init.signal = options.signal;

    const response = await fetch(url, init);
    const text = await response.text();
    let parsed: unknown = null;
    if (text.length > 0) {
      try {
        parsed = JSON.parse(text);
      } catch {
        parsed = null;
      }
    }

    if (!response.ok) {
      const errorBody =
        parsed && typeof parsed === 'object' && 'error_code' in parsed
          ? (parsed as ErrorResponse)
          : null;
      throw new ApiError(response.status, errorBody, `HTTP ${response.status} ${method} ${path}`);
    }
    return parsed as T;
  }

  /** 调用并解包 `{ data }`。 */
  private async data<T>(method: string, path: string, options: RequestOptions = {}): Promise<T> {
    const body = await this.request<ApiResponse<T>>(method, path, options);
    return body.data;
  }

  // ── 认证域 ──
  createSession(request: SessionRequest): Promise<SessionView> {
    return this.data<SessionView>('POST', '/auth/sessions', { body: request });
  }

  verify(): Promise<IdentityView> {
    return this.data<IdentityView>('GET', '/auth/verify');
  }

  revoke(sessionId: string): Promise<RevokeResult> {
    return this.data<RevokeResult>('DELETE', `/auth/sessions/${encodeURIComponent(sessionId)}`);
  }

  // ── 执行域 ──
  submitExecution(request: ExecuteRequest, identity?: Record<string, string>): Promise<AcceptedReceipt> {
    return this.data<AcceptedReceipt>('POST', '/executions', { body: request, headers: identity });
  }

  getExecution(id: string): Promise<ExecutionDetail> {
    return this.data<ExecutionDetail>('GET', `/executions/${encodeURIComponent(id)}`);
  }

  cancelExecution(id: string): Promise<ExecutionDetail> {
    return this.data<ExecutionDetail>('POST', `/executions/${encodeURIComponent(id)}/cancel`);
  }

  listExecutions(params: PaginationParams & { capability_id?: string; status?: string } = {}): Promise<
    PaginatedResponse<ExecutionSummary>
  > {
    return this.request<PaginatedResponse<ExecutionSummary>>('GET', '/executions', {
      query: { ...paginationQuery(params), capability_id: params.capability_id, status: params.status },
    });
  }

  /**
   * 读取一次执行的日志事实（分页）。
   *
   * 后端只投影真实落库的执行记录列与证据条目，不合成时间戳或消息文本；
   * 执行不存在回 404，不当成「无日志」返回空数组。
   */
  getExecutionLogs(id: string, params: PaginationParams = {}): Promise<PaginatedResponse<LogEntry>> {
    return this.request<PaginatedResponse<LogEntry>>(
      'GET',
      `/executions/${encodeURIComponent(id)}/logs`,
      { query: paginationQuery(params) },
    );
  }

  // ── 需求域 ──
  createRequirement(spec: unknown, idempotencyKey?: string): Promise<ExecutionOutcome> {
    return this.data<ExecutionOutcome>('POST', '/requirements/models', {
      body: spec,
      headers: idempotencyKey ? { 'idempotency-key': idempotencyKey } : undefined,
    });
  }

  readRequirement(modelId: string): Promise<RequirementReadView> {
    return this.data<RequirementReadView>('GET', `/requirements/models/${encodeURIComponent(modelId)}`);
  }

  importSource(source: unknown, idempotencyKey?: string): Promise<ExecutionOutcome> {
    return this.data<ExecutionOutcome>('POST', '/requirements/sources', {
      body: source,
      headers: idempotencyKey ? { 'idempotency-key': idempotencyKey } : undefined,
    });
  }

  // ── 基线域 ──
  createModelBaseline(body: unknown, idempotencyKey?: string): Promise<ExecutionOutcome> {
    return this.data<ExecutionOutcome>('POST', '/baselines/model', {
      body,
      headers: idempotencyKey ? { 'idempotency-key': idempotencyKey } : undefined,
    });
  }

  freezeRequirementBaseline(body: unknown, idempotencyKey?: string): Promise<ExecutionOutcome> {
    return this.data<ExecutionOutcome>('POST', '/baselines/requirement', {
      body,
      headers: idempotencyKey ? { 'idempotency-key': idempotencyKey } : undefined,
    });
  }

  // ── 项目域 ──
  listProjects(params: PaginationParams = {}): Promise<PaginatedResponse<ProjectSummary>> {
    return this.request<PaginatedResponse<ProjectSummary>>('GET', '/projects', {
      query: paginationQuery(params),
    });
  }

  getProject(id: string): Promise<ProjectDetail> {
    return this.data<ProjectDetail>('GET', `/projects/${encodeURIComponent(id)}`);
  }

  syncProject(id: string): Promise<unknown> {
    return this.data<unknown>('POST', `/projects/${encodeURIComponent(id)}/sync`);
  }

  // ── 模型域 ──
  listModels(params: PaginationParams & { schema_type?: string } = {}): Promise<
    PaginatedResponse<ModelSummary>
  > {
    return this.request<PaginatedResponse<ModelSummary>>('GET', '/models', {
      query: { ...paginationQuery(params), schema_type: params.schema_type },
    });
  }

  getModel(id: string): Promise<ModelDetail> {
    return this.data<ModelDetail>('GET', `/models/${encodeURIComponent(id)}`);
  }

  validateModel(id: string, request: ValidateModelRequest): Promise<ValidationResult> {
    return this.data<ValidationResult>('POST', `/models/${encodeURIComponent(id)}/validate`, {
      body: request,
    });
  }

  getModelBaseline(id: string): Promise<unknown> {
    return this.data<unknown>('GET', `/models/${encodeURIComponent(id)}/baseline`);
  }

  // ── Schema 域 ──
  /**
   * 列出 Schema。
   *
   * `category`（即模型类型键）必填：注册表只有 `find_by_model_type` 一种分页
   * 查询形状，不给条件就等于读整个目录，后端因此回 400。
   */
  listSchemas(
    params: PaginationParams & { category?: string } = {},
  ): Promise<PaginatedResponse<SchemaSummary>> {
    return this.request<PaginatedResponse<SchemaSummary>>('GET', '/schemas', {
      query: { ...paginationQuery(params), category: params.category },
    });
  }

  getSchema(id: string): Promise<SchemaDetail> {
    return this.data<SchemaDetail>('GET', `/schemas/${encodeURIComponent(id)}`);
  }

  validateSchema(id: string, request: ValidateSchemaRequest): Promise<SchemaValidationResult> {
    return this.data<SchemaValidationResult>('POST', `/schemas/${encodeURIComponent(id)}/validate`, {
      body: request,
    });
  }

  // ── Prototype 域 ──
  /**
   * 列出 Prototype。
   *
   * 不开放 `platform` 过滤参数：定义聚合无平台列，后端对 `?platform=` 显式回 400，
   * 客户端因此不构造该参数（静默丢弃会让调用方以为已经筛过）。
   */
  listPrototypes(params: PaginationParams = {}): Promise<
    PaginatedResponse<PrototypeSummary>
  > {
    return this.request<PaginatedResponse<PrototypeSummary>>('GET', '/prototypes', {
      query: paginationQuery(params),
    });
  }

  getPrototype(id: string): Promise<PrototypeDetail> {
    return this.data<PrototypeDetail>('GET', `/prototypes/${encodeURIComponent(id)}`);
  }

  validatePrototype(id: string): Promise<unknown> {
    return this.data<unknown>('POST', `/prototypes/${encodeURIComponent(id)}/validate`);
  }

  // ── 生成域 ──
  /**
   * 列出生成记录。
   *
   * `project_id` 必填：生成记录不按项目检索就会跨过项目边界读整表（单库无
   * 数据库层作用域兜底），后端因此回 400。
   */
  listGenerations(
    params: PaginationParams & { project_id?: string } = {},
  ): Promise<PaginatedResponse<GenerationSummary>> {
    return this.request<PaginatedResponse<GenerationSummary>>('GET', '/generations', {
      query: { ...paginationQuery(params), project_id: params.project_id },
    });
  }

  planGeneration(request: GenerationPlanRequest): Promise<GenerationPlan> {
    return this.data<GenerationPlan>('POST', '/generations/plan', { body: request });
  }

  runGeneration(request: GenerationRunRequest): Promise<unknown> {
    return this.data<unknown>('POST', '/generations/run', { body: request });
  }

  getGeneration(id: string): Promise<GenerationDetail> {
    return this.data<GenerationDetail>('GET', `/generations/${encodeURIComponent(id)}`);
  }

  getGenerationDiff(id: string): Promise<GenerationDiff> {
    return this.data<GenerationDiff>('GET', `/generations/${encodeURIComponent(id)}/diff`);
  }

  // ── 追溯域 ──
  traceRequirement(
    requirementRef: string,
    scope: { tenant?: string; project?: string; max_depth?: number } = {},
  ): Promise<TraceChainView> {
    return this.data<TraceChainView>('GET', `/traces/${encodeURIComponent(requirementRef)}`, {
      query: { tenant: scope.tenant, project: scope.project, max_depth: scope.max_depth },
    });
  }

  coverage(scope: { tenant?: string; project?: string } = {}): Promise<CoverageView> {
    return this.data<CoverageView>('GET', '/traces/coverage', {
      query: { tenant: scope.tenant, project: scope.project },
    });
  }

  // ── 审批域 ──
  listApprovals(principal: string): Promise<ApprovalView[]> {
    return this.data<ApprovalView[]>('GET', '/approvals', { query: { principal } });
  }

  decideApproval(approvalId: string, request: DecisionRequest): Promise<ApprovalView> {
    return this.data<ApprovalView>('POST', `/approvals/${encodeURIComponent(approvalId)}/decision`, {
      body: request,
    });
  }
}
