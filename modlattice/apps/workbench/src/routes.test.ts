import { describe, expect, it } from 'vitest';

import { NAVIGATION, ROUTE_PAGES, parseHash, resolvePage, toHash, type PageType } from './routes';

const PAGE_TYPES: readonly PageType[] = [
  'overview',
  'list',
  'detail',
  'editor',
  'review',
  'execution',
  'monitor',
  'comparison',
  'settings',
];

describe('导航词表（与 Rust navigation.rs 同构）', () => {
  it('恰好 10 个一级导航，且只有一个 home', () => {
    expect(NAVIGATION).toHaveLength(10);
    expect(NAVIGATION.filter((item) => item.isHome)).toHaveLength(1);
    expect(NAVIGATION[0]?.path).toBe('/');
  });

  it('每个导航 path（含子项）都落到九类页面之一', () => {
    for (const item of NAVIGATION) {
      expect(PAGE_TYPES).toContain(resolvePage(item.path));
      for (const child of item.children) {
        expect(PAGE_TYPES).toContain(resolvePage(child.path));
      }
    }
  });
});

describe('resolvePage', () => {
  it('精确路径按表解析', () => {
    expect(resolvePage('/')).toBe('overview');
    expect(resolvePage('/projects')).toBe('list');
    expect(resolvePage('/projects/new')).toBe('editor');
    expect(resolvePage('/requirements/analysis')).toBe('editor');
    expect(resolvePage('/governance/audit')).toBe('review');
    expect(resolvePage('/governance/traceability')).toBe('detail');
    expect(resolvePage('/agents/monitor')).toBe('monitor');
    expect(resolvePage('/engineering/plan')).toBe('execution');
    expect(resolvePage('/prototypes/compare')).toBe('comparison');
    expect(resolvePage('/settings/security')).toBe('settings');
  });

  it('详情模式：/{资源}/{id}', () => {
    expect(resolvePage('/requirements/01a296ee-12ff-74b1-8629-aab50a5e3a78')).toBe('detail');
    expect(resolvePage('/executions/abc')).toBe('detail');
  });

  it('未知路径回落到 overview，不抛错', () => {
    expect(resolvePage('/nope')).toBe('overview');
    expect(resolvePage('/a/b/c')).toBe('overview');
  });

  it('精确表覆盖全部九类页面类型', () => {
    expect(new Set(Object.values(ROUTE_PAGES)).size).toBe(9);
  });
});

describe('parseHash / toHash', () => {
  it('空 hash 视为首页', () => {
    expect(parseHash('').path).toBe('/');
    expect(parseHash('#').path).toBe('/');
  });

  it('解析 path 与 query', () => {
    const parsed = parseHash('#/requirements?tenant=local&project=demo');
    expect(parsed.path).toBe('/requirements');
    expect(parsed.query.get('tenant')).toBe('local');
    expect(parsed.query.get('project')).toBe('demo');
  });

  it('生成 hash 链接', () => {
    expect(toHash('/projects')).toBe('#/projects');
    expect(toHash('/projects', { page: '2' })).toBe('#/projects?page=2');
    expect(toHash('/projects', {})).toBe('#/projects');
  });
});
