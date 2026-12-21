/**
 * 测试工具（不作为测试文件被 Vitest 收集）。
 *
 * - `fakeResponse`：构造最小 HTTP 响应替身（jsdom 环境不提供完整 fetch 栈）；
 * - `renderWithSession`：在 `SessionProvider` 内渲染页面组件。
 *
 * 这里**不**内置任何「成功」默认行为：每个测试都必须显式给出各端点的响应，
 * 以保证「未接线＝失败」类断言来自测试自身而非工具默认。
 */

import { render, type RenderResult } from '@testing-library/react';
import type { ReactElement } from 'react';

import { SessionProvider } from '../auth/SessionProvider';

/** 最小响应替身。 */
export function fakeResponse(status: number, body?: unknown): Response {
  return {
    ok: status >= 200 && status < 300,
    status,
    text: async () => (body === undefined ? '' : JSON.stringify(body)),
  } as unknown as Response;
}

/** 路由式 fetch 替身：按 `METHOD path` 匹配，未命中回 404。 */
export function routeFetch(
  routes: Record<string, { status: number; body?: unknown }>,
): (input: RequestInfo | URL, init?: RequestInit) => Promise<Response> {
  return async (input, init) => {
    const url = String(input);
    const method = (init?.method ?? 'GET').toUpperCase();
    for (const [key, response] of Object.entries(routes)) {
      const [routeMethod, routePath] = key.split(' ');
      if (routeMethod !== method) continue;
      if (!url.includes(routePath ?? '')) continue;
      return fakeResponse(response.status, response.body);
    }
    return fakeResponse(404, { error_code: 'NOT_FOUND', message: `未声明的端点：${method} ${url}` });
  };
}

/** 在会话提供者内渲染。 */
export function renderWithSession(ui: ReactElement, baseUrl = 'http://host.test'): RenderResult {
  return render(<SessionProvider initialBaseUrl={baseUrl}>{ui}</SessionProvider>);
}
