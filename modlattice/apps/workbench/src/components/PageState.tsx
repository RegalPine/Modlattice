/**
 * 页面状态渲染（MLT-10-02 §4：10 种状态）。
 *
 * 词表与 `crates/modlattice-desktop/src/page_state.rs` 的 `PageState` 一一对应
 * （serde `snake_case`）；label／icon／spinner／interactive／color_token 取自同源描述符，
 * 前端不新增状态。
 */

import type { ReactNode } from 'react';

/** 页面状态（10 种）。 */
export type PageStateKind =
  | 'loading'
  | 'empty'
  | 'ready'
  | 'editing'
  | 'saving'
  | 'executing'
  | 'success'
  | 'failed'
  | 'read_only'
  | 'permission_denied';

/** 状态描述符（与 Rust `PageStateDescriptor` 对齐）。 */
export interface PageStateDescriptor {
  state: PageStateKind;
  label: string;
  icon: string;
  showSpinner: boolean;
  interactive: boolean;
  colorToken: string;
}

/** 全部状态描述符。 */
export const PAGE_STATES: Record<PageStateKind, PageStateDescriptor> = {
  loading: {
    state: 'loading',
    label: 'Loading...',
    icon: 'loader',
    showSpinner: true,
    interactive: false,
    colorToken: 'text-secondary',
  },
  empty: {
    state: 'empty',
    label: 'No data available',
    icon: 'inbox',
    showSpinner: false,
    interactive: false,
    colorToken: 'text-tertiary',
  },
  ready: {
    state: 'ready',
    label: 'Ready',
    icon: 'check',
    showSpinner: false,
    interactive: true,
    colorToken: 'text-primary',
  },
  editing: {
    state: 'editing',
    label: 'Editing (unsaved changes)',
    icon: 'edit',
    showSpinner: false,
    interactive: true,
    colorToken: 'status-warning',
  },
  saving: {
    state: 'saving',
    label: 'Saving...',
    icon: 'save',
    showSpinner: true,
    interactive: false,
    colorToken: 'text-secondary',
  },
  executing: {
    state: 'executing',
    label: 'Executing...',
    icon: 'play',
    showSpinner: true,
    interactive: false,
    colorToken: 'status-info',
  },
  success: {
    state: 'success',
    label: 'Operation completed',
    icon: 'check-circle',
    showSpinner: false,
    interactive: true,
    colorToken: 'status-success',
  },
  failed: {
    state: 'failed',
    label: 'Operation failed',
    icon: 'x-circle',
    showSpinner: false,
    interactive: true,
    colorToken: 'status-error',
  },
  read_only: {
    state: 'read_only',
    label: 'Read only',
    icon: 'eye',
    showSpinner: false,
    interactive: false,
    colorToken: 'text-secondary',
  },
  permission_denied: {
    state: 'permission_denied',
    label: 'Permission denied',
    icon: 'lock',
    showSpinner: false,
    interactive: false,
    colorToken: 'status-error',
  },
};

/** 全部状态键（稳定顺序）。 */
export const PAGE_STATE_KINDS: readonly PageStateKind[] = Object.keys(
  PAGE_STATES,
) as PageStateKind[];

export interface PageStateProps {
  state: PageStateKind;
  /** 附加说明（例如未接线原因、错误码）；不覆盖状态 label。 */
  detail?: string;
  children?: ReactNode;
}

/** 渲染页面状态条；`interactive=false` 时内容区不接收交互（由调用方据 descriptor 控制）。 */
export function PageState({ state, detail, children }: PageStateProps) {
  const descriptor = PAGE_STATES[state];
  return (
    <div className="page-state" data-state={descriptor.state} data-interactive={String(descriptor.interactive)}>
      {descriptor.showSpinner ? <span className="spinner" aria-hidden="true" /> : null}
      <span data-icon={descriptor.icon} style={{ color: `var(--${descriptor.colorToken})` }}>
        {descriptor.label}
      </span>
      {detail ? <span className="muted">— {detail}</span> : null}
      {children}
    </div>
  );
}
