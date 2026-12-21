/**
 * 对比页（PageType::Comparison）。
 *
 * - 执行对比：两个执行 ID 各自真实回读（`GET /api/v1/executions/{id}`）后并排展示；
 * - 生成差异：`GET /api/v1/generations/{id}/diff`；端点未装配时如实显示失败原因，
 *   不生成「看起来像差异」的占位内容。
 */

import { useState } from 'react';

import { useSession } from '../auth/SessionProvider';
import { ExecutionStatus } from '../components/ExecutionStatus';
import { PageState } from '../components/PageState';
import { useResource } from '../hooks/useResource';
import type { PageProps } from './pageProps';

/** 对比页。 */
export function Comparison({ query }: PageProps) {
  const [leftId, setLeftId] = useState(query.get('left') ?? '');
  const [rightId, setRightId] = useState(query.get('right') ?? '');
  const [submitted, setSubmitted] = useState<{ left: string; right: string } | null>(null);
  const [generationId, setGenerationId] = useState(query.get('generation') ?? '');
  const [submittedGeneration, setSubmittedGeneration] = useState(query.get('generation') ?? '');

  return (
    <>
      <section className="card" aria-labelledby="comparison-title">
        <h2 id="comparison-title">执行对比</h2>
        <p className="muted">端点：GET /api/v1/executions/&#123;id&#125;（两侧各自真实回读）</p>

        <div className="row">
          <input
            className="input"
            style={{ maxWidth: '260px' }}
            value={leftId}
            onChange={(event) => setLeftId(event.target.value)}
            placeholder="左侧执行 ID"
            aria-label="左侧执行 ID"
          />
          <input
            className="input"
            style={{ maxWidth: '260px' }}
            value={rightId}
            onChange={(event) => setRightId(event.target.value)}
            placeholder="右侧执行 ID"
            aria-label="右侧执行 ID"
          />
          <button
            className="button"
            type="button"
            disabled={leftId.trim().length === 0 || rightId.trim().length === 0}
            onClick={() => setSubmitted({ left: leftId.trim(), right: rightId.trim() })}
          >
            对比
          </button>
        </div>

        {submitted ? (
          <ExecutionComparison left={submitted.left} right={submitted.right} />
        ) : (
          <p className="muted">输入两个执行 ID 后并排对比真实记录。</p>
        )}
      </section>

      <section className="card" aria-labelledby="generation-diff-title">
        <h2 id="generation-diff-title">生成差异</h2>
        <p className="muted">端点：GET /api/v1/generations/&#123;id&#125;/diff</p>

        <div className="row">
          <input
            className="input"
            style={{ maxWidth: '320px' }}
            value={generationId}
            onChange={(event) => setGenerationId(event.target.value)}
            placeholder="生成记录 ID"
            aria-label="生成记录 ID"
          />
          <button
            className="button"
            type="button"
            disabled={generationId.trim().length === 0}
            onClick={() => setSubmittedGeneration(generationId.trim())}
          >
            读取差异
          </button>
        </div>

        {submittedGeneration ? (
          <GenerationDiff generationId={submittedGeneration} />
        ) : (
          <p className="muted">输入生成记录 ID 后读取真实差异。</p>
        )}
      </section>
    </>
  );
}

function ExecutionComparison({ left, right }: { left: string; right: string }) {
  const { client } = useSession();
  const leftResource = useResource(() => client.getExecution(left), [client, left]);
  const rightResource = useResource(() => client.getExecution(right), [client, right]);

  return (
    <>
      <PageState state={leftResource.state} detail={`左侧：${leftResource.detail ?? '—'}`} />
      <PageState state={rightResource.state} detail={`右侧：${rightResource.detail ?? '—'}`} />

      {leftResource.data && rightResource.data ? (
        <table className="table">
          <thead>
            <tr>
              <th>字段</th>
              <th>左侧</th>
              <th>右侧</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <th>执行 ID</th>
              <td>{leftResource.data.execution_id}</td>
              <td>{rightResource.data.execution_id}</td>
            </tr>
            <tr>
              <th>状态</th>
              <td>
                <ExecutionStatus
                  status={leftResource.data.status}
                  errorCode={leftResource.data.error_code}
                />
              </td>
              <td>
                <ExecutionStatus
                  status={rightResource.data.status}
                  errorCode={rightResource.data.error_code}
                />
              </td>
            </tr>
            <tr>
              <th>能力</th>
              <td>
                {leftResource.data.capability_id} @ {leftResource.data.capability_version}
              </td>
              <td>
                {rightResource.data.capability_id} @ {rightResource.data.capability_version}
              </td>
            </tr>
            <tr>
              <th>输入摘要</th>
              <td>{leftResource.data.input_digest ?? '—'}</td>
              <td>{rightResource.data.input_digest ?? '—'}</td>
            </tr>
            <tr>
              <th>输出摘要</th>
              <td>{leftResource.data.output_digest ?? '—'}</td>
              <td>{rightResource.data.output_digest ?? '—'}</td>
            </tr>
            <tr>
              <th>输入摘要是否一致</th>
              <td colSpan={2}>
                {leftResource.data.input_digest === rightResource.data.input_digest ? '一致' : '不一致'}
              </td>
            </tr>
          </tbody>
        </table>
      ) : null}

      <button
        className="button"
        type="button"
        onClick={() => {
          leftResource.reload();
          rightResource.reload();
        }}
      >
        重新对比
      </button>
    </>
  );
}

function GenerationDiff({ generationId }: { generationId: string }) {
  const { client } = useSession();
  const diff = useResource(() => client.getGenerationDiff(generationId), [client, generationId]);

  return (
    <>
      <PageState state={diff.state} detail={diff.detail ?? undefined} />
      {diff.data !== null ? <pre className="code">{JSON.stringify(diff.data, null, 2)}</pre> : null}
      <button className="button" type="button" onClick={diff.reload}>
        重新读取
      </button>
    </>
  );
}
