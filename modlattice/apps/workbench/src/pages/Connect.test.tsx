import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { Connect } from './Connect';
import { fakeResponse, renderWithSession } from '../test/utils';

const SESSION = { session_id: 's-1', token: 't-1', expires_at: '2026-01-01T00:00:00Z' };
const IDENTITY = {
  principal_id: 'p-1',
  actor_id: 'a-1',
  tenant: 'local',
  roles: ['platform_admin'],
  session_id: 's-1',
};

let fetchMock: ReturnType<typeof vi.fn>;

function sessionRouter(): (input: RequestInfo | URL) => Promise<Response> {
  return async (input) => {
    const url = String(input);
    if (url.endsWith('/api/v1/auth/sessions')) return fakeResponse(200, { data: SESSION });
    if (url.endsWith('/api/v1/auth/verify')) return fakeResponse(200, { data: IDENTITY });
    return fakeResponse(404, { error_code: 'NOT_FOUND', message: '未声明的端点' });
  };
}

function bodyOf(call: unknown[] | undefined): Record<string, unknown> {
  const init = call?.[1] as RequestInit | undefined;
  return JSON.parse(String(init?.body ?? '{}')) as Record<string, unknown>;
}

beforeEach(() => {
  fetchMock = vi.fn();
  vi.stubGlobal('fetch', fetchMock);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('Connect', () => {
  it('签发会话后回读可信身份并展示', async () => {
    fetchMock.mockImplementation(sessionRouter());
    const user = userEvent.setup();
    renderWithSession(<Connect />);

    await user.click(screen.getByRole('button', { name: '签发会话并连接' }));

    expect(await screen.findByTestId('identity')).toHaveTextContent('principal=p-1');
    const verifyCall = fetchMock.mock.calls.find(([input]) =>
      String(input).endsWith('/api/v1/auth/verify'),
    );
    expect(verifyCall).toBeDefined();
    expect((verifyCall?.[1] as RequestInit).headers).toMatchObject({
      Authorization: 'Bearer t-1',
    });
  });

  it('签发失败时保持未连接并显示稳定错误码，不伪造身份', async () => {
    fetchMock.mockResolvedValue(
      fakeResponse(401, { error_code: 'UNAUTHORIZED', message: '拒绝签发' }),
    );
    const user = userEvent.setup();
    renderWithSession(<Connect />);

    await user.click(screen.getByRole('button', { name: '签发会话并连接' }));

    expect(await screen.findByText(/UNAUTHORIZED/)).toBeInTheDocument();
    expect(screen.queryByTestId('identity')).toBeNull();
  });

  it('角色按逗号拆分并去除空白', async () => {
    fetchMock.mockImplementation(sessionRouter());
    const user = userEvent.setup();
    renderWithSession(<Connect />);

    const roles = screen.getByLabelText('角色（逗号分隔）');
    await user.clear(roles);
    await user.type(roles, 'a, b ,');
    await user.click(screen.getByRole('button', { name: '签发会话并连接' }));

    const createCall = fetchMock.mock.calls.find(([input]) =>
      String(input).endsWith('/api/v1/auth/sessions'),
    );
    expect(bodyOf(createCall).roles).toEqual(['a', 'b']);
  });

  it('非规范身份时不发请求并给出可读原因', async () => {
    const user = userEvent.setup();
    renderWithSession(<Connect />);

    const principal = screen.getByLabelText('主体 ID（principal）');
    await user.clear(principal);
    await user.type(principal, 'local-user');
    await user.click(screen.getByRole('button', { name: '签发会话并连接' }));

    expect(await screen.findByText(/必须是小写连字符 UUID/)).toBeInTheDocument();
    expect(fetchMock).not.toHaveBeenCalled();
  });
});
