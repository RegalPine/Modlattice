/**
 * 资源加载 hook：把 REST 结果映射到 10 种页面状态（MLT-10-02 §4）。
 *
 * 关键纪律：**503（端点未接线）不得当作空数据**；401/403 映射为 `permission_denied`；
 * 只有成功且数据为空才映射为 `empty`。
 */

import { useCallback, useEffect, useRef, useState } from 'react';

import { ApiError } from '../api/client';
import type { PageStateKind } from '../components/PageState';

/** 资源状态。 */
export interface Resource<T> {
  state: PageStateKind;
  data: T | null;
  error: ApiError | null;
  /** 面向用户的失败说明（含稳定错误码）。 */
  detail: string | null;
  reload: () => void;
}

/** 判定数据是否「空」。 */
export function isEmptyData(data: unknown): boolean {
  if (data === null || data === undefined) return true;
  if (Array.isArray(data)) return data.length === 0;
  if (typeof data === 'object' && 'items' in data) {
    const items = (data as { items: unknown }).items;
    return Array.isArray(items) && items.length === 0;
  }
  return false;
}

/** 把错误映射为页面状态与说明。 */
export function describeError(error: unknown): {
  state: PageStateKind;
  detail: string | null;
  apiError: ApiError | null;
} {
  if (error instanceof ApiError) {
    if (error.isUnauthorized || error.isForbidden) {
      return { state: 'permission_denied', detail: `${error.errorCode}: ${error.message}`, apiError: error };
    }
    if (error.isUnavailable) {
      return {
        state: 'failed',
        detail: `端点未接线（${error.status} ${error.errorCode}）：${error.message}`,
        apiError: error,
      };
    }
    return { state: 'failed', detail: `${error.status} ${error.errorCode}: ${error.message}`, apiError: error };
  }
  if (error instanceof DOMException && error.name === 'AbortError') {
    return { state: 'loading', detail: null, apiError: null };
  }
  return { state: 'failed', detail: String(error), apiError: null };
}

/**
 * 加载资源。
 *
 * @param loader 加载函数；可接收 `AbortSignal`（不支持取消的调用方可忽略，
 *   过期结果由本 hook 的 `cancelled` 标记丢弃，不会写回状态）。
 * @param deps 依赖数组（语义同 `useEffect`）。
 */
export function useResource<T>(loader: (signal: AbortSignal) => Promise<T>, deps: unknown[]): Resource<T> {
  const [state, setState] = useState<PageStateKind>('loading');
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<ApiError | null>(null);
  const [detail, setDetail] = useState<string | null>(null);
  const [nonce, setNonce] = useState(0);
  const loaderRef = useRef(loader);
  loaderRef.current = loader;

  useEffect(() => {
    const controller = new AbortController();
    let cancelled = false;
    setState('loading');
    setError(null);
    setDetail(null);

    loaderRef
      .current(controller.signal)
      .then((result) => {
        if (cancelled) return;
        setData(result);
        setState(isEmptyData(result) ? 'empty' : 'ready');
      })
      .catch((err: unknown) => {
        if (cancelled) return;
        const described = describeError(err);
        setData(null);
        setError(described.apiError);
        setDetail(described.detail);
        setState(described.state);
      });

    return () => {
      cancelled = true;
      controller.abort();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [...deps, nonce]);

  const reload = useCallback(() => setNonce((value) => value + 1), []);

  return { state, data, error, detail, reload };
}
