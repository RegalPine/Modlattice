/**
 * 监控页（PageType::Monitor）。
 *
 * - 执行列表：`GET /api/v1/executions`（Local 未装配时回 503，本页如实显示）；
 * - 按执行 ID：真实状态轮询 + `GET /api/v1/executions/{id}/logs`
 *   （受控进程日志属后续批次，未装配时同样如实显示）。
 */

import { useState } from 'react';

import { useSession } from '../auth/SessionProvider';
import { ExecutionPoller } from '../components/ExecutionPoller';
import { PageState } from '../components/PageState';
import { useResource } from '../hooks/useResource';
import type { PageProps } from './pageProps';

/** 监控页。 */
export function Monitor({ query }: PageProps) {
  const { client } = useSession();
  const [executionId, setExecutionId] = useState(query.get('execution') ?? '');
  const [submitted, setSubmitted] = useState(query.get('execution') ?? '');
  const list = useResource(
    () => client.listExecutions({ page: 1, page_size: 20 }),
    [client],
  );

  return (
    <>
      <section className="card" aria-labelledby="monitor-list-title">
        <h2 id="monitor-list-title">执行列表</h2>
        <p className="muted">端点：GET /api/v1/executions</p>

        <PageState state={list.state} detail={list.detail ?? undefined} />

        {list.data && list.data.items.length > 0 ? (
          <table className="table">
            <thead>
              <tr>
                <th>执行 ID</th>
                <th>能力</th>
                <th>版本</th>
                <th>状态</th>
              </tr>
            </thead>
            <tbody>
              {list.data.items.map((item) => (
                <tr key={item.id}>
                  <td>{item.id}</td>
                  <td>{item.capability_id}</td>
                  <td>{item.capability_version}</td>
                  <td>{item.status}</td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : null}

        <button className="button" type="button" onClick={list.reload}>
          重新加载
        </button>
      </section>

      <section className="card" aria-labelledby="monitor-detail-title">
        <h2 id="monitor-detail-title">按执行 ID 监控</h2>
        <div className="row">
          <input
            className="input"
            style={{ maxWidth: '320px' }}
            value={executionId}
            onChange={(event) => setExecutionId(event.target.value)}
            placeholder="execution id"
            aria-label="执行 ID"
          />
          <button
            className="button"
            type="button"
            onClick={() => setSubmitted(executionId.trim())}
            disabled={executionId.trim().length === 0}
          >
            开始监控
          </button>
        </div>

        {submitted ? (
          <>
            <h3>状态</h3>
            <ExecutionPoller executionId={submitted} />
            <h3>日志</h3>
            <ExecutionLogs executionId={submitted} />
          </>
        ) : (
          <p className="muted">输入执行 ID 后回读真实状态与日志。</p>
        )}
      </section>
    </>
  );
}

function ExecutionLogs({ executionId }: { executionId: string }) {
  const { client } = useSession();
  const logs = useResource(() => client.getExecutionLogs(executionId), [client, executionId]);
  const page = logs.data?.items ?? [];

  return (
    <>
      <PageState state={logs.state} detail={logs.detail ?? undefined} />
      {page.length > 0 ? (
        <table className="table">
          <thead>
            <tr>
              <th>时间</th>
              <th>级别</th>
              <th>消息</th>
            </tr>
          </thead>
          <tbody>
            {page.map((entry, index) => (
              <tr key={`${entry.timestamp}-${index}`}>
                <td>{entry.timestamp}</td>
                <td>{entry.level}</td>
                <td>{entry.message}</td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : null}
      {/* 后端只给 has_next（日志条数不来自 COUNT），不拿本页长度冒充总数。 */}
      {logs.data?.pagination.has_next ? (
        <p className="muted">还有更多日志未展示（默认只读首页）。</p>
      ) : null}
      <button className="button" type="button" onClick={logs.reload}>
        重新读取日志
      </button>
    </>
  );
}
