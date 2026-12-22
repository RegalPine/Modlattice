/**
 * 浏览器端到端（B11 §1 验收）。
 *
 * 需要**真实 Local 宿主**（`MODLATTICE_E2E_BASE_URL`，默认 `http://127.0.0.1:3847`），
 * 且宿主须显式放行本前端来源（默认不放行任何跨域）：
 * `MODLATTICE_CORS_ALLOWED_ORIGINS=http://127.0.0.1:5173`。
 * 未启动宿主时本套件必须失败，不得跳过冒充通过。
 *
 * 会话令牌只在内存，因此用例内一律用导航链接切换页面，不做整页重载。
 */

import { expect, test, type Page } from '@playwright/test';

const hostUrl = process.env.MODLATTICE_E2E_BASE_URL ?? 'http://127.0.0.1:3847';
// 生成段前置：由 `scripts/c8-browser-e2e.sh` 步骤 0 的真实生成写入 repo.db 后只读回取得，
// 不得在用例里凭记忆手填（手填一旦漂移就变成验一个不存在的记录）。
const generationId = process.env.MODLATTICE_E2E_GENERATION_ID ?? '';
const generationProjectId = process.env.MODLATTICE_E2E_PROJECT_ID ?? '';

/** 未连接 → 签发会话 → 进入总览；返回提交的主体 ID（用于校验真实回读）。 */
async function connect(page: Page): Promise<string> {
  await page.goto('/');
  await expect(page.getByRole('heading', { name: '连接 Modlattice 宿主' })).toBeVisible();
  await expect(page.getByRole('navigation', { name: '主导航' })).toHaveCount(0);

  const principalId = await page.getByLabel('主体 ID（principal）').inputValue();
  await page.getByLabel('宿主地址').fill(hostUrl);
  await page.getByRole('button', { name: '签发会话并连接' }).click();

  // 连接成功后跳到总览（连接页不再渲染）。
  await expect(page.getByRole('heading', { name: '总览' })).toBeVisible();
  return principalId;
}

test('未连接时只显示连接页；签发会话后进入总览并出现主导航', async ({ page }) => {
  const principalId = await connect(page);

  await expect(page.getByRole('navigation', { name: '主导航' })).toBeVisible();
  await expect(page.getByText(`宿主：${hostUrl}`)).toBeVisible();

  // 身份经 GET /api/v1/auth/verify 真实回读：设置页展示服务端返回的主体。
  await page.getByRole('link', { name: 'Settings' }).click();
  await expect(page.getByRole('row', { name: /^主体/ })).toContainText(principalId);
});

test('创建需求模型后按 modelId 真实回读落库资产', async ({ page }) => {
  await connect(page);

  await page.getByRole('link', { name: 'Analysis' }).click();
  await page.getByRole('button', { name: '创建需求模型' }).click();

  await expect(page.getByTestId('outcome-execution-id')).toBeVisible();
  await page.getByTestId('readback-link').click();

  await expect(page.getByTestId('requirement-model-id')).toBeVisible();
  await expect(page.getByTestId('requirement-revision-id')).not.toBeEmpty();
});

test('来源导入端点已接线：真实宿主按 Markdown 导入回显真实执行回执', async ({ page }) => {
  // B11 §1 主流程第一段（来源导入）接真实 Local 端点：Analysis 页提交默认 MARKDOWN 模板
  // → `POST /api/v1/requirements/sources`（经共享能力入口 `requirement.source.import` 真实写库）。
  await connect(page);

  await page.getByRole('link', { name: 'Analysis' }).click();
  await page.getByRole('button', { name: '导入需求来源' }).click();

  await expect(page.getByTestId('source-execution-id')).toBeVisible();
  // 必须真的 SUCCEEDED：不得出现「能力执行未成功」（空 sourceId 等入参错误会被如实暴露）。
  await expect(page.getByText(/能力执行未成功/)).toHaveCount(0);
});

test('生成段端点已接线：真实宿主按生成记录 ID 回读真实差异条目（不伪造、不冒充空）', async ({ page }) => {
  // B11 §1 主流程第三段（生成）接真实 Local 端点：`/engineering/history` 的「生成差异」面板
  // 打 `GET /api/v1/generations/{id}/diff`（serve 注入 generations 端口 → 200 真实行）。
  // 该记录由编排脚本步骤 0 的真实生成引擎写进同一个 repo.db；生成**写侧** REST 端点仍恒 503
  // （未裁决的写侧特性），因此本用例证的是浏览器→真实 Local 读侧端点→真库行的回读链。
  expect(
    generationId,
    'MODLATTICE_E2E_GENERATION_ID 未注入：本套件须经 scripts/c8-browser-e2e.sh 运行',
  ).toBeTruthy();
  await connect(page);

  await page.getByRole('link', { name: 'Generation History' }).click();
  await page.getByLabel('生成记录 ID').fill(generationId);
  const responded = page.waitForResponse((res) =>
    res.url().endsWith(`/api/v1/generations/${generationId}/diff`),
  );
  await page.getByRole('button', { name: '读取差异' }).click();
  expect((await responded).status(), '生成差异端点未回 200').toBe(200);

  const diff = page.locator('pre.code').last();
  await expect(diff).toContainText(generationId);
  // 差异条目只由已落库的 written_paths 构成（UPDATED），不是前端拼出来的占位内容。
  await expect(diff).toContainText('"action": "UPDATED"');
  // 不得被误判成「端点未接线」或空态。
  await expect(page.getByText('端点未接线')).toHaveCount(0);
});

