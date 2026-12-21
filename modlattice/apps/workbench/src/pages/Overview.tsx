/**
 * 总览页（PageType::Overview）。
 *
 * 只展示真实回读的数据：需求覆盖率（`GET /api/v1/traces/coverage`，服务端真算）与
 * 按执行 ID 回读的执行详情（`GET /api/v1/executions/{id}`）。列表端点未接线时如实显示，
 * 不以空面板冒充「没有数据」。
 */

import { useState } from 'react';

import { useSession } from '../auth/SessionProvider';
import { ExecutionStatus } from '../components/ExecutionStatus';
import { PageState } from '../components/PageState';
import { useResource } from '../hooks/useResource';
import type { ExecutionDetail } from '../api/contracts';
import type { PageProps } from './pageProps';

/** 总览页。 */
export function Overview({ query }: PageProps) {
  const { client, identity, baseUrl } = useSession();
  const tenant = query.get('tenant') ?? identity?.tenant ?? 'local';
  const project = query.get('project') ?? 'default';
  const [executionId, setExecutionId] = useState(query.get('execution') ?? '');
  const [submittedId, setSubmittedId] = useState(query.get('execution') ?? '');

  const coverage = useResource(
    (signal) => client.coverage({ tenant, project }),
    [client, tenant, project],
  );

  const execution = useResource<ExecutionDetail | null>(
    async (signal) => (submittedId ? client.getExecution(submittedId) : null),
    [client, submittedId],
  );

  return (
    <section className="card" aria-labelledby="overview-title">
      <h2 id="overview-title">总览</h2>
      <p className="muted">
        宿主：{baseUrl} · 租户：{tenant} · 项目：{project}
      </p>

      <h3>需求覆盖率</h3>
      <PageState state={coverage.state} detail={coverage.detail ?? undefined} />
      {coverage.data ? (
        <table className="table">
          <tbody>
            <tr>
              <th>已追踪 / 有效需求</th>
              <td>
                {coverage.data.traced} / {coverage.data.total}
              </td>
            </tr>
            <tr>
              <th>覆盖率</th>
              <td>{(coverage.data.ratio * 100).toFixed(1)}%</td>
            </tr>
            <tr>
              <th>未追踪引用</th>
              <td>{coverage.data.untraced.length > 0 ? coverage.data.untraced.join('、') : '—'}</td>
            </tr>
          </tbody>
        </table>
      ) : null}
      <button className="button" type="button" onClick={coverage.reload}>
        重新计算
      </button>

      <h3>按执行 ID 回读</h3>
      <div className="row">
        <input
          className="input"
          style={{ maxWidth: '320px' }}
          value={executionId}
          onChange={(e) => setExecutionId(e.target.value)}
          placeholder="execution id"
          aria-label="执行 ID"
        />
        <button className="button" type="button" onClick={() => setSubmittedId(executionId.trim())}>
          查询
        </button>
      </div>
      {submittedId ? (
        <>
          <PageState state={execution.state} detail={execution.detail ?? undefined} />
          {execution.data ? (
            <table className="table">
              <tbody>
                <tr>
                  <th>执行 ID</th>
                  <td>{execution.data.execution_id}</td>
                </tr>
                <tr>
                  <th>状态</th>
                  <td>
                    <ExecutionStatus
                      status={execution.data.status}
                      errorCode={execution.data.error_code}
                    />
                  </td>
                </tr>
                <tr>
                  <th>能力</th>
                  <td>
                    {execution.data.capability_id} @ {execution.data.capability_version}
                  </td>
                </tr>
                <tr>
                  <th>输入／输出摘要</th>
                  <td>
                    {execution.data.input_digest ?? '—'} / {execution.data.output_digest ?? '—'}
                  </td>
                </tr>
              </tbody>
            </table>
          ) : null}
        </>
      ) : (
        <p className="muted">输入执行 ID 后回读真实执行记录（不接受伪造的「最近执行」列表）。</p>
      )}
    </section>
  );
}
