/**
 * 执行状态展示（ARCH-014 §8.1 统一 11 态）。
 *
 * 只做展示与可取消性判定，不在浏览器侧复制状态机：取消一律经
 * `POST /api/v1/executions/{id}/cancel`，由服务端按合法迁移裁决。
 */

import { isTerminalStatus, type ExecutionStatus } from '../api/contracts';

/** 11 态的展示元数据。 */
export const EXECUTION_STATUS_META: Record<ExecutionStatus, { label: string; colorToken: string }> = {
  ACCEPTED: { label: '已受理', colorToken: 'status-info' },
  PENDING: { label: '待处理', colorToken: 'status-info' },
  AUTHORIZED: { label: '已授权', colorToken: 'status-info' },
  REJECTED: { label: '已拒绝', colorToken: 'status-error' },
  RUNNING: { label: '运行中', colorToken: 'status-info' },
  CANCEL_REQUESTED: { label: '取消中', colorToken: 'status-warning' },
  CANCELLED: { label: '已取消', colorToken: 'text-tertiary' },
  TIMED_OUT: { label: '已超时', colorToken: 'status-warning' },
  NEEDS_RECOVERY: { label: '待恢复', colorToken: 'status-warning' },
  SUCCEEDED: { label: '成功', colorToken: 'status-success' },
  FAILED: { label: '失败', colorToken: 'status-error' },
};

/** 是否为已知 11 态之一。 */
export function isKnownStatus(status: string): status is ExecutionStatus {
  return Object.prototype.hasOwnProperty.call(EXECUTION_STATUS_META, status);
}

/**
 * 是否允许发起取消：仅非终态且未处于取消流程中。
 * 服务端仍有最终裁决权（派发前取消 → REJECTED；运行中 → CANCEL_REQUESTED）。
 */
export function isCancellable(status: string): boolean {
  return !isTerminalStatus(status) && status !== 'CANCEL_REQUESTED';
}

export interface ExecutionStatusProps {
  status: string;
  /** 稳定错误码（终态失败时展示）。 */
  errorCode?: string | null;
}

/** 执行状态徽标。 */
export function ExecutionStatus({ status, errorCode }: ExecutionStatusProps) {
  const meta = isKnownStatus(status) ? EXECUTION_STATUS_META[status] : null;
  return (
    <span className="row">
      <span
        className="badge"
        data-status={status}
        data-terminal={String(isTerminalStatus(status))}
        style={meta ? { color: `var(--${meta.colorToken})` } : undefined}
      >
        {meta ? meta.label : status}
      </span>
      {errorCode ? <span className="error-text">{errorCode}</span> : null}
    </span>
  );
}
