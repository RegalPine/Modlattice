/**
 * 详情页（PageType::Detail）。
 *
 * 按 `/{资源}/{id}` 解析资源与身份，只调用真实详情端点：
 * - `requirements` → `GET /requirements/models/{id}`（真实仓储回读）；
 * - `executions` → `GET /executions/{id}`（真实执行记录，可发起取消）；
 * - 其余资源端点未装配时宿主回 503，本页如实显示失败原因，不伪造内容。
 */

import { useState } from 'react';

import { useSession } from '../auth/SessionProvider';
import { ExecutionStatus, isCancellable } from '../components/ExecutionStatus';
import { PageState } from '../components/PageState';
import { useResource } from '../hooks/useResource';
import { ApiError, type ApiClient } from '../api/client';
import type { ExecutionDetail, RequirementReadView } from '../api/contracts';
import type { PageProps } from './pageProps';

/** 详情资源定义。 */
interface DetailSpec {
  title: string;
  kind: 'execution' | 'requirement' | 'json';
  endpoint: (id: string) => string;
  load: (client: ApiClient, id: string) => Promise<unknown>;
}

const DETAIL_SPECS: Record<string, DetailSpec> = {
  projects: {
    title: '项目详情',
    kind: 'json',
    endpoint: (id) => `GET /api/v1/projects/${id}`,
    load: (client, id) => client.getProject(id),
  },
  requirements: {
    title: '需求资产详情',
    kind: 'requirement',
    endpoint: (id) => `GET /api/v1/requirements/models/${id}`,
    load: (client, id) => client.readRequirement(id),
  },
  models: {
    title: '模型详情',
    kind: 'json',
    endpoint: (id) => `GET /api/v1/models/${id}`,
    load: (client, id) => client.getModel(id),
  },
  schemas: {
    title: 'Schema 详情',
    kind: 'json',
    endpoint: (id) => `GET /api/v1/schemas/${id}`,
    load: (client, id) => client.getSchema(id),
  },
  prototypes: {
    title: '原型详情',
    kind: 'json',
    endpoint: (id) => `GET /api/v1/prototypes/${id}`,
    load: (client, id) => client.getPrototype(id),
  },
  generations: {
    title: '生成差异',
    kind: 'json',
    endpoint: (id) => `GET /api/v1/generations/${id}/diff`,
    load: (client, id) => client.getGenerationDiff(id),
  },
  executions: {
    title: '执行详情',
    kind: 'execution',
    endpoint: (id) => `GET /api/v1/executions/${id}`,
    load: (client, id) => client.getExecution(id),
  },
};

const DETAIL_PATH = /^\/([^/]+)\/([^/]+)$/;

/** 详情页。 */
export function AssetDetail({ path }: PageProps) {
  const match = DETAIL_PATH.exec(path);
  const resourceKey = match?.[1];
  const rawId = match?.[2];
  const spec = resourceKey === undefined ? undefined : DETAIL_SPECS[resourceKey];

  if (!spec || rawId === undefined) {
    return (
      <section className="card" aria-labelledby="detail-unknown-title">
        <h2 id="detail-unknown-title">详情</h2>
        <PageState state="failed" detail={`未定义的详情资源：${path}`} />
      </section>
    );
  }
  return <DetailView spec={spec} id={decodeURIComponent(rawId)} />;
}

function DetailView({ spec, id }: { spec: DetailSpec; id: string }) {
  const { client } = useSession();
  const resource = useResource(() => spec.load(client, id), [client, spec, id]);
  const [cancelling, setCancelling] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);

  const cancel = async () => {
    setCancelling(true);
    setActionError(null);
    try {
      await client.cancelExecution(id);
      resource.reload();
    } catch (err) {
      setActionError(
        err instanceof ApiError ? `${err.status} ${err.errorCode}: ${err.message}` : String(err),
      );
    } finally {
      setCancelling(false);
    }
  };

  return (
    <section className="card" aria-labelledby="detail-title">
      <h2 id="detail-title">{spec.title}</h2>
      <p className="muted">端点：{spec.endpoint(id)}</p>

      <PageState state={resource.state} detail={resource.detail ?? undefined} />

      {resource.data !== null && spec.kind === 'execution' ? (
        <ExecutionView
          detail={resource.data as ExecutionDetail}
          onCancel={cancel}
          cancelling={cancelling}
        />
      ) : null}
      {resource.data !== null && spec.kind === 'requirement' ? (
        <RequirementView view={resource.data as RequirementReadView} />
      ) : null}
      {resource.data !== null && spec.kind === 'json' ? (
        <pre className="code">{JSON.stringify(resource.data, null, 2)}</pre>
      ) : null}

      {actionError ? <p className="error-text">取消失败：{actionError}</p> : null}

      <button className="button" type="button" onClick={resource.reload}>
        重新加载
      </button>
    </section>
  );
}

function ExecutionView({
  detail,
  onCancel,
  cancelling,
}: {
  detail: ExecutionDetail;
  onCancel: () => void;
  cancelling: boolean;
}) {
  return (
    <>
      <table className="table">
        <tbody>
          <tr>
            <th>执行 ID</th>
            <td data-testid="execution-id">{detail.execution_id}</td>
          </tr>
          <tr>
            <th>状态</th>
            <td>
              <ExecutionStatus status={detail.status} errorCode={detail.error_code} />
            </td>
          </tr>
          <tr>
            <th>能力</th>
            <td>
              {detail.capability_id} @ {detail.capability_version}
            </td>
          </tr>
          <tr>
            <th>关联 ID</th>
            <td>{detail.correlation_id}</td>
          </tr>
          <tr>
            <th>父执行</th>
            <td>{detail.parent_execution_id ?? '—'}</td>
          </tr>
          <tr>
            <th>输入摘要</th>
            <td>{detail.input_digest ?? '—'}</td>
          </tr>
          <tr>
            <th>输出摘要</th>
            <td>{detail.output_digest ?? '—'}</td>
          </tr>
        </tbody>
      </table>
      <button
        className="button"
        type="button"
        onClick={onCancel}
        disabled={!isCancellable(detail.status) || cancelling}
      >
        {cancelling ? '取消中…' : '取消执行'}
      </button>
    </>
  );
}

function RequirementView({ view }: { view: RequirementReadView }) {
  return (
    <>
      <table className="table">
        <tbody>
          <tr>
            <th>模型 ID</th>
            <td data-testid="requirement-model-id">{view.model_id}</td>
          </tr>
          <tr>
            <th>修订 ID</th>
            <td data-testid="requirement-revision-id">{view.revision_id}</td>
          </tr>
        </tbody>
      </table>
      <h3>落库规格载荷（真实仓储回读）</h3>
      <pre className="code">{JSON.stringify(view.spec, null, 2)}</pre>
    </>
  );
}
