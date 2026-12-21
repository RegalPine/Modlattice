/**
 * 评审页（PageType::Review）。
 *
 * 审批列表与裁决都走真实端点：`GET /api/v1/approvals?principal=`、
 * `POST /api/v1/approvals/{id}/decision`。Local 宿主未注入审批端口时回 503，
 * 本页如实显示失败原因，不伪造待办队列（MLT-02-05 人机协作）。
 */

import { useState } from 'react';

import { useSession } from '../auth/SessionProvider';
import { PageState } from '../components/PageState';
import { useResource } from '../hooks/useResource';
import { ApiError } from '../api/client';
import type { PageProps } from './pageProps';

/** 评审页。 */
export function Review({ query }: PageProps) {
  const { identity } = useSession();
  const initial = query.get('principal') ?? identity?.principal_id ?? '';
  const [principal, setPrincipal] = useState(initial);
  const [submitted, setSubmitted] = useState(initial);

  return (
    <section className="card" aria-labelledby="review-title">
      <h2 id="review-title">人工审批</h2>
      <p className="muted">
        端点：GET /api/v1/approvals?principal= · POST /api/v1/approvals/&#123;id&#125;/decision
      </p>

      <div className="row">
        <input
          className="input"
          style={{ maxWidth: '320px' }}
          value={principal}
          onChange={(event) => setPrincipal(event.target.value)}
          aria-label="审批主体"
          placeholder="principal id"
        />
        <button
          className="button"
          type="button"
          onClick={() => setSubmitted(principal.trim())}
          disabled={principal.trim().length === 0}
        >
          查询待审批
        </button>
      </div>

      {submitted ? (
        <ApprovalList principal={submitted} />
      ) : (
        <p className="muted">输入主体后查询真实待审批项（不展示伪造待办）。</p>
      )}
    </section>
  );
}

function ApprovalList({ principal }: { principal: string }) {
  const { client } = useSession();
  const approvals = useResource(() => client.listApprovals(principal), [client, principal]);
  const [deciding, setDeciding] = useState<string | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);

  const decide = async (approvalId: string, decision: 'APPROVED' | 'REJECTED') => {
    setDeciding(approvalId);
    setActionError(null);
    try {
      await client.decideApproval(approvalId, { decision, principal });
      approvals.reload();
    } catch (err) {
      setActionError(
        err instanceof ApiError ? `${err.status} ${err.errorCode}: ${err.message}` : String(err),
      );
    } finally {
      setDeciding(null);
    }
  };

  return (
    <>
      <PageState state={approvals.state} detail={approvals.detail ?? undefined} />

      {approvals.data && approvals.data.length > 0 ? (
        <table className="table">
          <thead>
            <tr>
              <th>审批 ID</th>
              <th>操作</th>
              <th>目标资源</th>
              <th>输入摘要</th>
              <th>状态</th>
              <th>裁决人</th>
              <th>决定</th>
            </tr>
          </thead>
          <tbody>
            {approvals.data.map((item) => (
              <tr key={item.approval_id}>
                <td>{item.approval_id}</td>
                <td>{item.operation}</td>
                <td>{item.target_resource}</td>
                <td>{item.input_digest}</td>
                <td>{item.status}</td>
                <td>{item.decided_by ?? '—'}</td>
                <td>
                  <div className="row">
                    <button
                      className="button"
                      type="button"
                      disabled={deciding === item.approval_id}
                      onClick={() => decide(item.approval_id, 'APPROVED')}
                    >
                      批准
                    </button>
                    <button
                      className="button"
                      type="button"
                      disabled={deciding === item.approval_id}
                      onClick={() => decide(item.approval_id, 'REJECTED')}
                    >
                      拒绝
                    </button>
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : null}

      {actionError ? <p className="error-text">裁决失败：{actionError}</p> : null}

      <button className="button" type="button" onClick={approvals.reload}>
        重新查询
      </button>
    </>
  );
}
