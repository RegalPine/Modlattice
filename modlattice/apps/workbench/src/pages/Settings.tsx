/**
 * 设置页（PageType::Settings）。
 *
 * - 会话：宿主地址、已校验身份、重新校验与断开（令牌只在内存／OS 安全存储）。
 * - Desktop 宿主控制：仅在 Tauri 原生宿主内可用（启动／停止本地宿主、连接目标、
 *   登记远端 Server）；Web 宿主下如实标注不可用，不伪造原生能力。
 */

import { useState } from 'react';

import { invokeDesktop, useSession } from '../auth/SessionProvider';
import { PageState } from '../components/PageState';
import type { PageProps } from './pageProps';

/** 设置页。 */
export function Settings(_props: PageProps) {
  const { baseUrl, setBaseUrl, identity, session, status, error, refresh, logout, isDesktop } =
    useSession();
  const [baseUrlInput, setBaseUrlInput] = useState(baseUrl);

  return (
    <>
      <section className="card" aria-labelledby="settings-session-title">
        <h2 id="settings-session-title">会话与宿主</h2>

        <PageState
          state={status === 'connected' ? 'ready' : status === 'error' ? 'failed' : 'read_only'}
          detail={error ?? undefined}
        />

        <div className="field">
          <label htmlFor="settings-base-url">宿主地址</label>
          <input
            id="settings-base-url"
            className="input"
            value={baseUrlInput}
            onChange={(event) => setBaseUrlInput(event.target.value)}
          />
        </div>
        <div className="row">
          <button
            className="button"
            type="button"
            onClick={() => setBaseUrl(baseUrlInput.trim())}
            disabled={baseUrlInput.trim().length === 0 || baseUrlInput.trim() === baseUrl}
          >
            应用地址
          </button>
          <button className="button" type="button" onClick={() => void refresh()}>
            重新校验会话
          </button>
          <button className="button" type="button" onClick={() => void logout()}>
            断开连接
          </button>
        </div>

        <table className="table">
          <tbody>
            <tr>
              <th>连接状态</th>
              <td>{status}</td>
            </tr>
            <tr>
              <th>主体</th>
              <td>{identity?.principal_id ?? '—'}</td>
            </tr>
            <tr>
              <th>执行主体</th>
              <td>{identity?.actor_id ?? '—'}</td>
            </tr>
            <tr>
              <th>租户</th>
              <td>{identity?.tenant ?? '—'}</td>
            </tr>
            <tr>
              <th>角色</th>
              <td>{identity && identity.roles.length > 0 ? identity.roles.join(' / ') : '—'}</td>
            </tr>
            <tr>
              <th>会话 ID</th>
              <td>{identity?.session_id ?? '—'}</td>
            </tr>
            <tr>
              <th>过期时间</th>
              <td>{session?.expires_at ?? '—'}</td>
            </tr>
            <tr>
              <th>令牌存放</th>
              <td>{isDesktop ? 'OS 安全存储（keyring）' : '仅内存（不落 localStorage）'}</td>
            </tr>
          </tbody>
        </table>
      </section>

      <DesktopHostCard isDesktop={isDesktop} onBaseUrl={(url) => {
        setBaseUrlInput(url);
        setBaseUrl(url);
      }} />
    </>
  );
}

function DesktopHostCard({
  isDesktop,
  onBaseUrl,
}: {
  isDesktop: boolean;
  onBaseUrl: (baseUrl: string) => void;
}) {
  const [busy, setBusy] = useState<string | null>(null);
  const [result, setResult] = useState<string | null>(null);
  const [callError, setCallError] = useState<string | null>(null);
  const [remoteUrl, setRemoteUrl] = useState('');

  const call = async (command: string, args?: Record<string, unknown>) => {
    setBusy(command);
    setCallError(null);
    setResult(null);
    try {
      const value = await invokeDesktop(command, args);
      setResult(`${command} → ${JSON.stringify(value)}`);
      if (command === 'start_local_host' && typeof value === 'string') {
        onBaseUrl(value);
      }
    } catch (err) {
      setCallError(`${command} 失败：${String(err)}`);
    } finally {
      setBusy(null);
    }
  };

  if (!isDesktop) {
    return (
      <section className="card" aria-labelledby="desktop-host-title">
        <h2 id="desktop-host-title">本地宿主控制</h2>
        <PageState
          state="read_only"
          detail="当前为 Web 宿主，不提供本地宿主与远端目标控制（仅 Tauri Desktop）"
        />
      </section>
    );
  }

  return (
    <section className="card" aria-labelledby="desktop-host-title">
      <h2 id="desktop-host-title">本地宿主控制</h2>
      <p className="muted">原生 command：start_local_host / shutdown_local_host / host_status / connection_target</p>

      <div className="row">
        <button className="button" type="button" disabled={busy !== null} onClick={() => void call('start_local_host')}>
          启动本地宿主
        </button>
        <button className="button" type="button" disabled={busy !== null} onClick={() => void call('shutdown_local_host')}>
          停止本地宿主
        </button>
        <button className="button" type="button" disabled={busy !== null} onClick={() => void call('host_status')}>
          查询状态
        </button>
        <button className="button" type="button" disabled={busy !== null} onClick={() => void call('connection_target')}>
          连接目标
        </button>
      </div>

      <div className="field">
        <label htmlFor="remote-base-url">远端 Server 地址</label>
        <input
          id="remote-base-url"
          className="input"
          value={remoteUrl}
          onChange={(event) => setRemoteUrl(event.target.value)}
          placeholder="https://server.example.com"
        />
      </div>
      <div className="row">
        <button
          className="button"
          type="button"
          disabled={busy !== null || remoteUrl.trim().length === 0}
          onClick={() => void call('set_remote_server', { base_url: remoteUrl.trim() })}
        >
          登记远端
        </button>
        <button className="button" type="button" disabled={busy !== null} onClick={() => void call('clear_remote_server')}>
          清除远端
        </button>
      </div>

      {result ? <p className="muted" data-testid="desktop-result">{result}</p> : null}
      {callError ? <p className="error-text">{callError}</p> : null}
    </section>
  );
}
