/**
 * 执行状态轮询组件（真实回读 + 由服务端裁决的取消）。
 *
 * 状态迁移一律由宿主裁决：前端只做「非终态时轮询」与「可取消时提供按钮」，
 * 取消经 `POST /api/v1/executions/{id}/cancel` 提交，不在浏览器侧复制状态机。
 */

import { useEffect, useState } from 'react';

import { useSession } from '../auth/SessionProvider';
import { ExecutionStatus, isCancellable } from './ExecutionStatus';
import { PageState } from './PageState';
import { useResource } from '../hooks/useResource';
import { ApiError } from '../api/client';
import { isTerminalStatus } from '../api/contracts';

export interface ExecutionPollerProps {
  /** 执行 ID。 */
  executionId: string;
  /** 轮询间隔（毫秒）；`0` 表示不自动轮询。 */
  intervalMs?: number;
  /** 是否显示取消按钮。 */
  showCancel?: boolean;
}

/** 轮询并展示单个执行的真实状态。 */
export function ExecutionPoller({
  executionId,
  intervalMs = 2000,
  showCancel = true,
}: ExecutionPollerProps) {
  const { client } = useSession();
  const detail = useResource(() => client.getExecution(executionId), [client, executionId]);
  const [cancelling, setCancelling] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);

  const status = detail.data?.status;
  const polling = intervalMs > 0 && status !== undefined && !isTerminalStatus(status);
  const { reload } = detail;

  useEffect(() => {
    if (!polling) return;
    const timer = setInterval(() => reload(), intervalMs);
    return () => clearInterval(timer);
  }, [polling, intervalMs, reload]);

  const cancel = async () => {
    setCancelling(true);
    setActionError(null);
    try {
      await client.cancelExecution(executionId);
      reload();
    } catch (err) {
      setActionError(
        err instanceof ApiError ? `${err.status} ${err.errorCode}: ${err.message}` : String(err),
      );
    } finally {
      setCancelling(false);
    }
  };

  return (
    <>
      <PageState state={detail.state} detail={detail.detail ?? undefined} />
      {detail.data ? (
        <table className="table">
          <tbody>
            <tr>
              <th>执行 ID</th>
              <td data-testid="execution-id">{detail.data.execution_id}</td>
            </tr>
            <tr>
              <th>状态</th>
              <td>
                <ExecutionStatus status={detail.data.status} errorCode={detail.data.error_code} />
              </td>
            </tr>
            <tr>
              <th>能力</th>
              <td>
                {detail.data.capability_id} @ {detail.data.capability_version}
              </td>
            </tr>
            <tr>
              <th>关联 ID</th>
              <td>{detail.data.correlation_id}</td>
            </tr>
            <tr>
              <th>输入摘要</th>
              <td>{detail.data.input_digest ?? '—'}</td>
            </tr>
            <tr>
              <th>输出摘要</th>
              <td>{detail.data.output_digest ?? '—'}</td>
            </tr>
          </tbody>
        </table>
      ) : null}

      <div className="row">
        <button className="button" type="button" onClick={reload}>
          立即刷新
        </button>
        {showCancel && detail.data ? (
          <button
            className="button"
            type="button"
            onClick={cancel}
            disabled={!isCancellable(detail.data.status) || cancelling}
          >
            {cancelling ? '取消中…' : '取消执行'}
          </button>
        ) : null}
        {polling ? <span className="muted">非终态，每 {intervalMs} ms 自动回读</span> : null}
      </div>

      {actionError ? <p className="error-text">取消失败：{actionError}</p> : null}
    </>
  );
}