test('项目列表真实回读：生成落库时创建的真实 Project 行出现在表格（非空态、非伪造）', async ({ page }) => {
  // 生成记录受 FK 约束必须挂在真实 Project 行上；该行由同一轮真实生成写入，
  // `GET /api/v1/projects` 因而回真实一条——列表页必须渲染成 ready + 真行，
  // 既不得退回空态，也不得把无关行凑数。
  expect(generationProjectId, 'MODLATTICE_E2E_PROJECT_ID 未注入').toBeTruthy();
  await connect(page);

  await page.getByRole('link', { name: 'Project List' }).click();

  const stateBar = page.locator('.page-state').first();
  await expect(stateBar).toHaveAttribute('data-state', 'ready');
  await expect(page.getByRole('row', { name: new RegExp(generationProjectId) })).toBeVisible();
});

test('端点已接线但返回空分页：真实空响应仍映射为 honest empty（不误判 failed、不伪造行）', async ({ page }) => {
  // 上一例已把真实宿主的项目列表翻成「有真行」，因此「空态」分支只剩受控响应可驱动。
  // 保留该不变量的原因不变：`useResource` 只在成功且空才映射 empty，
  // 空响应被渲染成 failed 或被编造出表格行都是伪证（MLT-10-02 §4）。
  await connect(page);

  await page.route((url) => url.pathname.endsWith('/api/v1/projects'), (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        items: [],
        pagination: { page: 1, page_size: 20, total_count: 0, total_pages: 0, has_next: false, has_prev: false },
      }),
    }),
  );
  await page.getByRole('link', { name: 'Project List' }).click();

  const stateBar = page.locator('.page-state').first();
  await expect(stateBar).toHaveAttribute('data-state', 'empty');
  await expect(page.locator('table tbody tr')).toHaveCount(0);
});

test('端点未接线（503）绝不冒充空表：真实 503 响应驱动 UI 显示失败并标注未接线', async ({ page }) => {
  // 反伪绿不变量：宿主未装配某读侧端口时回 503，前端必须显示失败并给出「端点未接线」，
  // 绝不当作「没有数据」的空表（`useResource`/`describeError`：503 → failed）。
  // serve 已接线四类列表，无真实 503 列表可打，故用真实构建产物 + 强制 503 响应忠实驱动该契约分支。
  await connect(page);

  await page.route((url) => url.pathname.endsWith('/api/v1/projects'), (route) =>
    route.fulfill({
      status: 503,
      contentType: 'application/json',
      body: JSON.stringify({ error_code: 'SERVICE_UNAVAILABLE', message: 'assets 端口未装配' }),
    }),
  );
  await page.getByRole('link', { name: 'Project List' }).click();

  const stateBar = page.locator('.page-state').first();
  await expect(stateBar).toHaveAttribute('data-state', 'failed');
  await expect(stateBar).toContainText('端点未接线');
  await expect(page.locator('table tbody tr')).toHaveCount(0);
});

test('审批端点已接线：真实宿主按 principal 查询回 200，空宿主如实显示空态（不伪造待办）', async ({ page }) => {
  // B11 §1 主流程第四段（审批）接真实 Local 端点：`/governance` 渲染评审页，
  // 挂载即 `GET /api/v1/approvals?principal=<当前主体>`（serve 注入 approvals 端口 → 200）。
  // 空宿主回空数组 → honest empty，绝不展示伪造待办队列（MLT-02-05）。
  await connect(page);

  await page.getByRole('link', { name: 'Governance' }).first().click();

  const stateBar = page.locator('.page-state').first();
  await expect(stateBar).toHaveAttribute('data-state', 'empty');
  await expect(page.locator('table tbody tr')).toHaveCount(0);
});

test('需求域无列表端点：只提供按 modelId 回读入口', async ({ page }) => {
  await connect(page);

  await page.getByRole('link', { name: 'Requirement List' }).click();

  const stateBar = page.locator('.page-state').first();
  await expect(stateBar).toHaveAttribute('data-state', 'read_only');
  await expect(stateBar).toContainText('宿主未提供需求列表端点');
});
