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

test('未接线的列表端点如实显示失败，不冒充空列表', async ({ page }) => {
  await connect(page);

  await page.getByRole('link', { name: 'Project List' }).click();

  const stateBar = page.locator('.page-state').first();
  await expect(stateBar).toHaveAttribute('data-state', 'failed');
  await expect(stateBar).toContainText('端点未接线');
});

test('需求域无列表端点：只提供按 modelId 回读入口', async ({ page }) => {
  await connect(page);

  await page.getByRole('link', { name: 'Requirement List' }).click();

  const stateBar = page.locator('.page-state').first();
  await expect(stateBar).toHaveAttribute('data-state', 'read_only');
  await expect(stateBar).toContainText('宿主未提供需求列表端点');
});
