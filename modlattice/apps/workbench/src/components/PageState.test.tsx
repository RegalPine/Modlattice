import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { PAGE_STATES, PAGE_STATE_KINDS, PageState } from './PageState';

describe('PageState', () => {
  it('覆盖 10 种页面状态', () => {
    expect(PAGE_STATE_KINDS).toHaveLength(10);
    expect(Object.keys(PAGE_STATES)).toHaveLength(10);
  });

  it('渲染状态标签、data-state 与交互标记', () => {
    render(<PageState state="loading" />);
    const bar = screen.getByText('Loading...').closest('.page-state');
    expect(bar).toHaveAttribute('data-state', 'loading');
    expect(bar).toHaveAttribute('data-interactive', 'false');
  });

  it('loading / saving / executing 显示 spinner，其余不显示', () => {
    for (const state of PAGE_STATE_KINDS) {
      const { container, unmount } = render(<PageState state={state} />);
      const spinner = container.querySelector('.spinner');
      expect(spinner !== null).toBe(PAGE_STATES[state].showSpinner);
      unmount();
    }
  });

  it('detail 作为附加说明展示，不覆盖状态标签', () => {
    render(<PageState state="failed" detail="端点未接线（503 CAPABILITY_UNAVAILABLE）" />);
    expect(screen.getByText('Operation failed')).toBeInTheDocument();
    expect(screen.getByText(/端点未接线/)).toBeInTheDocument();
  });

  it('permission_denied 与 read_only 为非交互', () => {
    for (const state of ['permission_denied', 'read_only'] as const) {
      const { container, unmount } = render(<PageState state={state} />);
      expect(container.querySelector('.page-state')).toHaveAttribute('data-interactive', 'false');
      unmount();
    }
  });
});
