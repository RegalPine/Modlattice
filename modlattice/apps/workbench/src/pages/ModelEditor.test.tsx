import { fireEvent, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { ModelEditor } from './ModelEditor';
import { fakeResponse, renderWithSession } from '../test/utils';

const CANONICAL_UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

const OUTCOME = {
  execution_id: 'e-1',
  capability_id: 'requirement.model.create',
  capability_version: '1.0.0',
  status: 'SUCCEEDED',
  business_outcome: 'NOT_APPLICABLE',
  output: { modelId: 'm-1' },
  output_digest: 'd-1',
  reused: false,
  error_code: null,
};

let fetchMock: ReturnType<typeof vi.fn>;

beforeEach(() => {
  fetchMock = vi.fn();
  vi.stubGlobal('fetch', fetchMock);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

function requestBody(): Record<string, unknown> {
  const call = fetchMock.mock.calls.at(-1);
  const init = call?.[1] as RequestInit | undefined;
  return JSON.parse(String(init?.body ?? '{}')) as Record<string, unknown>;
}

describe('ModelEditor（需求建模）', () => {
  it('提交默认模板：补齐小写连字符 requirementId 并展示真实回执', async () => {
    fetchMock.mockResolvedValue(fakeResponse(200, { data: OUTCOME }));
    const user = userEvent.setup();
    renderWithSession(<ModelEditor path="/requirements/analysis" query={new URLSearchParams()} />);

    await user.click(screen.getByRole('button', { name: '创建需求模型' }));

    expect(await screen.findByTestId('outcome-execution-id')).toHaveTextContent('e-1');
    const body = requestBody();
    const identity = body.identity as Record<string, unknown>;
    expect(identity.requirementId).toMatch(CANONICAL_UUID);
    expect(body.category).toBe('FUNCTIONAL');
    expect(screen.getByTestId('readback-link')).toHaveAttribute('href', '#/requirements/m-1');
  });

  it('非法 JSON 时不发请求并显示失败原因', async () => {
    const user = userEvent.setup();
    renderWithSession(<ModelEditor path="/requirements/analysis" query={new URLSearchParams()} />);

    fireEvent.change(screen.getByLabelText('RequirementSpec（JSON）'), {
      target: { value: 'not json' },
    });
    await user.click(screen.getByRole('button', { name: '创建需求模型' }));

    expect(await screen.findByText(/不是合法 JSON/)).toBeInTheDocument();
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it('能力执行未成功时按失败呈现，不伪报成功', async () => {
    fetchMock.mockResolvedValue(
      fakeResponse(200, {
        data: { ...OUTCOME, status: 'FAILED', error_code: 'EXECUTION_FAILED', output: null },
      }),
    );
    const user = userEvent.setup();
    renderWithSession(<ModelEditor path="/requirements/analysis" query={new URLSearchParams()} />);

    await user.click(screen.getByRole('button', { name: '创建需求模型' }));

    expect(await screen.findByText(/能力执行未成功：FAILED/)).toBeInTheDocument();
    expect(screen.queryByTestId('readback-link')).toBeNull();
  });

  it('宿主回 503 时如实显示未接线', async () => {
    fetchMock.mockResolvedValue(
      fakeResponse(503, { error_code: 'CAPABILITY_UNAVAILABLE', message: '未装配' }),
    );
    const user = userEvent.setup();
    renderWithSession(<ModelEditor path="/requirements/analysis" query={new URLSearchParams()} />);

    await user.click(screen.getByRole('button', { name: '创建需求模型' }));

    expect(await screen.findByText(/503 CAPABILITY_UNAVAILABLE/)).toBeInTheDocument();
  });
});

const SOURCE_OUTCOME = {
  execution_id: 'e-src',
  capability_id: 'requirement.source.import',
  capability_version: '1.0.0',
  status: 'SUCCEEDED',
  business_outcome: 'NOT_APPLICABLE',
  output: {
    sourceId: 'src-1',
    sourceModelId: 'm-src',
    items: [{ statement: '系统应允许客户按订单号查询订单状态' }],
  },
  output_digest: 'd-src',
  reused: false,
  error_code: null,
};

describe('ModelEditor（来源导入）', () => {
  it('提交默认模板：POST /requirements/sources 并展示真实回执', async () => {
    fetchMock.mockResolvedValue(fakeResponse(200, { data: SOURCE_OUTCOME }));
    const user = userEvent.setup();
    renderWithSession(<ModelEditor path="/requirements/analysis" query={new URLSearchParams()} />);

    await user.click(screen.getByRole('button', { name: '导入需求来源' }));

    expect(await screen.findByTestId('source-execution-id')).toHaveTextContent('e-src');
    const url = String(fetchMock.mock.calls.at(-1)?.[0]);
    expect(url).toContain('/requirements/sources');
    // 默认模板必须带 sourceKind，否则不会真的导入。
    expect(requestBody().sourceKind).toBe('MARKDOWN');
    // 空白 sourceId 必须在发送前剔除（交服务端生成），否则空名写入被拒。
    expect(requestBody().sourceId).toBeUndefined();
  });

  it('非法 JSON 时不发请求并显示失败原因', async () => {
    const user = userEvent.setup();
    renderWithSession(<ModelEditor path="/requirements/analysis" query={new URLSearchParams()} />);

    fireEvent.change(screen.getByLabelText('SourceImportRequest（JSON）'), {
      target: { value: 'oops' },
    });
    await user.click(screen.getByRole('button', { name: '导入需求来源' }));

    expect(await screen.findByText(/不是合法 JSON/)).toBeInTheDocument();
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it('能力执行未成功时按失败呈现，不伪报成功', async () => {
    fetchMock.mockResolvedValue(
      fakeResponse(200, {
        data: { ...SOURCE_OUTCOME, status: 'FAILED', error_code: 'EXECUTION_FAILED', output: null },
      }),
    );
    const user = userEvent.setup();
    renderWithSession(<ModelEditor path="/requirements/analysis" query={new URLSearchParams()} />);

    await user.click(screen.getByRole('button', { name: '导入需求来源' }));

    expect(await screen.findByText(/能力执行未成功：FAILED/)).toBeInTheDocument();
  });
});

describe('ModelEditor（项目创建）', () => {
  it('无创建端点时只读说明，不提供伪造提交', () => {
    renderWithSession(<ModelEditor path="/projects/new" query={new URLSearchParams()} />);

    expect(screen.getByText(/宿主未提供项目创建端点/)).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: '创建需求模型' })).toBeNull();
  });
});
