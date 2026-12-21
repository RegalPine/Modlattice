/**
 * 列表页（PageType::List）。
 *
 * 只调用真实列表端点；端点未装配时宿主回 503，本页如实显示失败原因，
 * 绝不用空表格冒充「没有数据」（MLT-10-02 §4）。
 *
 * 需求域**没有列表端点**（只有 `POST /requirements/models` 与
 * `GET /requirements/models/{id}`），因此 `/requirements` 渲染为「按 modelId 回读」入口，
 * 不伪造列表。
 */

import { useState } from 'react';

import { useSession } from '../auth/SessionProvider';
import { PageState } from '../components/PageState';
import { useResource } from '../hooks/useResource';
import { toHash } from '../routes';
import type { ApiClient } from '../api/client';
import type { PaginatedResponse, PaginationParams } from '../api/contracts';
import type { PageProps } from './pageProps';

/** 表格行（列表端点的异构摘要统一按字段投影）。 */
type Row = Record<string, unknown>;

/** 列定义。 */
interface ListColumn {
  header: string;
  field: string;
}

/** 列表资源定义。 */
interface ListSpec {
  title: string;
  endpoint: string;
  columns: ListColumn[];
  load: (client: ApiClient, params: PaginationParams) => Promise<PaginatedResponse<Row>>;
}

function asRows<T>(promise: Promise<PaginatedResponse<T>>): Promise<PaginatedResponse<Row>> {
  return promise as unknown as Promise<PaginatedResponse<Row>>;
}

const LIST_SPECS: Record<string, ListSpec> = {
  projects: {
    title: '项目列表',
    endpoint: 'GET /api/v1/projects',
    columns: [
      { header: 'ID', field: 'id' },
      { header: '名称', field: 'name' },
      { header: '描述', field: 'description' },
      { header: '创建时间', field: 'created_at' },
      { header: '更新时间', field: 'updated_at' },
    ],
    load: (client, params) => asRows(client.listProjects(params)),
  },
  models: {
    title: '模型列表',
    endpoint: 'GET /api/v1/models',
    columns: [
      { header: 'ID', field: 'id' },
      { header: '名称', field: 'name' },
      { header: '类型', field: 'model_type' },
      { header: 'Schema', field: 'schema_id' },
      { header: '状态', field: 'status' },
      // 修订不是版本号：两个真实字段分开展示（后端无 `version` 列）。
      { header: '当前修订', field: 'current_revision_id' },
      { header: '修订数', field: 'revision_count' },
      { header: '更新时间', field: 'updated_at' },
    ],
    load: (client, params) => asRows(client.listModels(params)),
  },
  schemas: {
    title: 'Schema 目录',
    endpoint: 'GET /api/v1/schemas',
    columns: [
      { header: 'ID', field: 'id' },
      // 列表投影无显示名列（名称在 SchemaMetadata 里，详情才给），故不排该列。
      { header: '版本', field: 'version' },
      { header: '类别', field: 'category' },
      { header: '状态', field: 'status' },
      { header: '内容摘要', field: 'content_digest' },
    ],
    load: (client, params) => asRows(client.listSchemas(params)),
  },
  prototypes: {
    title: '原型注册表',
    endpoint: 'GET /api/v1/prototypes',
    columns: [
      { header: 'ID', field: 'id' },
      { header: '名称', field: 'name' },
      { header: '版本', field: 'version' },
      // 定义聚合无平台列（平台属版本记录的 Package 属性），只展真实分类。
      { header: '分类', field: 'category' },
      { header: '状态', field: 'status' },
    ],
    load: (client, params) => asRows(client.listPrototypes(params)),
  },
};

/** path → 列表资源键。 */
function listKind(path: string): string | null {
  switch (path) {
    case '/projects':
      return 'projects';
    case '/models':
      return 'models';
    case '/models/schemas':
      return 'schemas';
    case '/prototypes':
      return 'prototypes';
    default:
      return null;
  }
}

