/**
 * 导航与路由映射（MLT-10-01 §3 一级导航；MLT-10-02 §3 九种页面类型）。
 *
 * - `NAVIGATION` 与 `crates/modlattice-desktop/src/navigation.rs::build_navigation()`
 *   同构（10 个一级项及其子项，id 用 serde `snake_case`）。Rust 侧是权威源；
 *   前端不新增领域导航词表。
 * - 导航 path 落到九类 `PageType`（Rust `page_type.rs`，serde `snake_case`），
 *   不为每个子导航另造页面类型。
 */

/** 九种页面类型（与 Rust `PageType` 对齐）。 */
export type PageType =
  | 'overview'
  | 'list'
  | 'detail'
  | 'editor'
  | 'review'
  | 'execution'
  | 'monitor'
  | 'comparison'
  | 'settings';

/** 导航项（与 Rust `NavigationItem` 对齐；叶子节点 id 复用 `home`，前端按 path 区分）。 */
export interface NavigationItem {
  id: string;
  label: string;
  icon: string;
  path: string;
  isHome: boolean;
  children: NavigationItem[];
}

function leaf(label: string, icon: string, path: string): NavigationItem {
  return { id: 'home', label, icon, path, isHome: false, children: [] };
}

/** 一级导航（10 项）。 */
export const NAVIGATION: readonly NavigationItem[] = [
  { id: 'home', label: 'Home', icon: 'home', path: '/', isHome: true, children: [] },
  {
    id: 'projects',
    label: 'Projects',
    icon: 'folder',
    path: '/projects',
    isHome: false,
    children: [leaf('Project List', 'list', '/projects'), leaf('Create Project', 'plus', '/projects/new')],
  },
  {
    id: 'requirements',
    label: 'Requirements',
    icon: 'clipboard',
    path: '/requirements',
    isHome: false,
    children: [
      leaf('Requirement List', 'list', '/requirements'),
      leaf('Analysis', 'search', '/requirements/analysis'),
    ],
  },
  {
    id: 'models',
    label: 'Models',
    icon: 'box',
    path: '/models',
    isHome: false,
    children: [leaf('Model List', 'list', '/models'), leaf('Schema Catalog', 'database', '/models/schemas')],
  },
  {
    id: 'prototypes',
    label: 'Prototypes',
    icon: 'layers',
    path: '/prototypes',
    isHome: false,
    children: [
      leaf('Prototype Registry', 'list', '/prototypes'),
      leaf('Compare', 'git-compare', '/prototypes/compare'),
    ],
  },
  {
    id: 'engineering',
    label: 'Engineering',
    icon: 'code',
    path: '/engineering',
    isHome: false,
    children: [
      leaf('Generation Plan', 'file-text', '/engineering/plan'),
      leaf('Generation History', 'clock', '/engineering/history'),
    ],
  },
  {
    id: 'verification',
    label: 'Verification',
    icon: 'check-circle',
    path: '/verification',
    isHome: false,
    children: [leaf('Verification Runs', 'list', '/verification'), leaf('Reports', 'file', '/verification/reports')],
  },
  {
    id: 'agents',
    label: 'Agents',
    icon: 'bot',
    path: '/agents',
    isHome: false,
    children: [
      leaf('Agent Panel', 'message-square', '/agents/panel'),
      leaf('Execution Monitor', 'activity', '/agents/monitor'),
    ],
  },
  {
    id: 'governance',
    label: 'Governance',
    icon: 'shield',
    path: '/governance',
    isHome: false,
    children: [
      leaf('Audit Log', 'file-text', '/governance/audit'),
      leaf('Traceability', 'git-branch', '/governance/traceability'),
    ],
  },
  {
    id: 'settings',
    label: 'Settings',
    icon: 'settings',
    path: '/settings',
    isHome: false,
    children: [leaf('General', 'sliders', '/settings/general'), leaf('Security', 'lock', '/settings/security')],
  },
];

/** 精确 path → 页面类型。 */
export const ROUTE_PAGES: Record<string, PageType> = {
  '/': 'overview',
  '/projects': 'list',
  '/projects/new': 'editor',
  '/requirements': 'list',
  '/requirements/analysis': 'editor',
  '/models': 'list',
  '/models/schemas': 'list',
  '/prototypes': 'list',
  '/prototypes/compare': 'comparison',
  '/engineering': 'execution',
  '/engineering/plan': 'execution',
  '/engineering/history': 'comparison',
  '/verification': 'execution',
  '/verification/reports': 'monitor',
  '/agents': 'monitor',
  '/agents/panel': 'monitor',
  '/agents/monitor': 'monitor',
  '/governance': 'review',
  '/governance/audit': 'review',
  '/governance/traceability': 'detail',
  '/settings': 'settings',
  '/settings/general': 'settings',
  '/settings/security': 'settings',
};

/** 详情路由：`/{资源}/{id}`（`new` 等保留字除外，已在精确表中）。 */
const DETAIL_PATTERN = /^\/(projects|requirements|models|schemas|prototypes|generations|executions)\/[^/]+$/;

/** 解析 path → 页面类型；未知 path 回落到 overview（首页），不抛错。 */
export function resolvePage(path: string): PageType {
  const exact = ROUTE_PAGES[path];
  if (exact) return exact;
  if (DETAIL_PATTERN.test(path)) return 'detail';
  return 'overview';
}

/** 解析 location.hash → `{ path, query }`；空 hash 视为 `/`。 */
export function parseHash(hash: string): { path: string; query: URLSearchParams } {
  const raw = hash.startsWith('#') ? hash.slice(1) : hash;
  const [pathPart = '/', queryPart = ''] = raw.split('?');
  const path = pathPart.length > 0 ? pathPart : '/';
  return { path, query: new URLSearchParams(queryPart) };
}

/** 生成 hash 链接。 */
export function toHash(path: string, query?: Record<string, string>): string {
  if (!query) return `#${path}`;
  const params = new URLSearchParams(query);
  const text = params.toString();
  return text ? `#${path}?${text}` : `#${path}`;
}
