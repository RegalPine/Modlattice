/**
 * 执行页（PageType::Execution）。
 *
 * - 能力执行受理：`POST /api/v1/executions`（202 + 真实回执），随后按执行 ID 轮询真实状态；
 *   身份头（`x-tenant`／`x-actor-id`／`x-workspace-id`／`x-correlation-id`）取自已校验会话。
 * - 生成计划：`POST /api/v1/generations/plan`；端点未装配时宿主回 503，本页如实显示。
 */

import { useState, type FormEvent } from 'react';

import { useSession } from '../auth/SessionProvider';
import { ExecutionPoller } from '../components/ExecutionPoller';
import { PageState, type PageStateKind } from '../components/PageState';
import { ApiError } from '../api/client';
import { newEntityId } from '../api/ids';
import type { AcceptedReceipt, GenerationPlan } from '../api/contracts';
import type { PageProps } from './pageProps';

/** 提交阶段（页面状态的子集）。 */
type Phase = Extract<
  PageStateKind,
  'ready' | 'editing' | 'saving' | 'executing' | 'success' | 'failed'
>;

function describe(err: unknown): string {
  return err instanceof ApiError ? `${err.status} ${err.errorCode}: ${err.message}` : String(err);
}

/** 执行页。 */
export function ExecutionPage({ query }: PageProps) {
  const { client, identity } = useSession();

  const [capabilityId, setCapabilityId] = useState('requirement.model.create');
  const [capabilityVersion, setCapabilityVersion] = useState('1.0.0');
  const [inputText, setInputText] = useState('{}');
  const [idempotencyKey, setIdempotencyKey] = useState('');
  const [phase, setPhase] = useState<Phase>('ready');
  const [error, setError] = useState<string | null>(null);
  const [receipt, setReceipt] = useState<AcceptedReceipt | null>(null);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setError(null);
    setReceipt(null);

    let input: unknown;
    try {
      input = JSON.parse(inputText);
    } catch (err) {
      setPhase('failed');
      setError(`输入不是合法 JSON：${String(err)}`);
      return;
    }

    const headers: Record<string, string> = {
      'x-workspace-id': query.get('workspace') ?? 'local-workspace',
      'x-correlation-id': newEntityId(),
    };
    if (identity) {
      headers['x-tenant'] = identity.tenant;
      headers['x-actor-id'] = identity.actor_id;
    }

    setPhase('saving');
    try {
      const accepted = await client.submitExecution(
        {
          capability_id: capabilityId.trim(),
          capability_version: capabilityVersion.trim() || undefined,
          input,
          idempotency_key: idempotencyKey.trim() || undefined,
        },
        headers,
      );
      setReceipt(accepted);
      setPhase('executing');
    } catch (err) {
      setPhase('failed');
      setError(describe(err));
    }
  };

  return (
    <>
      <section className="card" aria-labelledby="execution-title">
        <h2 id="execution-title">能力执行受理</h2>
        <p className="muted">端点：POST /api/v1/executions（202 受理）→ GET /api/v1/executions/&#123;id&#125;</p>

        <PageState state={phase} detail={error ?? undefined} />

        <form onSubmit={submit}>
          <div className="field">
            <label htmlFor="capability-id">能力 ID</label>
            <input
              id="capability-id"
              className="input"
              value={capabilityId}
              onChange={(event) => setCapabilityId(event.target.value)}
              required
            />
          </div>
          <div className="field">
            <label htmlFor="capability-version">能力版本</label>
            <input
              id="capability-version"
              className="input"
              value={capabilityVersion}
              onChange={(event) => setCapabilityVersion(event.target.value)}
            />
          </div>
          <div className="field">
            <label htmlFor="execution-input">输入（JSON）</label>
            <textarea
              id="execution-input"
              className="textarea"
              rows={8}
              value={inputText}
              onChange={(event) => {
                setInputText(event.target.value);
                setPhase('editing');
              }}
            />
          </div>
          <div className="field">
            <label htmlFor="execution-idempotency-key">幂等键（可选）</label>
            <input
              id="execution-idempotency-key"
              className="input"
              value={idempotencyKey}
              onChange={(event) => setIdempotencyKey(event.target.value)}
              placeholder="留空则由受理侧生成"
            />
          </div>
          <button className="button" type="submit" disabled={phase === 'saving'}>
            {phase === 'saving' ? '受理中…' : '提交执行'}
          </button>
        </form>

        {receipt ? (
          <>
            <h3>受理回执（真实）</h3>
            <table className="table">
              <tbody>
                <tr>
                  <th>执行 ID</th>
                  <td data-testid="receipt-execution-id">{receipt.execution_id}</td>
                </tr>
                <tr>
                  <th>受理态</th>
                  <td>{receipt.status}</td>
                </tr>
                <tr>
                  <th>能力</th>
                  <td>{receipt.capability_id}</td>
                </tr>
                <tr>
                  <th>输入摘要</th>
                  <td>{receipt.input_digest}</td>
                </tr>
                <tr>
                  <th>轮询地址</th>
                  <td>{receipt.location}</td>
                </tr>
              </tbody>
            </table>

            <h3>执行状态</h3>
            <ExecutionPoller executionId={receipt.execution_id} />
          </>
        ) : null}
      </section>

      <GenerationPlanCard />
    </>
  );
}