/**
 * 总数文案：`null` 如实读作「总数未知」。
 *
 * 后端只在数据源真实 COUNT 过时给总数；把 `null` 渲染成 0 会伪造计数，
 * 拿本页条数推算总页码会把页码编出来（契约注释同义）。
 */
function totalLabel(pagination: PaginatedResponse<unknown>['pagination']): string {
  const { total_count: count, total_pages: pages } = pagination;
  if (count === null || pages === null) return '总数未知（后端未计数）';
  return `共 ${count} 条 / ${pages} 页`;
}

function positiveInt(raw: string | null, fallback: number): number {
  const parsed = Number(raw);
  return Number.isInteger(parsed) && parsed > 0 ? parsed : fallback;
}

function formatCell(value: unknown): string {
  if (value === null || value === undefined) return '—';
  if (typeof value === 'object') return JSON.stringify(value);
  return String(value);
}

/** 列表页。 */
export function Assets({ path, query }: PageProps) {
  const kind = listKind(path);
  const spec = kind === null ? undefined : LIST_SPECS[kind];
  if (spec) return <ResourceList spec={spec} query={query} />;
  if (path === '/requirements') return <RequirementLookup />;
  return (
    <section className="card" aria-labelledby="list-unknown-title">
      <h2 id="list-unknown-title">列表</h2>
      <PageState state="failed" detail={`未定义的列表资源：${path}`} />
    </section>
  );
}

function ResourceList({ spec, query }: { spec: ListSpec; query: URLSearchParams }) {
  const { client } = useSession();
  const page = positiveInt(query.get('page'), 1);
  const pageSize = positiveInt(query.get('page_size'), 20);
  const resource = useResource(
    () => spec.load(client, { page, page_size: pageSize }),
    [client, spec, page, pageSize],
  );
  const items = resource.data?.items ?? [];
  const pagination = resource.data?.pagination;

  return (
    <section className="card" aria-labelledby="list-title">
      <h2 id="list-title">{spec.title}</h2>
      <p className="muted">
        端点：{spec.endpoint} · 第 {page} 页 · 每页 {pageSize}
      </p>

      <PageState state={resource.state} detail={resource.detail ?? undefined} />

      {items.length > 0 ? (
        <table className="table">
          <thead>
            <tr>
              {spec.columns.map((column) => (
                <th key={column.field}>{column.header}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {items.map((row, index) => (
              <tr key={String(row.id ?? index)}>
                {spec.columns.map((column) => (
                  <td key={column.field}>{formatCell(row[column.field])}</td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      ) : null}

      <div className="row">
        <button className="button" type="button" onClick={resource.reload}>
          重新加载
        </button>
        {pagination ? <span className="muted">{totalLabel(pagination)}</span> : null}
      </div>
    </section>
  );
}

/** 需求域入口：无列表端点，只提供按 modelId 的真实回读跳转。 */
function RequirementLookup() {
  const [modelId, setModelId] = useState('');
  const trimmed = modelId.trim();

  return (
    <section className="card" aria-labelledby="requirement-lookup-title">
      <h2 id="requirement-lookup-title">需求资产</h2>
      <PageState
        state="read_only"
        detail="宿主未提供需求列表端点（无 GET /api/v1/requirements）；本页只提供按 modelId 的真实回读入口"
      />
      <div className="field">
        <label htmlFor="requirement-model-id">模型 ID（modelId）</label>
        <input
          id="requirement-model-id"
          className="input"
          value={modelId}
          onChange={(event) => setModelId(event.target.value)}
          placeholder="小写连字符 UUID"
        />
      </div>
      <button
        className="button"
        type="button"
        disabled={trimmed.length === 0}
        onClick={() => {
          window.location.hash = toHash(`/requirements/${encodeURIComponent(trimmed)}`);
        }}
      >
        回读资产
      </button>
    </section>
  );
}
