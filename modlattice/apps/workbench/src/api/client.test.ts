import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { ApiClient, ApiError, paginationQuery } from './client';
import { fakeResponse } from '../test/utils';

type FetchMock = ReturnType<typeof vi.fn>;

let fetchMock: FetchMock;

beforeEach(() => {
  fetchMock = vi.fn();
  vi.stubGlobal('fetch', fetchMock);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

function lastCall(): { url: string; init: RequestInit } {
  const call = fetchMock.mock.calls.at(-1);
  if (!call) throw new Error('fetch 未被调用');
  return { url: String(call[0]), init: (call[1] ?? {}) as RequestInit };
}

function headersOf(init: RequestInit): Record<string, string> {
  return (init.headers ?? {}) as Record<string, string>;
}

describe('成功响应', () => {
  it('解包 { data }', async () => {
    fetchMock.mockResolvedValue(
      fakeResponse(200, { data: { session_id: 's-1', token: 't-1', expires_at: 'x' } }),
    );
    const client = new ApiClient('http://host.test/');
    const session = await client.createSession({
      principal_id: 'p',
      actor_id: 'a',
      tenant: 'local',
      roles: ['platform_admin'],
      ttl_secs: 60,
    });

    expect(session.token).toBe('t-1');
    const { url, init } = lastCall();
    expect(url).toBe('http://host.test/api/v1/auth/sessions');
    expect(init.method).toBe('POST');
    expect(headersOf(init)['Content-Type']).toBe('application/json');
  });

  it('列表端点直接返回分页结构（不再包 data）', async () => {
    fetchMock.mockResolvedValue(
      fakeResponse(200, {
        items: [{ id: 'p-1', name: 'demo' }],
        pagination: {
          page: 2,
          page_size: 10,
          total_count: 1,
          total_pages: 1,
          has_next: false,
          has_prev: true,
        },
      }),
    );
    const client = new ApiClient('http://host.test');
    const page = await client.listProjects({ page: 2, page_size: 10 });

    expect(page.items).toHaveLength(1);
    expect(page.pagination.page).toBe(2);
    const { url } = lastCall();
    expect(url).toContain('/api/v1/projects?');
    expect(url).toContain('page=2');
    expect(url).toContain('page_size=10');
  });

  it('令牌经 Authorization: Bearer 发送；无令牌时不带该头', async () => {
    fetchMock.mockResolvedValue(fakeResponse(200, { data: { principal_id: 'p' } }));
    const client = new ApiClient('http://host.test');
    await client.verify();
    expect(headersOf(lastCall().init).Authorization).toBeUndefined();

    client.setToken('t-9');
    await client.verify();
    expect(headersOf(lastCall().init).Authorization).toBe('Bearer t-9');
  });

  it('幂等键经 idempotency-key 头透传', async () => {
    fetchMock.mockResolvedValue(fakeResponse(200, { data: { execution_id: 'e-1' } }));
    const client = new ApiClient('http://host.test');
    await client.createRequirement({ identity: {} }, 'key-1');
    expect(headersOf(lastCall().init)['idempotency-key']).toBe('key-1');
  });
});

describe('失败响应', () => {
  it('503 保留错误码并标记未接线（不得当作空数据）', async () => {
    fetchMock.mockResolvedValue(
      fakeResponse(503, { error_code: 'CAPABILITY_UNAVAILABLE', message: '端点未装配' }),
    );
    const client = new ApiClient('http://host.test');

    const error = await client.listProjects().catch((err: unknown) => err);
    expect(error).toBeInstanceOf(ApiError);
    const apiError = error as ApiError;
    expect(apiError.status).toBe(503);
    expect(apiError.isUnavailable).toBe(true);
    expect(apiError.errorCode).toBe('CAPABILITY_UNAVAILABLE');
    expect(apiError.message).toBe('端点未装配');
  });

  it('401/403/404/409 分类可判', async () => {
    const client = new ApiClient('http://host.test');
    for (const [status, flag] of [
      [401, 'isUnauthorized'],
      [403, 'isForbidden'],
      [404, 'isNotFound'],
      [409, 'isConflict'],
    ] as const) {
      fetchMock.mockResolvedValue(fakeResponse(status, { error_code: 'X', message: 'm' }));
      const error = (await client.verify().catch((err: unknown) => err)) as ApiError;
      expect(error[flag]).toBe(true);
    }
  });

  it('错误体缺失 error_code 时回落 UNKNOWN', async () => {
    fetchMock.mockResolvedValue(fakeResponse(500, { oops: true }));
    const client = new ApiClient('http://host.test');
    const error = (await client.verify().catch((err: unknown) => err)) as ApiError;
    expect(error.errorCode).toBe('UNKNOWN');
    expect(error.body).toBeNull();
  });
});

describe('paginationQuery', () => {
  it('丢弃未定义字段', () => {
    expect(paginationQuery({ page: 1 })).toEqual({
      page: 1,
      page_size: undefined,
      sort_by: undefined,
      sort_order: undefined,
    });
    expect(paginationQuery()).toEqual({
      page: undefined,
      page_size: undefined,
      sort_by: undefined,
      sort_order: undefined,
    });
  });
});

describe('读侧端点契约（B11 剩余 §1）', () => {
  it('日志端点返回分页结构而不是裸数组', async () => {
    fetchMock.mockResolvedValue(
      fakeResponse(200, {
        items: [{ timestamp: '2026-12-21T00:00:00Z', level: 'INFO', message: 'digest=abc' }],
        pagination: {
          page: 1,
          page_size: 20,
          total_count: null,
          total_pages: null,
          has_next: true,
          has_prev: false,
        },
      }),
    );
    const client = new ApiClient('http://host.test');
    const page = await client.getExecutionLogs('e-1');

    expect(page.items[0]?.message).toBe('digest=abc');
    // 总数未知得保持未知：后端未 COUNT 时前端不得把它读成 0。
    expect(page.pagination.total_count).toBeNull();
    expect(page.pagination.total_pages).toBeNull();
    expect(page.pagination.has_next).toBe(true);
    expect(lastCall().url).toContain('/api/v1/executions/e-1/logs');
  });

  it('原型列表不构造 platform 参数（后端对它会显式拒 400）', async () => {
    fetchMock.mockResolvedValue(
      fakeResponse(200, {
        items: [],
        pagination: {
          page: 1,
          page_size: 20,
          total_count: 0,
          total_pages: 0,
          has_next: false,
          has_prev: false,
        },
      }),
    );
    const client = new ApiClient('http://host.test');
    await client.listPrototypes({ page: 1 });

    expect(lastCall().url).not.toContain('platform');
  });

  it('生成详情解包 { data }', async () => {
    fetchMock.mockResolvedValue(
      fakeResponse(200, {
        data: {
          id: 'g-1',
          project_id: 'p-1',
          status: 'SUCCEEDED',
          created_at: '2026-12-21T00:00:00Z',
          plan_hash: 'sha256:1',
          written_paths: ['src/main.rs'],
          skipped_paths: [],
          errors: [],
          journal_ref: 'journal/g-1.jsonl',
        },
      }),
    );
    const client = new ApiClient('http://host.test');
    const detail = await client.getGeneration('g-1');

    expect(detail.written_paths).toEqual(['src/main.rs']);
    expect(lastCall().url).toBe('http://host.test/api/v1/generations/g-1');
  });
});
