/**
 * 连接页（认证入口，B11 §1）。
 *
 * 签发短期会话：`POST /api/v1/auth/sessions` → `GET /api/v1/auth/verify` 回读可信身份。
 * 令牌只在内存（Web）或 OS 安全存储（Desktop），**不写 localStorage、不打日志**。
 */

import { useState, type FormEvent } from 'react';

import { isCanonicalEntityId, newEntityId } from '../api/ids';
import { useSession } from '../auth/SessionProvider';
import { PageState } from '../components/PageState';

const DEFAULT_ROLES = 'platform_admin';

export interface ConnectProps {
  /** 登录成功后的跳转目标（hash path）。 */
  onConnected?: (path: string) => void;
}

/** 连接页。 */
export function Connect({ onConnected }: ConnectProps) {
  const { baseUrl, setBaseUrl, login, status, error, identity } = useSession();
  // 宿主只接受小写连字符 UUID 身份（`EntityId::parse` 严格口径），故预填随机身份。
  const [principalId, setPrincipalId] = useState(() => newEntityId());
  const [actorId, setActorId] = useState(() => newEntityId());
  const [tenant, setTenant] = useState('local');
  const [roles, setRoles] = useState(DEFAULT_ROLES);
  const [ttlSecs, setTtlSecs] = useState(3600);
  const [formError, setFormError] = useState<string | null>(null);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setFormError(null);

    if (!isCanonicalEntityId(principalId.trim()) || !isCanonicalEntityId(actorId.trim())) {
      // 宿主会回 503 + VALIDATION_ERROR；这里先给出可读原因，不发无效请求。
      setFormError('主体 ID 与执行主体 ID 必须是小写连字符 UUID（服务端严格身份口径）');
      return;
    }

    await login({
      principal_id: principalId.trim(),
      actor_id: actorId.trim(),
      tenant: tenant.trim(),
      roles: roles
        .split(',')
        .map((role) => role.trim())
        .filter((role) => role.length > 0),
      ttl_secs: Number.isFinite(ttlSecs) ? ttlSecs : 3600,
    });
    onConnected?.('/');
  };

  const state =
    status === 'connecting'
      ? 'saving'
      : status === 'connected'
        ? 'success'
        : status === 'error'
          ? 'failed'
          : 'ready';

  return (
    <section className="card" aria-labelledby="connect-title">
      <h2 id="connect-title">连接 Modlattice 宿主</h2>
      <p className="muted">
        平台业务调用统一走 REST 客户端；本页面只负责签发会话令牌（内存／OS 安全存储）。
      </p>

      <PageState state={state} detail={formError ?? error ?? undefined} />

      <p className="muted">
        主体／执行主体必须是服务端接受的小写连字符 UUID（已预填随机身份，可自行替换）。
      </p>

      <form onSubmit={submit}>
        <div className="field">
          <label htmlFor="base-url">宿主地址</label>
          <input
            id="base-url"
            className="input"
            value={baseUrl}
            onChange={(e) => setBaseUrl(e.target.value)}
            placeholder="http://127.0.0.1:3847"
            required
          />
        </div>
        <div className="field">
          <label htmlFor="principal-id">主体 ID（principal）</label>
          <input
            id="principal-id"
            className="input"
            value={principalId}
            onChange={(e) => setPrincipalId(e.target.value)}
            required
          />
        </div>
        <div className="field">
          <label htmlFor="actor-id">执行主体 ID（actor）</label>
          <input
            id="actor-id"
            className="input"
            value={actorId}
            onChange={(e) => setActorId(e.target.value)}
            required
          />
        </div>
        <div className="field">
          <label htmlFor="tenant">租户</label>
          <input
            id="tenant"
            className="input"
            value={tenant}
            onChange={(e) => setTenant(e.target.value)}
            required
          />
        </div>
        <div className="field">
          <label htmlFor="roles">角色（逗号分隔）</label>
          <input
            id="roles"
            className="input"
            value={roles}
            onChange={(e) => setRoles(e.target.value)}
            required
          />
        </div>
        <div className="field">
          <label htmlFor="ttl">会话 TTL（秒）</label>
          <input
            id="ttl"
            className="input"
            type="number"
            min={1}
            value={ttlSecs}
            onChange={(e) => setTtlSecs(Number(e.target.value))}
            required
          />
        </div>
        <button className="button" type="submit" disabled={status === 'connecting'}>
          {status === 'connecting' ? '签发中…' : '签发会话并连接'}
        </button>
      </form>

      {identity ? (
        <p className="muted" data-testid="identity">
          已连接：principal={identity.principal_id} tenant={identity.tenant} roles=
          {identity.roles.length > 0 ? identity.roles.join('/') : '—'} session={identity.session_id}
        </p>
      ) : null}
    </section>
  );
}
