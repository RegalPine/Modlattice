import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { Navigation } from './Navigation';
import { NAVIGATION } from '../routes';

describe('Navigation', () => {
  it('渲染全部一级导航与子项', () => {
    render(<Navigation currentPath="/" />);
    for (const item of NAVIGATION) {
      expect(screen.getByRole('link', { name: item.label })).toBeInTheDocument();
      for (const child of item.children) {
        expect(screen.getByRole('link', { name: child.label })).toBeInTheDocument();
      }
    }
  });

  it('当前页用 aria-current 标注', () => {
    render(<Navigation currentPath="/governance/audit" />);
    expect(screen.getByRole('link', { name: 'Audit Log' })).toHaveAttribute('aria-current', 'page');
    expect(screen.getByRole('link', { name: 'Home' })).not.toHaveAttribute('aria-current');
  });

  it('链接走 hash 路由（Web 与 Tauri 共用）', () => {
    render(<Navigation currentPath="/" />);
    expect(screen.getByRole('link', { name: 'Home' })).toHaveAttribute('href', '#/');
    expect(screen.getByRole('link', { name: 'Analysis' })).toHaveAttribute(
      'href',
      '#/requirements/analysis',
    );
  });
});
