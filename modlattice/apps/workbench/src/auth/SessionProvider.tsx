/**
 * 会话提供者（B11 §2／ARCH-011 §身份）。
 *
 * - Web 会话令牌**只在内存**，不写 localStorage／日志；Desktop（Tauri）下把原始令牌
 *   交给 OS 安全存储（`store_token` command → keyring），前端不落地明文。
 * - 会话经 `POST /api/v1/auth/sessions` 签发，随后 `GET /api/v1/auth/verify` 回读可信身份；
 *   任一步失败都保持未连接，绝不伪造已登录。
 */

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from 'react';

import { ApiClient, ApiError } from '../api/client';
import type { IdentityView, SessionRequest, SessionView } from '../api/contracts';

/** Tauri 注入的最小桥接面（不引入 @tauri-apps/api 依赖）。 */
export interface TauriBridge {
  core: { invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown> };
}

declare global {
  interface Window {
    __TAURI__?: TauriBridge;
  }
}

/** 会话连接状态。 */
export type SessionStatus = 'disconnected' | 'connecting' | 'connected' | 'error';

/** 会话上下文值。 */
export interface SessionContextValue {
  client: ApiClient;
  baseUrl: string;
  status: SessionStatus;
  identity: IdentityView | null;
  session: SessionView | null;
  error: string | null;
  /** 是否运行在 Tauri 原生宿主内。 */
  isDesktop: boolean;
  setBaseUrl: (baseUrl: string) => void;
  login: (request: SessionRequest) => Promise<void>;
  logout: () => Promise<void>;
  /** 重新校验当前令牌（令牌失效即断开）。 */
  refresh: () => Promise<void>;
}

const DEFAULT_BASE_URL =
  (import.meta.env?.VITE_API_BASE_URL as string | undefined) ?? 'http://127.0.0.1:3847';

const KEYRING_SERVICE = 'modlattice';

const SessionContext = createContext<SessionContextValue | null>(null);

/** 读取 Tauri 桥接（Web 下为 undefined）。 */
export function tauriBridge(): TauriBridge | undefined {
  return typeof window === 'undefined' ? undefined : window.__TAURI__;
}

/** 是否运行在 Tauri 原生宿主内。 */
export function isDesktopHost(): boolean {
  return tauriBridge() !== undefined;
}

/**
 * 调用 Desktop command；非 Desktop 宿主下抛错（调用方必须先判 `isDesktopHost()`），
 * 不得在 Web 下静默伪成功。
 */
export async function invokeDesktop(
  command: string,
  args?: Record<string, unknown>,
): Promise<unknown> {
  const bridge = tauriBridge();
  if (!bridge) throw new Error('当前不是 Desktop 宿主，无法调用原生 command');
  return bridge.core.invoke(command, args);
}

export interface SessionProviderProps {
  children: ReactNode;
  /** 测试注入：预置客户端基地址。 */
  initialBaseUrl?: string;
}

/** 会话提供者组件。 */
export function SessionProvider({ children, initialBaseUrl }: SessionProviderProps) {
  const [baseUrl, setBaseUrlState] = useState(initialBaseUrl ?? DEFAULT_BASE_URL);
  const [status, setStatus] = useState<SessionStatus>('disconnected');
  const [session, setSession] = useState<SessionView | null>(null);
  const [identity, setIdentity] = useState<IdentityView | null>(null);
  const [error, setError] = useState<string | null>(null);

  const client = useMemo(() => new ApiClient(baseUrl), [baseUrl]);
  const isDesktop = tauriBridge() !== undefined;

  // 客户端随 baseUrl 重建时必须把当前令牌装回，否则会出现「显示已连接但请求无凭证」。
  useEffect(() => {
    client.setToken(session?.token ?? null);
  }, [client, session]);

  const setBaseUrl = useCallback((next: string) => {
    setBaseUrlState(next.replace(/\/+$/, ''));
  }, []);

  const login = useCallback(
    async (request: SessionRequest) => {
      setStatus('connecting');
      setError(null);
      try {
        const issued = await client.createSession(request);
        client.setToken(issued.token);
        const verified = await client.verify();
        setSession(issued);
        setIdentity(verified);
        setStatus('connected');
        if (isDesktop) {
          // Desktop：原始令牌交给 OS 安全存储；失败不静默。
          await tauriBridge()?.core.invoke('store_token', {
            service: KEYRING_SERVICE,
            account: verified.principal_id,
            secret: issued.token,
          });
        }
      } catch (err) {
        client.setToken(null);
        setSession(null);
        setIdentity(null);
        setStatus('error');
        setError(err instanceof ApiError ? `${err.errorCode}: ${err.message}` : String(err));
      }
    },
    [client, isDesktop],
  );

  const logout = useCallback(async () => {
    const current = session;
    client.setToken(null);
    setSession(null);
    setIdentity(null);
    setStatus('disconnected');
    if (!current) return;
    try {
      await client.revoke(current.session_id);
    } catch {
      // 本地已断开；服务端撤销失败不影响本地状态，但不得伪报成功。
      setError('会话已在本地断开，但服务端撤销失败');
    }
    if (isDesktop) {
      await tauriBridge()?.core.invoke('delete_token', {
        service: KEYRING_SERVICE,
        account: current.session_id,
      });
    }
  }, [client, isDesktop, session]);

  const refresh = useCallback(async () => {
    if (!session) return;
    try {
      const verified = await client.verify();
      setIdentity(verified);
      setStatus('connected');
      setError(null);
    } catch (err) {
      client.setToken(null);
      setSession(null);
      setIdentity(null);
      setStatus('error');
      setError(err instanceof ApiError ? `${err.errorCode}: ${err.message}` : String(err));
    }
  }, [client, session]);

  const value = useMemo<SessionContextValue>(
    () => ({
      client,
      baseUrl,
      status,
      identity,
      session,
      error,
      isDesktop,
      setBaseUrl,
      login,
      logout,
      refresh,
    }),
    [client, baseUrl, status, identity, session, error, isDesktop, setBaseUrl, login, logout, refresh],
  );

  return <SessionContext.Provider value={value}>{children}</SessionContext.Provider>;
}

/** 读取会话上下文；必须在 {@link SessionProvider} 内使用。 */
export function useSession(): SessionContextValue {
  const value = useContext(SessionContext);
  if (!value) throw new Error('useSession 必须在 SessionProvider 内使用');
  return value;
}