function GenerationPlanCard() {
  const { client } = useSession();
  const [projectId, setProjectId] = useState('');
  const [prototypeId, setPrototypeId] = useState('');
  const [phase, setPhase] = useState<Phase>('ready');
  const [error, setError] = useState<string | null>(null);
  const [plan, setPlan] = useState<GenerationPlan | null>(null);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setError(null);
    setPlan(null);
    setPhase('saving');
    try {
      const result = await client.planGeneration({
        project_id: projectId.trim(),
        prototype_id: prototypeId.trim(),
      });
      setPlan(result);
      setPhase('success');
    } catch (err) {
      setPhase('failed');
      setError(describe(err));
    }
  };

  return (
    <section className="card" aria-labelledby="generation-plan-title">
      <h2 id="generation-plan-title">工程生成计划</h2>
      <p className="muted">端点：POST /api/v1/generations/plan</p>

      <PageState state={phase} detail={error ?? undefined} />

      <form onSubmit={submit}>
        <div className="field">
          <label htmlFor="plan-project-id">项目 ID</label>
          <input
            id="plan-project-id"
            className="input"
            value={projectId}
            onChange={(event) => setProjectId(event.target.value)}
            required
          />
        </div>
        <div className="field">
          <label htmlFor="plan-prototype-id">原型 ID</label>
          <input
            id="plan-prototype-id"
            className="input"
            value={prototypeId}
            onChange={(event) => setPrototypeId(event.target.value)}
            required
          />
        </div>
        <button className="button" type="submit" disabled={phase === 'saving'}>
          {phase === 'saving' ? '规划中…' : '生成计划'}
        </button>
      </form>

      {plan ? (
        <>
          <p className="muted">计划 ID：{plan.plan_id}</p>
          <h3>文件（{plan.files.length}）</h3>
          <table className="table">
            <thead>
              <tr>
                <th>路径</th>
                <th>动作</th>
              </tr>
            </thead>
            <tbody>
              {plan.files.map((file) => (
                <tr key={`${file.action}:${file.path}`}>
                  <td>{file.path}</td>
                  <td>{file.action}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <h3>门禁（{plan.guards.length}）</h3>
          <table className="table">
            <thead>
              <tr>
                <th>门禁</th>
                <th>结果</th>
                <th>说明</th>
              </tr>
            </thead>
            <tbody>
              {plan.guards.map((guard) => (
                <tr key={guard.name}>
                  <td>{guard.name}</td>
                  <td>{guard.passed ? '通过' : '未通过'}</td>
                  <td>{guard.message}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      ) : null}
    </section>
  );
}
