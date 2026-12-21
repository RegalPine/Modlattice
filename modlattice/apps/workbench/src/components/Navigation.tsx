/**
 * 一级导航组件（MLT-10-01 §3）。
 *
 * 渲染 Rust `navigation.rs` 同构的 10 项一级导航与子项；当前页用 `aria-current` 标注，
 * 交互经 hash 路由（`#/path`），Web 与 Tauri 共用。
 */

import { NAVIGATION, toHash, type NavigationItem } from '../routes';

export interface NavigationProps {
  /** 当前 path（不含 query）。 */
  currentPath: string;
}

/** 渲染单个导航项及其子项。 */
function NavigationEntry({ item, currentPath }: { item: NavigationItem; currentPath: string }) {
  const isCurrent = item.path === currentPath;
  return (
    <div>
      <a
        className="nav-item"
        href={toHash(item.path)}
        aria-current={isCurrent ? 'page' : undefined}
        data-nav-id={item.id}
        data-icon={item.icon}
      >
        {item.label}
      </a>
      {item.children.length > 0 ? (
        <div style={{ paddingLeft: 'var(--space-12)' }}>
          {item.children.map((child) => (
            <a
              key={child.path}
              className="nav-item"
              href={toHash(child.path)}
              aria-current={child.path === currentPath ? 'page' : undefined}
              data-nav-id={child.id}
              data-icon={child.icon}
            >
              {child.label}
            </a>
          ))}
        </div>
      ) : null}
    </div>
  );
}

/** 一级导航。 */
export function Navigation({ currentPath }: NavigationProps) {
  return (
    <nav className="nav" aria-label="主导航">
      {NAVIGATION.map((item) => (
        <NavigationEntry key={item.path} item={item} currentPath={currentPath} />
      ))}
    </nav>
  );
}
