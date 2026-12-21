/**
 * 页面组件统一入参（App 按 hash 路由分发）。
 *
 * `path` 为不含 query 的 hash path；`query` 为解析后的查询参数。
 * 页面只读这两项，不直接访问 `window.location`（便于单测与 Tauri 复用）。
 */

/** 页面入参。 */
export interface PageProps {
  /** 当前 path（不含 query）。 */
  path: string;
  /** 查询参数。 */
  query: URLSearchParams;
}
