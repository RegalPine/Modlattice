import { describe, expect, it } from 'vitest';

import { ApiError } from '../api/client';
import { describeError, isEmptyData } from './useResource';

describe('isEmptyData', () => {
  it('null / undefined / 空数组 / 空分页视为空', () => {
    expect(isEmptyData(null)).toBe(true);
    expect(isEmptyData(undefined)).toBe(true);
    expect(isEmptyData([])).toBe(true);
    expect(isEmptyData({ items: [], pagination: {} })).toBe(true);
  });

  it('非空数据不视为空', () => {
    expect(isEmptyData([{ id: 'x' }])).toBe(false);
    expect(isEmptyData({ items: [{ id: 'x' }] })).toBe(false);
    expect(isEmptyData({ total: 0 })).toBe(false);
    expect(isEmptyData(0)).toBe(false);
  });
});

describe('describeError', () => {
  it('401/403 映射为 permission_denied', () => {
    for (const status of [401, 403]) {
      const described = describeError(new ApiError(status, { error_code: 'DENIED', message: '无权限' }, 'x'));
      expect(described.state).toBe('permission_denied');
      expect(described.detail).toContain('DENIED');
    }
  });

  it('503 映射为 failed 且明确标注「端点未接线」（不得当作空数据）', () => {
    const described = describeError(
      new ApiError(503, { error_code: 'CAPABILITY_UNAVAILABLE', message: '未装配' }, 'x'),
    );
    expect(described.state).toBe('failed');
    expect(described.detail).toContain('端点未接线');
    expect(described.detail).toContain('503');
    expect(described.detail).toContain('CAPABILITY_UNAVAILABLE');
  });

  it('其它 API 错误映射为 failed 并保留状态码与错误码', () => {
    const described = describeError(new ApiError(409, { error_code: 'CONFLICT', message: '冲突' }, 'x'));
    expect(described.state).toBe('failed');
    expect(described.detail).toBe('409 CONFLICT: 冲突');
    expect(described.apiError).toBeInstanceOf(ApiError);
  });

  it('非 API 错误映射为 failed，不伪造 apiError', () => {
    const described = describeError(new Error('网络断了'));
    expect(described.state).toBe('failed');
    expect(described.detail).toContain('网络断了');
    expect(described.apiError).toBeNull();
  });
});
