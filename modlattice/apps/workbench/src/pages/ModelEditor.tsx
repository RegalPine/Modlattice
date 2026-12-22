/**
 * 编辑页（PageType::Editor）。
 *
 * - `/requirements/analysis`：两个经**三协议共享的同步能力执行入口**的真实写侧动作：
 *   ① 来源导入 `POST /api/v1/requirements/sources`（`requirement.source.import`），
 *   ② 创建 Requirement Model `POST /api/v1/requirements/models`；提交后均显示真实 `ExecutionOutcome`。
 *   需求模型默认模板是 Rust 侧 `RequirementSpec`（十二段最小合法规格）的 JSON 投影，
 *   `identity.requirementId` 留空时由前端生成小写连字符 UUID（服务端严格口径）。
 * - `/projects/new`：宿主**没有**项目创建端点（无 `POST /api/v1/projects`），
 *   本页如实说明，不提供伪造提交。
 */

import { useState, type FormEvent } from 'react';

import { useSession } from '../auth/SessionProvider';
import { ExecutionStatus } from '../components/ExecutionStatus';
import { PageState, type PageStateKind } from '../components/PageState';
import { ApiError } from '../api/client';
import { newEntityId } from '../api/ids';
import type { ExecutionOutcome } from '../api/contracts';
import { toHash } from '../routes';
import type { PageProps } from './pageProps';

/** 最小合法 RequirementSpec（Rust `RequirementSpec` 的 JSON 投影，字段名 camelCase）。 */
const REQUIREMENT_TEMPLATE = {
  identity: { requirementId: '', revision: 1, status: 'IMPORTED' },
  category: 'FUNCTIONAL',
  statement: {
    name: '查询订单',
    statement: '系统应允许客户按订单号查询订单状态',
  },
  actors: [{ kind: 'HUMAN_USER', label: '客户', reference: null }],
  behavior: { actorLabel: '客户', target: '订单', action: '查询' },
  acceptanceCriteria: [
    {
      id: 'ac-1',
      statement: '查询响应可观察',
      verificationMethod: 'TEST',
      expectedResult: 'P95 ≤ 500ms',
      priority: 'MAJOR',
      status: 'NOT_EVALUATED',
    },
  ],
  traceability: { sourceReferences: ['doc-001#s2'] },
};

/** 来源导入默认请求（`requirement.source.import` 的 MARKDOWN 形态：按标题切分）。
 * `sourceId` 留空由服务端生成；文本含二级标题以确保解析出可定位的原始需求条目。 */
const SOURCE_TEMPLATE = {
  sourceKind: 'MARKDOWN',
  sourceId: '',
  text:
    '# 订单相关需求\n\n## 订单查询\n系统应允许客户按订单号查询订单状态。\n\n## 订单取消\n系统应允许客户在发货前取消订单。',
};

/** 提交阶段（页面状态的子集）。 */
type Phase = Extract<PageStateKind, 'ready' | 'editing' | 'saving' | 'success' | 'failed'>;

/** 编辑页。 */
export function ModelEditor({ path }: PageProps) {
  if (path === '/projects/new') return <ProjectCreateNotice />;
  return (
    <>
      <SourceImportPanel />
      <RequirementEditor />
    </>
  );
}

/** 项目创建：宿主无此端点，如实说明。 */
function ProjectCreateNotice() {
  return (
    <section className="card" aria-labelledby="project-create-title">
      <h2 id="project-create-title">创建项目</h2>
      <PageState
        state="read_only"
        detail="宿主未提供项目创建端点（无 POST /api/v1/projects）；本页不做伪造提交"
      />
      <p className="muted">
        项目当前只能由宿主侧装配产生；等端点接线后本页才会开放表单。
      </p>
    </section>
  );
}

