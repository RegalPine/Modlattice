import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { EXECUTION_STATUS_META, ExecutionStatus, isCancellable, isKnownStatus } from './ExecutionStatus';
import { TERMINAL_EXECUTION_STATUSES } from '../api/contracts';

describe('ExecutionStatus', () => {
  it('覆盖统一 11 态', () => {
    expect(Object.keys(EXECUTION_STATUS_META)).toHaveLength(11);
  });

  it('已知状态显示中文标签与终态标记', () => {
    render(<ExecutionStatus status="SUCCEEDED" />);
    const badge = screen.getByText('成功');
    expect(badge).toHaveAttribute('data-status', 'SUCCEEDED');
    expect(badge).toHaveAttribute('data-terminal', 'true');
  });

  it('未知状态原样显示，不伪造标签', () => {
    render(<ExecutionStatus status="WEIRD_STATE" />);
    const badge = screen.getByText('WEIRD_STATE');
    expect(badge).toHaveAttribute('data-status', 'WEIRD_STATE');
    expect(isKnownStatus('WEIRD_STATE')).toBe(false);
  });

  it('错误码在终态失败时展示', () => {
    render(<ExecutionStatus status="FAILED" errorCode="EXECUTION_FAILED" />);
    expect(screen.getByText('EXECUTION_FAILED')).toBeInTheDocument();
  });
});

describe('isCancellable', () => {
  it('非终态且未在取消流程中才可取消', () => {
    expect(isCancellable('ACCEPTED')).toBe(true);
    expect(isCancellable('RUNNING')).toBe(true);
    expect(isCancellable('CANCEL_REQUESTED')).toBe(false);
  });

  it('终态一律不可取消', () => {
    for (const status of TERMINAL_EXECUTION_STATUSES) {
      expect(isCancellable(status)).toBe(false);
    }
  });
});
