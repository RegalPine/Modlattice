/**
 * 追溯详情页（`/governance/traceability`，PageType::Detail）。
 *
 * 只做真实查询：`GET /api/v1/traces/{requirementRef}`（经中立端口转调
 * `modlattice-traceability` 的真实边），返回节点、边与完整性判定；
 * 不在前端重算追踪链。
 */

import { useState } from 'react';

import { useSession } from '../auth/SessionProvider';
import { PageState } from '../components/PageState';
import { useResource } from '../hooks/useResource';
import type { PageProps } from './pageProps';

function positiveInt(raw: string | null, fallback: number): number {
  const parsed = Number(raw);
  return Number.isInteger(parsed) && parsed > 0 ? parsed : fallback;
}

/** 追溯页。 */
export function Traceability({ query }: PageProps) {
  const { identity } = useSession();
  const tenant = query.get('tenant') ?? identity?.tenant ?? 'local';
  const project = query.get('project') ?? 'default';
  const maxDepth = positiveInt(query.get('max_depth'), 32);
  const [reference, setReference] = useState(query.get('ref') ?? '');
  const [submitted, setSubmitted] = useState(query.get('ref') ?? '');

  return (
    <section className="card" aria-labelledby="traceability-title">
      <h2 id="traceability-title">需求追溯链</h2>
      <p className="muted">
        端点：GET /api/v1/traces/&#123;requirementRef&#125; · 租户：{tenant} · 项目：{project} · 最大深度：
        {maxDepth}
      </p>

      <div className="row">
        <input
          className="input"
          style={{ maxWidth: '320px' }}
          value={reference}
          onChange={(event) => setReference(event.target.value)}
          placeholder="需求引用（如 doc-001#s2）"
          aria-label="需求引用"
        />
        <button
          className="button"
          type="button"
          onClick={() => setSubmitted(reference.trim())}
          disabled={reference.trim().length === 0}
        >
          查询追溯链
        </button>
      </div>

      {submitted ? (
        <TraceChain reference={submitted} tenant={tenant} project={project} maxDepth={maxDepth} />
      ) : (
        <p className="muted">输入需求引用后回读真实追踪链（不展示伪造的追溯图）。</p>
      )}
    </section>
  );
}

function TraceChain({
  reference,
  tenant,
  project,
  maxDepth,
}: {
  reference: string;
  tenant: string;
  project: string;
  maxDepth: number;
}) {
  const { client } = useSession();
  const chain = useResource(
    () => client.traceRequirement(reference, { tenant, project, max_depth: maxDepth }),
    [client, reference, tenant, project, maxDepth],
  );

  return (
    <>
      <PageState state={chain.state} detail={chain.detail ?? undefined} />
      {chain.data ? (
        <>
          <p className="muted">
            起点：{chain.data.origin} · 完整性：{chain.data.completeness} ·{' '}
            {chain.data.complete ? '链完整' : '链不完整'}
          </p>
          <h3>节点（{chain.data.nodes.length}）</h3>
          <table className="table">
            <thead>
              <tr>
                <th>引用</th>
                <th>类型</th>
              </tr>
            </thead>
            <tbody>
              {chain.data.nodes.map((node) => (
                <tr key={`${node.kind}:${node.reference}`}>
                  <td>{node.reference}</td>
                  <td>{node.kind}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <h3>边（{chain.data.edges.length}）</h3>
          <table className="table">
            <thead>
              <tr>
                <th>起点</th>
                <th>关系</th>
                <th>终点</th>
              </tr>
            </thead>
            <tbody>
              {chain.data.edges.map((edge) => (
                <tr key={`${edge.from}->${edge.relation}->${edge.to}`}>
                  <td>{edge.from}</td>
                  <td>{edge.relation}</td>
                  <td>{edge.to}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      ) : null}
      <button className="button" type="button" onClick={chain.reload}>
        重新查询
      </button>
    </>
  );
}