function RequirementEditor() {
  const { client } = useSession();
  const [text, setText] = useState(() => JSON.stringify(REQUIREMENT_TEMPLATE, null, 2));
  const [idempotencyKey, setIdempotencyKey] = useState('');
  const [phase, setPhase] = useState<Phase>('ready');
  const [error, setError] = useState<string | null>(null);
  const [outcome, setOutcome] = useState<ExecutionOutcome | null>(null);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setError(null);
    setOutcome(null);

    let parsed: unknown;
    try {
      parsed = JSON.parse(text);
    } catch (err) {
      setPhase('failed');
      setError(`请求体不是合法 JSON：${String(err)}`);
      return;
    }

    const spec = withRequirementId(parsed);
    if (spec === null) {
      setPhase('failed');
      setError('请求体必须是 RequirementSpec 对象');
      return;
    }

    setPhase('saving');
    try {
      const result = await client.createRequirement(spec, idempotencyKey.trim() || undefined);
      setOutcome(result);
      setPhase(result.status === 'SUCCEEDED' ? 'success' : 'failed');
      if (result.status !== 'SUCCEEDED') {
        setError(`能力执行未成功：${result.status}`);
      }
    } catch (err) {
      setPhase('failed');
      setError(err instanceof ApiError ? `${err.status} ${err.errorCode}: ${err.message}` : String(err));
    }
  };

  const modelId = outcome ? readModelId(outcome.output) : null;

  return (
    <section className="card" aria-labelledby="requirement-editor-title">
      <h2 id="requirement-editor-title">需求建模（创建 Requirement Model）</h2>
      <p className="muted">
        端点：POST /api/v1/requirements/models（经共享能力执行入口真实写库）· 幂等键可选
      </p>

      <PageState state={phase} detail={error ?? undefined} />

      <form onSubmit={submit}>
        <div className="field">
          <label htmlFor="requirement-spec">RequirementSpec（JSON）</label>
          <textarea
            id="requirement-spec"
            className="textarea"
            rows={18}
            value={text}
            onChange={(event) => {
              setText(event.target.value);
              setPhase('editing');
            }}
          />
        </div>
        <div className="field">
          <label htmlFor="idempotency-key">幂等键（idempotency-key，可选）</label>
          <input
            id="idempotency-key"
            className="input"
            value={idempotencyKey}
            onChange={(event) => setIdempotencyKey(event.target.value)}
            placeholder="留空则由服务端生成一次性键"
          />
        </div>
        <div className="row">
          <button className="button" type="submit" disabled={phase === 'saving'}>
            {phase === 'saving' ? '提交中…' : '创建需求模型'}
          </button>
          <button
            className="button"
            type="button"
            onClick={() => {
              setText(JSON.stringify(REQUIREMENT_TEMPLATE, null, 2));
              setPhase('ready');
              setError(null);
              setOutcome(null);
            }}
          >
            重置模板
          </button>
        </div>
      </form>

      {outcome ? (
        <>
          <h3>执行结论（真实回执）</h3>
          <table className="table">
            <tbody>
              <tr>
                <th>执行 ID</th>
                <td data-testid="outcome-execution-id">{outcome.execution_id}</td>
              </tr>
              <tr>
                <th>能力</th>
                <td>
                  {outcome.capability_id} @ {outcome.capability_version}
                </td>
              </tr>
              <tr>
                <th>执行状态</th>
                <td>
                  <ExecutionStatus status={outcome.status} errorCode={outcome.error_code} />
                </td>
              </tr>
              <tr>
                <th>业务结论</th>
                <td>{outcome.business_outcome}</td>
              </tr>
              <tr>
                <th>输出摘要</th>
                <td>{outcome.output_digest ?? '—'}</td>
              </tr>
              <tr>
                <th>是否复用</th>
                <td>{outcome.reused ? '是' : '否'}</td>
              </tr>
            </tbody>
          </table>
          {modelId ? (
            <p>
              <a href={toHash(`/requirements/${encodeURIComponent(modelId)}`)} data-testid="readback-link">
                回读落库资产 {modelId}
              </a>
            </p>
          ) : null}
          <h3>能力输出</h3>
          <pre className="code">{JSON.stringify(outcome.output, null, 2)}</pre>
        </>
      ) : null}
    </section>
  );
}

