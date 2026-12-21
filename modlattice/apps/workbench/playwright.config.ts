import { defineConfig, devices } from '@playwright/test';

// 浏览器端到端（计划 B11 §验收 / B12 浏览器专项）。
// - 前端由 `npm run dev` 提供（默认 http://127.0.0.1:5173，可用 MODLATTICE_E2E_FRONTEND_URL 覆盖）；
// - 业务调用打到**真实 Local 宿主**：由 `MODLATTICE_E2E_BASE_URL` 指定（默认 127.0.0.1:3847），
//   在连接页填入；未启动宿主时本套件必须失败，而不是跳过冒充通过。
const frontendUrl = process.env.MODLATTICE_E2E_FRONTEND_URL ?? 'http://127.0.0.1:5173';

export default defineConfig({
  testDir: './tests',
  timeout: 60_000,
  expect: { timeout: 10_000 },
  fullyParallel: false,
  retries: 0,
  reporter: [['list']],
  use: {
    baseURL: frontendUrl,
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
  },
  // 用完整 Chromium（新版 headless），不依赖单独的 headless-shell 下载包。
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'], channel: 'chromium' } }],
  webServer: {
    command: 'npm run dev',
    url: frontendUrl,
    reuseExistingServer: true,
    timeout: 120_000,
  },
});