/** 来源导入（B11 §1 主流程第一段）：经共享能力执行入口 `POST /requirements/sources` 真实写库。 */
function SourceImportPanel() {
  const { client } = useSession();
  const [text, setText] = useState(() => JSON.stringify(SOURCE_TEMPLATE, null, 2));
  const [idempotencyKey, setIdempotencyKey] = useState('');
  const [phase, setPhase] = useState<Phase>('ready');
  const [error, setError] = useState<string | null>(null);
  const [outcome, setOutcome] = useState<ExecutionOutcome | null>(null);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setError(null);
    setOutcome(null);

    let parsed: unknown;
    try {
      parsed = JSON.parse(text);
    } catch (err) {
      setPhase('failed');
      setError(`请求体不是合法 JSON：${String(err)}`);
      return;
    }

    setPhase('saving');
    try {
      const result = await client.importSource(
        withoutBlankSourceId(parsed),
        idempotencyKey.trim() || undefined,
      );
      setOutcome(result);
      setPhase(result.status === 'SUCCEEDED' ? 'success' : 'failed');
      if (result.status !== 'SUCCEEDED') {
        setError(`能力执行未成功：${result.status}`);
      }
    } catch (err) {
      setPhase('failed');
      setError(err instanceof ApiError ? `${err.status} ${err.errorCode}: ${err.message}` : String(err));
    }
  };

  return (
    <section className="card" aria-labelledby="source-import-title">
      <h2 id="source-import-title">来源导入（导入文档为原始需求）</h2>
      <p className="muted">
        端点：POST /api/v1/requirements/sources（经共享能力执行入口真实写库）· 幂等键可选
      </p>

      <PageState state={phase} detail={error ?? undefined} />

      <form onSubmit={submit}>
        <div className="field">
          <label htmlFor="requirement-source">SourceImportRequest（JSON）</label>
          <textarea
            id="requirement-source"
            className="textarea"
            rows={12}
            value={text}
            onChange={(event) => {
              setText(event.target.value);
              setPhase('editing');
            }}
          />
        </div>
        <div className="field">
          <label htmlFor="source-idempotency-key">幂等键（idempotency-key，可选）</label>
          <input
            id="source-idempotency-key"
            className="input"
            value={idempotencyKey}
            onChange={(event) => setIdempotencyKey(event.target.value)}
            placeholder="留空则由服务端生成一次性键"
          />
        </div>
        <div className="row">
          <button className="button" type="submit" disabled={phase === 'saving'}>
            {phase === 'saving' ? '提交中…' : '导入需求来源'}
          </button>
          <button
            className="button"
            type="button"
            onClick={() => {
              setText(JSON.stringify(SOURCE_TEMPLATE, null, 2));
              setPhase('ready');
              setError(null);
              setOutcome(null);
            }}
          >
            重置来源模板
          </button>
        </div>
      </form>

      {outcome ? (
        <>
          <h3>来源导入回执（真实）</h3>
          <table className="table">
            <tbody>
              <tr>
                <th>执行 ID</th>
                <td data-testid="source-execution-id">{outcome.execution_id}</td>
              </tr>
              <tr>
                <th>能力</th>
                <td>
                  {outcome.capability_id} @ {outcome.capability_version}
                </td>
              </tr>
              <tr>
                <th>执行状态</th>
                <td>
                  <ExecutionStatus status={outcome.status} errorCode={outcome.error_code} />
                </td>
              </tr>
              <tr>
                <th>业务结论</th>
                <td>{outcome.business_outcome}</td>
              </tr>
            </tbody>
          </table>
          <h3>解析出的原始需求</h3>
          <pre className="code">{JSON.stringify(outcome.output, null, 2)}</pre>
        </>
      ) : null}
    </section>
  );
}

/** 非对象→null；否则删除空白 `sourceId`（留空交服务端生成，避免空名写入被拒） */
function withoutBlankSourceId(source: unknown): unknown {
  if (source === null || typeof source !== 'object' || Array.isArray(source)) return source;
  const record = source as Record<string, unknown>;
  const current = record.sourceId;
  if (typeof current === 'string' && current.trim().length === 0) {
    const rest = { ...record };
    delete rest.sourceId;
    return rest;
  }
  return record;
}

/** 补齐 `identity.requirementId`（留空时生成新身份）；非对象返回 null。 */
function withRequirementId(spec: unknown): unknown | null {
  if (spec === null || typeof spec !== 'object' || Array.isArray(spec)) return null;
  const record = spec as Record<string, unknown>;
  const identity = record.identity;
  const identityRecord =
    identity !== null && typeof identity === 'object' && !Array.isArray(identity)
      ? (identity as Record<string, unknown>)
      : {};
  const current = identityRecord.requirementId;
  if (typeof current === 'string' && current.trim().length > 0) return record;
  return { ...record, identity: { ...identityRecord, requirementId: newEntityId() } };
}

/** 从能力输出取真实 modelId。 */
function readModelId(output: unknown): string | null {
  if (output === null || typeof output !== 'object') return null;
  const value = (output as Record<string, unknown>).modelId;
  return typeof value === 'string' && value.length > 0 ? value : null;
}
